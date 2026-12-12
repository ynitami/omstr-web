mod support;

use omstr_path::{region, Path, Point, Rect};
use std::f64::consts::PI;
use support::measure::Measure;
use support::oracle::DistanceFieldOracle;
use support::p;

fn expect_region(path: &Path, expected: f64, holes: usize, components: Option<usize>, tolerance: f64) {
    let m = Measure::of(path);
    assert!((m.area - expected).abs() <= tolerance * expected, "contour area {} vs {expected}", m.area);
    assert!((m.scanline_area - expected).abs() <= 0.01 * expected, "scanline area {} vs {expected}", m.scanline_area);
    assert_eq!(m.holes, holes, "holes");
    if let Some(components) = components {
        assert_eq!(m.components, components, "components");
    }
}

fn lens(r: f64, d: f64) -> f64 {
    2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt()
}

fn looped_leg_area(h: f64) -> f64 {
    let outer = (5.0 + 2.0 * h) * (10.0 + 2.0 * h) - 3.0 * (1.0 - PI / 4.0) * h * h;
    let arms = 2.0 * ((5.0 - h) * 2.0 * h + PI * h * h / 2.0);
    let loop_ = (5.0 - 2.0 * h) * (10.0 - 2.0 * h);
    outer + arms - loop_
}

fn legs_from(o: Point, ends: &[Point]) -> Vec<Path> {
    ends.iter().map(|e| region::polyline(&[o, *e])).collect()
}

#[test]
fn tangent_circles_keep_both_discs() {
    let path = region::window(&[p(0.0, 0.0), p(2.0, 0.0)], 1.0);
    expect_region(&path, 2.0 * PI, 0, None, 0.002);
}

#[test]
fn ring_of_tangent_circles_leaves_the_middle_uncovered() {
    let centres = [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0), p(0.0, 2.0)];
    let m = Measure::of(&region::window(&centres, 1.0));
    assert!((m.area - 4.0 * PI).abs() <= 0.002 * 4.0 * PI, "contour area {}", m.area);
    assert!((m.scanline_area - 4.0 * PI).abs() <= 0.01 * 4.0 * PI, "scanline area {}", m.scanline_area);
}

#[test]
fn ring_of_slightly_overlapping_circles_encloses_one_hole() {
    let d = 1.98;
    let centres = [p(0.0, 0.0), p(d, 0.0), p(d, d), p(0.0, d)];
    expect_region(&region::window(&centres, 1.0), 4.0 * PI - 4.0 * lens(1.0, d), 1, Some(1), 0.002);
}

#[test]
fn nearly_overlapping_circles_merge_into_one() {
    let d = 1e-4;
    let path = region::window(&[p(0.0, 0.0), p(d, 0.0)], 1.0);
    expect_region(&path, 2.0 * PI - lens(1.0, d), 0, Some(1), 0.002);
}

#[test]
fn coincident_circles_count_once() {
    let path = region::window(&[p(5.0, 5.0), p(5.0, 5.0)], 1.0);
    expect_region(&path, PI, 0, Some(1), 0.002);
}

#[test]
fn nearly_tangent_circles_stay_separate() {
    let path = region::window(&[p(0.0, 0.0), p(2.001, 0.0)], 1.0);
    expect_region(&path, 2.0 * PI, 0, Some(2), 0.002);
}

#[test]
fn self_intersecting_leg_encloses_the_loop() {
    let h = 0.5;
    let leg = region::polyline(&[p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(5.0, 10.0), p(5.0, -5.0)]);
    expect_region(&region::corridor(&leg, 2.0 * h), looped_leg_area(h), 1, Some(1), 0.002);
}

#[test]
fn crossing_zigzag_leg_encloses_the_triangle() {
    let points = vec![p(0.0, 0.0), p(10.0, 10.0), p(10.0, 0.0), p(0.0, 10.0)];
    let expected = DistanceFieldOracle::new(vec![], std::slice::from_ref(&points), 0.5).area();
    expect_region(&region::corridor(&region::polyline(&points), 1.0), expected, 1, Some(1), 0.003);
}

#[test]
fn dogleg_returning_on_itself_is_one_capsule() {
    let leg = region::polyline(&[p(0.0, 0.0), p(10.0, 0.0), p(0.0, 0.0)]);
    expect_region(&region::corridor(&leg, 1.0), 10.0 + PI / 4.0, 0, Some(1), 0.002);
}

#[test]
fn acute_dogleg_leaves_no_sliver() {
    let points = vec![p(0.0, 0.0), p(10.0, 0.0), p(0.0, 0.4)];
    let expected = DistanceFieldOracle::new(vec![], std::slice::from_ref(&points), 0.5).area();
    expect_region(&region::corridor(&region::polyline(&points), 1.0), expected, 0, Some(1), 0.003);
}

#[test]
fn curved_leg_keeps_its_width_along_the_bezier() {
    let mut leg = Path::new();
    leg.add_arc(Point::ZERO, 5.0, 0.0, PI, false);
    expect_region(&region::corridor(&leg, 1.0), 5.0 * PI + PI / 4.0, 0, Some(1), 0.002);
}

#[test]
fn legs_through_the_same_point_form_one_cross() {
    let ends = [p(10.0, 0.0), p(-10.0, 0.0), p(0.0, 10.0), p(0.0, -10.0), p(10.0, 0.0)];
    let path = region::visible_area(&[], 0.0, &legs_from(Point::ZERO, &ends), 1.0);
    expect_region(&path, 39.0 + PI / 2.0, 0, Some(1), 0.002);
}

#[test]
fn legs_through_a_control_circle_union_with_the_window() {
    let o = Point::ZERO;
    let ends = [p(10.0, 0.0), p(-10.0, 0.0), p(7.0, 7.0)];
    let path = region::visible_area(&[o], 3.0, &legs_from(o, &ends), 1.0);
    let lines: Vec<Vec<Point>> = ends.iter().map(|e| vec![o, *e]).collect();
    let expected = DistanceFieldOracle::new(vec![(o, 3.0)], &lines, 0.5).area();
    expect_region(&path, expected, 0, Some(1), 0.003);
}

#[test]
fn mask_has_one_hole_per_separate_window() {
    let visible = region::window(&[p(20.0, 20.0), p(60.0, 70.0)], 3.0);
    let mask = region::mask(Rect::new(0.0, 0.0, 100.0, 100.0), &visible);
    expect_region(&mask, 10_000.0 - 18.0 * PI, 2, Some(1), 0.002);
}

#[test]
fn mask_keeps_the_island_inside_a_looped_leg() {
    let h = 0.5;
    let leg = region::polyline(&[p(20.0, 20.0), p(30.0, 20.0), p(30.0, 30.0), p(25.0, 30.0), p(25.0, 15.0)]);
    let visible = region::corridor(&leg, 2.0 * h);
    let mask = region::mask(Rect::new(0.0, 0.0, 50.0, 50.0), &visible);
    expect_region(&mask, 2500.0 - looped_leg_area(h), 1, Some(2), 0.002);
}

#[test]
fn pairwise_union_agrees_with_single_normalisation() {
    let circles: Vec<Path> = (0..25).map(|i| region::circle(p((i % 5) as f64 * 4.5, (i / 5) as f64 * 4.5), 2.5)).collect();
    let single = Measure::of(&region::union(&circles));
    let pairwise = Measure::of(&region::union_pairwise(&circles));
    assert!((single.area - pairwise.area).abs() < 1e-3 * single.area, "{} vs {}", single.area, pairwise.area);
    assert_eq!(single.holes, pairwise.holes);
    assert_eq!(single.holes, 16);
}
