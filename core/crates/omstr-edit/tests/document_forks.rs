mod support;

use omstr_edit::document_state::DocumentState;
use omstr_edit::fork_editing::{BranchOwner, ElementContainer, ElementLocation};
use omstr_edit::fork_tree::ForkTreeCommand;
use omstr_edit::map_menu::MapMenuCommand;
use omstr_edit::map_press::PageMessage;
use omstr_edit::picking::Selection;
use omstr_model::event::{CourseElement, Event};
use omstr_model::forking::{BranchID, ForkID};
use support::{state, Forked};

fn fork_of(event: &Event) -> ForkID {
    event.forks()[0].id.clone()
}

fn branch_ids(event: &Event, fork: &ForkID) -> Vec<BranchID> {
    event.fork(fork).unwrap().branches.iter().map(|branch| branch.id.clone()).collect()
}

fn forked_state() -> (DocumentState, ForkID) {
    let subject = Forked::new();
    let fork = fork_of(&subject.event);
    (state(subject.event), fork)
}

#[test]
fn adding_a_branch_from_the_map_menu_runs_and_one_undo_takes_it_back() {
    let (mut s, fork) = forked_state();
    let before = branch_ids(s.event(), &fork);
    assert_eq!(before.len(), 2);
    let picked = first_control_in_a_branch(&s);
    let outcome = s.run_menu(MapMenuCommand::AddBranch(fork.clone()), &picked);
    assert!(outcome.later().is_none());
    let after = branch_ids(s.event(), &fork);
    assert_eq!(after.len(), 3);
    assert_eq!(after[..2], before[..]);
    assert_eq!(s.undo_action_name(), Some("枝を足す"));
    assert!(s.undo());
    assert_eq!(branch_ids(s.event(), &fork), before);
}

fn first_control_in_a_branch(s: &DocumentState) -> Selection {
    let fork = fork_of(s.event());
    let branch = &s.event().fork(&fork).unwrap().branches[0];
    let CourseElement::Control(placed) = &branch.elements[0] else { panic!("no control") };
    Selection::Control(placed.id.clone())
}

fn changed_and_undone(s: &mut DocumentState, name: &str, act: impl FnOnce(&mut DocumentState)) {
    let before = s.event().clone();
    act(s);
    assert_ne!(*s.event(), before, "{name}");
    assert_eq!(s.undo_action_name(), Some(name));
    assert!(s.undo());
    assert_eq!(*s.event(), before, "{name}");
}

#[test]
fn every_fork_tree_edit_changes_the_document_carries_its_swift_name_and_is_undone_by_one_undo() {
    let (mut s, fork) = forked_state();
    let course = s.course_id().unwrap().clone();
    let branches = branch_ids(s.event(), &fork);

    changed_and_undone(&mut s, "分岐を入れる", |s| s.insert_fork(ElementLocation::new(ElementContainer::Course(course.clone()), 1)));
    changed_and_undone(&mut s, "周回にする", |s| {
        let CourseElement::Control(placed) = s.event().course(&course).unwrap().elements[0].clone() else { panic!() };
        let location = omstr_edit::fork_editing::location_of(s.event(), &placed.id, &course).unwrap();
        s.make_loop(location);
    });
    changed_and_undone(&mut s, "同じ分岐をもう一度入れる", |s| s.insert_existing_fork_at(&fork, ElementLocation::new(ElementContainer::Course(course.clone()), 0)));
    changed_and_undone(&mut s, "枝を足す", |s| s.run_fork_tree_command(ForkTreeCommand::AddBranch(BranchOwner::Fork(fork.clone()))));
    changed_and_undone(&mut s, "枝を消す", |s| s.run_fork_tree_command(ForkTreeCommand::RemoveBranch(branches[0].clone())));
    changed_and_undone(&mut s, "枝の順番を変える", |s| s.run_fork_tree_command(ForkTreeCommand::MoveBranch(branches[0].clone(), 1)));
    changed_and_undone(&mut s, "コースから外す", |s| {
        s.run_fork_tree_command(ForkTreeCommand::RemoveElement(ElementLocation::new(ElementContainer::Course(course.clone()), 0)))
    });

    s.make_loop(ElementLocation::new(ElementContainer::Course(course.clone()), 0));
    let loop_id = s.event().course(&course).unwrap().elements.iter().find_map(|element| match element {
        CourseElement::Loop(found) => Some(found.id.clone()),
        _ => None,
    });
    let loop_id = loop_id.unwrap();
    changed_and_undone(&mut s, "周回をやめる", |s| s.run_fork_tree_command(ForkTreeCommand::UnmakeLoop(loop_id.clone())));
}

fn nested_too_deep() -> (DocumentState, ElementLocation) {
    let (mut s, _) = forked_state();
    let course = s.course_id().unwrap().clone();
    let top = ElementLocation::new(ElementContainer::Course(course), 0);
    let mut location = top.clone();
    for _ in 0..=omstr_model::forking::ForkingLimits::NESTING_DEPTH {
        let known: Vec<ForkID> = s.event().forks().iter().map(|fork| fork.id.clone()).collect();
        s.insert_fork(location);
        let fresh = s.event().forks().iter().map(|fork| fork.id.clone()).find(|id| !known.contains(id)).unwrap();
        location = ElementLocation::new(ElementContainer::Branch(branch_ids(s.event(), &fresh)[0].clone()), 0);
    }
    (s, top)
}

#[test]
fn an_edit_that_changes_the_document_sets_the_notice_message_and_a_later_clean_edit_clears_it() {
    let (mut s, top) = nested_too_deep();
    let expected = omstr_edit::fork_editing::fork_edit_notices(s.event());
    assert!(expected.iter().any(|line| line.contains("上限の 4 段")));
    assert_eq!(s.message(), Some(&PageMessage::Info(expected.join("\n"))));
    let mut seen = std::collections::HashSet::new();
    assert!(expected.iter().all(|line| seen.insert(line.clone())));

    s.remove_element_at(top);
    assert_eq!(omstr_edit::fork_editing::fork_edit_notices(s.event()), Vec::<String>::new());
    assert_eq!(s.message(), None);
}

#[test]
fn a_refused_edit_leaves_the_message_alone() {
    let (mut s, fork) = forked_state();
    let only = {
        s.remove_branch(&branch_ids(s.event(), &fork)[0]);
        branch_ids(s.event(), &fork)
    };
    assert_eq!(only.len(), 1);
    let (mut nested, _) = nested_too_deep();
    let message = nested.message().cloned();
    assert!(message.is_some());
    let last = {
        let fork = nested.event().forks().last().unwrap().id.clone();
        branch_ids(nested.event(), &fork)
    };
    nested.remove_branch(&last[0]);
    nested.remove_branch(&last[1]);
    let events = nested.undo_count();
    let lone = nested.event().forks().last().unwrap().id.clone();
    let remaining = branch_ids(nested.event(), &lone);
    assert_eq!(remaining.len(), 1);
    nested.remove_branch(&remaining[0]);
    assert_eq!(nested.undo_count(), events);
    assert!(matches!(nested.message(), Some(PageMessage::Failure(text)) if text.starts_with("「枝を消す」はできませんでした")));
}

#[test]
fn a_forked_course_lists_its_variations_and_its_structure_and_an_unforked_one_lists_no_variations() {
    let (s, _) = forked_state();
    let rows = s.variation_rows();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| !row.name.is_empty()));
    assert!(!s.structure_rows().is_empty());

    let plain = state(Event::new("Plain", 10000));
    assert!(plain.variation_rows().is_empty());
    assert!(plain.structure_rows().is_empty());
}
