mod support;

use omstr_edit::fork_editing::{add_branch, insert_at, insert_existing_fork, insert_fork, make_loop, BranchOwner, ElementContainer, ElementLocation};
use omstr_edit::fork_tree::{fork_tree, ForkTreeCommand, ForkTreeNode};
use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::fork_editing::loop_label;
use omstr_edit::other_branches::{variation_keeping, OtherBranchLeg};
use omstr_edit::picking::{CourseDisplay, CourseView, Selection};
use omstr_model::event::{ControlID, ControlKind, Course, CourseID, Event};
use omstr_model::forking::{BranchID, ForkID};
use support::{ids, point};

fn in_course(course_id: &CourseID, index: usize) -> ElementLocation {
    ElementLocation::new(ElementContainer::Course(course_id.clone()), index)
}

struct Subject {
    event: Event,
    course_id: CourseID,
    start: ControlID,
    one: ControlID,
    left: ControlID,
    right: ControlID,
    two: ControlID,
    finish: ControlID,
    fork: ForkID,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "リレー 1 走", 10000, &mut ids);
        let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let one = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
        let left = add_control(&mut event, ControlKind::Control, point(150.0, 50.0), None, &mut ids);
        let right = add_control(&mut event, ControlKind::Control, point(150.0, -60.0), None, &mut ids);
        let two = add_control(&mut event, ControlKind::Control, point(200.0, 0.0), None, &mut ids);
        let finish = add_control(&mut event, ControlKind::Finish, point(300.0, 0.0), None, &mut ids);
        for control in [&start, &one, &finish] {
            insert_into(&mut event, control, &course_id, None, &mut ids).unwrap();
        }
        let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course_id.clone()), 2), 2, &mut ids).unwrap();
        let mut subject = Subject { event, course_id, start, one, left, right, two, finish, fork };
        let first = subject.branch(0, None);
        let second = subject.branch(1, None);
        insert_at(&mut subject.event, &subject.left.clone(), &ElementLocation::new(ElementContainer::Branch(first), 0), &mut ids).unwrap();
        insert_at(&mut subject.event, &subject.right.clone(), &ElementLocation::new(ElementContainer::Branch(second), 0), &mut ids).unwrap();
        let end = subject.in_course(3);
        insert_at(&mut subject.event, &subject.two.clone(), &end, &mut ids).unwrap();
        subject
    }

    fn course(&self) -> Course {
        self.event.course(&self.course_id).unwrap().clone()
    }

    fn code(&self, id: &ControlID) -> String {
        self.event.control(id).unwrap().code.clone()
    }

    fn branch(&self, index: usize, of: Option<&ForkID>) -> BranchID {
        self.event.fork(of.unwrap_or(&self.fork)).unwrap().branches[index].id.clone()
    }

    fn in_course(&self, index: usize) -> ElementLocation {
        ElementLocation::new(ElementContainer::Course(self.course_id.clone()), index)
    }

    fn codes(&self, node: &ForkTreeNode) -> Vec<String> {
        node.chips().iter().map(|chip| chip.code.clone()).collect()
    }
}

#[test]
fn the_tree_groups_controls_around_the_fork_box_with_branch_lengths_and_menus() {
    let s = Subject::new();
    let nodes = fork_tree(&s.event, &s.course());
    assert_eq!(nodes.len(), 3);
    assert_eq!(s.codes(&nodes[0]), vec![s.code(&s.start), s.code(&s.one)]);
    assert_eq!(s.codes(&nodes[2]), vec![s.code(&s.two), s.code(&s.finish)]);
    let found = nodes[1].as_box().unwrap();
    assert_eq!(found.title, format!("分岐 {}", s.event.fork_label(&s.fork)));
    assert_eq!(found.add_branch().command, ForkTreeCommand::AddBranch(BranchOwner::Fork(s.fork.clone())));
    assert_eq!(found.menu.iter().map(|item| item.command.clone()).collect::<Vec<_>>(), vec![ForkTreeCommand::RemoveElement(s.in_course(2))]);
    assert_eq!(found.branches.iter().map(|branch| branch.title()).collect::<Vec<_>>(), vec!["枝 A".to_string(), "枝 B".to_string()]);
    let inner: Vec<Vec<String>> = found.branches.iter().map(|branch| branch.nodes.iter().flat_map(|node| s.codes(node)).collect()).collect();
    assert_eq!(inner, vec![vec![s.code(&s.left)], vec![s.code(&s.right)]]);
    let lengths: Vec<f64> = found.branches.iter().filter_map(|branch| branch.length.as_ref().map(|length| length.metres)).collect();
    assert_eq!(lengths.len(), 2);
    assert!(lengths[1] > lengths[0]);
    let first = &found.branches[0];
    let second = &found.branches[1];
    assert_eq!(first.menu.iter().map(|item| item.title.as_str()).collect::<Vec<_>>(), vec!["↑ 上へ", "↓ 下へ", "枝を消す"]);
    assert_eq!(first.menu.iter().map(|item| item.is_enabled).collect::<Vec<_>>(), vec![false, true, true]);
    assert_eq!(second.menu.iter().map(|item| item.is_enabled).collect::<Vec<_>>(), vec![true, false, true]);
    assert_eq!(
        second.menu.iter().map(|item| item.command.clone()).collect::<Vec<_>>(),
        vec![
            ForkTreeCommand::MoveBranch(s.branch(1, None), -1),
            ForkTreeCommand::MoveBranch(s.branch(1, None), 1),
            ForkTreeCommand::RemoveBranch(s.branch(1, None)),
        ]
    );
    assert!(first.menu[2].is_destructive);
}

#[test]
fn a_loop_is_a_box_that_can_be_unmade_and_a_repeated_fork_shows_no_branches() {
    let mut s = Subject::new();
    let loop_id = make_loop(&mut s.event, &in_course(&s.course_id, 1), 2, &mut ids).unwrap();
    let fork = s.fork.clone();
    insert_existing_fork(&mut s.event, &fork, &in_course(&s.course_id, 4)).unwrap();
    let nodes = fork_tree(&s.event, &s.course());
    let titles: Vec<String> = nodes
        .iter()
        .map(|node| match node.as_box() {
            Some(found) => found.title.clone(),
            None => s.codes(node).join(" "),
        })
        .collect();
    let label = s.event.fork_label(&s.fork);
    assert_eq!(
        titles,
        vec![
            s.code(&s.start),
            format!("周回 {}", loop_label(&s.event, &loop_id)),
            format!("分岐 {label}"),
            s.code(&s.two),
            format!("分岐 {label}（上と同じ分岐）"),
            s.code(&s.finish),
        ]
    );
    let looped = nodes[1].as_box().unwrap();
    assert_eq!(looped.menu.iter().map(|item| item.command.clone()).collect::<Vec<_>>(), vec![ForkTreeCommand::UnmakeLoop(loop_id.clone())]);
    assert_eq!(looped.add_branch().command, ForkTreeCommand::AddBranch(BranchOwner::Loop(loop_id)));
    assert_eq!(looped.branches.len(), 2);
    let repeated = nodes[4].as_box().unwrap();
    assert!(repeated.repeated);
    assert!(repeated.branches.is_empty());
}

#[test]
fn choosing_a_branch_keeps_what_the_other_forks_show() {
    let mut s = Subject::new();
    let second = insert_fork(&mut s.event, &in_course(&s.course_id, 4), 2, &mut ids).unwrap();
    let extra = add_control(&mut s.event, ControlKind::Control, point(250.0, 40.0), None, &mut ids);
    let other = add_control(&mut s.event, ControlKind::Control, point(250.0, -40.0), None, &mut ids);
    let first_of_second = ElementLocation::new(ElementContainer::Branch(s.branch(0, Some(&second))), 0);
    let second_of_second = ElementLocation::new(ElementContainer::Branch(s.branch(1, Some(&second))), 0);
    insert_at(&mut s.event, &extra, &first_of_second, &mut ids).unwrap();
    insert_at(&mut s.event, &other, &second_of_second, &mut ids).unwrap();
    let course = s.course();
    let base = s.event.variation_through(&course, &s.branch(1, None)).unwrap();
    let chosen = variation_keeping(&s.event, &course, &base, &s.branch(1, Some(&second))).unwrap();
    assert_eq!(chosen.branch_of(&s.fork), Some(&s.branch(1, None)));
    assert_eq!(chosen.branch_of(&second), Some(&s.branch(1, Some(&second))));
    assert_eq!(s.event.variation_through(&course, &s.branch(1, Some(&second))).unwrap().branch_of(&s.fork), Some(&s.branch(0, None)));
}

#[test]
fn the_representative_shows_the_other_branch_as_legs_and_controls_that_can_be_pressed() {
    let s = Subject::new();
    let course = s.course();
    let through_a = s.event.variation_through(&course, &s.branch(0, None)).unwrap();
    let view = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Variation, Some(&through_a), true);
    let others = view.other_branches();
    assert_eq!(others.iter().map(|other| other.title()).collect::<Vec<_>>(), vec!["枝 B".to_string()]);
    assert_eq!(others[0].controls, vec![s.right.clone()]);
    assert_eq!(
        others[0].legs,
        vec![
            OtherBranchLeg { from: s.one.clone(), to: s.right.clone() },
            OtherBranchLeg { from: s.right.clone(), to: s.two.clone() }
        ]
    );
    assert_eq!(view.other_branch_at(point(152.0, -58.0), 1.0), Some(s.branch(1, None)));
    assert_eq!(view.other_branch_at(point(125.0, -30.0), 1.0), Some(s.branch(1, None)));
    assert_eq!(view.other_branch_at(point(150.0, 50.0), 1.0), None);
    assert_eq!(view.other_branch_at(point(250.0, 80.0), 1.0), None);
    let overview = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Overview, None, true);
    assert!(overview.other_branches().is_empty());
}

#[test]
fn a_branch_without_controls_is_shown_as_the_leg_it_skips() {
    let mut s = Subject::new();
    let empty = add_branch(&mut s.event, &BranchOwner::Fork(s.fork.clone()), &mut ids).unwrap();
    let course = s.course();
    let through_a = s.event.variation_through(&course, &s.branch(0, None)).unwrap();
    let view = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Variation, Some(&through_a), true);
    let skipped = view.other_branches().iter().find(|other| other.branch == empty).unwrap();
    assert_eq!(skipped.controls, Vec::<ControlID>::new());
    assert_eq!(skipped.legs, vec![OtherBranchLeg { from: s.one.clone(), to: s.two.clone() }]);
}

#[test]
fn controls_outside_the_course_can_be_left_off_the_view_and_the_pick() {
    let mut s = Subject::new();
    let pool = add_control(&mut s.event, ControlKind::Control, point(400.0, 400.0), None, &mut ids);
    let anything = |_: &Selection| true;
    let shown = CourseView::new(&s.event, Some(&s.course_id));
    assert_eq!(shown.pool_controls().iter().map(|control| control.id.clone()).collect::<Vec<_>>(), vec![pool.clone()]);
    assert_eq!(shown.pick(point(400.0, 400.0), 1.0, None, anything), Some(Selection::PoolControl(pool)));
    let hidden = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Variation, None, false);
    assert!(hidden.pool_controls().is_empty());
    assert_eq!(hidden.pick(point(400.0, 400.0), 1.0, None, anything), None);
}
