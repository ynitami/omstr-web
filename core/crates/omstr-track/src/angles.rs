use crate::geo::{angle_difference, Xy};

pub fn resample(path: &[Xy], step_m: f64) -> Vec<Xy> {
    let Some(&first) = path.first() else { return Vec::new() };
    let mut result = vec![first];
    let mut carried = 0.0;
    for pair in path.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = a.distance(b);
        let mut along = step_m - carried;
        while along <= length {
            result.push(a.add(b.sub(a).scale(along / length)));
            along += step_m;
        }
        carried = (carried + length) % step_m;
    }
    result
}

fn signed_turn(from_bearing: f64, to_bearing: f64) -> f64 {
    (to_bearing - from_bearing + 540.0).rem_euclid(360.0) - 180.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turning {
    pub per_100m_degrees: f64,
    pub reversals: usize,
}

/// 遠回りはゆるく曲がるだけだが、迷うとジグザグや折り返しで曲がった角度の合計が跳ねる
pub fn turning(path: &[Xy], step_m: f64, excluded: impl Fn(Xy) -> bool) -> Option<Turning> {
    let points = resample(path, step_m);
    let headings: Vec<Option<f64>> = points
        .windows(2)
        .map(|pair| (!excluded(pair[0]) && !excluded(pair[1])).then(|| pair[0].bearing_to(pair[1])))
        .collect();
    let (mut total, mut steps) = (0.0, 0usize);
    for pair in headings.windows(2) {
        if let (Some(a), Some(b)) = (pair[0], pair[1]) {
            total += signed_turn(a, b).abs();
            steps += 1;
        }
    }
    if steps < 3 {
        return None;
    }
    let mut reversals = 0;
    let mut index = 0;
    while index + 2 < headings.len() {
        if let (Some(a), Some(b)) = (headings[index], headings[index + 2]) {
            if angle_difference(a, b) > 120.0 {
                reversals += 1;
                index += 3;
                continue;
            }
        }
        index += 1;
    }
    Some(Turning { per_100m_degrees: total / (steps as f64 * step_m) * 100.0, reversals })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    pub off_straight_degrees: f64,
    pub off_route_degrees: f64,
}

impl Exit {
    pub fn suspect(&self) -> bool {
        self.off_straight_degrees > 45.0 && self.off_route_degrees > 45.0
    }
}

/// 出て 30m の向きを、次のコントロールの方位と、本人が結局向かった方向（120m 先）の両方と比べる。
/// 両方からずれていれば出だしの誤り、方位からだけずれていればルートの選択
pub fn exit(path: &[Xy], to: Xy) -> Option<Exit> {
    let origin = *path.first()?;
    let exit_point = path.iter().find(|p| p.distance(origin) >= 30.0)?;
    let route_point = path.iter().find(|p| p.distance(origin) >= 120.0).or(path.last())?;
    let heading = origin.bearing_to(*exit_point);
    Some(Exit {
        off_straight_degrees: angle_difference(heading, origin.bearing_to(to)),
        off_route_degrees: angle_difference(heading, origin.bearing_to(*route_point)),
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attack {
    pub time_s: f64,
    pub entry_off_degrees: f64,
    pub turning_degrees: f64,
    pub path_m: f64,
}

/// 最後に半径 radius の円に入ってから通過までを見る。入る向きは「前のコントロールからの方位」とのずれ
pub fn attack(path: &[Xy], times: &[f64], from: Xy, to: Xy, radius: f64) -> Option<Attack> {
    let end = path.len().checked_sub(1)?;
    let outside = path.iter().rposition(|p| p.distance(to) >= radius)?;
    let entry = outside + 1;
    if entry > end {
        return None;
    }
    let inside = &path[outside..=end];
    let points = resample(inside, 5.0);
    let headings: Vec<f64> = points.windows(2).map(|pair| pair[0].bearing_to(pair[1])).collect();
    let turning_degrees = headings.windows(2).map(|pair| signed_turn(pair[0], pair[1]).abs()).sum();
    Some(Attack {
        time_s: times[end] - times[entry],
        entry_off_degrees: angle_difference(path[entry].bearing_to(to), from.bearing_to(to)),
        turning_degrees,
        path_m: inside.windows(2).map(|pair| pair[0].distance(pair[1])).sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(from: Xy, to: Xy, count: usize) -> Vec<Xy> {
        (0..=count).map(|i| from.add(to.sub(from).scale(i as f64 / count as f64))).collect()
    }

    #[test]
    fn a_straight_path_barely_turns_and_a_zigzag_does() {
        let straight = line(Xy::new(0.0, 0.0), Xy::new(0.0, 300.0), 300);
        assert!(turning(&straight, 20.0, |_| false).unwrap().per_100m_degrees < 1.0);
        let zigzag: Vec<Xy> = (0..=300).map(|i| Xy::new(if (i / 30) % 2 == 0 { (i % 30) as f64 } else { 30.0 - (i % 30) as f64 }, i as f64)).collect();
        assert!(turning(&zigzag, 20.0, |_| false).unwrap().per_100m_degrees > 50.0);
    }

    #[test]
    fn a_wrong_exit_differs_from_both_the_bearing_and_the_route() {
        let mut path = line(Xy::new(0.0, 0.0), Xy::new(60.0, 0.0), 60);
        path.extend(line(Xy::new(60.0, 0.0), Xy::new(0.0, 300.0), 300));
        assert!(exit(&path, Xy::new(0.0, 300.0)).unwrap().suspect());
        let detour = line(Xy::new(0.0, 0.0), Xy::new(100.0, 200.0), 200);
        let choice = exit(&detour, Xy::new(0.0, 300.0)).unwrap();
        assert!(choice.off_straight_degrees > 20.0 && !choice.suspect());
    }
}
