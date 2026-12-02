mod support;

use omstr_path::registration::{similarity, PointCorrespondence};
use omstr_path::{AffineTransform, Point};
use support::{assert_close, p};

fn known() -> AffineTransform {
    AffineTransform::rotation(0.3).scaled_by(2.5, 2.5).concatenating(&AffineTransform::translation(40.0, -12.0))
}

fn pairs(sources: &[Point]) -> Vec<PointCorrespondence> {
    sources.iter().map(|s| PointCorrespondence::new(*s, known().apply(*s))).collect()
}

#[test]
fn two_points_recover_rotation_scale_and_shift() {
    let fit = similarity(&pairs(&[p(0.0, 0.0), p(100.0, 20.0)])).expect("a fit");
    assert_close(fit.scale(), 2.5, 1e-9);
    assert_close(fit.rotation_degrees(), 0.3_f64.to_degrees(), 1e-9);
    assert_close(fit.transform.apply(p(50.0, 50.0)).distance(known().apply(p(50.0, 50.0))), 0.0, 1e-9);
    assert_close(fit.root_mean_square(), 0.0, 1e-9);
}

#[test]
fn more_points_average_the_error_and_report_residuals() {
    let mut pairs = pairs(&[p(0.0, 0.0), p(100.0, 0.0), p(0.0, 100.0), p(100.0, 100.0)]);
    pairs[0].target.x += 1.0;
    let fit = similarity(&pairs).expect("a fit");
    assert_eq!(fit.residuals.len(), 4);
    assert!(fit.root_mean_square() > 0.3, "{}", fit.root_mean_square());
    assert!(fit.root_mean_square() < 1.0, "{}", fit.root_mean_square());
}

#[test]
fn one_point_or_coincident_points_are_not_enough() {
    assert_eq!(similarity(&[PointCorrespondence::new(Point::ZERO, Point::ZERO)]), None);
    assert_eq!(
        similarity(&[PointCorrespondence::new(Point::ZERO, Point::ZERO), PointCorrespondence::new(Point::ZERO, p(1.0, 1.0))]),
        None
    );
}
