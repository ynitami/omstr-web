use crate::course::ControlRole;
use crate::geo::Xy;
use crate::passage::{CoursePoint, Passage};
use crate::track::Track;

const SIDE_SAMPLES: usize = 10;
const MIN_SIDE_EXTENT_M: f64 = 10.0;

/// 時計の癖のずれを、走りごとの平行移動として求める。
/// 通過の前と後の生の点にそれぞれ直線を当て、コントロールがその直線に乗るようにずらす。
/// 平滑した軌跡は角を内側へ削るので使わない。直線の法線 n ごとに n·o = n·(c − p) を最小二乗で解き、
/// 法線の向きが偏って解けなければ残差の平均にとどめる
pub fn estimate_translation(course: &[CoursePoint], track: &Track, passages: &[Option<Passage>]) -> Option<Xy> {
    let mut normal_matrix = [[0.0; 2]; 2];
    let mut right_side = [0.0; 2];
    let mut residual_sum = Xy::default();
    let mut used = 0;
    for (point, passage) in course.iter().zip(passages) {
        let Some(passage) = passage.filter(|_| point.role == ControlRole::Control) else { continue };
        let sides = [
            passage.sample.checked_sub(SIDE_SAMPLES).map(|from| from..passage.sample),
            Some(passage.sample + 1..(passage.sample + 1 + SIDE_SAMPLES).min(track.samples.len())),
        ];
        let mut lines = 0;
        for side in sides.into_iter().flatten() {
            let positions: Vec<Xy> = track.samples[side].iter().map(|s| s.position).collect();
            let Some((through, normal)) = fit_line(&positions) else { continue };
            let along_normal = normal.dot(point.position.sub(through));
            normal_matrix[0][0] += normal.x * normal.x;
            normal_matrix[0][1] += normal.x * normal.y;
            normal_matrix[1][1] += normal.y * normal.y;
            right_side[0] += normal.x * along_normal;
            right_side[1] += normal.y * along_normal;
            lines += 1;
        }
        if lines > 0 {
            residual_sum = residual_sum.add(point.position.sub(track.samples[passage.sample].position));
            used += 1;
        }
    }
    if used < 2 {
        return None;
    }
    let determinant = normal_matrix[0][0] * normal_matrix[1][1] - normal_matrix[0][1] * normal_matrix[0][1];
    let trace = normal_matrix[0][0] + normal_matrix[1][1];
    if determinant < 0.05 * trace * trace {
        return Some(residual_sum.scale(1.0 / used as f64));
    }
    Some(Xy::new(
        (right_side[0] * normal_matrix[1][1] - right_side[1] * normal_matrix[0][1]) / determinant,
        (right_side[1] * normal_matrix[0][0] - right_side[0] * normal_matrix[0][1]) / determinant,
    ))
}

/// 重心を通り、最初と最後の点を結ぶ向きの直線。止まっていて向きが決まらなければ None
fn fit_line(positions: &[Xy]) -> Option<(Xy, Xy)> {
    let (first, last) = (*positions.first()?, *positions.last()?);
    if first.distance(last) < MIN_SIDE_EXTENT_M {
        return None;
    }
    let direction = last.sub(first).normalized()?;
    let centroid = positions.iter().fold(Xy::default(), |sum, p| sum.add(*p)).scale(1.0 / positions.len() as f64);
    Some((centroid, Xy::new(-direction.y, direction.x)))
}
