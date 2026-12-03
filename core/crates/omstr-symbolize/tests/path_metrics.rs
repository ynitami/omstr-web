use std::f64::consts::PI;

use omstr_path::{Path, Point};
use omstr_symbolize::line_layout::Interval;
use omstr_symbolize::path_metrics::PathMetrics;

fn polyline(points: &[Point]) -> Path {
    let mut path = Path::new();
    path.add_lines(points);
    path
}

fn corner() -> PathMetrics {
    PathMetrics::new(&polyline(&[Point::new(0.0, 0.0), Point::new(3.0, 0.0), Point::new(3.0, 4.0)]))
}

#[test]
fn measures_polyline_length_and_locates_points_along_it() {
    let metrics = corner();
    assert_eq!(metrics.length(), 7.0);
    let at = metrics.location(5.0).expect("location");
    assert!((at.point.x - 3.0).abs() < 1e-9 && (at.point.y - 2.0).abs() < 1e-9);
    assert!((at.angle - PI / 2.0).abs() < 1e-9);
}

#[test]
fn slices_an_interval_including_the_corner_inside() {
    let slice = corner().slice(Interval::new(2.0, 4.0));
    assert_eq!(slice.first(), Some(&Point::new(2.0, 0.0)));
    assert!(slice.contains(&Point::new(3.0, 0.0)));
    assert_eq!(slice.last(), Some(&Point::new(3.0, 1.0)));
}

#[test]
fn offsets_a_straight_line_to_its_left_for_positive_distance() {
    let shifted = PathMetrics::offset(&[Point::new(0.0, 0.0), Point::new(10.0, 0.0)], 1.0);
    assert_eq!(shifted, vec![Point::new(0.0, 1.0), Point::new(10.0, 1.0)]);
}

#[test]
fn curves_are_flattened_close_to_their_true_length() {
    let mut path = Path::new();
    path.add_arc(Point::ZERO, 10.0, 0.0, PI / 2.0, false);
    let metrics = PathMetrics::new(&path);
    assert!((metrics.length() - 5.0 * PI).abs() < 0.05);
}

#[test]
fn ignores_a_second_move_and_continues_the_same_polyline() {
    let mut path = Path::new();
    path.move_to(Point::new(0.0, 0.0)).line_to(Point::new(1.0, 0.0));
    path.move_to(Point::new(1.0, 5.0)).line_to(Point::new(1.0, 6.0));
    let metrics = PathMetrics::new(&path);
    assert_eq!(metrics.points(), &[Point::new(0.0, 0.0), Point::new(1.0, 0.0), Point::new(1.0, 6.0)]);
    assert_eq!(metrics.length(), 7.0);
}

#[test]
fn offset_clamps_the_corner_cosine_so_sharp_turns_stay_bounded() {
    let shifted = PathMetrics::offset(&[Point::new(0.0, 0.0), Point::new(10.0, 0.0), Point::new(0.0, 0.1)], 1.0);
    let middle = shifted[1];
    assert!((middle.x - 10.0).hypot(middle.y) <= 4.0 + 1e-9);
}
