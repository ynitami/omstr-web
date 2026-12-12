use serde::{Deserialize, Serialize};

use crate::geo::{distance_to_segment, path_length, Xy};
use crate::legs::{Episode, EpisodeKind};
use crate::map::Vegetation;
use crate::route::{profile, CostModel, RouteProfile};
use crate::terrain::Terrain;
use crate::track::Track;

pub const VOCABULARY: &str = "causes-1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    EasierRoute,
    Path,
    AvoidsRough,
    AvoidsClimb,
    Direction,
    Stop,
    Rough,
    Climb,
    Hesitation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CauseGroup {
    OffDirection,
    Slowdown,
}

impl CauseGroup {
    pub fn of(kind: EpisodeKind) -> CauseGroup {
        match kind {
            EpisodeKind::OffDirection | EpisodeKind::Reversal => CauseGroup::OffDirection,
            EpisodeKind::Slowdown | EpisodeKind::Stop | EpisodeKind::Hesitation => CauseGroup::Slowdown,
        }
    }
}

impl Cause {
    pub const ALL: [Cause; 9] = [
        Cause::EasierRoute,
        Cause::Path,
        Cause::AvoidsRough,
        Cause::AvoidsClimb,
        Cause::Direction,
        Cause::Stop,
        Cause::Rough,
        Cause::Climb,
        Cause::Hesitation,
    ];

    pub fn applies_to(self) -> &'static [CauseGroup] {
        match self {
            Cause::Stop => &[CauseGroup::OffDirection, CauseGroup::Slowdown],
            Cause::Rough | Cause::Climb | Cause::Hesitation => &[CauseGroup::Slowdown],
            Cause::EasierRoute | Cause::Path | Cause::AvoidsRough | Cause::AvoidsClimb | Cause::Direction => &[CauseGroup::OffDirection],
        }
    }

    pub fn unexplained_by_map(self) -> bool {
        matches!(self, Cause::Direction | Cause::Hesitation | Cause::Stop)
    }

    pub fn meaning(self) -> &'static str {
        match self {
            Cause::EasierRoute => "地図から求めた最も走りやすいルートの近く（意図したルート選択の可能性）",
            Cause::Path => "ずれた区間の半分以上が道の上",
            Cause::AvoidsRough => "目標へまっすぐ進むより藪や走りにくい植生を避けている",
            Cause::AvoidsClimb => "目標へまっすぐ進むより登りが少ない",
            Cause::Direction => "地図の上で避ける理由が見当たらない方向のずれ",
            Cause::Stop => "ほぼ立ち止まっている",
            Cause::Rough => "道の外の走りにくい植生の中での減速",
            Cause::Climb => "登りでの減速",
            Cause::Hesitation => "地図の上で遅くなる理由が見当たらない減速",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CauseThresholds {
    pub near_easiest_m: f64,
    pub path_share: f64,
    pub rough_share_gap: f64,
    pub climb_gap_m: f64,
    pub stop_speed_mps: f64,
    pub climb_gradient: f64,
    pub straight_ahead_min_m: f64,
    pub gradient_window_s: f64,
    pub thinning_m: f64,
}

impl Default for CauseThresholds {
    fn default() -> Self {
        CauseThresholds {
            near_easiest_m: 20.0,
            path_share: 0.5,
            rough_share_gap: 0.25,
            climb_gap_m: 7.5,
            stop_speed_mps: 0.4,
            climb_gradient: 0.08,
            straight_ahead_min_m: 150.0,
            gradient_window_s: 15.0,
            thinning_m: 5.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectionEvidence {
    pub near_easiest_m: Option<f64>,
    pub off_straight_m: f64,
    pub path_share: f64,
    pub actual: RouteProfile,
    pub straight_ahead: RouteProfile,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlowdownEvidence {
    pub mean_speed_mps: f64,
    pub on_path: bool,
    pub vegetation: Vegetation,
    pub gradient: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evidence {
    Direction(DirectionEvidence),
    Slowdown(SlowdownEvidence),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnosis {
    pub causes: Vec<Cause>,
    pub evidence: Evidence,
}

impl Diagnosis {
    pub fn unexplained_by_map(&self) -> bool {
        !self.causes.is_empty() && self.causes.iter().all(|cause| cause.unexplained_by_map())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LegPlace<'a> {
    pub terrain: &'a Terrain,
    pub model: &'a CostModel,
    pub thresholds: &'a CauseThresholds,
    pub from: Xy,
    pub to: Xy,
    pub start_time: f64,
    pub end_time: f64,
    pub easiest: Option<&'a [Xy]>,
}

pub fn track_between(track: &Track, from_time: f64, to_time: f64, thinning_m: f64) -> Vec<Xy> {
    let first = track.index_at_or_after(from_time);
    let last = track.index_at_or_after(to_time).max(first);
    let mut line: Vec<Xy> = Vec::new();
    for &p in &track.smoothed[first..=last] {
        if line.last().is_none_or(|q| q.distance(p) >= thinning_m) {
            line.push(p);
        }
    }
    if line.len() == 1 {
        line.push(track.smoothed[last]);
    }
    line
}

fn until_remaining(line: &[Xy], target: Xy, remaining: f64) -> &[Xy] {
    let end = line.iter().position(|p| p.distance(target) <= remaining).unwrap_or(line.len() - 1);
    &line[..=end.max(1).min(line.len() - 1)]
}

pub fn distance_to_line(p: Xy, line: &[Xy]) -> f64 {
    line.windows(2).map(|pair| distance_to_segment(p, pair[0], pair[1])).fold(f64::INFINITY, f64::min)
}

fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let (sum, count) = values.fold((0.0, 0usize), |(sum, count), v| (sum + v, count + 1));
    (count > 0).then(|| sum / count as f64)
}

pub fn diagnose(place: &LegPlace, track: &Track, episode: &Episode, window_s: f64) -> Diagnosis {
    let (from, to) = (place.start_time + episode.from_s, place.start_time + episode.to_s);
    let mean_speed_mps = mean_speed(track, from, to, window_s);
    match CauseGroup::of(episode.kind) {
        CauseGroup::OffDirection => diagnose_direction(place, track, episode, mean_speed_mps),
        CauseGroup::Slowdown => diagnose_slowdown(place, track, episode, mean_speed_mps),
    }
}

fn mean_speed(track: &Track, from: f64, to: f64, window_s: f64) -> f64 {
    let seconds = (to - from).max(0.0).ceil() as usize;
    mean((0..=seconds).map(|i| {
        let at = from + i as f64;
        track.position_at(at - window_s).distance(track.position_at(at + window_s)) / (2.0 * window_s)
    }))
    .unwrap_or(0.0)
}

fn diagnose_direction(place: &LegPlace, track: &Track, episode: &Episode, mean_speed_mps: f64) -> Diagnosis {
    let t = place.thresholds;
    let (from, to) = (place.start_time + episode.from_s, place.start_time + episode.to_s);
    let episode_line = track_between(track, from, to, t.thinning_m);
    let begin = episode_line[0];
    let reach = (2.0 * path_length(&episode_line)).max(t.straight_ahead_min_m).min(begin.distance(place.to));
    let ahead_end = begin + (place.to - begin).normalized().unwrap_or_default().scale(reach);
    let straight_ahead = profile(place.terrain, place.model, &[begin, ahead_end]);
    let rest_of_leg = track_between(track, from, place.end_time, t.thinning_m);
    let actual = profile(place.terrain, place.model, until_remaining(&rest_of_leg, place.to, begin.distance(place.to) - reach));
    let straight_line = [place.from, place.to];
    let off_straight_m = mean(episode_line.iter().map(|p| distance_to_line(*p, &straight_line))).unwrap_or(0.0);
    let near_easiest_m = place.easiest.and_then(|line| mean(episode_line.iter().map(|p| distance_to_line(*p, line))));
    let path_share = profile(place.terrain, place.model, &episode_line).path_share();

    let mut causes = Vec::new();
    if mean_speed_mps < t.stop_speed_mps {
        causes.push(Cause::Stop);
    } else if off_straight_m > t.near_easiest_m && near_easiest_m.is_some_and(|d| d <= t.near_easiest_m) {
        causes.push(Cause::EasierRoute);
    }
    if path_share >= t.path_share {
        causes.push(Cause::Path);
    }
    if straight_ahead.rough_share() - actual.rough_share() >= t.rough_share_gap {
        causes.push(Cause::AvoidsRough);
    }
    if straight_ahead.climb.expected_up_m() >= actual.climb.expected_up_m() + t.climb_gap_m {
        causes.push(Cause::AvoidsClimb);
    }
    if causes.is_empty() {
        causes.push(Cause::Direction);
    }
    Diagnosis { causes, evidence: Evidence::Direction(DirectionEvidence { near_easiest_m, off_straight_m, path_share, actual, straight_ahead }) }
}

fn diagnose_slowdown(place: &LegPlace, track: &Track, episode: &Episode, mean_speed_mps: f64) -> Diagnosis {
    let t = place.thresholds;
    let (from, to) = (place.start_time + episode.from_s, place.start_time + episode.to_s);
    let widened = (from - t.gradient_window_s, to + t.gradient_window_s);
    let gradient = map_gradient(place.terrain, track, from, to, t.thinning_m)
        .or_else(|| map_gradient(place.terrain, track, widened.0, widened.1, t.thinning_m))
        .or_else(|| gradient(track, from, to))
        .or_else(|| gradient(track, widened.0, widened.1));
    let on_path = place.terrain.distance_to_path(episode.at, place.model.path_tolerance_m).is_some();
    let vegetation = place.terrain.vegetation_at(episode.at);

    let mut causes = Vec::new();
    if episode.kind == EpisodeKind::Stop || mean_speed_mps < t.stop_speed_mps {
        causes.push(Cause::Stop);
    }
    if !on_path && vegetation.is_rough() {
        causes.push(Cause::Rough);
    }
    if gradient.is_some_and(|g| g >= t.climb_gradient) {
        causes.push(Cause::Climb);
    }
    if causes.is_empty() {
        causes.push(Cause::Hesitation);
    }
    Diagnosis { causes, evidence: Evidence::Slowdown(SlowdownEvidence { mean_speed_mps, on_path, vegetation, gradient }) }
}

fn map_gradient(terrain: &Terrain, track: &Track, from: f64, to: f64, thinning_m: f64) -> Option<f64> {
    let (a, b) = (track.smoothed[track.index_at_or_after(from)], track.smoothed[track.index_at_or_after(to)]);
    let heights = terrain.heights();
    if !(heights.direction_known_at(a) && heights.direction_known_at(b)) {
        return None;
    }
    let span = a.distance(b);
    let climb = terrain.climb_along(&track_between(track, from, to, thinning_m));
    (span >= 10.0 && climb.unsure_m <= climb.up_m + climb.down_m).then(|| (climb.up_m - climb.down_m) / span)
}

fn gradient(track: &Track, from: f64, to: f64) -> Option<f64> {
    let (a, b) = (track.index_at_or_after(from), track.index_at_or_after(to));
    let span = track.smoothed[a].distance(track.smoothed[b]);
    let rise = track.samples[b].elevation? - track.samples[a].elevation?;
    (span >= 10.0).then(|| rise / span)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VegetationShare {
    pub time_s: f64,
    pub distance_m: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainFacts {
    pub contour_crossings: usize,
    pub climb_m: Option<f64>,
    pub descent_m: Option<f64>,
    pub vegetation: Vec<(Vegetation, VegetationShare)>,
}

pub fn terrain_facts(terrain: &Terrain, track: &Track, start_time: f64, end_time: f64) -> TerrainFacts {
    let first = track.index_at_or_after(start_time);
    let last = track.index_at_or_after(end_time).max(first);
    let trend = |time: f64| {
        let before = track.samples[track.index_at_or_after(time - 10.0)].elevation?;
        let after = track.samples[track.index_at_or_after(time + 10.0)].elevation?;
        Some(after - before)
    };
    let (mut up, mut down, mut crossings, mut known) = (0usize, 0usize, 0usize, true);
    let mut shares = [VegetationShare::default(); Vegetation::ALL.len()];
    for index in first..last {
        let (a, b) = (track.smoothed[index], track.smoothed[index + 1]);
        let count = terrain.contour_crossings(a, b);
        if count > 0 {
            crossings += count;
            match trend(track.samples[index].time) {
                Some(rise) if rise >= 0.0 => up += count,
                Some(_) => down += count,
                None => known = false,
            }
        }
        let class = terrain.vegetation_at((a + b).scale(0.5));
        let share = &mut shares[Vegetation::ALL.iter().position(|c| *c == class).unwrap_or(0)];
        share.time_s += track.samples[index + 1].time - track.samples[index].time;
        share.distance_m += a.distance(b);
    }
    TerrainFacts {
        contour_crossings: crossings,
        climb_m: known.then_some(up as f64 * terrain.contour_interval_m),
        descent_m: known.then_some(down as f64 * terrain.contour_interval_m),
        vegetation: Vegetation::ALL.into_iter().zip(shares).filter(|(_, share)| share.time_s > 0.0).collect(),
    }
}
