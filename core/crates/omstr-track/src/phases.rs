use serde::{Deserialize, Serialize};

use crate::geo::Xy;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PhaseSettings {
    pub control_radius_m: f64,
    pub exit_radius_m: f64,
    pub attack_radius_m: f64,
}

impl Default for PhaseSettings {
    fn default() -> Self {
        PhaseSettings { control_radius_m: 15.0, exit_radius_m: 50.0, attack_radius_m: 60.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radii {
    pub control_m: f64,
    pub exit_m: f64,
    pub attack_m: f64,
}

impl PhaseSettings {
    /// 直線が脱出とアタックの半径の和より短い区間では、どちらも直線の半分にする
    pub fn radii(&self, straight_m: f64) -> Radii {
        let (exit_m, attack_m) = if straight_m < self.exit_radius_m + self.attack_radius_m {
            (straight_m / 2.0, straight_m / 2.0)
        } else {
            (self.exit_radius_m, self.attack_radius_m)
        };
        Radii { control_m: self.control_radius_m, exit_m, attack_m }
    }
}

/// 点の並びの添字。leave は前のコントロールの小さな円を最後に出た所、exit_end は脱出の円を初めて出た所、
/// attack_start はアタックの円に初めて入った所（脱出の終わりより前にはしない）、arrival は次のコントロールの小さな円に初めて入った所
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub leave: usize,
    pub exit_end: usize,
    pub attack_start: usize,
    pub arrival: usize,
}

/// points[lo..=hi] を切る。小さな円に入らなかったときは、hi を着いた所、lo を出た所とする
pub fn cut(points: &[Xy], lo: usize, hi: usize, from: Xy, to: Xy, radii: &Radii) -> Cut {
    cut_with_reach(points, lo, hi, from, to, radii, radii.control_m, radii.control_m)
}

/// 小さな円の半径を前と次のコントロールで別にして切る。GPS が円に入らなかったコントロールで、そばにいた所を取るため
#[expect(clippy::too_many_arguments, reason = "切る範囲と二つのコントロールとそれぞれの半径を並べて渡す")]
pub fn cut_with_reach(points: &[Xy], lo: usize, hi: usize, from: Xy, to: Xy, radii: &Radii, from_reach_m: f64, to_reach_m: f64) -> Cut {
    let hi = hi.max(lo).min(points.len().saturating_sub(1));
    let lo = lo.min(hi);
    let arrival = (lo..=hi).find(|&i| points[i].distance(to) <= to_reach_m).unwrap_or(hi);
    let leave = (lo..=arrival).rev().find(|&i| points[i].distance(from) <= from_reach_m).unwrap_or(lo);
    let exit_end = (leave..=arrival).find(|&i| points[i].distance(from) >= radii.exit_m).unwrap_or(arrival);
    let attack_start = (leave..=arrival).find(|&i| points[i].distance(to) <= radii.attack_m).unwrap_or(arrival).max(exit_end);
    Cut { leave, exit_end, attack_start, arrival }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(from: Xy, to: Xy, count: usize) -> Vec<Xy> {
        (0..=count).map(|i| from + (to - from).scale(i as f64 / count as f64)).collect()
    }

    #[test]
    fn a_straight_leg_is_cut_at_the_circles() {
        let (from, to) = (Xy::new(0.0, 0.0), Xy::new(300.0, 0.0));
        let points = line(from, to, 300);
        let cut = cut(&points, 0, 300, from, to, &PhaseSettings::default().radii(300.0));
        assert_eq!(cut, Cut { leave: 15, exit_end: 50, attack_start: 240, arrival: 285 });
    }

    #[test]
    fn a_short_leg_halves_both_circles() {
        let radii = PhaseSettings::default().radii(80.0);
        assert_eq!((radii.exit_m, radii.attack_m), (40.0, 40.0));
        let (from, to) = (Xy::new(0.0, 0.0), Xy::new(80.0, 0.0));
        let points = line(from, to, 80);
        let cut = cut(&points, 0, 80, from, to, &radii);
        assert_eq!((cut.exit_end, cut.attack_start), (40, 40));
    }
}
