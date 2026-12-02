mod support;

use omstr_path::DEFAULT_TOLERANCE;
use support::circle_holes::Holes;
use support::hausdorff::directed;
use support::measure::Measure;
use support::scene::{build, golden_polylines, scene, AREA_RELATIVE_TOLERANCE, HAUSDORFF_TOLERANCE};

fn assert_follows_the_bezier_circles(name: &str) {
    let scene = scene(name);
    let input = scene.get("input");
    assert_eq!(input.get("op").text(), "symmetricDifference");
    let expected = Holes::of(input.get("a")).symmetric_difference_scanline_area(&Holes::of(input.get("b")));
    let rust = build(input);
    let area = Measure::of(&rust).area;
    assert!((area - expected).abs() <= AREA_RELATIVE_TOLERANCE * expected, "{name}: area {area} vs scanline {expected}");
    let distance = directed(&rust.flatten(DEFAULT_TOLERANCE), &golden_polylines(scene.get("result")));
    assert!(distance <= HAUSDORFF_TOLERANCE, "{name}: rust points are {distance} from the Swift outline");
}

#[test]
fn random_move_0_follows_the_bezier_circles() {
    assert_follows_the_bezier_circles("fill_difference_random_move_0_symmetric_difference");
}

#[test]
fn random_move_1_follows_the_bezier_circles() {
    assert_follows_the_bezier_circles("fill_difference_random_move_1_symmetric_difference");
}

#[test]
fn random_move_2_follows_the_bezier_circles() {
    assert_follows_the_bezier_circles("fill_difference_random_move_2_symmetric_difference");
}

#[test]
fn random_move_3_follows_the_bezier_circles() {
    assert_follows_the_bezier_circles("fill_difference_random_move_3_symmetric_difference");
}

#[test]
fn random_move_4_follows_the_bezier_circles() {
    assert_follows_the_bezier_circles("fill_difference_random_move_4_symmetric_difference");
}
