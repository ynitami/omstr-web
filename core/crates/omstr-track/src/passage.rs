use crate::course::ControlRole;
use crate::geo::Xy;
use crate::track::Track;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassageSettings {
    pub radius_m: f64,
    pub max_speed_mps: f64,
    pub skip_penalty: f64,
    pub suspect_distance_m: f64,
}

impl Default for PassageSettings {
    fn default() -> Self {
        PassageSettings { radius_m: 30.0, max_speed_mps: 7.0, skip_penalty: 1000.0, suspect_distance_m: 15.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassageSource {
    Detected,
    Manual,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub time: f64,
    pub sample: usize,
    pub distance_m: f64,
    pub source: PassageSource,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoursePoint {
    pub role: ControlRole,
    pub position: Xy,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Detection {
    pub passages: Vec<Option<Passage>>,
    pub cost: f64,
}

/// 円の中にいた一続きの区間ごとに候補を 1 つ出す。コントロールは最接近で、そこで立ち止まっていたら着いた時刻。
/// スタートは円を出た瞬間から、フィニッシュは円に入った瞬間から、そのときの速さで中心までの時刻をさかのぼる（進める）。
/// 縁の前後の生の点で「中心からの距離と時刻」に直線を当て、距離 0 の時刻を採る。最接近の時刻を越えては動かさない
fn candidates(point: CoursePoint, track: &Track, radius: f64) -> Vec<Passage> {
    let distance = |index: usize| track.smoothed[index].distance(point.position);
    let mut visits: Vec<Vec<usize>> = Vec::new();
    let mut inside = false;
    for index in 0..track.smoothed.len() {
        let now_inside = distance(index) <= radius;
        if now_inside {
            if !inside {
                visits.push(Vec::new());
            }
            visits.last_mut().unwrap().push(index);
        }
        inside = now_inside;
    }
    visits
        .into_iter()
        .map(|visit| {
            let closest = *visit.iter().min_by(|a, b| distance(**a).total_cmp(&distance(**b))).unwrap();
            let passage = |index: usize| Passage { time: track.samples[index].time, sample: index, distance_m: distance(index), source: PassageSource::Detected };
            match point.role {
                ControlRole::Control => match lingering(track, &visit, |index| distance(index) <= distance(closest) + LINGER_NEAR_M) {
                    Some(last) => {
                        let time = edge_time(track, point.position, visit[0], 1);
                        at(track, time.clamp(track.samples[visit[0]].time, track.samples[last].time), distance(closest))
                    }
                    None => Passage { time: closest_time(track, point.position, closest), ..passage(closest) },
                },
                ControlRole::Start => {
                    let exit = *visit.last().unwrap();
                    let time = edge_time(track, point.position, exit, -1);
                    at(track, time.clamp(track.samples[closest].time, track.samples[exit].time), distance(closest))
                }
                ControlRole::Finish => {
                    let entry = visit[0];
                    let time = edge_time(track, point.position, entry, 1);
                    at(track, time.clamp(track.samples[entry].time, track.samples[closest].time), distance(closest))
                }
            }
        })
        .collect()
}

const EDGE_SPEED_SPAN: usize = 5;

/// 最接近の点の前後の線分の上で、いちばん近い所の時刻
fn closest_time(track: &Track, center: Xy, index: usize) -> f64 {
    let mut best = (track.smoothed[index].distance(center), track.samples[index].time);
    for (a, b) in [(index.wrapping_sub(1), index), (index, index + 1)] {
        let (Some(pa), Some(pb)) = (track.smoothed.get(a), track.smoothed.get(b)) else { continue };
        let segment = *pb - *pa;
        let length_squared = segment.dot(segment);
        if length_squared <= 0.0 {
            continue;
        }
        let t = ((center - *pa).dot(segment) / length_squared).clamp(0.0, 1.0);
        let distance = (*pa + segment.scale(t)).distance(center);
        if distance < best.0 {
            let (ta, tb) = (track.samples[a].time, track.samples[b].time);
            best = (distance, ta + (tb - ta) * t);
        }
    }
    best.1
}
const LINGER_NEAR_M: f64 = 8.0;
const LINGER_SPEED_MPS: f64 = 1.0;
const LINGER_S: usize = 3;
const EDGE_RAMP_SHARE: f64 = 0.7;
const EDGE_BEYOND_S: f64 = 3.0;

/// 最接近の近くで、前後 2 秒の動きから見て止まっていた秒が LINGER_S 以上あれば、その最後の添字
fn lingering(track: &Track, visit: &[usize], near: impl Fn(usize) -> bool) -> Option<usize> {
    let last = track.smoothed.len() - 1;
    let still: Vec<usize> = visit
        .iter()
        .copied()
        .filter(|&index| {
            let (a, b) = (index.saturating_sub(2), (index + 2).min(last));
            near(index) && track.smoothed[a].distance(track.smoothed[b]) / ((b - a).max(1) as f64) < LINGER_SPEED_MPS
        })
        .collect();
    (still.len() >= LINGER_S).then(|| *still.last().unwrap())
}

/// direction が -1 ならスタート（縁より前が中心からの道）、1 ならフィニッシュ（縁より後が中心への道）
fn edge_time(track: &Track, center: Xy, edge: usize, direction: i32) -> f64 {
    let edge_time = track.samples[edge].time;
    let edge_distance = track.smoothed[edge].distance(center);
    let speed = speed_around(track, edge, direction);
    let ramp = EDGE_RAMP_SHARE * edge_distance / speed;
    let (from, to) = if direction < 0 { (edge_time - ramp, edge_time + EDGE_BEYOND_S) } else { (edge_time - EDGE_BEYOND_S, edge_time + ramp) };
    let points: Vec<(f64, f64)> =
        track.samples.iter().filter(|s| s.time >= from && s.time <= to).map(|s| (s.time - edge_time, s.position.distance(center))).collect();
    let simple = edge_time + direction as f64 * edge_distance / speed;
    let Some((intercept, slope)) = fit(&points) else { return simple };
    if slope * -(direction as f64) < 0.3 {
        return simple;
    }
    edge_time - intercept / slope
}

fn fit(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    if points.len() < 4 {
        return None;
    }
    let n = points.len() as f64;
    let mean_t = points.iter().map(|p| p.0).sum::<f64>() / n;
    let mean_d = points.iter().map(|p| p.1).sum::<f64>() / n;
    let spread: f64 = points.iter().map(|p| (p.0 - mean_t).powi(2)).sum();
    if spread <= 0.0 {
        return None;
    }
    let slope = points.iter().map(|p| (p.0 - mean_t) * (p.1 - mean_d)).sum::<f64>() / spread;
    Some((mean_d - slope * mean_t, slope))
}

/// 円の縁での速さ。direction が -1 なら縁より前、1 なら後の数秒から
fn speed_around(track: &Track, index: usize, direction: i32) -> f64 {
    let other = if direction < 0 { index.saturating_sub(EDGE_SPEED_SPAN) } else { (index + EDGE_SPEED_SPAN).min(track.smoothed.len() - 1) };
    let (a, b) = (index.min(other), index.max(other));
    let path: f64 = track.smoothed[a..=b].windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let elapsed = track.samples[b].time - track.samples[a].time;
    if elapsed > 0.0 {
        (path / elapsed).max(0.5)
    } else {
        0.5
    }
}

fn at(track: &Track, time: f64, distance_m: f64) -> Passage {
    Passage { time, sample: track.index_at_or_after(time), distance_m, source: PassageSource::Detected }
}

/// コース順の動的計画法。時刻が進むこと、直線距離 / 時間が上限速度を超えないことを守り、
type PointPassage = (usize, usize);

/// 最接近の距離の和と飛ばしの罰の和が最小になる組を選ぶ。同じコントロールを 2 度通る蝶型もそのまま扱える。
/// fixed にある添字は、その時刻だけを候補にする（本人の手直し）。手直しの前後では速さの上限を見ない
pub fn detect(course: &[CoursePoint], track: &Track, settings: &PassageSettings, fixed: &[(usize, f64)]) -> Detection {
    let all: Vec<Vec<Passage>> = course
        .iter()
        .enumerate()
        .map(|(i, point)| match fixed.iter().find(|(index, _)| *index == i) {
            Some(&(_, time)) => {
                let sample = track.index_at_or_after(time);
                vec![Passage {
                    time,
                    sample,
                    distance_m: track.position_at(time).distance(point.position),
                    source: PassageSource::Manual,
                }]
            }
            None => candidates(*point, track, settings.radius_m),
        })
        .collect();
    let count = course.len();
    let own_cost = |p: &Passage| if p.source == PassageSource::Manual { 0.0 } else { p.distance_m };

    let mut best: Vec<Vec<(f64, Option<PointPassage>)>> = Vec::with_capacity(count);
    for i in 0..count {
        let mut row = Vec::with_capacity(all[i].len());
        for candidate in &all[i] {
            let mut choice = (settings.skip_penalty * i as f64, None);
            for j in 0..i {
                for (k, previous) in all[j].iter().enumerate() {
                    let elapsed = candidate.time - previous.time;
                    if elapsed <= 0.0 {
                        continue;
                    }
                    let by_hand = candidate.source == PassageSource::Manual || previous.source == PassageSource::Manual;
                    let straight = course[i].position.distance(course[j].position);
                    if !by_hand && straight / elapsed > settings.max_speed_mps {
                        continue;
                    }
                    let cost = best[j][k].0 + settings.skip_penalty * (i - j - 1) as f64;
                    if cost < choice.0 {
                        choice = (cost, Some((j, k)));
                    }
                }
            }
            row.push((choice.0 + own_cost(candidate), choice.1));
        }
        best.push(row);
    }

    let mut end: Option<(usize, usize)> = None;
    let mut end_cost = settings.skip_penalty * count as f64;
    for (i, row) in best.iter().enumerate() {
        for (k, (cost, _)) in row.iter().enumerate() {
            let total = cost + settings.skip_penalty * (count - 1 - i) as f64;
            if total < end_cost {
                end_cost = total;
                end = Some((i, k));
            }
        }
    }

    let mut passages = vec![None; count];
    while let Some((i, k)) = end {
        passages[i] = Some(all[i][k]);
        end = best[i][k].1;
    }
    prefer_latest_start(course, &all, &mut passages);
    Detection { passages, cost: end_cost }
}

/// スタートの円には集合や準備で何度も出入りする。1 番へ向かって最後に出た時刻を採る
fn prefer_latest_start(course: &[CoursePoint], all: &[Vec<Passage>], passages: &mut [Option<Passage>]) {
    let Some(start) = course.iter().position(|p| p.role == ControlRole::Start) else { return };
    if passages[start].is_some_and(|p| p.source == PassageSource::Manual) {
        return;
    }
    let next_time = passages[start + 1..].iter().flatten().map(|p| p.time).next().unwrap_or(f64::INFINITY);
    if let Some(latest) = all[start].iter().filter(|c| c.time < next_time).max_by(|a, b| a.time.total_cmp(&b.time)) {
        passages[start] = Some(*latest);
    }
}
