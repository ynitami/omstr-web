use std::ops::RangeInclusive;

use omstr_model::event::{ControlID, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_path::SegmentedPath;

use crate::leg_editing::bends;
use crate::leg_handles::handles;
use crate::leg_trace::ControlCircle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegPlus {
    pub segment: usize,
    pub position: MapPoint,
}

impl LegPlus {
    pub const MINIMUM_VISIBLE_POINTS: f64 = 28.0;
    pub const REACH_POINTS: f64 = 9.0;

    pub fn new(segment: usize, position: MapPoint) -> Self {
        LegPlus { segment, position }
    }
}

pub fn leg_pluses(event: &Event, from: &ControlID, to: &ControlID, course: &CourseID, map_per_point: f64, circles: &[ControlCircle]) -> Vec<LegPlus> {
    let Some(path) = event.leg_path(from, to, course).filter(|path| !path.segments.is_empty()) else { return Vec::new() };
    let ends = path.bend_distances();
    let pieces: Vec<(f64, f64)> = std::iter::once(0.0).chain(ends.iter().copied()).zip(ends.iter().copied()).collect();
    let hidden = inside_ranges(&path, circles);
    let grips: Vec<MapPoint> =
        handles(event, from, to, course).into_iter().map(|handle| handle.position).chain(bends(event, from, to, course)).collect();
    let reach = LegPlus::REACH_POINTS * map_per_point;
    let (segments, middles): (Vec<usize>, Vec<f64>) = pieces
        .iter()
        .enumerate()
        .filter_map(|(segment, piece)| {
            let run = longest_visible_run(piece.0..=piece.1, &hidden)?;
            if run.end() - run.start() < LegPlus::MINIMUM_VISIBLE_POINTS * map_per_point {
                return None;
            }
            Some((segment, (run.start() + run.end()) / 2.0))
        })
        .unzip();
    let pluses: Vec<LegPlus> = segments
        .into_iter()
        .zip(path.points_at_distances(&middles))
        .filter_map(|(segment, position)| {
            let position: MapPoint = position.into();
            if grips.iter().any(|grip| grip.distance(&position) <= reach) {
                return None;
            }
            Some(LegPlus::new(segment, position))
        })
        .collect();
    if !pluses.is_empty() {
        return pluses;
    }
    let Some(longest) = (0..pieces.len()).reduce(|best, index| {
        if pieces[best].1 - pieces[best].0 < pieces[index].1 - pieces[index].0 {
            index
        } else {
            best
        }
    }) else {
        return pluses;
    };
    let middle = (pieces[longest].0 + pieces[longest].1) / 2.0;
    vec![LegPlus::new(longest, path.point_at_distance(middle).into())]
}

fn inside_ranges(path: &SegmentedPath, circles: &[ControlCircle]) -> Vec<RangeInclusive<f64>> {
    let Some(bounds) = path.to_path().bounding_box() else { return Vec::new() };
    circles
        .iter()
        .filter(|circle| {
            let dx = (bounds.min_x() - circle.center.x).max(0.0).max(circle.center.x - bounds.max_x());
            let dy = (bounds.min_y() - circle.center.y).max(0.0).max(circle.center.y - bounds.max_y());
            dx.hypot(dy) < circle.radius
        })
        .flat_map(|circle| path.inside_ranges_of_circle(circle.center.point(), circle.radius))
        .collect()
}

fn longest_visible_run(piece: RangeInclusive<f64>, hidden: &[RangeInclusive<f64>]) -> Option<RangeInclusive<f64>> {
    let mut runs = vec![piece];
    for range in hidden {
        runs = runs
            .into_iter()
            .flat_map(|run| {
                let overlaps = range.start() <= run.end() && run.start() <= range.end();
                if !overlaps {
                    return vec![run];
                }
                [*run.start()..=run.start().max(*range.start()), run.end().min(*range.end())..=*run.end()]
                    .into_iter()
                    .filter(|part| part.end() > part.start())
                    .collect()
            })
            .collect();
    }
    runs.into_iter().reduce(|best, run| if best.end() - best.start() < run.end() - run.start() { run } else { best })
}
