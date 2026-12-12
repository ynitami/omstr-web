use crate::course::ControlRole;
use crate::geo::Xy;
use crate::run::Sample;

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub time: f64,
    pub sample: usize,
    pub distance_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoursePoint {
    pub role: ControlRole,
    pub position: Xy,
}

/// 円の中にいた一続きの区間ごとに候補を 1 つ出す。
/// コントロールは最接近、スタートは出た瞬間、フィニッシュは入った瞬間
fn candidates(point: CoursePoint, samples: &[Sample], radius: f64) -> Vec<Passage> {
    let mut visits: Vec<Vec<usize>> = Vec::new();
    let mut inside = false;
    for (index, sample) in samples.iter().enumerate() {
        let now_inside = sample.position.distance(point.position) <= radius;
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
            let index = match point.role {
                ControlRole::Start => *visit.last().unwrap(),
                ControlRole::Finish => visit[0],
                ControlRole::Control => *visit
                    .iter()
                    .min_by(|a, b| {
                        let da = samples[**a].position.distance(point.position);
                        let db = samples[**b].position.distance(point.position);
                        da.total_cmp(&db)
                    })
                    .unwrap(),
            };
            Passage { time: samples[index].time, sample: index, distance_m: samples[index].position.distance(point.position) }
        })
        .collect()
}

/// コース順の動的計画法。時刻が進むこと、直線距離 / 時間が上限速度を超えないことを守り、
/// 最接近の距離の和と飛ばしの罰の和が最小になる組を選ぶ。
/// 同じコントロールを 2 度通る蝶型もそのまま扱える
pub fn detect(course: &[CoursePoint], samples: &[Sample], settings: &PassageSettings) -> Vec<Option<Passage>> {
    let all: Vec<Vec<Passage>> = course.iter().map(|point| candidates(*point, samples, settings.radius_m)).collect();
    let count = course.len();

    let mut best: Vec<Vec<(f64, Option<(usize, usize)>)>> = Vec::with_capacity(count);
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
                    let straight = course[i].position.distance(course[j].position);
                    if straight / elapsed > settings.max_speed_mps {
                        continue;
                    }
                    let cost = best[j][k].0 + settings.skip_penalty * (i - j - 1) as f64;
                    if cost < choice.0 {
                        choice = (cost, Some((j, k)));
                    }
                }
            }
            row.push((choice.0 + candidate.distance_m, choice.1));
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
    passages
}

fn prefer_latest_start(course: &[CoursePoint], all: &[Vec<Passage>], passages: &mut [Option<Passage>]) {
    let Some(start) = course.iter().position(|p| p.role == ControlRole::Start) else { return };
    let next_time = passages[start + 1..].iter().flatten().map(|p| p.time).next().unwrap_or(f64::INFINITY);
    if let Some(latest) = all[start].iter().filter(|c| c.time < next_time).max_by(|a, b| a.time.total_cmp(&b.time)) {
        passages[start] = Some(*latest);
    }
}
