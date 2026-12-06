#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::leg_editing::{add_bend, move_bend};
use omstr_edit::fork_editing::{insert_at, insert_fork, ElementContainer, ElementLocation};
use omstr_edit::picking::{CourseDisplay, CourseView};
use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_path::Point;

static NEXT: AtomicU64 = AtomicU64::new(1);

pub fn ids() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes[8..].copy_from_slice(&NEXT.fetch_add(1, Ordering::Relaxed).to_be_bytes());
    bytes
}

pub fn point(x: f64, y: f64) -> MapPoint {
    MapPoint::new(x, y)
}

pub struct LegCourseFixture {
    pub event: Event,
    pub course_id: CourseID,
    pub start: ControlID,
    pub one: ControlID,
    pub two: ControlID,
    pub finish: ControlID,
    pub placed: HashMap<ControlID, CourseControlID>,
}

impl LegCourseFixture {
    pub const MAP_PER_POINT: f64 = 25.4 / 72.0;
    pub const TOLERANCE: f64 = 4.0 * LegCourseFixture::MAP_PER_POINT;

    pub fn new() -> LegCourseFixture {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let one = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
        let two = add_control(&mut event, ControlKind::Control, point(200.0, 0.0), None, &mut ids);
        let finish = add_control(&mut event, ControlKind::Finish, point(300.0, 0.0), None, &mut ids);
        let mut placed = HashMap::new();
        for control in [&start, &one, &two, &finish] {
            placed.insert(control.clone(), insert_into(&mut event, control, &course_id, None, &mut ids).unwrap());
        }
        LegCourseFixture { event, course_id, start, one, two, finish, placed }
    }

    pub fn view(&self) -> CourseView<'_> {
        CourseView::new(&self.event, Some(&self.course_id))
    }

    pub fn placed(&self, control: &ControlID) -> CourseControlID {
        self.placed[control].clone()
    }

    pub fn bend(&mut self, a: &ControlID, b: &ControlID, points: &[MapPoint]) {
        for target in points {
            let path = self.event.leg_path(a, b, &self.course_id).unwrap();
            let along = path.nearest(Point::new(target.x, 0.0)).distance_along;
            let index = add_bend(&mut self.event, a, b, &self.course_id, path.point_at_distance(along).into(), &mut ids).unwrap();
            move_bend(&mut self.event, a, b, &self.course_id, index, *target, &mut ids).unwrap();
        }
    }
}

pub struct Forked {
    pub event: Event,
    pub course_id: CourseID,
    pub up: ControlID,
    pub down: ControlID,
}

impl Forked {
    pub fn new() -> Forked {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let up = add_control(&mut event, ControlKind::Control, point(100.0, 50.0), None, &mut ids);
        let down = add_control(&mut event, ControlKind::Control, point(100.0, -50.0), None, &mut ids);
        let finish = add_control(&mut event, ControlKind::Finish, point(200.0, 0.0), None, &mut ids);
        insert_into(&mut event, &start, &course_id, None, &mut ids).unwrap();
        insert_into(&mut event, &finish, &course_id, None, &mut ids).unwrap();
        let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course_id.clone()), 1), 2, &mut ids).unwrap();
        let branches: Vec<_> = event.fork(&fork).unwrap().branches.iter().map(|branch| branch.id.clone()).collect();
        insert_at(&mut event, &up, &ElementLocation::new(ElementContainer::Branch(branches[0].clone()), 0), &mut ids).unwrap();
        insert_at(&mut event, &down, &ElementLocation::new(ElementContainer::Branch(branches[1].clone()), 0), &mut ids).unwrap();
        Forked { event, course_id, up, down }
    }

    pub fn view(&self, display: CourseDisplay) -> CourseView<'_> {
        CourseView::with(&self.event, Some(&self.course_id), display, None, true)
    }
}

pub fn print_area() -> omstr_model::primitives::MapRect {
    omstr_model::primitives::MapRect::new(-10.0, -40.0, 110.0, 20.0)
}

pub fn two_courses() -> Event {
    let mut event = Event::new("Two", 10000);
    let mut random_bytes = ids;
    let course = add_course(&mut event, "A", 10000, &mut random_bytes);
    for (kind, x, y) in [(ControlKind::Start, 0.0, 0.0), (ControlKind::Control, 40.0, -10.0), (ControlKind::Control, 80.0, 0.0), (ControlKind::Finish, 100.0, -30.0)] {
        let control = add_control(&mut event, kind, point(x, y), None, &mut random_bytes);
        insert_into(&mut event, &control, &course, None, &mut random_bytes).unwrap();
    }
    event.courses[0].print_area = Some(print_area());
    let mut second = event.courses[0].clone();
    second.id = CourseID::new("course-b");
    second.name = "B".to_string();
    second.print_area = None;
    event.courses.push(second);
    event
}

pub fn state(event: Event) -> omstr_edit::document_state::DocumentState {
    omstr_edit::document_state::DocumentState::new(event, Box::new(ids))
}
