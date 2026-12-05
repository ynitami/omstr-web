mod support;

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::leg_editing::{
    add_bend, add_gap, bends, clear_gaps, curve_leg, move_bend, remove_bend, set_length_measure, set_marked_route, straighten_leg,
};
use omstr_model::event::{ControlID, ControlKind, CourseID, Event, LegGap, LengthMeasure, MarkedSpan};
use omstr_path::{Point, SegmentedPath};
use support::{ids, point};

struct Subject {
    event: Event,
    a: ControlID,
    b: ControlID,
    course_id: CourseID,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let a = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let b = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
        insert_into(&mut event, &a, &course_id, None, &mut ids).unwrap();
        insert_into(&mut event, &b, &course_id, None, &mut ids).unwrap();
        Subject { event, a, b, course_id }
    }

    fn path(&self) -> SegmentedPath {
        self.event.leg_path(&self.a, &self.b, &self.course_id).unwrap()
    }

    fn add_bend(&mut self, near: (f64, f64)) -> usize {
        add_bend(&mut self.event, &self.a, &self.b, &self.course_id, point(near.0, near.1), &mut ids).unwrap()
    }

    fn bends(&self) -> Vec<omstr_model::primitives::MapPoint> {
        bends(&self.event, &self.a, &self.b, &self.course_id)
    }

    fn leg(&self) -> &omstr_model::event::Leg {
        self.event.leg(&self.a, &self.b, &self.course_id).unwrap()
    }
}

fn close(actual: f64, expected: f64, accuracy: f64) {
    assert!((actual - expected).abs() <= accuracy, "{actual} is not within {accuracy} of {expected}");
}

#[test]
fn a_bend_splits_the_leg_and_can_be_moved() {
    let mut s = Subject::new();
    let index = s.add_bend((40.0, 3.0));
    assert_eq!(index, 0);
    assert_eq!(s.bends(), vec![point(40.0, 0.0)]);
    move_bend(&mut s.event, &s.a, &s.b, &s.course_id, 0, point(40.0, 30.0), &mut ids).unwrap();
    close(s.path().length(), 40f64.hypot(30.0) + 60f64.hypot(30.0), 1e-6);
    s.add_bend((70.0, 15.0));
    assert_eq!(s.bends().len(), 2);
    assert_eq!(s.bends()[0], point(40.0, 30.0));
}

#[test]
fn removing_the_last_bend_makes_the_leg_straight_again() {
    let mut s = Subject::new();
    s.add_bend((50.0, 0.0));
    remove_bend(&mut s.event, &s.a, &s.b, &s.course_id, 0, &mut ids).unwrap();
    assert_eq!(s.leg().shape, Vec::new());
    assert!(s.path().is_straight());
}

#[test]
fn a_curved_leg_passes_through_the_dragged_point() {
    let mut s = Subject::new();
    curve_leg(&mut s.event, &s.a, &s.b, &s.course_id, point(50.0, 20.0), &mut ids).unwrap();
    assert!(!s.path().is_straight());
    close(s.path().nearest(Point::new(50.0, 20.0)).distance, 0.0, 0.05);
}

#[test]
fn a_bend_on_a_curve_keeps_the_curve_shape() {
    let mut s = Subject::new();
    curve_leg(&mut s.event, &s.a, &s.b, &s.course_id, point(50.0, 20.0), &mut ids).unwrap();
    let before = s.path().flattened(1.0);
    s.add_bend((30.0, 15.0));
    let after = s.path();
    assert_eq!(s.bends().len(), 1);
    let farthest = before.iter().map(|sample| after.nearest(*sample).distance).fold(f64::NEG_INFINITY, f64::max);
    assert!(farthest < 0.05, "{farthest}");
}

#[test]
fn straightening_keeps_a_marked_route_on_the_whole_leg() {
    let mut s = Subject::new();
    s.add_bend((30.0, 0.0));
    s.add_bend((60.0, 0.0));
    set_marked_route(&mut s.event, &s.a, &s.b, &s.course_id, Some(MarkedSpan { from_bend: Some(0), to_bend: Some(1) }), &mut ids).unwrap();
    straighten_leg(&mut s.event, &s.a, &s.b, &s.course_id, &mut ids).unwrap();
    assert_eq!(s.leg().marked_route, Some(MarkedSpan::WHOLE_LEG));
}

#[test]
fn adding_a_bend_before_a_marked_span_shifts_its_bend_indices() {
    let mut s = Subject::new();
    s.add_bend((50.0, 0.0));
    s.add_bend((80.0, 0.0));
    set_marked_route(&mut s.event, &s.a, &s.b, &s.course_id, Some(MarkedSpan { from_bend: Some(0), to_bend: Some(1) }), &mut ids).unwrap();
    s.add_bend((20.0, 0.0));
    assert_eq!(s.leg().marked_route, Some(MarkedSpan { from_bend: Some(1), to_bend: Some(2) }));
}

#[test]
fn gaps_are_centred_on_the_click_and_sorted() {
    let mut s = Subject::new();
    add_gap(&mut s.event, &s.a, &s.b, &s.course_id, 60.0, 4.0, &mut ids).unwrap();
    add_gap(&mut s.event, &s.a, &s.b, &s.course_id, 20.0, 2.0, &mut ids).unwrap();
    assert_eq!(s.leg().gaps, vec![LegGap { start: 19.0, length: 2.0 }, LegGap { start: 58.0, length: 4.0 }]);
    clear_gaps(&mut s.event, &s.a, &s.b, &s.course_id, &mut ids).unwrap();
    assert_eq!(s.leg().gaps, Vec::new());
}

#[test]
fn length_follows_the_measure_choice_of_d10() {
    let mut s = Subject::new();
    s.add_bend((50.0, 0.0));
    move_bend(&mut s.event, &s.a, &s.b, &s.course_id, 0, point(50.0, 50.0), &mut ids).unwrap();
    close(s.event.length(s.event.course(&s.course_id).unwrap()).metres, 1000.0, 1e-6);
    set_length_measure(&mut s.event, &s.a, &s.b, &s.course_id, LengthMeasure::AlongPath, &mut ids).unwrap();
    close(s.event.length(s.event.course(&s.course_id).unwrap()).metres, 2.0 * 50f64.hypot(50.0) * 10.0, 1e-6);
}
