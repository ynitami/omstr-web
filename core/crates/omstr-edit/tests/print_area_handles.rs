use std::collections::HashSet;

use omstr_edit::print_area_handles::{moved, PrintAreaHandle, PrintAreaHit, Side};
use omstr_model::primitives::{MapPoint, MapRect};

fn area() -> MapRect {
    MapRect::new(0.0, 0.0, 100.0, 60.0)
}

fn handle(x: Side, y: Side) -> Option<PrintAreaHit> {
    Some(PrintAreaHit::Handle(PrintAreaHandle::new(x, y)))
}

#[test]
fn there_are_handles_on_the_four_corners_and_the_middle_of_each_side() {
    let positions: Vec<MapPoint> = PrintAreaHandle::all().iter().map(|handle| handle.position(&area())).collect();
    assert_eq!(positions.len(), 8);
    let found: HashSet<String> = positions.iter().map(|point| format!("{:?},{:?}", point.x, point.y)).collect();
    let expected: HashSet<String> =
        ["0.0,0.0", "50.0,0.0", "100.0,0.0", "0.0,30.0", "100.0,30.0", "0.0,60.0", "50.0,60.0", "100.0,60.0"].iter().map(|text| text.to_string()).collect();
    assert_eq!(found, expected);
}

#[test]
fn a_corner_moves_two_sides_and_a_side_handle_moves_one() {
    let corner = PrintAreaHandle::new(Side::High, Side::Low);
    assert_eq!(corner.resized(&area(), MapPoint::new(120.0, -10.0), 10.0), MapRect::new(0.0, -10.0, 120.0, 60.0));
    let side = PrintAreaHandle::new(Side::Low, Side::Middle);
    assert_eq!(side.resized(&area(), MapPoint::new(20.0, 500.0), 10.0), MapRect::new(20.0, 0.0, 100.0, 60.0));
}

#[test]
fn a_handle_cannot_pull_the_area_smaller_than_the_minimum() {
    let side = PrintAreaHandle::new(Side::Low, Side::Middle);
    assert_eq!(side.resized(&area(), MapPoint::new(150.0, 30.0), 10.0), MapRect::new(90.0, 0.0, 100.0, 60.0));
    let top = PrintAreaHandle::new(Side::Middle, Side::High);
    assert_eq!(top.resized(&area(), MapPoint::new(50.0, -40.0), 10.0), MapRect::new(0.0, 0.0, 100.0, 10.0));
}

#[test]
fn a_handle_wins_over_the_side_and_the_side_over_the_inside() {
    let hit = |x: f64, y: f64| PrintAreaHit::hit(MapPoint::new(x, y), &area(), 3.0, 1.0);
    assert_eq!(hit(2.0, 2.0), handle(Side::Low, Side::Low));
    assert_eq!(hit(52.0, 59.0), handle(Side::Middle, Side::High));
    assert_eq!(hit(20.0, 0.5), handle(Side::Middle, Side::Low));
    assert_eq!(hit(100.8, 45.0), handle(Side::High, Side::Middle));
    assert_eq!(hit(40.0, 20.0), Some(PrintAreaHit::Inside));
    assert_eq!(hit(40.0, 70.0), None);
    assert_eq!(hit(-5.0, 20.0), None);
}

#[test]
fn moving_keeps_the_size() {
    assert_eq!(moved(&area(), 5.0, -3.0), MapRect::new(5.0, -3.0, 105.0, 57.0));
}

#[test]
fn the_handles_run_row_by_row_from_the_low_side_without_the_centre() {
    let order: Vec<(Side, Side)> = PrintAreaHandle::all().iter().map(|handle| (handle.x, handle.y)).collect();
    assert_eq!(
        order,
        [
            (Side::Low, Side::Low),
            (Side::Middle, Side::Low),
            (Side::High, Side::Low),
            (Side::Low, Side::Middle),
            (Side::High, Side::Middle),
            (Side::Low, Side::High),
            (Side::Middle, Side::High),
            (Side::High, Side::High),
        ]
    );
}

#[test]
fn every_handle_is_hit_at_its_own_place_and_at_exactly_the_radius() {
    let rect = area();
    let mut hits = 0;
    for expected in PrintAreaHandle::all() {
        let at = expected.position(&rect);
        assert_eq!(PrintAreaHit::hit(at, &rect, 3.0, 1.0), Some(PrintAreaHit::Handle(expected)));
        hits += 1;
    }
    assert_eq!(hits, 8);
    assert_eq!(PrintAreaHit::hit(MapPoint::new(50.0, 3.0), &rect, 3.0, 1.0), handle(Side::Middle, Side::Low));
    assert_eq!(PrintAreaHit::hit(MapPoint::new(50.0, 3.0 + 1e-9), &rect, 3.0, 1.0), Some(PrintAreaHit::Inside));
}

#[test]
fn a_point_as_near_two_handles_takes_the_earlier_one_in_the_list() {
    let rect = MapRect::new(0.0, 0.0, 4.0, 60.0);
    assert_eq!(PrintAreaHit::hit(MapPoint::new(1.0, 0.0), &rect, 3.0, 0.5), handle(Side::Low, Side::Low));
    assert_eq!(PrintAreaHit::hit(MapPoint::new(3.0, 0.0), &rect, 3.0, 0.5), handle(Side::Middle, Side::Low));
    let rect = MapRect::new(0.0, 0.0, 100.0, 60.0);
    assert_eq!(PrintAreaHit::hit(MapPoint::new(25.0, 0.0), &rect, 30.0, 1.0), handle(Side::Low, Side::Low));
}

#[test]
fn each_side_is_hit_within_the_tolerance_and_the_left_is_looked_at_before_the_right() {
    let rect = area();
    let hit = |x: f64, y: f64, tolerance: f64| PrintAreaHit::hit(MapPoint::new(x, y), &rect, 3.0, tolerance);
    assert_eq!(hit(-1.0, 45.0, 1.0), handle(Side::Low, Side::Middle));
    assert_eq!(hit(101.0, 15.0, 1.0), handle(Side::High, Side::Middle));
    assert_eq!(hit(20.0, -1.0, 1.0), handle(Side::Middle, Side::Low));
    assert_eq!(hit(80.0, 61.0, 1.0), handle(Side::Middle, Side::High));
    assert_eq!(hit(-1.0 - 1e-9, 45.0, 1.0), None);
    assert_eq!(hit(50.0, 45.0, 60.0), handle(Side::Low, Side::Middle));
    assert_eq!(hit(10.0, 15.0, 10.0), handle(Side::Low, Side::Middle));
    assert_eq!(hit(20.0, 10.0, 10.0), handle(Side::Middle, Side::Low));
}
