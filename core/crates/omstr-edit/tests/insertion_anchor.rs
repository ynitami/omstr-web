mod support;

use omstr_edit::event_editing::{add_control, add_course, insert_into, remove_from_course};
use omstr_edit::finish_conversion::{finish_refusal, make_finish, FinishRefusal};
use omstr_edit::fork_editing::{branch, insert_at, insert_fork, ElementContainer, ElementLocation};
use omstr_edit::insertion_anchor::{anchor_after, anchor_after_removing, anchor_before, location_of_anchor, ElementKey, InsertionAnchor};
use omstr_edit::picking::Selection;
use omstr_model::control_description::ControlDescription;
use omstr_model::event::{ControlKind, Course, CourseControlID, CourseID, Event};
use support::{ids, point};

struct Subject {
    event: Event,
    course_id: CourseID,
    placed: Vec<CourseControlID>,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let placed = [ControlKind::Start, ControlKind::Control, ControlKind::Control, ControlKind::Finish]
            .into_iter()
            .enumerate()
            .map(|(index, kind)| {
                let control = add_control(&mut event, kind, point(index as f64 * 100.0, 0.0), None, &mut ids);
                insert_into(&mut event, &control, &course_id, None, &mut ids).unwrap()
            })
            .collect();
        Subject { event, course_id, placed }
    }

    fn course(&self) -> &Course {
        self.event.course(&self.course_id).unwrap()
    }

    fn codes(&self) -> Vec<String> {
        self.course().course_controls().into_iter().filter_map(|placed| self.event.control(&placed.control_id)).map(|control| control.code.clone()).collect()
    }

    fn placed_ids(&self) -> Vec<CourseControlID> {
        self.course().course_controls().into_iter().map(|placed| placed.id.clone()).collect()
    }

    fn insert_new(&mut self, anchor: Option<&InsertionAnchor>) -> CourseControlID {
        let control = add_control(&mut self.event, ControlKind::Control, point(50.0, 50.0), None, &mut ids);
        let location = location_of_anchor(&self.event, anchor, self.course());
        insert_at(&mut self.event, &control, &location, &mut ids).unwrap()
    }

    fn anchor_after(&self, id: &CourseControlID) -> Option<InsertionAnchor> {
        anchor_after(&self.event, &Selection::Control(id.clone()), self.course())
    }
}

#[test]
fn without_an_anchor_new_controls_go_before_the_finish() {
    let mut s = Subject::new();
    s.insert_new(None);
    assert_eq!(s.codes(), ["S1", "31", "32", "33", "F1"]);
}

#[test]
fn an_anchor_keeps_pointing_after_its_element_when_earlier_elements_change() {
    let mut s = Subject::new();
    let anchor = s.anchor_after(&s.placed[1]).unwrap();
    let early = add_control(&mut s.event, ControlKind::Control, point(10.0, 10.0), None, &mut ids);
    insert_at(&mut s.event, &early, &ElementLocation::new(ElementContainer::Course(s.course_id.clone()), 1), &mut ids).unwrap();
    let added = s.insert_new(Some(&anchor));
    assert_eq!(s.placed_ids().iter().position(|id| id == &added), Some(3));
    assert_eq!(s.placed_ids()[2], s.placed[1]);
}

#[test]
fn an_expanded_copy_of_a_control_anchors_after_the_original_element() {
    let s = Subject::new();
    let expanded = CourseControlID::new(format!("{}#2", s.placed[1].raw_value()));
    assert_eq!(s.anchor_after(&expanded), s.anchor_after(&s.placed[1]));
    assert_eq!(s.anchor_after(&expanded).unwrap().element(), Some(&ElementKey::Control(s.placed[1].clone())));
}

#[test]
fn an_anchor_whose_element_is_gone_falls_back_to_the_end() {
    let mut s = Subject::new();
    let anchor = s.anchor_after(&s.placed[1]).unwrap();
    remove_from_course(&mut s.event, &s.placed[1].clone(), &s.course_id.clone()).unwrap();
    let added = s.insert_new(Some(&anchor));
    let ids = s.placed_ids();
    assert_eq!(ids[ids.len() - 2], added);
}

#[test]
fn removing_the_anchor_control_moves_the_anchor_to_the_element_before_it() {
    let mut s = Subject::new();
    let next = anchor_after_removing(&s.event, &s.placed[2], s.course()).unwrap();
    remove_from_course(&mut s.event, &s.placed[2].clone(), &s.course_id.clone()).unwrap();
    let added = s.insert_new(Some(&next));
    assert_eq!(s.placed_ids(), vec![s.placed[0].clone(), s.placed[1].clone(), added, s.placed[3].clone()]);
}

#[test]
fn an_anchor_after_the_finish_still_inserts_before_the_finish() {
    let mut s = Subject::new();
    let anchor = anchor_before(&s.event, &ElementLocation::new(ElementContainer::Course(s.course_id.clone()), 4)).unwrap();
    s.insert_new(Some(&anchor));
    assert_eq!(s.codes().last().map(String::as_str), Some("F1"));
    assert_eq!(s.codes().len(), 5);
}

#[test]
fn a_fork_branch_anchor_inserts_into_that_branch() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &ElementLocation::new(ElementContainer::Course(s.course_id.clone()), 2), 2, &mut ids).unwrap();
    let first = s.event.fork(&fork).unwrap().branches[0].id.clone();
    let anchor = anchor_before(&s.event, &ElementLocation::new(ElementContainer::Branch(first.clone()), 0)).unwrap();
    let added = s.insert_new(Some(&anchor));
    assert_eq!(branch(&s.event, &first).and_then(|found| found.elements.first()).and_then(|element| element.control()).map(|control| control.id.clone()), Some(added));
}

#[test]
fn only_the_last_control_of_a_course_without_a_finish_becomes_the_finish() {
    let mut s = Subject::new();
    remove_from_course(&mut s.event, &s.placed[3].clone(), &s.course_id.clone()).unwrap();
    assert_eq!(finish_refusal(&s.event, &s.placed[1], s.course()), Some(FinishRefusal::NotLast));
    assert_eq!(finish_refusal(&s.event, &s.placed[2], s.course()), None);
    make_finish(&mut s.event, &s.placed[2].clone(), &s.course_id.clone()).unwrap();
    let finish = s.event.control(&s.course().course_controls()[2].control_id).unwrap().clone();
    assert_eq!(finish.kind, ControlKind::Finish);
    assert!(finish.code.starts_with('F'));
    assert_eq!(finish.description, ControlDescription::default());
    assert_eq!(finish_refusal(&s.event, &s.placed[2], s.course()), Some(FinishRefusal::CourseHasFinish));
}

#[test]
fn a_control_shared_with_another_course_or_a_course_with_a_finish_is_refused() {
    let mut s = Subject::new();
    assert_eq!(finish_refusal(&s.event, &s.placed[2], s.course()), Some(FinishRefusal::NotLast));
    remove_from_course(&mut s.event, &s.placed[3].clone(), &s.course_id.clone()).unwrap();
    let other = add_course(&mut s.event, "B", 10000, &mut ids);
    let shared = s.course().course_controls()[2].control_id.clone();
    insert_into(&mut s.event, &shared, &other, None, &mut ids).unwrap();
    assert_eq!(finish_refusal(&s.event, &s.placed[2], s.course()), Some(FinishRefusal::UsedByOtherCourses(1)));
    assert_eq!(FinishRefusal::UsedByOtherCourses(1).reason(), "ほかに 1 コースで使っているので、種類を替えられません");
    assert!(make_finish(&mut s.event, &s.placed[2].clone(), &s.course_id.clone()).is_err());
}
