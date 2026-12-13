mod support;

use omstr_path::{circle_arcs, PathSegment, SegmentedPath};
use std::f64::consts::PI;
use support::{assert_close, p};

fn quarter_circle() -> SegmentedPath {
    let k = 0.5522847498 * 10.0;
    SegmentedPath::new(p(10.0, 0.0), vec![PathSegment::Cubic { control1: p(10.0, k), control2: p(k, 10.0), to: p(0.0, 10.0) }])
}

#[test]
fn path_segments_end_at_their_last_point() {
    assert_eq!(PathSegment::Line { to: p(3.0, 4.0) }.end(), p(3.0, 4.0));
    assert_eq!(PathSegment::Cubic { control1: p(1.0, 1.0), control2: p(2.0, 1.0), to: p(3.0, 0.0) }.end(), p(3.0, 0.0));
    assert_eq!(quarter_circle().end(), p(0.0, 10.0));
}

fn hundred_long_leg() -> SegmentedPath {
    SegmentedPath::straight(p(0.0, 0.0), p(100.0, 0.0))
}

#[test]
fn straight_length_is_the_distance_between_ends() {
    assert_close(SegmentedPath::straight(p(0.0, 0.0), p(3.0, 4.0)).length(), 5.0, 1e-9);
}

#[test]
fn bezier_length_matches_the_arc_it_approximates() {
    assert_close(quarter_circle().length(), PI * 5.0, 0.01);
}

#[test]
fn trimming_keeps_the_requested_arc_length_on_a_curve() {
    let curve = quarter_circle();
    let piece = curve.trimmed(2.0, 9.0).expect("a piece");
    assert_close(piece.length(), 7.0, 0.01);
    assert_close(piece.start.distance(curve.point_at_distance(2.0)), 0.0, 0.01);
    assert_close(piece.end().distance(curve.point_at_distance(9.0)), 0.0, 0.01);
}

#[test]
fn leaving_and_entering_circles_at_the_ends_of_a_straight_leg() {
    let leg = hundred_long_leg();
    assert_close(leg.distance_leaving_circle(p(0.0, 0.0), 3.75), 3.75, 1e-6);
    assert_close(leg.distance_entering_circle(p(100.0, 0.0), 4.5), 95.5, 1e-6);
}

#[test]
fn leaving_a_circle_along_a_curve() {
    let curve = quarter_circle();
    let s = curve.distance_leaving_circle(p(10.0, 0.0), 5.0);
    assert_close(curve.point_at_distance(s).distance(p(10.0, 0.0)), 5.0, 1e-3);
}

#[test]
fn inside_ranges_give_the_chord_through_a_circle() {
    let ranges = hundred_long_leg().inside_ranges_of_circle(p(50.0, 3.0), 5.0);
    assert_eq!(ranges.len(), 1);
    assert_close(*ranges[0].start(), 46.0, 1e-4);
    assert_close(*ranges[0].end(), 54.0, 1e-4);
}

#[test]
fn removing_gaps_splits_the_leg() {
    let pieces = hundred_long_leg().removing(&[0.0..=5.0, 40.0..=45.0, 43.0..=50.0, 95.0..=100.0]);
    let lengths: Vec<f64> = pieces.iter().map(|piece| (piece.length() * 1000.0).round() / 1000.0).collect();
    assert_eq!(lengths, vec![35.0, 45.0]);
}

#[test]
fn intersections_between_crossing_legs() {
    let a = SegmentedPath::straight(p(0.0, 0.0), p(10.0, 0.0));
    let b = SegmentedPath::straight(p(4.0, -5.0), p(4.0, 5.0));
    let hits = a.intersections(&b);
    assert_eq!(hits.len(), 1);
    assert_close(hits[0], 4.0, 0.01);
}

#[test]
fn path_round_trip() {
    let curve = quarter_circle();
    assert_eq!(SegmentedPath::from_path(&curve.to_path()), Some(curve));
}

#[test]
fn overlapping_circles_cut_each_other_symmetrically() {
    let gap = circle_arcs::overlap_gap(p(0.0, 0.0), 5.0, p(6.0, 0.0), 5.0).expect("a gap");
    assert_close(*gap.start(), -gap.end(), 1e-9);
    assert_close(gap.end().cos() * 5.0, 3.0, 1e-9);
    assert_eq!(circle_arcs::overlap_gap(p(0.0, 0.0), 5.0, p(20.0, 0.0), 5.0), None);
}

#[test]
fn visible_arcs_wrap_around_zero() {
    let arcs = circle_arcs::visible_arcs(&[-0.5..=0.5]);
    assert_eq!(arcs.len(), 1);
    assert_close(*arcs[0].start(), 0.5, 1e-9);
    assert_close(*arcs[0].end(), 2.0 * PI - 0.5, 1e-9);
    assert_eq!(circle_arcs::visible_arcs(&[1.0..=2.0, 4.0..=5.0]).len(), 2);
}

fn wavy_leg(bends: usize) -> SegmentedPath {
    let point = |index: usize| {
        let along = index as f64 / (bends + 1) as f64;
        p(along * 40.0, 8.0 * (along * 6.0 * PI).sin())
    };
    let segments = (1..=bends + 1)
        .map(|index| {
            let (start, end) = (point(index - 1), point(index));
            if index % 3 == 0 {
                PathSegment::Line { to: end }
            } else {
                PathSegment::Cubic { control1: p(start.x + 1.0, start.y + 2.0), control2: p(end.x - 1.0, end.y - 2.0), to: end }
            }
        })
        .collect();
    SegmentedPath::new(point(0), segments)
}

#[test]
fn bend_distances_are_exactly_each_distance_to_bend() {
    for path in [wavy_leg(0), wavy_leg(1), wavy_leg(30), SegmentedPath::new(p(0.0, 0.0), Vec::new())] {
        let one_by_one: Vec<f64> = (0..path.segments.len()).map(|index| path.distance_to_bend(index)).collect();
        assert_eq!(path.bend_distances(), one_by_one);
    }
}

#[test]
fn points_at_distances_are_exactly_each_point_at_distance() {
    let path = wavy_leg(30);
    let distances: Vec<f64> = [-1.0, 0.0, 0.5, 13.25, path.length() / 2.0, path.length(), path.length() + 3.0].to_vec();
    let one_by_one: Vec<_> = distances.iter().map(|s| path.point_at_distance(*s)).collect();
    assert_eq!(path.points_at_distances(&distances), one_by_one);
}

fn nearest_by_every_sample(path: &SegmentedPath, point: omstr_path::Point) -> omstr_path::Nearest {
    let points = path.flattened(omstr_path::NEAREST_STEP);
    let mut along = vec![0.0];
    for pair in points.windows(2) {
        along.push(along.last().unwrap() + pair[0].distance(pair[1]));
    }
    let mut best = omstr_path::Nearest { distance_along: 0.0, distance: f64::INFINITY };
    for index in 1..points.len() {
        let (a, b) = (points[index - 1], points[index]);
        let ab = b - a;
        let len2 = ab.dot(ab);
        let u = if len2 > 0.0 { ((point - a).dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let d = a.lerp(b, u).distance(point);
        if d < best.distance {
            best = omstr_path::Nearest { distance_along: along[index - 1] + u * (along[index] - along[index - 1]), distance: d };
        }
    }
    best
}

#[test]
fn nearest_skipping_far_samples_finds_exactly_what_every_sample_finds() {
    for path in [wavy_leg(0), wavy_leg(3), wavy_leg(200), SegmentedPath::new(p(0.0, 0.0), Vec::new())] {
        let finder = path.nearest_finder();
        for x in (-10..=50).step_by(3) {
            for y in (-15..=15).step_by(2) {
                let point = p(x as f64 + 0.37, y as f64 * 0.9);
                let expected = nearest_by_every_sample(&path, point);
                assert_eq!(finder.nearest(point), expected, "{point:?}");
                assert_eq!(finder.distance(point), expected.distance, "{point:?}");
                assert_eq!(path.nearest(point), expected, "{point:?}");
            }
        }
    }
}

#[test]
fn a_circle_off_the_chord_still_catches_the_bulge_of_a_curve() {
    let bulge = SegmentedPath::new(p(0.0, 0.0), vec![PathSegment::Cubic { control1: p(0.0, 20.0), control2: p(20.0, 20.0), to: p(20.0, 0.0) }]);
    let ranges = bulge.inside_ranges_of_circle(p(10.0, 15.0), 1.0);
    assert_eq!(ranges.len(), 1);
    assert!(bulge.inside_ranges_of_circle(p(10.0, 25.0), 1.0).is_empty());
}
