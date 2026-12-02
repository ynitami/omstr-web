mod support;

use omstr_path::{region, LineCap, LineJoin, Path, Rect, StrokeError, StrokeStyle};
use std::f64::consts::PI;
use support::measure::Measure;
use support::{assert_close, p};

fn segment() -> Path {
    region::polyline(&[p(0.0, 0.0), p(10.0, 0.0)])
}

fn corner() -> Path {
    region::polyline(&[p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0)])
}

fn area(path: &Path, style: StrokeStyle) -> f64 {
    Measure::of(&path.stroked(&style).expect("stroke")).area
}

#[test]
fn butt_caps_end_at_the_line_ends() {
    let stroke = segment().stroked(&StrokeStyle::new(2.0)).expect("stroke");
    assert_close(Measure::of(&stroke).area, 20.0, 1e-9);
    assert_eq!(stroke.bounding_box(), Some(Rect::new(0.0, -1.0, 10.0, 2.0)));
}

#[test]
fn square_caps_extend_half_the_width() {
    let stroke = segment().stroked(&StrokeStyle::new(2.0).cap(LineCap::Square)).expect("stroke");
    assert_close(Measure::of(&stroke).area, 24.0, 1e-9);
    assert_eq!(stroke.bounding_box(), Some(Rect::new(-1.0, -1.0, 12.0, 2.0)));
}

#[test]
fn round_caps_add_a_half_disc_at_each_end() {
    let style = StrokeStyle::new(2.0).cap(LineCap::Round);
    assert_close(area(&segment(), style), 20.0 + PI, 1e-3);
}

#[test]
fn joins_fill_the_outer_corner_differently() {
    let style = StrokeStyle::new(2.0);
    assert_close(area(&corner(), style.join(LineJoin::Miter)), 40.0, 1e-9);
    assert_close(area(&corner(), style.join(LineJoin::Bevel)), 39.5, 1e-9);
    assert_close(area(&corner(), style.join(LineJoin::Round)), 39.0 + PI / 4.0, 1e-3);
}

#[test]
fn a_miter_limit_of_one_or_less_bevels_every_corner() {
    let style = StrokeStyle::new(2.0).join(LineJoin::Miter).miter_limit(1.0);
    assert_close(area(&corner(), style), 39.5, 1e-9);
}

#[test]
fn a_corner_beyond_the_miter_limit_is_beveled() {
    let right_angle_ratio = 2f64.sqrt();
    let style = StrokeStyle::new(2.0).join(LineJoin::Miter);
    assert_close(area(&corner(), style.miter_limit(right_angle_ratio - 0.01)), 39.5, 1e-9);
    assert_close(area(&corner(), style.miter_limit(right_angle_ratio + 0.01)), 40.0, 1e-9);
}

#[test]
fn every_corner_of_a_closed_line_gets_the_miter() {
    let square = region::rectangle(Rect::new(0.0, 0.0, 10.0, 10.0));
    let style = StrokeStyle::new(2.0).join(LineJoin::Miter);
    assert_close(area(&square, style), 12.0 * 12.0 - 8.0 * 8.0, 1e-9);
    assert_close(area(&square, style.miter_limit(1.0)), 12.0 * 12.0 - 8.0 * 8.0 - 4.0 * 0.5, 1e-9);
}

#[test]
fn a_sharp_corner_beyond_the_miter_limit_matches_the_bevel_join() {
    let sharp = region::polyline(&[p(0.0, 0.0), p(10.0, 0.0), p(0.0, 1.0)]);
    let limited = StrokeStyle::new(1.0).join(LineJoin::Miter).miter_limit(4.0);
    assert_close(area(&sharp, limited), area(&sharp, limited.join(LineJoin::Bevel)), 1e-9);
    assert!(area(&sharp, limited.miter_limit(100.0)) > area(&sharp, limited) + 1.0);
}

#[test]
fn a_line_that_folds_back_strokes_with_the_default_style() {
    let folded = region::polyline(&[p(0.0, 0.0), p(10.0, 0.0), p(5.0, 0.0)]);
    let stroke = folded.stroked(&StrokeStyle::new(1.0)).expect("stroke");
    assert_close(Measure::of(&stroke).area, 10.0, 1e-9);
    assert_eq!(stroke.bounding_box(), Some(Rect::new(0.0, -0.5, 10.0, 1.0)));
}

#[test]
fn invalid_widths_and_tolerances_are_errors() {
    assert_eq!(segment().stroked(&StrokeStyle::new(-1.0)), Err(StrokeError::InvalidWidth(-1.0)));
    assert!(matches!(segment().stroked(&StrokeStyle::new(f64::NAN)), Err(StrokeError::InvalidWidth(_))));
    assert_eq!(segment().stroked(&StrokeStyle::new(1.0).tolerance(0.0)), Err(StrokeError::InvalidTolerance(0.0)));
    assert_eq!(segment().stroked(&StrokeStyle::new(0.0)), Ok(Path::new()));
}

#[test]
fn round_caps_stay_within_the_flattening_tolerance_at_every_width() {
    let tolerance = 0.0002;
    let grid = 2e-6;
    for width in [1.0, 5.0, 40.0] {
        let radius = width / 2.0;
        let style = StrokeStyle::new(width).cap(LineCap::Round).join(LineJoin::Round).tolerance(tolerance);
        let stroke = segment().stroked(&style).expect("stroke");
        for line in stroke.flatten(tolerance) {
            let n = line.points.len();
            for i in 0..n {
                let (a, b) = (line.points[i], line.points[(i + 1) % n]);
                for q in [a, p((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)] {
                    let nearest = if q.x < 0.0 { q.distance(p(0.0, 0.0)) } else if q.x > 10.0 { q.distance(p(10.0, 0.0)) } else { q.y.abs() };
                    assert!(
                        nearest <= radius + grid && nearest >= radius - tolerance - grid,
                        "width {width}: {q:?} is {nearest} from the line"
                    );
                }
            }
        }
    }
}
