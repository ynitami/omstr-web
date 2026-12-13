use serde::{Deserialize, Serialize};

use crate::geo::{angle_difference, Xy};
use crate::track::Track;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProposalSettings {
    pub visit_radius_m: f64,
    pub unknown_min_m: f64,
    pub stop_s: f64,
    pub stop_speed_mps: f64,
    pub turn_degrees: f64,
    pub turn_span_m: f64,
    pub turn_step_m: f64,
    pub merge_m: f64,
    pub same_control_m: f64,
}

impl Default for ProposalSettings {
    fn default() -> Self {
        ProposalSettings {
            visit_radius_m: 30.0,
            unknown_min_m: 50.0,
            stop_s: 10.0,
            stop_speed_mps: 0.5,
            turn_degrees: 120.0,
            turn_span_m: 20.0,
            turn_step_m: 5.0,
            merge_m: 30.0,
            same_control_m: 10.0,
        }
    }
}

/// 知っているコントロールの出どころ。Course はこのコースのファイル、Map は地図に刷られた記号、OtherCourse は本人が足したほかのコースのファイル
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownSource {
    Course,
    Map,
    OtherCourse,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KnownControl {
    pub code: String,
    pub position: Xy,
    pub source: KnownSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposedHow {
    Known(KnownSource),
    Stop,
    Turn,
}

/// コースのコントロールに、地図の記号とほかのコースのコントロールを足す。コースにある記号か、すでにあるコントロールから same_m 未満の所は同じコントロールとして足さない
pub fn known_controls(course: &[(String, Xy)], extra: impl IntoIterator<Item = KnownControl>, same_m: f64) -> Vec<KnownControl> {
    let mut known: Vec<KnownControl> =
        course.iter().map(|(code, position)| KnownControl { code: code.clone(), position: *position, source: KnownSource::Course }).collect();
    for control in extra {
        if known.iter().any(|k| k.code == control.code || k.position.distance(control.position) < same_m) {
            continue;
        }
        known.push(control);
    }
    known
}

/// 並びの案の 1 つ。知らない所の position は止まりの真ん中か、向きを変えた所
#[derive(Clone, Debug, PartialEq)]
pub struct ProposedControl {
    pub how: ProposedHow,
    pub code: String,
    pub position: Xy,
    pub time: f64,
}

/// 知っているコントロールを半径の中を通った順に並べ、その間の離れた所で止まったか大きく向きを変えた所を候補として挟む
pub fn propose(track: &Track, known: &[KnownControl], settings: &ProposalSettings) -> Vec<ProposedControl> {
    let visits = visits(track, known, settings.visit_radius_m);
    let (Some(&(first, _)), Some(&(last, _))) = (visits.first(), visits.last()) else { return Vec::new() };
    let far = |p: Xy| known.iter().all(|k| p.distance(k.position) >= settings.unknown_min_m);
    let mut unknown: Vec<ProposedControl> = stops(track, first, last, settings).into_iter().chain(turns(track, first, last, settings)).filter(|c| far(c.position)).collect();
    unknown.sort_by(|a, b| a.time.total_cmp(&b.time));
    let unknown = merged(unknown, settings.merge_m);
    let mut all: Vec<ProposedControl> = visits
        .into_iter()
        .map(|(index, control)| ProposedControl {
            how: ProposedHow::Known(known[control].source),
            code: known[control].code.clone(),
            position: known[control].position,
            time: track.samples[index].time,
        })
        .chain(unknown)
        .collect();
    all.sort_by(|a, b| a.time.total_cmp(&b.time));
    let mut number = 0;
    for control in all.iter_mut().filter(|c| !matches!(c.how, ProposedHow::Known(_))) {
        number += 1;
        control.code = format!("u{number}");
    }
    all
}

fn visits(track: &Track, known: &[KnownControl], radius: f64) -> Vec<(usize, usize)> {
    let mut visits: Vec<(usize, usize)> = Vec::new();
    for (control, center) in known.iter().map(|k| &k.position).enumerate() {
        let mut best: Option<(usize, f64)> = None;
        for (index, point) in track.smoothed.iter().enumerate() {
            let distance = point.distance(*center);
            if distance <= radius {
                if best.is_none_or(|(_, d)| distance < d) {
                    best = Some((index, distance));
                }
            } else if let Some((at, _)) = best.take() {
                visits.push((at, control));
            }
        }
        if let Some((at, _)) = best {
            visits.push((at, control));
        }
    }
    visits.sort();
    visits.dedup_by(|later, earlier| later.1 == earlier.1);
    visits
}

fn stops(track: &Track, first: usize, last: usize, settings: &ProposalSettings) -> Vec<ProposedControl> {
    let radius = settings.stop_speed_mps * settings.stop_s;
    let mut result = Vec::new();
    let mut index = first;
    while index <= last {
        let anchor = track.smoothed[index];
        let stop_end = (index..=last).take_while(|&i| track.smoothed[i].distance(anchor) <= radius).last().unwrap_or(index);
        if track.samples[stop_end].time - track.samples[index].time < settings.stop_s {
            index += 1;
            continue;
        }
        let span = &track.smoothed[index..=stop_end];
        let center = span.iter().fold(Xy::default(), |sum, p| sum + *p).scale(1.0 / span.len() as f64);
        let time = (track.samples[index].time + track.samples[stop_end].time) / 2.0;
        result.push(ProposedControl { how: ProposedHow::Stop, code: String::new(), position: center, time });
        index = stop_end + 1;
    }
    result
}

fn turns(track: &Track, first: usize, last: usize, settings: &ProposalSettings) -> Vec<ProposedControl> {
    let points = resample_timed(&track.smoothed[first..=last], &track.samples[first..=last].iter().map(|s| s.time).collect::<Vec<_>>(), settings.turn_step_m);
    let reach = ((settings.turn_span_m / 2.0) / settings.turn_step_m).round().max(1.0) as usize;
    let mut flagged: Vec<(usize, f64)> = Vec::new();
    for i in reach..points.len().saturating_sub(reach) {
        let before = points[i - reach].1.bearing_to(points[i].1);
        let after = points[i].1.bearing_to(points[i + reach].1);
        let turned = angle_difference(before, after);
        if turned >= settings.turn_degrees {
            flagged.push((i, turned));
        }
    }
    let mut result: Vec<(ProposedControl, f64)> = Vec::new();
    let mut previous: Option<usize> = None;
    for (i, turned) in flagged {
        let joined = previous.is_some_and(|p| i <= p + reach);
        previous = Some(i);
        let candidate = ProposedControl { how: ProposedHow::Turn, code: String::new(), position: points[i].1, time: points[i].0 };
        match result.last_mut() {
            Some(last) if joined => {
                if turned > last.1 {
                    *last = (candidate, turned);
                }
            }
            _ => result.push((candidate, turned)),
        }
    }
    result.into_iter().map(|(candidate, _)| candidate).collect()
}

/// 続いて近い候補は 1 つにまとめる。止まった所があればそれを残す
fn merged(candidates: Vec<ProposedControl>, within_m: f64) -> Vec<ProposedControl> {
    let mut result: Vec<ProposedControl> = Vec::new();
    for candidate in candidates {
        match result.last_mut() {
            Some(last) if last.position.distance(candidate.position) < within_m => {
                if last.how == ProposedHow::Turn && candidate.how == ProposedHow::Stop {
                    *last = candidate;
                }
            }
            _ => result.push(candidate),
        }
    }
    result
}

/// 道のりに沿って step_m ごとに置き直した (時刻, 位置)。最初の点は残す
pub fn resample_timed(positions: &[Xy], times: &[f64], step_m: f64) -> Vec<(f64, Xy)> {
    let Some(&first) = positions.first() else { return Vec::new() };
    let mut result = vec![(times[0], first)];
    let mut carried = 0.0;
    for (pair, time) in positions.windows(2).zip(times.windows(2)) {
        let (a, b) = (pair[0], pair[1]);
        let length = a.distance(b);
        let mut along = step_m - carried;
        while along <= length {
            let t = along / length;
            result.push((time[0] + (time[1] - time[0]) * t, a + (b - a).scale(t)));
            along += step_m;
        }
        carried = (carried + length) % step_m;
    }
    result
}
