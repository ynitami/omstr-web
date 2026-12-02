mod support;

use omstr_path::{region, Point, Polyline, Rect};
use std::f64::consts::PI;
use support::hausdorff::hausdorff;
use support::json::Json;
use support::measure::{scanline_area, Measure};
use support::oracle::DistanceFieldOracle;
use support::{assert_close, p};

fn square_line(x: f64, closed: bool) -> Polyline {
    Polyline { points: vec![p(x, 0.0), p(x + 1.0, 0.0), p(x + 1.0, 1.0), p(x, 1.0)], closed }
}

#[test]
fn hausdorff_is_zero_for_identical_and_the_offset_for_moved_shapes() {
    assert_eq!(hausdorff(&[square_line(0.0, true)], &[square_line(0.0, true)]), 0.0);
    assert_close(hausdorff(&[square_line(0.0, true)], &[square_line(0.25, true)]), 0.25, 1e-9);
    assert_eq!(hausdorff(&[], &[]), 0.0);
    assert_eq!(hausdorff(&[square_line(0.0, true)], &[]), f64::INFINITY);
}

#[test]
fn hausdorff_counts_the_closing_edge_only_for_closed_lines() {
    let d = hausdorff(&[square_line(0.0, true)], &[square_line(0.0, false)]);
    assert_close(d, 0.5, 1e-9);
}

#[test]
fn measure_counts_components_holes_and_signed_area_by_depth() {
    let ring = region::subtract(&region::rectangle(Rect::new(0.0, 0.0, 4.0, 4.0)), &region::rectangle(Rect::new(1.0, 1.0, 2.0, 2.0)));
    let m = Measure::of(&ring);
    assert_close(m.area, 12.0, 1e-9);
    assert_eq!((m.components, m.holes), (1, 1));
    assert_close(m.scanline_area, 12.0, 1e-9);
}

#[test]
fn scanline_area_of_a_disc_is_close_to_pi() {
    let disc = support::measure::contours(&region::circle(Point::ZERO, 1.0));
    assert_close(scanline_area(&disc, 40.0), PI, 1e-3 * PI);
}

#[test]
fn distance_field_oracle_measures_a_capsule() {
    let oracle = DistanceFieldOracle::new(vec![], &[vec![p(0.0, 0.0), p(10.0, 0.0)]], 0.5);
    assert_close(oracle.area(), 10.0 + PI / 4.0, 0.01);
}

#[test]
fn json_reads_numbers_texts_and_nesting() {
    let json = Json::parse(r#"{"a": [1, -2.5e3, true, null], "b": {"c": "d\"e"}}"#);
    assert_eq!(json.get("a").array()[1].number(), -2500.0);
    assert!(json.get("a").array()[2].boolean());
    assert_eq!(json.get("a").array()[3].number_or_null(), None);
    assert_eq!(json.get("b").get("c").text(), "d\"e");
}

#[test]
fn seeded_random_numbers_repeat() {
    let mut a = support::rng::SplitMix64::new(7);
    let mut b = support::rng::SplitMix64::new(7);
    let xs: Vec<f64> = (0..5).map(|_| a.range(-1.0, 1.0)).collect();
    let ys: Vec<f64> = (0..5).map(|_| b.range(-1.0, 1.0)).collect();
    assert_eq!(xs, ys);
    assert!(xs.iter().all(|x| (-1.0..1.0).contains(x)));
}
