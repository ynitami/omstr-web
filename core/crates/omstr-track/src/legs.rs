use crate::angles::{attack, exit, turning, Attack, Exit, Turning};
use crate::geo::{angle_difference, distance_to_segment, path_length, signed_turn, Xy};
use crate::track::Track;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegSettings {
    pub window_s: f64,
    pub near_control_m: f64,
    pub off_direction_degrees: f64,
    pub min_direction_episode_s: f64,
    pub wide_off_degrees: f64,
    pub slow_fraction: f64,
    pub min_slow_episode_s: f64,
    pub stop_speed_mps: f64,
    pub min_stop_s: f64,
    pub reversal_degrees: f64,
    pub reversal_span_s: f64,
    pub hesitation_box_m: f64,
    pub hesitation_s: f64,
    pub hesitation_turning_degrees: f64,
    pub turning_step_m: f64,
    pub attack_radius_m: f64,
}

impl Default for LegSettings {
    fn default() -> Self {
        LegSettings {
            window_s: 5.0,
            near_control_m: 35.0,
            off_direction_degrees: 60.0,
            min_direction_episode_s: 8.0,
            wide_off_degrees: 45.0,
            slow_fraction: 0.4,
            min_slow_episode_s: 6.0,
            stop_speed_mps: 0.5,
            min_stop_s: 3.0,
            reversal_degrees: 120.0,
            reversal_span_s: 10.0,
            hesitation_box_m: 30.0,
            hesitation_s: 20.0,
            hesitation_turning_degrees: 270.0,
            turning_step_m: 20.0,
            attack_radius_m: 50.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EpisodeKind {
    OffDirection,
    Slowdown,
    Stop,
    Reversal,
    Hesitation,
}

impl EpisodeKind {
    pub fn name(self) -> &'static str {
        match self {
            EpisodeKind::OffDirection => "off_direction",
            EpisodeKind::Slowdown => "slowdown",
            EpisodeKind::Stop => "stop",
            EpisodeKind::Reversal => "reversal",
            EpisodeKind::Hesitation => "hesitation",
        }
    }
}

/// ブレや減速の候補。from_s と to_s は区間の始まり（前のコントロールの通過）からの秒
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Episode {
    pub kind: EpisodeKind,
    pub from_s: f64,
    pub to_s: f64,
    pub at: Xy,
    pub mean_off_degrees: Option<f64>,
    pub min_speed_mps: f64,
    pub estimated_loss_s: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    pub attack: Attack,
    pub expected_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegFacts {
    pub time_s: f64,
    pub run_distance_m: f64,
    pub straight_distance_m: f64,
    pub speed_mps: f64,
    pub cruise_speed_mps: f64,
    pub speed_variation: Option<f64>,
    pub stopped_s: f64,
    pub max_lateral_m: f64,
    pub mean_lateral_m: f64,
    pub mean_off_degrees: Option<f64>,
    pub wide_off_s: f64,
    pub ascent_m: Option<f64>,
    pub descent_m: Option<f64>,
    pub heart_rate: Option<HeartRate>,
    pub turning: Option<Turning>,
    pub exit: Option<Exit>,
    pub approach: Option<Approach>,
    pub episodes: Vec<Episode>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeartRate {
    pub mean: f64,
    pub max: f64,
    pub change: f64,
}

impl LegFacts {
    pub fn distance_ratio(&self) -> Option<f64> {
        (self.straight_distance_m > 1.0).then(|| self.run_distance_m / self.straight_distance_m)
    }

    pub fn episodes_of(&self, kind: EpisodeKind) -> impl Iterator<Item = &Episode> {
        self.episodes.iter().filter(move |e| e.kind == kind)
    }
}

/// 1 秒ごとの見方。heading と speed は前後 window_s 秒の移動から、still_speed は前後 2 秒の平滑な位置から
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub index: usize,
    pub time: f64,
    pub position: Xy,
    pub heading: Option<f64>,
    pub speed: f64,
    pub still_speed: f64,
    pub near_control: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegSpan {
    pub from: Xy,
    pub to: Xy,
    pub start_time: f64,
    pub end_time: f64,
}

pub fn moments(track: &Track, span: &LegSpan, settings: &LegSettings) -> Vec<Moment> {
    let first = track.index_at_or_after(span.start_time);
    let last = track.index_at_or_after(span.end_time).max(first);
    (first..=last)
        .map(|index| {
            let sample = track.samples[index];
            let before = track.position_at(sample.time - settings.window_s);
            let after = track.position_at(sample.time + settings.window_s);
            let moved = before.distance(after);
            let near = index.saturating_sub(2);
            let far = (index + 2).min(track.smoothed.len() - 1);
            let still_time = (track.samples[far].time - track.samples[near].time).max(1.0);
            Moment {
                index,
                time: sample.time,
                position: track.smoothed[index],
                heading: (moved > 3.0).then(|| before.bearing_to(after)),
                speed: moved / (2.0 * settings.window_s),
                still_speed: track.smoothed[near].distance(track.smoothed[far]) / still_time,
                near_control: track.smoothed[index].distance(span.from) < settings.near_control_m
                    || track.smoothed[index].distance(span.to) < settings.near_control_m,
            }
        })
        .collect()
}

pub fn leg_facts(track: &Track, span: &LegSpan, settings: &LegSettings) -> LegFacts {
    let LegSpan { from, to, start_time, end_time } = *span;
    let moments = moments(track, span, settings);
    let first = moments[0].index;
    let last = moments[moments.len() - 1].index;
    let smoothed = &track.smoothed[first..=last];
    let samples = &track.samples[first..=last];
    let times: Vec<f64> = samples.iter().map(|s| s.time).collect();

    let run_distance_m = path_length(smoothed);
    let straight_distance_m = smoothed[0].distance(smoothed[smoothed.len() - 1]);
    let time_s = end_time - start_time;

    let mut cruise: Vec<f64> = moments.iter().filter(|m| !m.near_control).map(|m| m.speed).collect();
    cruise.sort_by(f64::total_cmp);
    let cruise_speed_mps = cruise.get(cruise.len() / 2).copied().unwrap_or(run_distance_m / time_s.max(1.0));

    let speeds: Vec<f64> = moments.iter().map(|m| m.speed).collect();
    let speed_variation = coefficient_of_variation(&speeds);
    let stopped_s = moments.iter().filter(|m| m.still_speed < settings.stop_speed_mps).count() as f64;

    let laterals: Vec<f64> = smoothed.iter().map(|p| distance_to_segment(*p, from, to)).collect();
    let max_lateral_m = laterals.iter().copied().fold(0.0, f64::max);
    let mean_lateral_m = laterals.iter().sum::<f64>() / laterals.len() as f64;

    let offs: Vec<f64> = moments
        .iter()
        .filter(|m| !m.near_control)
        .filter_map(|m| Some(angle_difference(m.heading?, m.position.bearing_to(to))))
        .collect();
    let mean_off_degrees = (!offs.is_empty()).then(|| offs.iter().sum::<f64>() / offs.len() as f64);
    let wide_off_s = offs.iter().filter(|off| **off > settings.wide_off_degrees).count() as f64;

    let near = |p: Xy| p.distance(from) < settings.near_control_m || p.distance(to) < settings.near_control_m;
    let turning = turning(smoothed, settings.turning_step_m, near);
    let exit = exit(smoothed, to);
    let approach = attack(smoothed, &times, from, to, settings.attack_radius_m).map(|attack| {
        let entry_distance = attack_entry_distance(smoothed, to, settings.attack_radius_m);
        Approach { attack, expected_s: entry_distance / (run_distance_m / time_s.max(1.0)).max(0.1) }
    });

    let mut episodes = Vec::new();
    episodes.extend(spells(&moments, start_time, to, settings.min_direction_episode_s, cruise_speed_mps, EpisodeKind::OffDirection, |m| {
        let off = angle_difference(m.heading?, m.position.bearing_to(to));
        (!m.near_control && off > settings.off_direction_degrees).then_some(off)
    }));
    episodes.extend(spells(&moments, start_time, to, settings.min_slow_episode_s, cruise_speed_mps, EpisodeKind::Slowdown, |m| {
        (!m.near_control && cruise_speed_mps > 0.5 && m.speed < settings.slow_fraction * cruise_speed_mps).then_some(0.0)
    }));
    episodes.extend(spells(&moments, start_time, to, settings.min_stop_s, cruise_speed_mps, EpisodeKind::Stop, |m| {
        (!m.near_control && m.still_speed < settings.stop_speed_mps).then_some(0.0)
    }));
    episodes.extend(reversals(&moments, start_time, to, cruise_speed_mps, settings));
    episodes.extend(hesitations(&moments, start_time, to, cruise_speed_mps, settings));
    episodes.sort_by(|a, b| a.from_s.total_cmp(&b.from_s).then(a.kind.cmp(&b.kind)));

    let elevations: Vec<f64> = samples.iter().filter_map(|s| s.elevation).collect();
    let (ascent_m, descent_m) = match elevations.len() {
        0 | 1 => (None, None),
        _ => {
            let (up, down) = climb(&elevations);
            (Some(up), Some(down))
        }
    };
    let heart_rates: Vec<f64> = samples.iter().filter_map(|s| s.heart_rate).collect();
    let heart_rate = (!heart_rates.is_empty()).then(|| HeartRate {
        mean: heart_rates.iter().sum::<f64>() / heart_rates.len() as f64,
        max: heart_rates.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        change: heart_rates[heart_rates.len() - 1] - heart_rates[0],
    });

    LegFacts {
        time_s,
        run_distance_m,
        straight_distance_m,
        speed_mps: run_distance_m / time_s.max(1.0),
        cruise_speed_mps,
        speed_variation,
        stopped_s,
        max_lateral_m,
        mean_lateral_m,
        mean_off_degrees,
        wide_off_s,
        ascent_m,
        descent_m,
        heart_rate,
        turning,
        exit,
        approach,
        episodes,
    }
}

fn attack_entry_distance(path: &[Xy], to: Xy, radius: f64) -> f64 {
    path.iter().rposition(|p| p.distance(to) >= radius).and_then(|i| path.get(i + 1)).map_or(0.0, |p| p.distance(to))
}

fn coefficient_of_variation(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    if mean < 0.1 {
        return None;
    }
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
    Some(variance.sqrt() / mean)
}

fn episode(moments: &[Moment], a: usize, b: usize, leg_start: f64, target: Xy, cruise_speed: f64, kind: EpisodeKind, offs: Option<f64>) -> Episode {
    let duration = moments[b].time - moments[a].time;
    let progress = moments[a].position.distance(target) - moments[b].position.distance(target);
    Episode {
        kind,
        from_s: moments[a].time - leg_start,
        to_s: moments[b].time - leg_start,
        at: moments[(a + b) / 2].position,
        mean_off_degrees: offs,
        min_speed_mps: moments[a..=b].iter().map(|m| m.speed).fold(f64::INFINITY, f64::min),
        estimated_loss_s: (duration - progress / cruise_speed.max(0.1)).max(0.0),
    }
}

/// flagged が値を返す瞬間が続いた所を 1 つにまとめる。2.5 秒までの切れ目はつなぐ
fn spells(
    moments: &[Moment],
    leg_start: f64,
    target: Xy,
    min_duration: f64,
    cruise_speed: f64,
    kind: EpisodeKind,
    flagged: impl Fn(&Moment) -> Option<f64>,
) -> Vec<Episode> {
    let mut result = Vec::new();
    let mut current: Vec<(usize, f64)> = Vec::new();
    let mut close = |current: &mut Vec<(usize, f64)>| {
        if let (Some(&(a, _)), Some(&(b, _))) = (current.first(), current.last()) {
            if moments[b].time - moments[a].time >= min_duration {
                let offs = (kind == EpisodeKind::OffDirection)
                    .then(|| current.iter().map(|(_, off)| off).sum::<f64>() / current.len() as f64);
                result.push(episode(moments, a, b, leg_start, target, cruise_speed, kind, offs));
            }
        }
        current.clear();
    };
    for (index, moment) in moments.iter().enumerate() {
        let gap = current.last().is_some_and(|&(previous, _)| moment.time - moments[previous].time > 2.5);
        if gap {
            close(&mut current);
        }
        if let Some(value) = flagged(moment) {
            current.push((index, value));
        }
    }
    close(&mut current);
    result
}

/// 進む向きが reversal_span_s 秒のうちに reversal_degrees 以上変わった所
fn reversals(moments: &[Moment], leg_start: f64, target: Xy, cruise_speed: f64, settings: &LegSettings) -> Vec<Episode> {
    let span = settings.reversal_span_s as usize;
    let mut result: Vec<Episode> = Vec::new();
    let mut index = 0;
    while index + span < moments.len() {
        let (a, b) = (&moments[index], &moments[index + span]);
        let turned = match (a.heading, b.heading) {
            (Some(x), Some(y)) => angle_difference(x, y) >= settings.reversal_degrees,
            _ => false,
        };
        if turned && !a.near_control && !b.near_control {
            result.push(episode(moments, index, index + span, leg_start, target, cruise_speed, EpisodeKind::Reversal, None));
            index += span + 1;
            continue;
        }
        index += 1;
    }
    result
}

/// hesitation_s 秒のあいだ hesitation_box_m 四方に収まり、そのあいだに向きを何度も変えた所。
/// 立ち止まっているだけの所は除く
fn hesitations(moments: &[Moment], leg_start: f64, target: Xy, cruise_speed: f64, settings: &LegSettings) -> Vec<Episode> {
    let span = settings.hesitation_s as usize;
    let mut flagged = vec![false; moments.len()];
    for start in 0..moments.len().saturating_sub(span) {
        let window = &moments[start..=start + span];
        let (min, max) = window.iter().fold(
            (Xy::new(f64::INFINITY, f64::INFINITY), Xy::new(f64::NEG_INFINITY, f64::NEG_INFINITY)),
            |(min, max), m| (Xy::new(min.x.min(m.position.x), min.y.min(m.position.y)), Xy::new(max.x.max(m.position.x), max.y.max(m.position.y))),
        );
        if max.x - min.x > settings.hesitation_box_m || max.y - min.y > settings.hesitation_box_m {
            continue;
        }
        let travelled: f64 = window.windows(2).map(|pair| pair[0].position.distance(pair[1].position)).sum();
        let headings: Vec<f64> = window.iter().step_by(2).filter_map(|m| m.heading).collect();
        let turned: f64 = headings.windows(2).map(|pair| signed_turn(pair[0], pair[1]).abs()).sum();
        if travelled >= settings.hesitation_box_m && turned >= settings.hesitation_turning_degrees {
            flagged[start..=start + span].iter_mut().for_each(|f| *f = true);
        }
    }
    let mut result = Vec::new();
    let mut index = 0;
    while index < flagged.len() {
        if !flagged[index] {
            index += 1;
            continue;
        }
        let end = (index..flagged.len()).take_while(|i| flagged[*i]).last().unwrap();
        result.push(episode(moments, index, end, leg_start, target, cruise_speed, EpisodeKind::Hesitation, None));
        index = end + 1;
    }
    result
}

/// 1m 未満の上下は数えない
fn climb(elevations: &[f64]) -> (f64, f64) {
    let (mut up, mut down) = (0.0, 0.0);
    let mut reference = elevations[0];
    for &elevation in &elevations[1..] {
        if elevation - reference >= 1.0 {
            up += elevation - reference;
            reference = elevation;
        } else if reference - elevation >= 1.0 {
            down += reference - elevation;
            reference = elevation;
        }
    }
    (up, down)
}
