mod support;

use omstr_path::registration::MINIMUM_POINTS;
use omstr_path::{bounds_of, AffineTransform, Path, PathElement, Point, Rect, ARC_LENGTH_STEP, DEFAULT_TOLERANCE, NEAREST_STEP, QUARTER_ARC_HANDLE};
use std::f64::consts::FRAC_PI_2;
use support::{assert_close, p};

#[test]
fn transforms_apply_concatenate_and_invert() {
    let t = AffineTransform::translation(1.0, 0.0).concatenating(&AffineTransform::scale(2.0, 2.0));
    assert_eq!(t.apply(Point::ZERO), p(2.0, 0.0));
    let r = AffineTransform::rotation(FRAC_PI_2).apply(p(1.0, 0.0));
    assert_close(r.x, 0.0, 1e-12);
    assert_close(r.y, 1.0, 1e-12);
    let any = AffineTransform::rotation(0.3).scaled_by(2.0, 3.0).translated_by(5.0, -7.0).rotated_by(0.1);
    let back = any.inverted().expect("invertible").apply(any.apply(p(4.0, 9.0)));
    assert_close(back.distance(p(4.0, 9.0)), 0.0, 1e-9);
    assert_eq!(AffineTransform::scale(0.0, 1.0).inverted(), None);
    assert_eq!(AffineTransform::IDENTITY.apply(p(3.0, 4.0)), p(3.0, 4.0));
    assert_close(any.determinant(), 6.0, 1e-9);
}

#[test]
fn prepended_transforms_act_first_like_core_graphics() {
    let t = AffineTransform::translation(10.0, 0.0).scaled_by(2.0, 2.0);
    assert_eq!(t.apply(p(1.0, 0.0)), p(12.0, 0.0));
}

#[test]
fn rects_union_contain_and_inset() {
    let a = Rect::new(0.0, 0.0, 2.0, 2.0);
    assert_eq!(a.union(&Rect::new(3.0, 1.0, 1.0, 1.0)), Rect::new(0.0, 0.0, 4.0, 2.0));
    assert!(a.contains(p(0.0, 0.0)));
    assert!(!a.contains(p(2.0, 1.0)));
    assert!(a.inset_by(-1.0, -1.0).contains_rect(&a));
    assert!(a.intersects(&Rect::new(1.0, 1.0, 5.0, 5.0)));
    assert_eq!(Rect::new(2.0, 2.0, -2.0, -2.0), a);
    assert_eq!(Rect::from_corners(p(2.0, 0.0), p(0.0, 2.0)), a);
    assert_eq!(Rect::at_point(p(1.0, 1.0)).including(p(3.0, 2.0)), Rect::new(1.0, 1.0, 2.0, 1.0));
    assert_eq!(bounds_of([p(1.0, 5.0), p(-1.0, 2.0)]), Some(Rect::new(-1.0, 2.0, 2.0, 3.0)));
    assert_eq!(bounds_of(Vec::<Point>::new()), None);
}

#[test]
fn points_measure_distance_and_interpolate() {
    assert_eq!(p(1.0, 1.0).distance(p(4.0, 5.0)), 5.0);
    assert_eq!(p(4.0, 5.0).distance(p(1.0, 1.0)), 5.0);
    assert_eq!(p(2.0, 2.0).distance(p(2.0, 2.0)), 0.0);
    assert_eq!(p(0.0, 0.0).lerp(p(4.0, 8.0), 0.25), p(1.0, 2.0));
}

#[test]
fn flattening_follows_the_tolerance() {
    let tolerance = DEFAULT_TOLERANCE;
    let mut circle = Path::new();
    circle.add_ellipse(Rect::new(-10.0, -10.0, 20.0, 20.0));
    let lines = circle.flatten(tolerance);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].closed);
    for pair in lines[0].points.windows(2) {
        let mid = pair[0].lerp(pair[1], 0.5);
        assert!(10.0 - mid.length() <= tolerance + 1e-6, "chord sagitta {}", 10.0 - mid.length());
    }
    assert!(circle.flatten(0.01)[0].points.len() < lines[0].points.len());
}

#[test]
fn named_steps_and_tolerance_keep_the_swift_values() {
    const { assert!(DEFAULT_TOLERANCE <= 0.0005) };
    assert_eq!(ARC_LENGTH_STEP, 0.05);
    assert_eq!(NEAREST_STEP, 0.02);
    assert_eq!(MINIMUM_POINTS, 2);
    assert_close(QUARTER_ARC_HANDLE, 4.0 / 3.0 * (2f64.sqrt() - 1.0), 1e-10);
}

#[test]
fn paths_transform_and_report_their_current_point() {
    let mut path = Path::new();
    assert!(path.is_empty());
    path.move_to(p(0.0, 0.0)).line_to(p(1.0, 0.0)).quad_to(p(2.0, 0.0), p(2.0, 1.0)).cubic_to(p(2.0, 2.0), p(1.0, 2.0), p(0.0, 2.0));
    assert_eq!(path.current_point(), Some(p(0.0, 2.0)));
    path.close();
    assert_eq!(path.current_point(), Some(p(0.0, 0.0)));
    let moved = path.transformed(&AffineTransform::translation(5.0, 0.0));
    assert_eq!(moved.elements()[1], PathElement::LineTo(p(6.0, 0.0)));
    assert_eq!(Path::from_elements(path.elements().to_vec()), path);
}
