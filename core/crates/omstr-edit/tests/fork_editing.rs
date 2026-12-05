mod support;

use std::collections::HashSet;

use omstr_edit::event_editing::{add_control, add_course, delete_control, insert_into, EditError};
use omstr_edit::fork_editing::{branch, insert_at, insert_existing_fork, insert_fork, remove_element, ElementContainer, ElementLocation, ForkEditError};
use omstr_model::event::{ControlID, ControlKind, CourseID, Event};
use support::{ids, point};

struct Subject {
    event: Event,
    course_id: CourseID,
    two: ControlID,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let one = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
        let two = add_control(&mut event, ControlKind::Control, point(200.0, 0.0), None, &mut ids);
        let finish = add_control(&mut event, ControlKind::Finish, point(300.0, 0.0), None, &mut ids);
        for control in [&start, &one, &finish] {
            insert_into(&mut event, control, &course_id, None, &mut ids).unwrap();
        }
        Subject { event, course_id, two }
    }

}

fn in_course(course_id: &CourseID, index: usize) -> ElementLocation {
    ElementLocation::new(ElementContainer::Course(course_id.clone()), index)
}

#[test]
fn putting_a_fork_inside_its_own_branch_is_refused_and_leaves_the_event_alone() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &in_course(&s.course_id, 2), 2, &mut ids).unwrap();
    let first = s.event.fork(&fork).unwrap().branches[0].id.clone();
    let before = s.event.clone();
    assert_eq!(
        insert_existing_fork(&mut s.event, &fork, &ElementLocation::new(ElementContainer::Branch(first), 0)),
        Err(EditError::Fork(ForkEditError::WouldContainItself(fork)))
    );
    assert_eq!(s.event.forks(), before.forks());
}

#[test]
fn indirect_cycles_through_another_fork_are_refused_too() {
    let mut s = Subject::new();
    let outer = insert_fork(&mut s.event, &in_course(&s.course_id, 2), 2, &mut ids).unwrap();
    let outer_branch = s.event.fork(&outer).unwrap().branches[0].id.clone();
    let inner = insert_fork(&mut s.event, &ElementLocation::new(ElementContainer::Branch(outer_branch), 0), 2, &mut ids).unwrap();
    let inner_branch = s.event.fork(&inner).unwrap().branches[0].id.clone();
    assert!(insert_existing_fork(&mut s.event, &outer, &ElementLocation::new(ElementContainer::Branch(inner_branch), 0)).is_err());
}

#[test]
fn removing_the_last_use_of_a_fork_drops_it_from_the_event() {
    let mut s = Subject::new();
    let outer = insert_fork(&mut s.event, &in_course(&s.course_id, 2), 2, &mut ids).unwrap();
    let first = s.event.fork(&outer).unwrap().branches[0].id.clone();
    let inner = insert_fork(&mut s.event, &ElementLocation::new(ElementContainer::Branch(first), 0), 2, &mut ids).unwrap();
    let forks: HashSet<_> = s.event.forks().iter().map(|fork| fork.id.clone()).collect();
    assert_eq!(forks, HashSet::from([outer, inner]));
    remove_element(&mut s.event, &in_course(&s.course_id, 2)).unwrap();
    assert_eq!(s.event.forks(), &[]);
}

#[test]
fn deleting_a_control_takes_it_out_of_every_branch_that_visits_it() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &in_course(&s.course_id, 2), 2, &mut ids).unwrap();
    let branches: Vec<_> = s.event.fork(&fork).unwrap().branches.iter().map(|found| found.id.clone()).collect();
    for id in &branches {
        insert_at(&mut s.event, &s.two.clone(), &ElementLocation::new(ElementContainer::Branch(id.clone()), 0), &mut ids).unwrap();
    }
    assert!(branches.iter().all(|id| branch(&s.event, id).is_some_and(|found| found.elements.len() == 1)));
    delete_control(&mut s.event, &s.two.clone());
    assert!(branches.iter().all(|id| branch(&s.event, id).is_some_and(|found| found.elements.is_empty())));
}
