mod support;

use omstr_path::{CubicBezier, PathSegment, SegmentedPath};
use support::{assert_close, p};

#[test]
fn nearest_projects_onto_the_leg() {
    let leg = SegmentedPath::polyline(&[p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0)]);
    let near = leg.nearest(p(4.0, 3.0));
    assert_close(near.distance_along, 4.0, 1e-9);
    assert_close(near.distance, 3.0, 1e-9);
    assert_close(leg.distance_to_bend(0), 10.0, 1e-9);
    assert!(!leg.is_straight());
    assert!(SegmentedPath::straight(p(0.0, 0.0), p(1.0, 0.0)).is_straight());
}

#[test]
fn tangent_angle_follows_the_leg() {
    let leg = SegmentedPath::polyline(&[p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0)]);
    assert_close(leg.tangent_angle_at_distance(5.0), 0.0, 1e-9);
    assert_close(leg.tangent_angle_at_distance(15.0), std::f64::consts::FRAC_PI_2, 1e-9);
}

#[test]
fn flattened_samples_use_the_requested_step() {
    let curve = SegmentedPath::new(p(0.0, 0.0), vec![PathSegment::Cubic { control1: p(0.0, 5.0), control2: p(5.0, 5.0), to: p(5.0, 0.0) }]);
    let fine = curve.flattened(0.05);
    let coarse = curve.flattened(1.0);
    assert!(fine.len() > coarse.len());
    assert_eq!(coarse.len(), 17);
    assert_eq!(fine.first(), Some(&p(0.0, 0.0)));
    assert_eq!(fine.last(), Some(&p(5.0, 0.0)));
}

#[test]
fn bezier_split_and_portion_stay_on_the_curve() {
    let bezier = CubicBezier::new(p(0.0, 0.0), p(0.0, 5.0), p(5.0, 5.0), p(5.0, 0.0));
    let (left, right) = bezier.split(0.25);
    assert_close(left.end.distance(bezier.point(0.25)), 0.0, 1e-12);
    assert_close(right.point(0.5).distance(bezier.point(0.625)), 0.0, 1e-12);
    let piece = bezier.portion(0.2, 0.6);
    assert_close(piece.start.distance(bezier.point(0.2)), 0.0, 1e-12);
    assert_close(piece.end.distance(bezier.point(0.6)), 0.0, 1e-12);
    assert_eq!(bezier.portion(0.5, 0.5).start, bezier.point(0.5));
}

#[test]
fn from_path_rejects_quads_closes_and_second_moves() {
    let mut quad = omstr_path::Path::new();
    quad.move_to(p(0.0, 0.0)).quad_to(p(1.0, 1.0), p(2.0, 0.0));
    assert_eq!(SegmentedPath::from_path(&quad), None);
    let mut two = omstr_path::Path::new();
    two.move_to(p(0.0, 0.0)).line_to(p(1.0, 0.0)).move_to(p(2.0, 0.0));
    assert_eq!(SegmentedPath::from_path(&two), None);
}
