use serde::{Deserialize, Serialize};

use crate::causes::distance_to_line;
use crate::geo::{distance_to_segment, path_length, resample, Xy};
use crate::route::{profile, CostGrid, CostModel, RouteProfile};
use crate::terrain::Terrain;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CandidateKind {
    Easiest,
    Paths,
    LowClimb,
    Straight,
}

impl CandidateKind {
    pub const ALL: [CandidateKind; 4] = [CandidateKind::Easiest, CandidateKind::Paths, CandidateKind::LowClimb, CandidateKind::Straight];

    pub fn name(self) -> &'static str {
        match self {
            CandidateKind::Easiest => "easiest",
            CandidateKind::Paths => "paths",
            CandidateKind::LowClimb => "lowClimb",
            CandidateKind::Straight => "straight",
        }
    }

    pub fn from_name(name: &str) -> Option<CandidateKind> {
        CandidateKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CandidateSettings {
    pub discard_ratio: f64,
    pub same_mean_m: f64,
    pub same_max_m: f64,
    pub same_max_share: f64,
    pub max_count: usize,
    pub paths_path_factor: f64,
    pub paths_off_path_factor: f64,
    pub low_climb_factor: f64,
    pub straight_gain: f64,
    pub straight_reach_m: f64,
    pub sample_m: f64,
}

impl Default for CandidateSettings {
    fn default() -> Self {
        CandidateSettings {
            discard_ratio: 1.3,
            same_mean_m: 15.0,
            same_max_m: 40.0,
            same_max_share: 0.1,
            max_count: 3,
            paths_path_factor: 0.5,
            paths_off_path_factor: 1.5,
            low_climb_factor: 2.0,
            straight_gain: 0.2,
            straight_reach_m: 50.0,
            sample_m: 5.0,
        }
    }
}

impl CandidateSettings {
    pub fn paths_model(&self, model: &CostModel) -> CostModel {
        let off = self.paths_off_path_factor;
        CostModel {
            open: model.open * off,
            forest: model.forest * off,
            slow: model.slow * off,
            walk: model.walk * off,
            fight: model.fight * off,
            path: model.path * self.paths_path_factor,
            ..*model
        }
    }

    pub fn low_climb_model(&self, model: &CostModel) -> CostModel {
        CostModel { climb_per_m: model.climb_per_m * self.low_climb_factor, ..*model }
    }

    pub fn straight_weight(&self, from: Xy, to: Xy) -> impl Fn(Xy) -> f64 {
        let (gain, reach) = (self.straight_gain, self.straight_reach_m.max(1e-9));
        move |p: Xy| 1.0 + gain * distance_to_segment(p, from, to) / reach
    }
}

/// profile は既定の手間の係数で測る。same_as はこの線と同じとみなして畳んだほかの探し方
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub kind: CandidateKind,
    pub same_as: Vec<CandidateKind>,
    pub line: Vec<Xy>,
    pub profile: RouteProfile,
}

impl Candidate {
    pub fn covers(&self, kind: CandidateKind) -> bool {
        self.kind == kind || self.same_as.contains(&kind)
    }
}

/// 探し方ごとの線。格子の線と直線のうち、その探し方の手間で安い方を採る。通れない所を横切る線は捨てる
pub fn found_line(terrain: &Terrain, kind_model: &CostModel, grid_route: Option<Vec<Xy>>, from: Xy, to: Xy) -> Option<Vec<Xy>> {
    let straight = [from, to];
    let straight_open = !terrain.crosses_impassable(&straight);
    let route = grid_route.filter(|route| !terrain.crosses_impassable(route));
    match route {
        Some(route) if !straight_open => Some(route),
        Some(route) => {
            let cheaper = profile(terrain, kind_model, &route).equivalent_m < profile(terrain, kind_model, &straight).equivalent_m;
            Some(if cheaper { route } else { straight.to_vec() })
        }
        None => straight_open.then(|| straight.to_vec()),
    }
}

pub fn straight_route(terrain: &Terrain, model: &CostModel, settings: &CandidateSettings, from: Xy, to: Xy, cell_m: f64, margin_m: f64) -> Option<Vec<Xy>> {
    let margin = Xy::new(margin_m, margin_m);
    let min = Xy::new(from.x.min(to.x), from.y.min(to.y)) - margin;
    let max = Xy::new(from.x.max(to.x), from.y.max(to.y)) + margin;
    let mut grid = CostGrid::build(terrain, model, min, max, cell_m);
    grid.scale_cells(settings.straight_weight(from, to));
    grid.easiest_route(from, to)
}

/// 手間が最も走りやすい線の discard_ratio 倍を超える線を捨て、横の離れの小さい 2 本は手間の小さい方に畳み、手間の小さい順に max_count 本まで残す
pub fn choose(found: Vec<(CandidateKind, Vec<Xy>)>, terrain: &Terrain, model: &CostModel, settings: &CandidateSettings, leg_m: f64) -> Vec<Candidate> {
    let mut measured: Vec<Candidate> = found
        .into_iter()
        .map(|(kind, line)| {
            let profile = profile(terrain, model, &line);
            Candidate { kind, same_as: Vec::new(), line, profile }
        })
        .collect();
    let Some(easiest) = measured.iter().find(|c| c.kind == CandidateKind::Easiest).map(|c| c.profile.equivalent_m) else { return Vec::new() };
    measured.retain(|c| c.profile.equivalent_m <= easiest * settings.discard_ratio + 1e-9);
    measured.sort_by(|a, b| a.profile.equivalent_m.total_cmp(&b.profile.equivalent_m).then(a.kind.cmp(&b.kind)));
    let max_m = settings.same_max_m.max(settings.same_max_share * leg_m);
    let mut kept: Vec<Candidate> = Vec::new();
    for candidate in measured {
        match kept.iter_mut().find(|k| same_line(&k.line, &candidate.line, settings, max_m)) {
            Some(keeper) => keeper.same_as.push(candidate.kind),
            None => kept.push(candidate),
        }
    }
    kept.truncate(settings.max_count);
    kept
}

fn same_line(a: &[Xy], b: &[Xy], settings: &CandidateSettings, max_m: f64) -> bool {
    let (mean_ab, max_ab) = separation(a, b, settings.sample_m);
    let (mean_ba, max_ba) = separation(b, a, settings.sample_m);
    mean_ab.max(mean_ba) < settings.same_mean_m && max_ab.max(max_ba) < max_m
}

/// line の道のりに沿って sample_m ごとに置いた点から other までの距離の平均と最大
pub fn separation(line: &[Xy], other: &[Xy], sample_m: f64) -> (f64, f64) {
    let mut points = resample(line, sample_m);
    if let Some(&last) = line.last() {
        points.push(last);
    }
    if other.len() < 2 || points.is_empty() || path_length(other) <= 0.0 {
        let distances: Vec<f64> = points.iter().map(|p| other.first().map_or(0.0, |q| p.distance(*q))).collect();
        let max = distances.iter().copied().fold(0.0, f64::max);
        return (distances.iter().sum::<f64>() / distances.len().max(1) as f64, max);
    }
    let distances: Vec<f64> = points.iter().map(|p| distance_to_line(*p, other)).collect();
    let max = distances.iter().copied().fold(0.0, f64::max);
    (distances.iter().sum::<f64>() / distances.len() as f64, max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::MapFeatures;
    use crate::synth;

    fn bent(from: Xy, to: Xy, aside_m: f64) -> Vec<Xy> {
        vec![from, (from + to).scale(0.5) + Xy::new(0.0, aside_m), to]
    }

    #[test]
    fn a_candidate_dearer_than_1_3_times_the_easiest_is_dropped_and_a_cheaper_one_is_kept() {
        let terrain = Terrain::new(&MapFeatures::new(5.0), &synth::frame());
        let model = CostModel::default();
        let settings = CandidateSettings::default();
        let (from, to) = (Xy::new(0.0, 0.0), Xy::new(200.0, 0.0));
        let kept_aside = 70.0;
        let dropped_aside = 95.0;
        let found = vec![
            (CandidateKind::Easiest, vec![from, to]),
            (CandidateKind::Paths, bent(from, to, kept_aside)),
            (CandidateKind::LowClimb, bent(from, to, -dropped_aside)),
        ];
        let cost = |line: &[Xy]| profile(&terrain, &model, line).equivalent_m;
        let easiest = cost(&[from, to]);
        assert!(cost(&bent(from, to, kept_aside)) < 1.3 * easiest && cost(&bent(from, to, kept_aside)) > 1.15 * easiest);
        assert!(cost(&bent(from, to, -dropped_aside)) > 1.3 * easiest && cost(&bent(from, to, -dropped_aside)) < 1.45 * easiest);

        let chosen = choose(found, &terrain, &model, &settings, from.distance(to));
        let kinds: Vec<CandidateKind> = chosen.iter().map(|c| c.kind).collect();
        assert_eq!(kinds, [CandidateKind::Easiest, CandidateKind::Paths]);
        assert!(chosen.iter().all(|c| c.same_as.is_empty()), "{chosen:?}");
    }
}
