mod support;

use omstr_edit::event_editing::{add_control, add_course, insert_into, EditError};
use omstr_edit::fork_editing::{insert_existing_fork, insert_fork, make_loop, ElementContainer, ElementLocation, ForkEditError};
use omstr_edit::relay_specification::{RelaySpecification, RelaySpecificationError};
use omstr_model::event::{Control, ControlID, ControlKind, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, Loop, LoopID};
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::{ProjectFormat, ProjectFormatError};
use support::{ids, point};

const DEEPEST: usize = ProjectFormat::DEEPEST_FORK_NESTING;

fn course_event() -> (Event, CourseID) {
    let mut event = Event::new("E", 10000);
    let course_id = add_course(&mut event, "A", 10000, &mut ids);
    let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
    let finish = add_control(&mut event, ControlKind::Finish, point(300.0, 0.0), None, &mut ids);
    for control in [&start, &finish] {
        insert_into(&mut event, control, &course_id, None, &mut ids).unwrap();
    }
    (event, course_id)
}

fn first_branch(event: &Event, fork: &ForkID) -> ElementLocation {
    ElementLocation::new(ElementContainer::Branch(event.fork(fork).unwrap().branches[0].id.clone()), 0)
}

fn chain(event: &mut Event, course_id: &CourseID, length: usize) -> ElementLocation {
    let mut location = ElementLocation::new(ElementContainer::Course(course_id.clone()), 1);
    for _ in 0..length {
        let fork = insert_fork(event, &location, 1, &mut ids).unwrap();
        location = first_branch(event, &fork);
    }
    location
}

fn nesting(event: &Event) -> usize {
    event.fork_catalog().unwrap().nesting_depth()
}

#[test]
fn insert_fork_passes_at_exactly_the_deepest_nesting_and_refuses_one_more_leaving_the_event_alone() {
    let (mut event, course_id) = course_event();
    let location = chain(&mut event, &course_id, DEEPEST);
    assert_eq!(nesting(&event), DEEPEST);
    let before = event.clone();
    assert_eq!(insert_fork(&mut event, &location, 1, &mut ids), Err(EditError::Fork(ForkEditError::NestedTooDeep)));
    assert_eq!(event, before);
}

#[test]
fn insert_existing_fork_passes_at_exactly_the_deepest_nesting_and_refuses_one_more_leaving_the_event_alone() {
    let (mut event, course_id) = course_event();
    let standalone = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course_id.clone()), 1), 1, &mut ids).unwrap();
    let mut location = ElementLocation::new(ElementContainer::Course(course_id.clone()), 2);
    for _ in 0..DEEPEST - 1 {
        let fork = insert_fork(&mut event, &location, 1, &mut ids).unwrap();
        location = first_branch(&event, &fork);
    }
    insert_existing_fork(&mut event, &standalone, &location).unwrap();
    assert_eq!(nesting(&event), DEEPEST);

    let (mut deeper, course_id) = course_event();
    let standalone = insert_fork(&mut deeper, &ElementLocation::new(ElementContainer::Course(course_id.clone()), 1), 1, &mut ids).unwrap();
    let mut location = ElementLocation::new(ElementContainer::Course(course_id), 2);
    for _ in 0..DEEPEST {
        let fork = insert_fork(&mut deeper, &location, 1, &mut ids).unwrap();
        location = first_branch(&deeper, &fork);
    }
    let before = deeper.clone();
    assert_eq!(insert_existing_fork(&mut deeper, &standalone, &location), Err(EditError::Fork(ForkEditError::NestedTooDeep)));
    assert_eq!(deeper, before);
}

fn chained_specification(length: usize) -> String {
    let mut lines = vec!["fork K1 = 31".to_string()];
    lines.extend((2..=length).map(|index| format!("fork K{index} = @K{}", index - 1)));
    lines.join("\n")
}

fn spec_base() -> Event {
    let mut event = Event::new("Base", 10000);
    event.controls = vec![Control::new(ControlID::new("id-31"), "31", ControlKind::Control, MapPoint::new(0.0, 0.0))];
    event
}

#[test]
fn a_specification_builds_a_chain_of_exactly_the_deepest_nesting_and_refuses_one_more() {
    let built = RelaySpecification::parse(&chained_specification(DEEPEST)).unwrap().build(&spec_base(), &mut ids).unwrap();
    assert_eq!(nesting(&built), DEEPEST);
    let error = RelaySpecification::parse(&chained_specification(DEEPEST + 1)).unwrap().build(&spec_base(), &mut ids).unwrap_err();
    assert_eq!(
        error,
        RelaySpecificationError { line: DEEPEST + 1, message: "分岐の入れ子が 100 段を超えるので、この操作はできません".to_string() }
    );
}

#[test]
fn making_a_loop_does_not_change_the_nesting_depth() {
    let (mut event, course_id) = course_event();
    let location = chain(&mut event, &course_id, 3);
    let inside = add_control(&mut event, ControlKind::Control, point(50.0, 0.0), None, &mut ids);
    omstr_edit::fork_editing::insert_at(&mut event, &inside, &location, &mut ids).unwrap();
    let before = nesting(&event);
    make_loop(&mut event, &location, 2, &mut ids).unwrap();
    assert_eq!(nesting(&event), before);
    assert_eq!(before, 3);
}

fn nested_forks(length: usize) -> Event {
    let mut event = Event::new("Deep", 10000);
    event.controls = vec![Control::new(ControlID::new("c"), "31", ControlKind::Control, MapPoint::new(0.0, 0.0))];
    let mut inner: Option<ForkID> = None;
    for index in 0..length {
        let elements = match &inner {
            Some(id) => vec![CourseElement::Fork(id.clone())],
            None => vec![CourseElement::Control(CourseControl::new(CourseControlID::new("p"), ControlID::new("c")))],
        };
        let fork = Fork { id: ForkID::new(format!("f{index}")), branches: vec![Branch { id: BranchID::new(format!("b{index}")), elements }] };
        inner = Some(fork.id.clone());
        event.set_fork(fork).unwrap();
    }
    let mut course = omstr_model::event::Course::new(CourseID::new("A"), "A", 10000);
    course.elements = vec![CourseElement::Fork(inner.unwrap())];
    event.courses = vec![course];
    event
}

#[test]
fn a_document_with_forks_nested_exactly_the_deepest_depth_is_written_and_read_back() {
    let event = nested_forks(DEEPEST);
    assert_eq!(nesting(&event), DEEPEST);
    let reopened = ProjectFormat::decode(&ProjectFormat::encode(&event).unwrap()).unwrap();
    assert_eq!(reopened.forks().len(), DEEPEST);
    assert_eq!(nesting(&reopened), DEEPEST);
}

#[test]
fn reading_refuses_one_more_level_than_editing_allows() {
    let event = nested_forks(DEEPEST + 1);
    let bytes = ProjectFormat::encode(&event).unwrap();
    assert!(matches!(ProjectFormat::decode(&bytes), Err(ProjectFormatError::ForksNestedTooDeeply { depth, deepest }) if depth == DEEPEST + 1 && deepest == DEEPEST));
}

fn nested_loops(levels: usize) -> Event {
    let mut event = Event::new("Loops", 10000);
    event.controls = vec![Control::new(ControlID::new("c"), "31", ControlKind::Control, MapPoint::new(0.0, 0.0))];
    let placed = |name: &str| CourseControl::new(CourseControlID::new(name), ControlID::new("c"));
    let mut innermost = vec![CourseElement::Control(placed("leaf"))];
    for level in 0..levels {
        let found = Loop {
            id: LoopID::new(format!("l{level}")),
            center: placed(&format!("centre{level}")),
            branches: vec![Branch { id: BranchID::new(format!("lb{level}")), elements: innermost }],
        };
        innermost = vec![CourseElement::Loop(found)];
    }
    let mut course = omstr_model::event::Course::new(CourseID::new("A"), "A", 10000);
    course.elements = innermost;
    event.courses = vec![course];
    event
}

fn reads_back(levels: usize) -> bool {
    let event = nested_loops(levels);
    ProjectFormat::decode(&ProjectFormat::encode(&event).unwrap()).is_ok_and(|reopened| reopened.courses[0].elements == event.courses[0].elements)
}

#[test]
fn loops_nested_more_than_swifts_own_limit_are_written_but_the_json_reader_gives_up_before_thirty() {
    assert!(reads_back(5));
    assert!(reads_back(10));
    let deepest_readable = (1..=30).take_while(|levels| reads_back(*levels)).last().unwrap();
    assert!(deepest_readable < 30);
    assert!(matches!(ProjectFormat::decode(&ProjectFormat::encode(&nested_loops(30)).unwrap()), Err(ProjectFormatError::UnreadableJson { .. })));
    println!("deepest readable loop nesting: {deepest_readable}");
}
