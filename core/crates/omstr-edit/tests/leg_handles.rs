mod support;

use omstr_edit::event_editing::{add_control, add_course, delete_control, insert_into, move_control};
use omstr_edit::leg_editing::{add_bend, move_bend};
use omstr_edit::leg_handles::{handles, is_smooth_bend, move_handle, retract_handle, toggle_smooth_bend, HandleEnd};
use omstr_model::event::{ControlID, ControlKind, CourseID, Event};
use omstr_model::primitives::MapPoint;
use support::{ids, point};

struct Subject {
    event: Event,
    a: ControlID,
    b: ControlID,
    course_id: CourseID,
}

const ACCURACY: f64 = 1e-9;

fn reach() -> f64 {
    50f64.hypot(30.0) / 3.0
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

    fn handle_in(&self, course: &CourseID, segment: usize, end: HandleEnd) -> Option<MapPoint> {
        handles(&self.event, &self.a, &self.b, course).into_iter().find(|handle| handle.segment == segment && handle.end == end).map(|handle| handle.position)
    }

    fn handle(&self, segment: usize, end: HandleEnd) -> Option<MapPoint> {
        self.handle_in(&self.course_id, segment, end)
    }

    fn move_handle(&mut self, segment: usize, end: HandleEnd, to: MapPoint, keeping_smooth: bool) {
        move_handle(&mut self.event, &self.a, &self.b, &self.course_id, segment, end, to, keeping_smooth, &mut ids).unwrap();
    }

    fn smooth_bend_at_50(&mut self) {
        add_bend(&mut self.event, &self.a, &self.b, &self.course_id, point(50.0, 0.0), &mut ids).unwrap();
        move_bend(&mut self.event, &self.a, &self.b, &self.course_id, 0, point(50.0, 30.0), &mut ids).unwrap();
        toggle_smooth_bend(&mut self.event, &self.a, &self.b, &self.course_id, 0, &mut ids).unwrap();
    }

    fn is_smooth(&self) -> bool {
        is_smooth_bend(&self.event, &self.a, &self.b, &self.course_id, 0)
    }
}

fn assert_close(actual: Option<MapPoint>, expected: MapPoint) {
    let actual = actual.expect("no point");
    assert!(actual.distance(&expected) <= ACCURACY, "{actual:?} is not {expected:?}");
}

#[test]
fn a_straight_leg_has_no_handles_until_one_is_pulled_out() {
    let mut s = Subject::new();
    assert_eq!(handles(&s.event, &s.a, &s.b, &s.course_id), Vec::new());
    s.move_handle(0, HandleEnd::Start, point(20.0, 25.0), true);
    assert_close(s.handle(0, HandleEnd::Start), point(20.0, 25.0));
    assert_eq!(s.handle(0, HandleEnd::End), None);
    let path = s.event.leg_path(&s.a, &s.b, &s.course_id).unwrap();
    assert!(path.point_at_distance(path.length() / 2.0).y > 1.0);
}

#[test]
fn making_a_bend_smooth_gives_it_opposite_handles_and_corner_takes_them_back() {
    let mut s = Subject::new();
    s.smooth_bend_at_50();
    assert!(s.is_smooth());
    assert_close(s.handle(0, HandleEnd::End), point(50.0 - reach(), 30.0));
    assert_close(s.handle(1, HandleEnd::Start), point(50.0 + reach(), 30.0));
    toggle_smooth_bend(&mut s.event, &s.a, &s.b, &s.course_id, 0, &mut ids).unwrap();
    assert!(!s.is_smooth());
    assert_eq!(handles(&s.event, &s.a, &s.b, &s.course_id), Vec::new());
    let length = s.event.leg_path(&s.a, &s.b, &s.course_id).unwrap().length();
    assert!((length - 2.0 * 50f64.hypot(30.0)).abs() <= ACCURACY);
}

#[test]
fn dragging_one_handle_of_a_smooth_bend_turns_the_other_and_keeps_its_length() {
    let mut s = Subject::new();
    s.smooth_bend_at_50();
    s.move_handle(0, HandleEnd::End, point(50.0, 10.0), true);
    assert_close(s.handle(0, HandleEnd::End), point(50.0, 10.0));
    assert_close(s.handle(1, HandleEnd::Start), point(50.0, 30.0 + reach()));
    assert!(s.is_smooth());
}

#[test]
fn breaking_the_link_moves_only_the_dragged_handle() {
    let mut s = Subject::new();
    s.smooth_bend_at_50();
    s.move_handle(0, HandleEnd::End, point(50.0, 10.0), false);
    assert_close(s.handle(1, HandleEnd::Start), point(50.0 + reach(), 30.0));
    assert!(!s.is_smooth());
}

#[test]
fn moving_a_bend_or_a_control_carries_its_handles() {
    let mut s = Subject::new();
    s.smooth_bend_at_50();
    move_bend(&mut s.event, &s.a, &s.b, &s.course_id, 0, point(55.0, 40.0), &mut ids).unwrap();
    assert_close(s.handle(0, HandleEnd::End), point(55.0 - reach(), 40.0));
    assert_close(s.handle(1, HandleEnd::Start), point(55.0 + reach(), 40.0));
    s.move_handle(1, HandleEnd::End, point(90.0, 20.0), true);
    move_control(&mut s.event, &s.b, point(110.0, 5.0)).unwrap();
    assert_close(s.handle(1, HandleEnd::End), point(100.0, 25.0));
}

#[test]
fn retracting_a_handle_brings_it_back_to_its_anchor() {
    let mut s = Subject::new();
    s.move_handle(0, HandleEnd::Start, point(20.0, 25.0), true);
    retract_handle(&mut s.event, &s.a, &s.b, &s.course_id, 0, HandleEnd::Start, &mut ids).unwrap();
    assert_eq!(handles(&s.event, &s.a, &s.b, &s.course_id), Vec::new());
    assert_eq!(s.event.leg(&s.a, &s.b, &s.course_id).map(|leg| leg.shape.clone()), Some(Vec::new()));
}

#[test]
fn two_courses_with_handles_on_the_same_leg_both_follow_a_moved_control_and_both_forget_it_when_it_is_deleted() {
    let mut s = Subject::new();
    let other = add_course(&mut s.event, "B", 10000, &mut ids);
    insert_into(&mut s.event, &s.a, &other, None, &mut ids).unwrap();
    insert_into(&mut s.event, &s.b, &other, None, &mut ids).unwrap();
    s.move_handle(0, HandleEnd::End, point(90.0, 20.0), true);
    move_handle(&mut s.event, &s.a, &s.b, &other, 0, HandleEnd::End, point(80.0, -20.0), true, &mut ids).unwrap();
    move_control(&mut s.event, &s.b, point(110.0, 5.0)).unwrap();
    assert_close(s.handle(0, HandleEnd::End), point(100.0, 25.0));
    assert_close(s.handle_in(&other, 0, HandleEnd::End), point(90.0, -15.0));
    assert!(s.event.courses.iter().all(|course| course.legs.len() == 1));
    delete_control(&mut s.event, &s.b);
    assert!(s.event.courses.iter().all(|course| course.legs.is_empty()));
}
