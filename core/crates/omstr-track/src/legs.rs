use crate::angles::{attack, exit, turning, Attack, Exit, Turning};
use crate::geo::{angle_difference, distance_to_segment, Xy};
use crate::run::{index_at_or_after, position_at, Sample};
use crate::terrain::{Terrain, Vegetation};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegSettings {
    pub window_s: f64,
    pub smoothing_s: f64,
    pub near_control_m: f64,
    pub off_direction_degrees: f64,
    pub min_direction_episode_s: f64,
    pub slow_fraction: f64,
    pub min_slow_episode_s: f64,
    pub turning_step_m: f64,
    pub attack_radius_m: f64,
}

impl Default for LegSettings {
    fn default() -> Self {
        LegSettings {
            window_s: 5.0,
            smoothing_s: 3.0,
            near_control_m: 35.0,
            off_direction_degrees: 60.0,
            min_direction_episode_s: 8.0,
            slow_fraction: 0.4,
            min_slow_episode_s: 6.0,
            turning_step_m: 20.0,
            attack_radius_m: 50.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Episode {
    pub from_s: f64,
    pub to_s: f64,
    pub where_: Xy,
    pub mean_off_degrees: f64,
    pub min_speed_mps: f64,
    pub estimated_loss_s: f64,
    pub vegetation: Option<Vegetation>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegFacts {
    pub time_s: f64,
    pub run_distance_m: f64,
    pub straight_distance_m: f64,
    pub speed_mps: f64,
    pub cruise_speed_mps: f64,
    pub ascent_m: Option<f64>,
    pub heart_rate_mean: Option<f64>,
    pub max_lateral_m: f64,
    pub off_direction: Vec<Episode>,
    pub slowdowns: Vec<Episode>,
    pub turning: Option<Turning>,
    pub exit: Option<Exit>,
    pub attack: Option<Attack>,
    pub terrain: Option<TerrainFacts>,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct VegetationShare {
    pub time_s: f64,
    pub distance_m: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainFacts {
    pub climb_m: Option<f64>,
    pub descent_m: Option<f64>,
    pub contour_crossings: usize,
    pub vegetation: Vec<(Vegetation, VegetationShare)>,
}

impl LegFacts {
    pub fn distance_ratio(&self) -> Option<f64> {
        (self.straight_distance_m > 1.0).then(|| self.run_distance_m / self.straight_distance_m)
    }
}

struct Moment {
    time: f64,
    position: Xy,
    heading: Option<f64>,
    speed: f64,
    near_control: bool,
}

pub struct LegInput<'a> {
    pub samples: &'a [Sample],
    pub from: Xy,
    pub to: Xy,
    pub start_time: f64,
    pub end_time: f64,
    pub terrain: Option<&'a Terrain>,
}

pub fn leg_facts(input: &LegInput, settings: &LegSettings) -> LegFacts {
    let LegInput { samples, from, to, start_time, end_time, terrain } = *input;
    let first = index_at_or_after(samples, start_time);
    let last = index_at_or_after(samples, end_time);
    let slice = &samples[first..=last.max(first)];

    let smoothed: Vec<Xy> = (first..=last.max(first)).map(|index| smoothed_position(samples, index, settings.smoothing_s)).collect();
    let run_distance_m = smoothed.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let straight_distance_m = smoothed[0].distance(smoothed[smoothed.len() - 1]);
    let time_s = end_time - start_time;
    let times: Vec<f64> = slice.iter().map(|s| s.time).collect();

    let moments: Vec<Moment> = slice
        .iter()
        .map(|sample| {
            let before = position_at(samples, sample.time - settings.window_s);
            let after = position_at(samples, sample.time + settings.window_s);
            let moved = before.distance(after);
            Moment {
                time: sample.time,
                position: sample.position,
                heading: (moved > 3.0).then(|| before.bearing_to(after)),
                speed: moved / (2.0 * settings.window_s),
                near_control: sample.position.distance(from) < settings.near_control_m
                    || sample.position.distance(to) < settings.near_control_m,
            }
        })
        .collect();

    let mut cruise: Vec<f64> = moments.iter().filter(|m| !m.near_control).map(|m| m.speed).collect();
    cruise.sort_by(f64::total_cmp);
    let cruise_speed_mps = cruise.get(cruise.len() / 2).copied().unwrap_or(run_distance_m / time_s.max(1.0));

    let near = |p: Xy| p.distance(from) < settings.near_control_m || p.distance(to) < settings.near_control_m;
    let turning = turning(&smoothed, settings.turning_step_m, near);
    let exit = exit(&smoothed, to);
    let attack = attack(&smoothed, &times, from, to, settings.attack_radius_m);
    let terrain_facts = terrain.map(|terrain| terrain_facts(samples, slice, &smoothed, terrain));

    let mut off_direction = episodes(&moments, start_time, to, settings.min_direction_episode_s, cruise_speed_mps, |m| {
        let heading = m.heading?;
        let off = angle_difference(heading, m.position.bearing_to(to));
        (!m.near_control && off > settings.off_direction_degrees).then_some(off)
    });
    let mut slowdowns = episodes(&moments, start_time, to, settings.min_slow_episode_s, cruise_speed_mps, |m| {
        (!m.near_control && cruise_speed_mps > 0.5 && m.speed < settings.slow_fraction * cruise_speed_mps).then_some(0.0)
    });

    if let Some(terrain) = terrain {
        for episode in off_direction.iter_mut().chain(slowdowns.iter_mut()) {
            episode.vegetation = Some(terrain.vegetation_at(episode.where_));
        }
    }

    let elevations: Vec<f64> = slice.iter().filter_map(|s| s.elevation).collect();
    let ascent_m = (elevations.len() >= 2).then(|| ascent(&elevations));
    let heart_rates: Vec<f64> = slice.iter().filter_map(|s| s.heart_rate).collect();
    let heart_rate_mean = (!heart_rates.is_empty()).then(|| heart_rates.iter().sum::<f64>() / heart_rates.len() as f64);
    let max_lateral_m = slice.iter().map(|s| distance_to_segment(s.position, from, to)).fold(0.0, f64::max);

    LegFacts {
        time_s,
        run_distance_m,
        straight_distance_m,
        speed_mps: run_distance_m / time_s.max(1.0),
        cruise_speed_mps,
        ascent_m,
        heart_rate_mean,
        max_lateral_m,
        off_direction,
        slowdowns,
        turning,
        exit,
        attack,
        terrain: terrain_facts,
    }
}

fn terrain_facts(samples: &[Sample], slice: &[Sample], smoothed: &[Xy], terrain: &Terrain) -> TerrainFacts {
    let elevation_trend = |time: f64| {
        let before = samples[index_at_or_after(samples, time - 10.0)].elevation?;
        let after = samples[index_at_or_after(samples, time + 10.0)].elevation?;
        Some(after - before)
    };
    let (mut up, mut down, mut crossings) = (0usize, 0usize, 0usize);
    let mut known = true;
    let mut shares = [VegetationShare::default(); Vegetation::ALL.len()];
    for (index, pair) in smoothed.windows(2).enumerate() {
        let count = terrain.contour_crossings(pair[0], pair[1]);
        if count > 0 {
            crossings += count;
            match elevation_trend(slice[index].time) {
                Some(trend) if trend >= 0.0 => up += count,
                Some(_) => down += count,
                None => known = false,
            }
        }
        let class = terrain.vegetation_at(pair[0].add(pair[1]).scale(0.5));
        let share = &mut shares[Vegetation::ALL.iter().position(|c| *c == class).unwrap()];
        share.time_s += slice[index + 1].time - slice[index].time;
        share.distance_m += pair[0].distance(pair[1]);
    }
    let interval = terrain.contour_interval_m;
    TerrainFacts {
        climb_m: known.then(|| up as f64 * interval),
        descent_m: known.then(|| down as f64 * interval),
        contour_crossings: crossings,
        vegetation: Vegetation::ALL.iter().copied().zip(shares).filter(|(_, share)| share.time_s > 0.0).collect(),
    }
}

/// 1 秒ごとの GPS の揺れをそのまま足すと走った距離が 1〜5 割増える
pub(crate) fn smoothed_position(samples: &[Sample], index: usize, half_window_s: f64) -> Xy {
    let center = samples[index].time;
    let (mut sum, mut count) = (Xy::default(), 0.0);
    for sample in samples[..index].iter().rev().take_while(|s| center - s.time <= half_window_s).chain(
        samples[index..].iter().take_while(|s| s.time - center <= half_window_s),
    ) {
        sum = sum.add(sample.position);
        count += 1.0;
    }
    sum.scale(1.0 / count)
}

fn episodes(
    moments: &[Moment],
    leg_start: f64,
    target: Xy,
    min_duration: f64,
    cruise_speed: f64,
    flagged: impl Fn(&Moment) -> Option<f64>,
) -> Vec<Episode> {
    let mut result = Vec::new();
    let mut current: Vec<(usize, f64)> = Vec::new();
    let mut close = |current: &mut Vec<(usize, f64)>| {
        if let (Some(&(a, _)), Some(&(b, _))) = (current.first(), current.last()) {
            let duration = moments[b].time - moments[a].time;
            if duration >= min_duration {
                let progress = moments[a].position.distance(target) - moments[b].position.distance(target);
                result.push(Episode {
                    from_s: moments[a].time - leg_start,
                    to_s: moments[b].time - leg_start,
                    where_: moments[(a + b) / 2].position,
                    mean_off_degrees: current.iter().map(|(_, off)| off).sum::<f64>() / current.len() as f64,
                    min_speed_mps: moments[a..=b].iter().map(|m| m.speed).fold(f64::INFINITY, f64::min),
                    estimated_loss_s: (duration - progress / cruise_speed.max(0.1)).max(0.0),
                    vegetation: None,
                });
            }
        }
        current.clear();
    };
    for (index, moment) in moments.iter().enumerate() {
        match flagged(moment) {
            Some(value) => {
                if let Some(&(previous, _)) = current.last() {
                    if moment.time - moments[previous].time > 2.5 {
                        close(&mut current);
                    }
                }
                current.push((index, value));
            }
            None => {
                if current.last().is_some_and(|&(previous, _)| moment.time - moments[previous].time > 2.5) {
                    close(&mut current);
                }
            }
        }
    }
    close(&mut current);
    result
}

fn ascent(elevations: &[f64]) -> f64 {
    let mut total = 0.0;
    let mut reference = elevations[0];
    for &elevation in &elevations[1..] {
        if elevation - reference >= 1.0 {
            total += elevation - reference;
            reference = elevation;
        } else if reference - elevation >= 1.0 {
            reference = elevation;
        }
    }
    total
}
