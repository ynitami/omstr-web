mod support;

use omstr_path::{region, Path, Rect};
use std::f64::consts::PI;
use support::{assert_close, p};

#[test]
fn the_area_of_curved_and_straight_loops_matches_their_shapes() {
    let circle = region::circle(p(10.0, 20.0), 5.0);
    assert_close(circle.loops()[0].area.abs(), PI * 25.0, 0.05);
    let mut quad = Path::new();
    quad.move_to(p(0.0, 0.0)).quad_to(p(3.0, 6.0), p(6.0, 0.0)).close();
    assert_close(quad.loops()[0].area.abs(), 2.0 / 3.0 * 6.0 * 3.0, 1e-9);
    assert_close(region::rectangle(Rect::new(0.0, 0.0, 4.0, 3.0)).loops()[0].area, 12.0, 1e-9);
}

#[test]
fn only_closed_loops_smaller_than_the_limit_are_dropped() {
    let mut path = Path::new();
    path.add_rect(Rect::new(0.0, 0.0, 10.0, 10.0));
    path.add_lines(&[p(3.0, 3.0), p(3.01, 3.0), p(3.0, 3.01)]).close();
    path.add_lines(&[p(20.0, 0.0), p(20.01, 0.0), p(20.0, 0.01)]);
    let kept = path.dropping_closed_loops(0.01).loops();
    assert_eq!(kept.len(), 2);
    assert_close(kept[0].area, 100.0, 1e-9);
    assert!(!kept[1].closed);
}
