mod support;

use omstr_edit::class_editing::{add_class, set_relay_leg, set_relay_leg_count};
use omstr_edit::course_structure::{insertion_location, structure_rows, StructureKind};
use omstr_edit::event_editing::{add_control, add_course, insert_into, EditError};
use omstr_edit::fork_editing::{
    add_branch, branch, fork_edit_notices, insert_at, insert_existing_fork, insert_fork, location_of, loop_of, make_loop, move_branch, remove_branch,
    unmake_loop, BranchOwner, ElementContainer, ElementLocation, ForkEditError,
};
use omstr_edit::picking::{CourseDisplay, CourseView, Selection};
use omstr_model::event::{ControlID, ControlKind, Course, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{BranchID, ForkID, ForkingProblem};
use support::{ids, point};

struct Subject {
    event: Event,
    course_id: CourseID,
    start: ControlID,
    one: ControlID,
    two: ControlID,
    finish: ControlID,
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
        Subject { event, course_id, start, one, two, finish }
    }

    fn course(&self) -> Course {
        self.event.course(&self.course_id).unwrap().clone()
    }

    fn code(&self, id: &ControlID) -> String {
        self.event.control(id).unwrap().code.clone()
    }

    fn codes(&self, elements: &[CourseElement]) -> Vec<String> {
        elements.iter().filter_map(|element| element.control().map(|placed| self.code(&placed.control_id))).collect()
    }

    fn branch_ids(&self, fork: &ForkID) -> Vec<BranchID> {
        self.event.fork(fork).unwrap().branches.iter().map(|found| found.id.clone()).collect()
    }
}

fn at(course_id: &CourseID, index: usize) -> ElementLocation {
    ElementLocation::new(ElementContainer::Course(course_id.clone()), index)
}

fn in_branch(id: &BranchID, index: usize) -> ElementLocation {
    ElementLocation::new(ElementContainer::Branch(id.clone()), index)
}

#[test]
fn a_fork_put_in_the_course_gets_controls_in_each_branch_and_two_variations() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &at(&s.course_id, 2), 2, &mut ids).unwrap();
    let branches = s.branch_ids(&fork);
    insert_at(&mut s.event, &s.two.clone(), &in_branch(&branches[0], 0), &mut ids).unwrap();
    let extra = add_control(&mut s.event, ControlKind::Control, point(150.0, 50.0), None, &mut ids);
    insert_at(&mut s.event, &extra, &in_branch(&branches[1], 0), &mut ids).unwrap();
    assert_eq!(s.event.forking_problems(), vec![]);
    assert_eq!(s.event.variations(&s.course()).unwrap().variations.len(), 2);
    assert_eq!(s.codes(&branch(&s.event, &branches[0]).unwrap().elements), vec![s.code(&s.two)]);
}

#[test]
fn branches_can_be_added_reordered_and_removed_but_not_the_last_one() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &at(&s.course_id, 2), 2, &mut ids).unwrap();
    let added = add_branch(&mut s.event, &BranchOwner::Fork(fork.clone()), &mut ids).unwrap();
    assert_eq!(s.event.fork(&fork).unwrap().branches.len(), 3);
    move_branch(&mut s.event, &added, -2).unwrap();
    assert_eq!(s.event.fork(&fork).unwrap().branches.first().map(|found| found.id.clone()), Some(added.clone()));
    move_branch(&mut s.event, &added, -1).unwrap();
    assert_eq!(s.event.fork(&fork).unwrap().branches.first().map(|found| found.id.clone()), Some(added.clone()));
    for id in s.branch_ids(&fork).into_iter().skip(1) {
        remove_branch(&mut s.event, &id).unwrap();
    }
    assert_eq!(remove_branch(&mut s.event, &added), Err(EditError::Fork(ForkEditError::LastBranch)));
}

#[test]
fn a_control_becomes_a_loop_centre_and_back_again() {
    let mut s = Subject::new();
    let center = ElementLocation::new(ElementContainer::Course(s.course_id.clone()), 1);
    let loop_id = make_loop(&mut s.event, &center, 2, &mut ids).unwrap();
    assert_eq!(s.event.forking_problems(), vec![ForkingProblem::EmptyLoopBranch(loop_id.clone())]);
    let notices = fork_edit_notices(&s.event);
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains("空の枝"));
    for found in loop_of(&s.event, &loop_id).unwrap().branches.clone() {
        insert_at(&mut s.event, &s.two.clone(), &in_branch(&found.id, 0), &mut ids).unwrap();
    }
    assert_eq!(s.event.forking_problems(), vec![]);
    assert_eq!(s.event.variations(&s.course()).unwrap().variations.len(), 2);
    unmake_loop(&mut s.event, &loop_id).unwrap();
    assert_eq!(s.codes(&s.course().elements), vec![s.code(&s.start), s.code(&s.one), s.code(&s.finish)]);
    assert_eq!(
        make_loop(&mut s.event, &at(&s.course_id, 9), 2, &mut ids),
        Err(EditError::Fork(ForkEditError::NoSuchElement))
    );
}

#[test]
fn nesting_beyond_the_limit_is_reported_at_edit_time() {
    let mut s = Subject::new();
    let mut location = at(&s.course_id, 2);
    for _ in 0..=omstr_model::forking::ForkingLimits::NESTING_DEPTH {
        let fork = insert_fork(&mut s.event, &location, 1, &mut ids).unwrap();
        location = in_branch(&s.branch_ids(&fork)[0], 0);
    }
    assert!(fork_edit_notices(&s.event).iter().any(|notice| notice.contains("上限の 4 段")));
}

#[test]
fn a_fork_run_twice_in_a_relay_leg_is_a_shape_notice() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &at(&s.course_id, 2), 2, &mut ids).unwrap();
    for id in s.branch_ids(&fork) {
        insert_at(&mut s.event, &s.two.clone(), &in_branch(&id, 0), &mut ids).unwrap();
    }
    insert_existing_fork(&mut s.event, &fork, &at(&s.course_id, 3)).unwrap();
    assert_eq!(fork_edit_notices(&s.event), Vec::<String>::new());
    let relay = add_class(&mut s.event, "Relay", None, &mut ids).unwrap();
    set_relay_leg_count(&mut s.event, 2, &relay).unwrap();
    set_relay_leg(&mut s.event, 1, &relay, Some(&s.course_id.clone())).unwrap();
    assert!(!fork_edit_notices(&s.event).is_empty());
}

#[test]
fn controls_in_branches_are_found_by_their_repeated_ids() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &at(&s.course_id, 2), 2, &mut ids).unwrap();
    let first = s.branch_ids(&fork)[0].clone();
    let placed = insert_at(&mut s.event, &s.two.clone(), &in_branch(&first, 0), &mut ids).unwrap();
    let course = s.course();
    assert_eq!(location_of(&s.event, &placed, &course.id), Some(in_branch(&first, 0)));
    let repeated = CourseControlID::new(format!("{}#2", placed.raw_value()));
    assert_eq!(location_of(&s.event, &repeated, &course.id), Some(in_branch(&first, 0)));
    let selected = Selection::Control(placed);
    assert_eq!(insertion_location(&s.event, Some(&selected), &course), in_branch(&first, 1));
}

#[test]
fn the_structure_lists_branches_under_their_fork_with_letters() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &at(&s.course_id, 2), 2, &mut ids).unwrap();
    let branches = s.branch_ids(&fork);
    insert_at(&mut s.event, &s.two.clone(), &in_branch(&branches[0], 0), &mut ids).unwrap();
    insert_existing_fork(&mut s.event, &fork, &at(&s.course_id, 4)).unwrap();
    let course = s.course();
    let rows = structure_rows(&s.event, &course);
    let label = s.event.fork_label(&fork);
    let titles: Vec<String> = rows.iter().map(|row| row.title()).collect();
    assert_eq!(
        titles,
        vec![
            s.code(&s.start),
            s.code(&s.one),
            format!("分岐 {label}"),
            "枝 A（1 個）".to_string(),
            s.code(&s.two),
            "枝 B（0 個）".to_string(),
            s.code(&s.finish),
            format!("分岐 {label}（上と同じ分岐）"),
        ]
    );
    assert_eq!(rows.iter().map(|row| row.depth).collect::<Vec<_>>(), vec![0, 0, 0, 1, 2, 1, 0, 0]);
    assert!(matches!(rows[3].kind, StructureKind::Branch { .. }));
    let overview = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Overview, None, true);
    let markers = overview.branch_markers();
    assert_eq!(markers.iter().map(|marker| marker.letter.clone()).collect::<Vec<_>>(), vec!["A".to_string()]);
    assert_eq!(markers[0].position, s.event.control(&s.two).unwrap().position);
}

#[test]
fn the_shown_variation_follows_the_chosen_branch() {
    let mut s = Subject::new();
    let fork = insert_fork(&mut s.event, &at(&s.course_id, 2), 2, &mut ids).unwrap();
    let branches = s.branch_ids(&fork);
    insert_at(&mut s.event, &s.two.clone(), &in_branch(&branches[0], 0), &mut ids).unwrap();
    let extra = add_control(&mut s.event, ControlKind::Control, point(150.0, 50.0), None, &mut ids);
    insert_at(&mut s.event, &extra, &in_branch(&branches[1], 0), &mut ids).unwrap();
    let course = s.course();
    let through_b = s.event.variation_through(&course, &branches[1]).unwrap();
    let view = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Variation, Some(&through_b), true);
    assert_eq!(view.shown_variation.as_ref(), Some(&through_b));
    let shown = view.shown_course.as_ref().unwrap();
    assert!(shown.course_controls().iter().any(|placed| placed.control_id == extra));
    assert!(!shown.course_controls().iter().any(|placed| placed.control_id == s.two));
    let overview = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Overview, None, true);
    assert_eq!(overview.branch_markers().len(), 2);
    assert_eq!(view.branch_markers(), vec![]);
}
