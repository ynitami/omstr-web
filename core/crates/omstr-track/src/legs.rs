use crate::geo::{angle_difference, distance_to_segment, Xy};
use crate::run::{index_at_or_after, position_at, Sample};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegSettings {
    pub window_s: f64,
    pub smoothing_s: f64,
    pub near_control_m: f64,
    pub off_direction_degrees: f64,
    pub min_direction_episode_s: f64,
    pub slow_fraction: f64,
    pub min_slow_episode_s: f64,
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

pub fn leg_facts(samples: &[Sample], from: Xy, to: Xy, start_time: f64, end_time: f64, settings: &LegSettings) -> LegFacts {
    let first = index_at_or_after(samples, start_time);
    let last = index_at_or_after(samples, end_time);
    let slice = &samples[first..=last.max(first)];

    let smoothed: Vec<Xy> = (first..=last.max(first)).map(|index| smoothed_position(samples, index, settings.smoothing_s)).collect();
    let run_distance_m = smoothed.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let straight_distance_m = smoothed[0].distance(smoothed[smoothed.len() - 1]);
    let time_s = end_time - start_time;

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

    let off_direction = episodes(&moments, start_time, to, settings.min_direction_episode_s, cruise_speed_mps, |m| {
        let heading = m.heading?;
        let off = angle_difference(heading, m.position.bearing_to(to));
        (!m.near_control && off > settings.off_direction_degrees).then_some(off)
    });
    let slowdowns = episodes(&moments, start_time, to, settings.min_slow_episode_s, cruise_speed_mps, |m| {
        (!m.near_control && cruise_speed_mps > 0.5 && m.speed < settings.slow_fraction * cruise_speed_mps).then_some(0.0)
    });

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
    }
}

/// 1 秒ごとの GPS の揺れをそのまま足すと走った距離が 1〜5 割増える
fn smoothed_position(samples: &[Sample], index: usize, half_window_s: f64) -> Xy {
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
