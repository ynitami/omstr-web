use omstr_ocad::OcadCoordinate;
use omstr_path::Point;
use omstr_rules::{OcadOutline, CURVE_STEPS};

fn c(x: i32, y: i32, x_flags: i32, y_flags: i32) -> OcadCoordinate {
    OcadCoordinate::from_hundredths(x * 100, y * 100, x_flags, y_flags)
}

#[test]
fn curves_are_flattened_through_their_end_points() {
    let rings = OcadOutline::rings(&[c(0, 0, 0, 0), c(0, 10, 1, 0), c(10, 10, 2, 0), c(10, 0, 0, 0)]);
    assert_eq!(rings.len(), 1);
    assert_eq!(rings[0].len(), 1 + CURVE_STEPS);
    assert_eq!(rings[0].last(), Some(&Point::new(10.0, 0.0)));
    assert!(rings[0].iter().map(|p| p.y).fold(f64::MIN, f64::max) > 7.0);
}

#[test]
fn holes_start_new_rings() {
    let rings = OcadOutline::rings(&[c(0, 0, 0, 0), c(10, 0, 0, 0), c(10, 10, 0, 0), c(2, 2, 0, 2), c(4, 2, 0, 0), c(4, 4, 0, 0)]);
    assert_eq!(rings.iter().map(Vec::len).collect::<Vec<_>>(), vec![3, 3]);
}
