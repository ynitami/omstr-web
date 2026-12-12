//! ブレと減速の一つ一つに、理由の候補と根拠の数字を付ける。決めるのは読む側（人や AI）
use crate::geo::{distance_to_segment, Xy};
use crate::legs::Episode;
use crate::route::{profile, CostModel, RouteProfile};
use crate::legs::smoothed_position;
use crate::run::{index_at_or_after, position_at, Sample};
use crate::terrain::{Terrain, Vegetation};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// 地図上で最も走りやすいルートの近くを通っている
    EasierRoute,
    Path,
    AvoidsRough,
    AvoidsClimb,
    /// 地図の上で避ける理由が見当たらない方向のずれ
    Direction,
    Stop,
    Rough,
    Climb,
    /// 地図の上で遅くなる理由が見当たらない減速
    Hesitation,
}

/// 分類名を変えたら上げる。蓄積した結果を版ごとに読み分けるため
pub const VOCABULARY: &str = "causes-1";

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

    pub fn applies_to(self) -> &'static str {
        match self {
            Cause::Stop | Cause::Rough | Cause::Climb | Cause::Hesitation => "slowdown",
            _ => "off_direction",
        }
    }

    /// 地図の上で説明が付かない、選手の判断や読図に原因がありそうなもの
    pub fn unexplained(self) -> bool {
        matches!(self, Cause::Direction | Cause::Hesitation | Cause::Stop)
    }

    pub fn meaning(self) -> &'static str {
        match self {
            Cause::EasierRoute => "地図から求めた最も走りやすいルートの近く（意図したルート選択の可能性）",
            Cause::Path => "ずれた区間の半分以上が道の上",
            Cause::AvoidsRough => "目標へまっすぐ進むより藪や走りにくい植生を避けている",
            Cause::AvoidsClimb => "目標へまっすぐ進むより等高線を横切る数が少ない",
            Cause::Direction => "地図の上で避ける理由が見当たらない方向のずれ",
            Cause::Stop => "ほぼ立ち止まっている",
            Cause::Rough => "道の外の走りにくい植生の中での減速",
            Cause::Climb => "登りでの減速",
            Cause::Hesitation => "地図の上で遅くなる理由が見当たらない減速",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Cause::EasierRoute => "easier_route",
            Cause::Path => "path",
            Cause::AvoidsRough => "avoids_rough",
            Cause::AvoidsClimb => "avoids_climb",
            Cause::Direction => "direction",
            Cause::Stop => "stop",
            Cause::Rough => "rough",
            Cause::Climb => "climb",
            Cause::Hesitation => "hesitation",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Evidence {
    Direction {
        near_easiest_m: Option<f64>,
        path_share: f64,
        actual: RouteProfile,
        straight_ahead: RouteProfile,
    },
    Slow {
        mean_speed_mps: f64,
        on_path: bool,
        vegetation: Vegetation,
        gradient: Option<f64>,
        contour_crossings: usize,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnosis {
    pub causes: Vec<Cause>,
    pub evidence: Evidence,
}

pub struct Thresholds {
    pub near_easiest_m: f64,
    pub path_share: f64,
    pub rough_share_gap: f64,
    pub crossing_gap: usize,
    pub stop_speed_mps: f64,
    pub climb_gradient: f64,
}

pub const THRESHOLDS: Thresholds = Thresholds {
    near_easiest_m: 20.0,
    path_share: 0.5,
    rough_share_gap: 0.25,
    crossing_gap: 2,
    stop_speed_mps: 0.4,
    climb_gradient: 0.08,
};

/// 前後 3 秒でならし、5m ごとに間引いた軌跡
pub fn track_between(samples: &[Sample], from_time: f64, to_time: f64) -> Vec<Xy> {
    let first = index_at_or_after(samples, from_time);
    let last = index_at_or_after(samples, to_time);
    let mut line: Vec<Xy> = Vec::new();
    for index in first..=last.max(first) {
        let p = smoothed_position(samples, index, 3.0);
        if line.last().is_none_or(|q| q.distance(p) >= 5.0) {
            line.push(p);
        }
    }
    if line.len() == 1 {
        line.push(smoothed_position(samples, last, 3.0));
    }
    line
}

/// 目標までの残りが `remaining` になるまでの部分
fn until_remaining(line: &[Xy], target: Xy, remaining: f64) -> Vec<Xy> {
    let end = line.iter().position(|p| p.distance(target) <= remaining).unwrap_or(line.len() - 1);
    line[..=end.max(1).min(line.len() - 1)].to_vec()
}

pub fn distance_to_line(p: Xy, line: &[Xy]) -> f64 {
    line.windows(2).map(|pair| distance_to_segment(p, pair[0], pair[1])).fold(f64::INFINITY, f64::min)
}

/// 方向のずれ。ずれ始めた所から目標へまっすぐ進んだ場合と、同じだけ目標に近づくまでの実際の進路を、地図の中身で比べる
pub fn diagnose_direction(
    terrain: &Terrain,
    model: &CostModel,
    samples: &[Sample],
    leg_start: f64,
    episode: &Episode,
    target: Xy,
    easiest: Option<&[Xy]>,
) -> Diagnosis {
    let episode_line = track_between(samples, leg_start + episode.from_s, leg_start + episode.to_s);
    let begin = episode_line[0];
    let length: f64 = episode_line.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let reach = (2.0 * length).max(150.0).min(begin.distance(target));
    let ahead_end = begin.add(target.sub(begin).normalized().unwrap_or_default().scale(reach));
    let straight_ahead = profile(terrain, model, &[begin, ahead_end]);
    let rest_of_leg = track_between(samples, leg_start + episode.from_s, f64::INFINITY);
    let actual = profile(terrain, model, &until_remaining(&rest_of_leg, target, begin.distance(target) - reach));
    let near_easiest_m =
        easiest.map(|line| episode_line.iter().map(|p| distance_to_line(*p, line)).sum::<f64>() / episode_line.len() as f64);
    let path_share = profile(terrain, model, &episode_line).path_share();

    let t = &THRESHOLDS;
    let mut causes = Vec::new();
    if near_easiest_m.is_some_and(|d| d <= t.near_easiest_m) {
        causes.push(Cause::EasierRoute);
    }
    if path_share >= t.path_share {
        causes.push(Cause::Path);
    }
    if straight_ahead.rough_share() - actual.rough_share() >= t.rough_share_gap {
        causes.push(Cause::AvoidsRough);
    }
    if straight_ahead.contour_crossings >= actual.contour_crossings + t.crossing_gap {
        causes.push(Cause::AvoidsClimb);
    }
    if causes.is_empty() {
        causes.push(Cause::Direction);
    }
    Diagnosis { causes, evidence: Evidence::Direction { near_easiest_m, path_share, actual, straight_ahead } }
}

/// 減速。前後 15 秒の標高の変化と、その場所の地図の中身から
pub fn diagnose_slowdown(terrain: &Terrain, model: &CostModel, samples: &[Sample], leg_start: f64, episode: &Episode) -> Diagnosis {
    let (from, to) = (leg_start + episode.from_s, leg_start + episode.to_s);
    let seconds = (to - from).max(1.0).ceil() as usize;
    let mean_speed_mps = (0..=seconds)
        .map(|i| {
            let t = from + i as f64;
            position_at(samples, t - 3.0).distance(position_at(samples, t + 3.0)) / 6.0
        })
        .sum::<f64>()
        / (seconds + 1) as f64;
    let (wa, wb) = (index_at_or_after(samples, from - 15.0), index_at_or_after(samples, to + 15.0));
    let span = samples[wa].position.distance(samples[wb].position);
    let gradient = match (samples[wa].elevation, samples[wb].elevation) {
        (Some(low), Some(high)) if span >= 10.0 => Some((high - low) / span),
        _ => None,
    };
    let window = track_between(samples, from - 15.0, to + 15.0);
    let contour_crossings = profile(terrain, model, &window).contour_crossings;
    let on_path = terrain.distance_to_path(episode.where_, model.path_tolerance_m).is_some();
    let vegetation = terrain.vegetation_at(episode.where_);

    let t = &THRESHOLDS;
    let mut causes = Vec::new();
    if mean_speed_mps < t.stop_speed_mps {
        causes.push(Cause::Stop);
    }
    if !on_path && matches!(vegetation, Vegetation::Slow | Vegetation::Walk | Vegetation::Fight) {
        causes.push(Cause::Rough);
    }
    if gradient.is_some_and(|g| g >= t.climb_gradient) {
        causes.push(Cause::Climb);
    }
    if causes.is_empty() {
        causes.push(Cause::Hesitation);
    }
    Diagnosis { causes, evidence: Evidence::Slow { mean_speed_mps, on_path, vegetation, gradient, contour_crossings } }
}
