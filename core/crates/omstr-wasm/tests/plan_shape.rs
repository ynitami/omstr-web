use std::sync::atomic::{AtomicU64, Ordering};

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::leg_editing::{add_bend, bend_leg, move_bend, remove_bend};
use omstr_edit::leg_handles::{handles, is_smooth_bend, move_handle, toggle_smooth_bend, HandleEnd};
use omstr_model::event::{ControlID, ControlKind, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_path::{CubicBezier, Point};
use omstr_wasm::track::{
    edited_shape, plan_points, shape_hit, shape_view, EditableShape, MapPointView, PlanHandleEndName, PlanShapeEdit, PlanShapeEditRequest, PlanShapeHit,
    PlanShapeHitRequest, SegmentControls, ShapeHandleEnd, TrackProblemKind, FLATTENING_TOLERANCE_MM,
};

const ACCURACY: f64 = 1e-9;
const FROM: MapPoint = MapPoint::new(10.0, 20.0);
const TO: MapPoint = MapPoint::new(110.0, -10.0);

static NEXT: AtomicU64 = AtomicU64::new(1);

fn ids() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes[8..].copy_from_slice(&NEXT.fetch_add(1, Ordering::Relaxed).to_be_bytes());
    bytes
}

fn p(x: f64, y: f64) -> MapPoint {
    MapPoint::new(x, y)
}

fn view(point: MapPoint) -> MapPointView {
    MapPointView { x: point.x, y: point.y }
}

fn edit_end(end: HandleEnd) -> PlanHandleEndName {
    match end {
        HandleEnd::Start => PlanHandleEndName::Start,
        HandleEnd::End => PlanHandleEndName::End,
    }
}

fn shape_end(end: HandleEnd) -> ShapeHandleEnd {
    match end {
        HandleEnd::Start => ShapeHandleEnd::Start,
        HandleEnd::End => ShapeHandleEnd::End,
    }
}

struct Twin {
    event: Event,
    a: ControlID,
    b: ControlID,
    course: CourseID,
    shape: EditableShape,
}

impl Twin {
    fn new() -> Twin {
        let mut event = Event::new("E", 15000);
        let course = add_course(&mut event, "A", 15000, &mut ids);
        let a = add_control(&mut event, ControlKind::Start, FROM, None, &mut ids);
        let b = add_control(&mut event, ControlKind::Control, TO, None, &mut ids);
        insert_into(&mut event, &a, &course, None, &mut ids).unwrap();
        insert_into(&mut event, &b, &course, None, &mut ids).unwrap();
        Twin { event, a, b, course, shape: EditableShape::corners(FROM, TO, &[]) }
    }

    fn edited(&mut self, edit: PlanShapeEdit) -> Result<(), TrackProblemKind> {
        let shape = edited_shape(&PlanShapeEditRequest { shape: shape_view(&self.shape), edit }).map_err(|problem| problem.kind)?;
        self.shape = shape;
        Ok(())
    }

    fn leg_shape(&self) -> EditableShape {
        let shape = self.event.leg(&self.a, &self.b, &self.course).map(|leg| leg.shape.clone()).unwrap_or_default();
        EditableShape::from_leg(FROM, TO, &shape)
    }

    fn on_line(&self, fraction: f64) -> MapPoint {
        let path = self.shape.path();
        path.point_at_distance(path.length() * fraction).into()
    }

    fn assert_same(&self, step: &str) {
        let expected = self.leg_shape();
        assert_eq!(self.shape.anchors.len(), expected.anchors.len(), "{step}: 曲げ点の数");
        for (index, (actual, wanted)) in self.shape.anchors.iter().zip(&expected.anchors).enumerate() {
            assert!(actual.distance(wanted) <= ACCURACY, "{step}: 曲げ点 {index} {actual:?} と {wanted:?}");
        }
        for (index, (actual, wanted)) in self.shape.segments.iter().zip(&expected.segments).enumerate() {
            for (name, a, w) in [("control1", actual.control1, wanted.control1), ("control2", actual.control2, wanted.control2)] {
                match (a, w) {
                    (Some(a), Some(w)) => assert!(a.distance(&w) <= ACCURACY, "{step}: 区切り {index} の {name} {a:?} と {w:?}"),
                    (None, None) => {}
                    _ => panic!("{step}: 区切り {index} の {name} の有無が違う {a:?} と {w:?}"),
                }
            }
        }
        let edit_handles = handles(&self.event, &self.a, &self.b, &self.course);
        let shape_handles = self.shape.handles();
        assert_eq!(shape_handles.len(), edit_handles.len(), "{step}: 方向線の数");
        for (actual, wanted) in shape_handles.iter().zip(&edit_handles) {
            assert_eq!((actual.segment, actual.end), (wanted.segment, shape_end(wanted.end)), "{step}");
            assert!(actual.position.distance(&wanted.position) <= ACCURACY, "{step}: 方向線の端");
            assert!(actual.anchor.distance(&wanted.anchor) <= ACCURACY, "{step}: 方向線の元");
        }
        for index in 0..self.shape.bends().len() {
            assert_eq!(self.shape.is_smooth_bend(index), is_smooth_bend(&self.event, &self.a, &self.b, &self.course, index), "{step}: 曲げ点 {index} のなめらかさ");
        }
    }

    fn add_bend(&mut self, near: MapPoint) {
        add_bend(&mut self.event, &self.a, &self.b, &self.course, near, &mut ids).unwrap();
        self.edited(PlanShapeEdit::AddBend { near: view(near) }).unwrap();
        self.assert_same("曲げ点を足す");
    }

    fn move_bend(&mut self, index: usize, to: MapPoint) {
        move_bend(&mut self.event, &self.a, &self.b, &self.course, index, to, &mut ids).unwrap();
        self.edited(PlanShapeEdit::MoveBend { index, to: view(to) }).unwrap();
        self.assert_same("曲げ点を動かす");
    }

    fn remove_bend(&mut self, index: usize) {
        remove_bend(&mut self.event, &self.a, &self.b, &self.course, index, &mut ids).unwrap();
        self.edited(PlanShapeEdit::RemoveBend { index }).unwrap();
        self.assert_same("曲げ点を消す");
    }

    fn toggle_smooth(&mut self, index: usize) {
        toggle_smooth_bend(&mut self.event, &self.a, &self.b, &self.course, index, &mut ids).unwrap();
        self.edited(PlanShapeEdit::ToggleSmooth { index }).unwrap();
        self.assert_same("角となめらか");
    }

    fn move_handle(&mut self, segment: usize, end: HandleEnd, to: MapPoint, alt: bool) {
        move_handle(&mut self.event, &self.a, &self.b, &self.course, segment, end, to, !alt, &mut ids).unwrap();
        self.edited(PlanShapeEdit::MoveHandle { segment, end: edit_end(end), to: view(to), keeping_smooth: !alt }).unwrap();
        self.assert_same(if alt { "Alt で方向線を動かす" } else { "方向線を動かす" });
    }

    fn bend_line(&mut self, grabbed: MapPoint, current: MapPoint) {
        bend_leg(&mut self.event, &self.a, &self.b, &self.course, grabbed, current, &mut ids).unwrap();
        self.edited(PlanShapeEdit::BendLine { grabbed: view(grabbed), current: view(current) }).unwrap();
        self.assert_same("線を曲げる");
    }
}

#[test]
fn adding_moving_smoothing_and_removing_bends_matches_the_leg_editing_of_the_course_page() {
    let mut twin = Twin::new();
    twin.add_bend(p(60.0, 5.0));
    twin.move_bend(0, p(60.0, 30.0));
    twin.toggle_smooth(0);
    assert!(twin.shape.is_smooth_bend(0));
    twin.toggle_smooth(0);
    assert!(!twin.shape.is_smooth_bend(0));
    twin.toggle_smooth(0);
    twin.add_bend(twin.on_line(0.8));
    twin.move_bend(1, p(95.0, 15.0));
    twin.toggle_smooth(1);
    twin.remove_bend(0);
    assert_eq!(twin.shape.bends().len(), 1);
    twin.remove_bend(0);
    assert!(twin.shape.bends().is_empty());
    assert_eq!(twin.shape.segments, vec![SegmentControls::default()]);
}

#[test]
fn moving_a_direction_line_turns_the_opposite_one_without_alt_and_leaves_it_with_alt_as_the_course_page_does() {
    let mut twin = Twin::new();
    twin.add_bend(p(60.0, 5.0));
    twin.move_bend(0, p(60.0, 30.0));
    twin.toggle_smooth(0);
    let opposite = twin.shape.segments[1].control1;
    twin.move_handle(0, HandleEnd::End, p(45.0, 15.0), false);
    assert_ne!(twin.shape.segments[1].control1, opposite);
    assert!(twin.shape.is_smooth_bend(0));
    let opposite = twin.shape.segments[1].control1;
    twin.move_handle(0, HandleEnd::End, p(40.0, 35.0), true);
    assert_eq!(twin.shape.segments[1].control1, opposite);
    assert!(!twin.shape.is_smooth_bend(0));
    twin.move_handle(1, HandleEnd::Start, p(80.0, 40.0), false);
    twin.move_handle(1, HandleEnd::End, p(100.0, 5.0), true);
    twin.move_handle(0, HandleEnd::Start, p(25.0, 30.0), false);
}

#[test]
fn dragging_the_line_curves_a_leg_without_bends_and_pulls_a_new_bend_out_of_a_leg_with_bends() {
    let mut twin = Twin::new();
    twin.bend_line(twin.on_line(0.5), p(60.0, 20.0));
    assert!(twin.shape.bends().is_empty());
    twin.bend_line(twin.on_line(0.3), p(30.0, 30.0));
    assert!(twin.shape.bends().is_empty());
    twin.add_bend(twin.on_line(0.5));
    twin.bend_line(twin.on_line(0.25), p(25.0, 40.0));
    assert_eq!(twin.shape.bends().len(), 2);
    twin.toggle_smooth(0);
    twin.bend_line(twin.on_line(0.6), p(80.0, 30.0));
    assert_eq!(twin.shape.bends().len(), 3);
}

#[test]
fn a_straight_segment_takes_a_pulled_out_direction_line_and_drops_it_when_it_goes_back_to_the_bend() {
    let mut twin = Twin::new();
    twin.move_handle(0, HandleEnd::Start, p(30.0, 35.0), false);
    assert_eq!(twin.shape.handles().len(), 1);
    twin.move_handle(0, HandleEnd::Start, FROM, false);
    assert!(twin.shape.handles().is_empty());
    assert_eq!(twin.shape.segments, vec![SegmentControls::default()]);
}

#[test]
fn the_ends_of_the_line_are_not_bends_that_can_be_moved_removed_or_smoothed() {
    let mut twin = Twin::new();
    twin.add_bend(p(60.0, 5.0));
    let past = twin.shape.bends().len();
    for edit in [PlanShapeEdit::MoveBend { index: past, to: view(p(0.0, 0.0)) }, PlanShapeEdit::RemoveBend { index: past }, PlanShapeEdit::ToggleSmooth { index: past }] {
        assert_eq!(twin.edited(edit), Err(TrackProblemKind::NoSuchBend), "{edit:?}");
    }
    assert!(move_bend(&mut twin.event, &twin.a, &twin.b, &twin.course, past, p(0.0, 0.0), &mut ids).is_err());
    assert!(remove_bend(&mut twin.event, &twin.a, &twin.b, &twin.course, past, &mut ids).is_err());
    assert!(toggle_smooth_bend(&mut twin.event, &twin.a, &twin.b, &twin.course, past, &mut ids).is_err());
    assert_eq!((twin.shape.start(), twin.shape.end()), (FROM, TO));
    twin.assert_same("端は動かない");
}

fn hit(shape: &EditableShape, at: MapPoint) -> PlanShapeHit {
    shape_hit(&PlanShapeHitRequest { shape: shape_view(shape), at: view(at), tolerance_mm: 2.0 })
}

#[test]
fn a_press_finds_a_direction_line_end_before_a_bend_before_the_line() {
    let mut shape = EditableShape::corners(p(0.0, 0.0), p(100.0, 0.0), &[p(50.0, 30.0)]);
    shape.toggle_smooth(0).unwrap();
    shape.move_handle(0, ShapeHandleEnd::End, p(49.0, 30.0), false).unwrap();
    assert_eq!(hit(&shape, p(49.4, 30.0)), PlanShapeHit::Handle { segment: 0, end: PlanHandleEndName::End });
    let outgoing = shape.segments[1].control1.unwrap();
    assert_eq!(hit(&shape, outgoing), PlanShapeHit::Handle { segment: 1, end: PlanHandleEndName::Start });
    assert_eq!(hit(&shape, p(50.8, 31.2)), PlanShapeHit::Bend { index: 0 });
    let on_line: MapPoint = shape.path().point_at_distance(shape.path().length() * 0.85).into();
    assert_eq!(hit(&shape, on_line), PlanShapeHit::Line);
    assert_eq!(hit(&shape, p(0.5, 0.5)), PlanShapeHit::End);
    assert_eq!(hit(&shape, p(100.0, 1.0)), PlanShapeHit::End);
    assert_eq!(hit(&shape, p(50.0, -20.0)), PlanShapeHit::Nothing);
}

fn distance_to_polyline(point: Point, polyline: &[Point]) -> f64 {
    polyline
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let d = b - a;
            let t = if d.dot(d) > 0.0 { ((point - a).dot(d) / d.dot(d)).clamp(0.0, 1.0) } else { 0.0 };
            point.distance(a + d * t)
        })
        .fold(f64::INFINITY, f64::min)
}

fn curves(shape: &EditableShape) -> Vec<CubicBezier> {
    shape
        .segments
        .iter()
        .enumerate()
        .map(|(index, controls)| {
            let (a, b) = (shape.anchors[index].point(), shape.anchors[index + 1].point());
            CubicBezier::new(a, controls.control1.map_or(a, |c| c.point()), controls.control2.map_or(b, |c| c.point()), b)
        })
        .collect()
}

fn flattening_error(shape: &EditableShape) -> (f64, f64) {
    let polyline: Vec<Point> = plan_points(shape).iter().map(|at| Point::new(at.x, at.y)).collect();
    let samples: Vec<Point> = curves(shape).iter().flat_map(|curve| (0..=4000).map(|k| curve.point(f64::from(k) / 4000.0)).collect::<Vec<_>>()).collect();
    let away = samples.iter().map(|sample| distance_to_polyline(*sample, &polyline)).fold(0.0, f64::max);
    let off = polyline.iter().map(|vertex| samples.iter().map(|sample| sample.distance(*vertex)).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    (away, off)
}

#[test]
fn a_curve_becomes_points_within_half_a_millimetre_that_start_and_end_on_the_controls() {
    assert_eq!(FLATTENING_TOLERANCE_MM, 0.25);
    let mut smooth = EditableShape::corners(p(100.0, 0.0), p(130.0, 0.0), &[p(112.5, -8.0)]);
    smooth.toggle_smooth(0).unwrap();
    let arch = EditableShape::new(vec![p(0.0, 0.0), p(40.0, 0.0)], vec![SegmentControls { control1: Some(p(0.0, 40.0)), control2: Some(p(40.0, 40.0)) }]).unwrap();
    let tight = EditableShape::new(vec![p(0.0, 0.0), p(1.0, 0.0)], vec![SegmentControls { control1: Some(p(0.3, 0.4)), control2: Some(p(0.7, 0.4)) }]).unwrap();
    for (name, shape) in [("なめらかな曲げ点", &smooth), ("大きな弧", &arch), ("小さな弧", &tight)] {
        let points = plan_points(shape);
        assert_eq!((points[0].x, points[0].y), (shape.start().x, shape.start().y), "{name}");
        let last = points[points.len() - 1];
        assert_eq!((last.x, last.y), (shape.end().x, shape.end().y), "{name}");
        let (away, off) = flattening_error(shape);
        assert!(away <= 0.5, "{name}: 曲線から折れ線まで {away}");
        assert!(away <= FLATTENING_TOLERANCE_MM + 0.01, "{name}: 曲線から折れ線まで {away} は細かさ {FLATTENING_TOLERANCE_MM} を超える");
        assert!(off <= 0.01, "{name}: 折れ線の点が曲線から {off}");
    }
    assert_eq!(plan_points(&arch).len(), 15);
    assert_eq!(plan_points(&tight).len(), 3);
    let corners = EditableShape::corners(p(100.0, 0.0), p(130.0, 0.0), &[p(112.5, -8.0)]);
    let points: Vec<(f64, f64)> = plan_points(&corners).iter().map(|at| (at.x, at.y)).collect();
    assert_eq!(points, [(100.0, 0.0), (112.5, -8.0), (130.0, 0.0)]);
}
