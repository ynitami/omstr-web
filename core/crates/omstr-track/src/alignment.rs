use crate::course::ControlRole;
use crate::geo::Xy;
use crate::passage::{CoursePoint, Passage};
use crate::run::{position_at, Sample};

/// 各コントロールで「軌跡の進行方向に直交する成分」だけがずれの手がかりになる。
/// 直交方向 n ごとに n·o = n·r を最小二乗で解く。向きが偏って解けなければ残差の平均にとどめる
pub fn estimate_translation(course: &[CoursePoint], samples: &[Sample], passages: &[Option<Passage>]) -> Option<Xy> {
    let mut normal_matrix = [[0.0; 2]; 2];
    let mut right_side = [0.0; 2];
    let mut residual_sum = Xy::default();
    let mut used = 0;
    for (point, passage) in course.iter().zip(passages) {
        let Some(passage) = passage.filter(|_| point.role == ControlRole::Control) else { continue };
        let at = samples[passage.sample].position;
        let residual = point.position.sub(at);
        let tangent = position_at(samples, passage.time + 3.0).sub(position_at(samples, passage.time - 3.0));
        let Some(direction) = tangent.normalized() else { continue };
        let normal = Xy::new(-direction.y, direction.x);
        let along_normal = normal.dot(residual);
        normal_matrix[0][0] += normal.x * normal.x;
        normal_matrix[0][1] += normal.x * normal.y;
        normal_matrix[1][1] += normal.y * normal.y;
        right_side[0] += normal.x * along_normal;
        right_side[1] += normal.y * along_normal;
        residual_sum = residual_sum.add(residual);
        used += 1;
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
