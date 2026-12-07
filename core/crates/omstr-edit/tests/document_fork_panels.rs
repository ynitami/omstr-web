mod support;

use omstr_edit::document_state::classes::Entrant;
use omstr_edit::document_state::DocumentState;
use omstr_edit::fork_editing::{elements_in, BranchOwner, ElementContainer, ElementLocation};
use omstr_edit::fork_tree::ForkTreeCommand;
use omstr_edit::map_press::PageMessage;
use omstr_edit::picking::Selection;
use omstr_edit::tool::Tool;
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use omstr_model::project_format::ProjectFormat;
use omstr_model::relay::RelayLeg;
use support::{ids, point, state, App};

fn forked_relay_event() -> Event {
    let mut event = Event::new("Relay", 10000);
    let kinds = [("S1", ControlKind::Start), ("31", ControlKind::Control), ("32", ControlKind::Control), ("33", ControlKind::Control), ("F1", ControlKind::Finish)];
    event.controls = kinds
        .iter()
        .enumerate()
        .map(|(index, (code, kind))| Control::new(ControlID::new(*code), *code, *kind, point(20.0 * index as f64, -10.0 * (index % 2) as f64)))
        .collect();
    let placed = |id: &str, tag: &str| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}-{tag}")), ControlID::new(id)));
    event
        .set_fork(Fork {
            id: ForkID::new("fork"),
            branches: vec![
                Branch { id: BranchID::new("left"), elements: vec![placed("31", "left")] },
                Branch { id: BranchID::new("right"), elements: vec![placed("32", "right")] },
            ],
        })
        .unwrap();
    let mut course = Course::new(CourseID::new("R"), "R", 10000);
    course.kind = CourseKind::RelayLeg;
    course.elements = vec![placed("S1", "start"), CourseElement::Fork(ForkID::new("fork")), placed("33", "after"), placed("F1", "finish")];
    let relay = CompetitionClassID::new("relay");
    event.classes = vec![CompetitionClass {
        id: relay.clone(),
        name: "Relay".to_string(),
        course_id: None,
        relay_legs: Some(vec![RelayLeg { course_id: Some(course.id.clone()) }, RelayLeg { course_id: Some(course.id.clone()) }]),
    }];
    event.courses = vec![course];
    let mut random_bytes = ids;
    event.add_teams(2, &relay, 1, &mut random_bytes);
    event.assign_relay(&relay).unwrap();
    event
}


fn open_relay() -> (App, CourseID, CourseID) {
    use omstr_edit::event_editing::{add_course, insert_into};
    use omstr_edit::fork_editing::{insert_at, insert_fork};
    let mut event = Event::new("Jynkänvuori のコース設定", 10000);
    let mut by_code = std::collections::HashMap::new();
    for (code, kind, x, y) in [
        ("S1", ControlKind::Start, 10.0, -10.0),
        ("31", ControlKind::Control, 30.0, -20.0),
        ("45", ControlKind::Control, 55.0, -5.0),
        ("47", ControlKind::Control, 60.0, -60.0),
        ("52", ControlKind::Control, 80.0, -20.0),
        ("F1", ControlKind::Finish, 90.0, -20.0),
        ("61", ControlKind::Control, 40.0, -70.0),
        ("62", ControlKind::Control, 70.0, -75.0),
        ("70", ControlKind::Control, 20.0, -80.0),
    ] {
        by_code.insert(code, omstr_edit::event_editing::add_control(&mut event, kind, point(x, y), Some(code), &mut ids));
    }
    let mut courses = Vec::new();
    for (name, branches) in [("リレー 1 走", ["45", "47"]), ("リレー 2 走", ["61", "62"])] {
        let course = add_course(&mut event, name, 10000, &mut ids);
        for code in ["S1", "31", "52", "F1"] {
            insert_into(&mut event, &by_code[code], &course, None, &mut ids).unwrap();
        }
        let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course.clone()), 2), 2, &mut ids).unwrap();
        for (index, code) in branches.iter().enumerate() {
            let branch = event.fork(&fork).unwrap().branches[index].id.clone();
            insert_at(&mut event, &by_code[code], &ElementLocation::new(ElementContainer::Branch(branch), 0), &mut ids).unwrap();
        }
        courses.push(course);
    }
    let mut app = App::with(event);
    app.model.set_course_id(Some(courses[0].clone()));
    (app, courses[0].clone(), courses[1].clone())
}

fn fork_of(app: &App, course: &CourseID) -> ForkID {
    let event = app.model.event();
    event.forks_in_tree(event.course(course).unwrap())[0].clone()
}

fn branch_of(app: &App, course: &CourseID, index: usize) -> BranchID {
    app.model.event().fork(&fork_of(app, course)).unwrap().branches[index].id.clone()
}

fn placed(app: &App, course: &CourseID, code: &str) -> CourseControlID {
    let event = app.model.event();
    let found = event.controls.iter().find(|control| control.code == code).unwrap().id.clone();
    event.course_controls_in_tree(event.course(course).unwrap()).into_iter().find(|placed| placed.control_id == found).unwrap().id.clone()
}

#[test]
fn pressing_a_branch_makes_it_the_placement_and_the_representative_and_the_next_control_goes_into_it() {
    let (mut app, relay, _) = open_relay();
    let b = branch_of(&app, &relay, 1);
    assert_eq!(app.model.representative_label_text().as_deref(), Some("リレー 1 走（代表 A）"));
    assert!(!app.model.is_placement(&b));
    app.model.place_into(&b);
    assert!(app.model.is_placement(&b));
    assert!(app.model.is_shown_branch(&b));
    assert_eq!(app.model.insertion_target_title(), "枝 B の47 の後");
    assert_eq!(app.model.representative_label_text().as_deref(), Some("リレー 1 走（代表 B）"));
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(45.0, -55.0);
    assert_eq!(elements_in(app.model.event(), &ElementContainer::Branch(b.clone())).unwrap().len(), 2);
}

#[test]
fn pressing_an_empty_branch_makes_it_the_placement_so_the_next_control_starts_it() {
    let (mut app, relay, _) = open_relay();
    let fork = fork_of(&app, &relay);
    app.model.add_branch(BranchOwner::Fork(fork));
    let c = branch_of(&app, &relay, 2);
    assert_eq!(elements_in(app.model.event(), &ElementContainer::Branch(c.clone())).unwrap().len(), 0);
    app.model.place_into(&c);
    assert!(app.model.is_placement(&c));
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(45.0, -55.0);
    assert_eq!(elements_in(app.model.event(), &ElementContainer::Branch(c.clone())).unwrap().len(), 1);
}

#[test]
fn a_fork_only_another_course_has_goes_after_the_placement_or_before_the_end() {
    let (mut app, relay, other) = open_relay();
    let other_fork = fork_of(&app, &other);
    let original = fork_of(&app, &relay);
    let label = |app: &App, fork: &ForkID| app.model.event().fork_label(fork);
    let titles: Vec<String> = app.model.other_forks().into_iter().map(|fork| fork.title).collect();
    assert_eq!(titles, vec![format!("分岐 {}（リレー 1 走）", label(&app, &original)), format!("分岐 {}（リレー 2 走）", label(&app, &other_fork))]);

    let thirty_one = placed(&app, &relay, "31");
    app.model.open_card_on(Selection::Control(thirty_one));
    app.model.close_card();
    assert_eq!(app.model.insertion_target_title(), "31 の後");
    app.model.insert_existing_fork_at_placement(&other_fork);
    let elements = app.model.event().course(&relay).unwrap().elements.clone();
    assert_eq!(elements[2], CourseElement::Fork(other_fork.clone()));
    assert_eq!(elements[3], CourseElement::Fork(original));
    assert!(app.model.undo());
    app.model.place_into_course();
    assert_eq!(app.model.insertion_target(), None);
    app.model.insert_existing_fork_at_placement(&other_fork);
    let elements = app.model.event().course(&relay).unwrap().elements.clone();
    assert_eq!(elements[elements.len() - 2], CourseElement::Fork(other_fork));
    let last = elements.last().unwrap().control().unwrap();
    assert_eq!(app.model.event().control(&last.control_id).unwrap().code, "F1");
}

#[test]
fn the_tree_menu_of_a_control_offers_the_old_panels_commands_and_appending_a_fork_goes_last() {
    let (mut app, relay, _) = open_relay();
    let chip = app.model.fork_tree().into_iter().flat_map(|node| node.chips().to_vec()).find(|chip| chip.code == "31").unwrap();
    let titles: Vec<String> = app.model.tree_control_menu(&chip).into_iter().map(|item| item.title).collect();
    assert!(titles.contains(&"後に新しい分岐".to_string()), "{titles:?}");
    assert!(titles.contains(&"周回をつくる…".to_string()), "{titles:?}");
    assert!(titles.contains(&"このコースから外す".to_string()), "{titles:?}");

    let fork = fork_of(&app, &relay);
    app.model.add_branch(BranchOwner::Fork(fork.clone()));
    let third = branch_of(&app, &relay, 2);
    app.model.run_fork_tree_command(ForkTreeCommand::MoveBranch(third.clone(), -1));
    assert_eq!(app.model.event().fork(&fork).unwrap().branches[1].id, third);
    app.model.run_fork_tree_command(ForkTreeCommand::RemoveBranch(third));
    assert_eq!(app.model.event().fork(&fork).unwrap().branches.len(), 2);

    let first = branch_of(&app, &relay, 0);
    app.model.place_into(&first);
    app.model.place_into_course();
    assert_eq!(app.model.insertion_target(), None);
    app.model.append_fork();
    let elements = app.model.event().course(&relay).unwrap().elements.clone();
    assert_eq!(elements.len(), 6);
    assert!(matches!(elements[4], CourseElement::Fork(_)));
}

#[test]
fn showing_a_variation_or_the_overview_names_the_variation_and_clears_the_placement_marks() {
    let (mut app, relay, _) = open_relay();
    let rows = app.model.variation_rows();
    assert_eq!(rows.len(), 2);
    app.model.show_variation(Some(rows[1].variation.clone()));
    assert_eq!(app.model.shown_variation_name().as_deref(), Some(rows[1].name.as_str()));
    assert!(app.model.is_shown_branch(&branch_of(&app, &relay, 1)));
    assert!(!app.model.is_shown_branch(&branch_of(&app, &relay, 0)));
    app.model.show_variation(None);
    assert!(app.model.view().shows_overview);
    assert!(!app.model.is_shown_branch(&branch_of(&app, &relay, 1)));
    assert_eq!(app.model.representative_label_text(), None);
}

fn built_by_clicking() -> (App, ForkID) {
    let mut app = App::new();
    app.model.set_tool(Tool::Add(ControlKind::Start));
    app.click(10.0, -10.0);
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(30.0, -20.0);
    app.model.set_tool(Tool::Add(ControlKind::Finish));
    app.click(90.0, -20.0);
    let course = app.model.course_id().unwrap().clone();
    app.model.insert_fork(ElementLocation::new(ElementContainer::Course(course.clone()), 2));
    let fork = app.model.event().forks()[0].id.clone();
    app.model.set_tool(Tool::Select);
    (app, fork)
}

#[test]
fn a_cyclic_edit_is_refused_with_a_reason_and_an_empty_loop_branch_is_noted_at_once() {
    let (mut app, fork) = built_by_clicking();
    let course = app.model.course_id().unwrap().clone();
    let first_branch = app.model.event().fork(&fork).unwrap().branches[0].id.clone();
    let before = app.model.event().clone();
    let count = app.model.undo_count();
    app.model.insert_existing_fork_at(&fork, ElementLocation::new(ElementContainer::Branch(first_branch), 0));
    assert_eq!(*app.model.event(), before);
    assert_eq!(app.model.undo_count(), count);
    match app.model.message() {
        Some(PageMessage::Failure(text)) => assert!(text.contains("自分自身"), "{text}"),
        other => panic!("{other:?}"),
    }

    app.model.make_loop(ElementLocation::new(ElementContainer::Course(course), 1));
    match app.model.message() {
        Some(PageMessage::Info(text)) => assert!(text.contains("空の枝"), "{text}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn deleting_a_control_inside_a_branch_takes_it_out_of_that_branch_and_undo_brings_it_back() {
    let (mut app, relay, _) = open_relay();
    let a = branch_of(&app, &relay, 0);
    app.model.place_into(&a);
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(45.0, -55.0);
    app.model.set_tool(Tool::Select);
    assert_eq!(elements_in(app.model.event(), &ElementContainer::Branch(a.clone())).unwrap().len(), 2);
    let inside = elements_in(app.model.event(), &ElementContainer::Branch(a.clone())).unwrap()[0].control().unwrap().id.clone();
    app.model.set_selection(Some(Selection::Control(inside)));
    app.model.delete_selection();
    assert_eq!(elements_in(app.model.event(), &ElementContainer::Branch(a.clone())).unwrap().len(), 1);
    assert!(app.model.undo());
    assert_eq!(elements_in(app.model.event(), &ElementContainer::Branch(a.clone())).unwrap().len(), 2);
}

#[test]
fn every_fork_edit_redoes_in_order_and_the_edited_document_survives_a_write_and_read() {
    let (mut app, fork) = built_by_clicking();
    let built = app.model.event().clone();
    app.model.add_branch(BranchOwner::Fork(fork.clone()));
    let c = app.model.event().fork(&fork).unwrap().branches[2].id.clone();
    app.model.move_branch(&c, -2);
    assert_eq!(app.model.event().fork(&fork).unwrap().branches[0].id, c);
    app.model.remove_branch(&c);
    assert_eq!(app.model.event().fork(&fork).unwrap().branches.len(), 2);
    let edited = app.model.event().clone();
    assert!(app.model.undo());
    assert_eq!(app.model.event().fork(&fork).unwrap().branches[0].id, c);
    assert!(app.model.undo());
    assert_eq!(app.model.event().fork(&fork).unwrap().branches.last().unwrap().id, c);
    assert!(app.model.undo());
    assert_eq!(*app.model.event(), built);
    assert!(app.model.redo() && app.model.redo() && app.model.redo());
    assert_eq!(*app.model.event(), edited);
    let reopened = ProjectFormat::decode(&ProjectFormat::encode(&edited).unwrap()).unwrap();
    assert_eq!(reopened, edited);
}

fn forked_relay_state() -> (DocumentState, CompetitionClassID) {
    (state(forked_relay_event()), CompetitionClassID::new("relay"))
}

#[test]
fn a_forked_relay_gets_legs_and_team_rows_with_reasons_when_impossible_and_one_undo_goes_back_a_step() {
    let (mut s, relay) = forked_relay_state();
    s.set_relay_leg_count(3, &relay);
    assert_eq!(s.event().competition_class(&relay).unwrap().relay_legs.as_ref().unwrap().len(), 3);
    assert!(!s.assignment_refusal_reasons(&relay).is_empty());
    let before = s.event().clone();
    s.build_assignments(&relay, 4);
    assert_eq!(*s.event(), before);
    assert!(matches!(s.message(), Some(PageMessage::Failure(text)) if !text.is_empty()));

    s.set_relay_leg_count(2, &relay);
    assert_eq!(s.assignment_refusal_reasons(&relay), Vec::<String>::new());
    s.build_assignments(&relay, 4);
    let rows = s.assignment_rows(&relay);
    assert_eq!(rows.len(), 8);
    assert_eq!(rows.iter().map(|row| row.leg).collect::<Vec<_>>(), [1, 2, 1, 2, 1, 2, 1, 2].map(Some));
    let names: std::collections::BTreeSet<String> = rows.iter().map(|row| row.variation.clone()).collect();
    assert_eq!(names, ["R A".to_string(), "R B".to_string()].into_iter().collect());
    let entries = s.assignment_entries(&relay);
    assert_eq!(entries.len(), 4);
    assert!(entries.iter().all(|entry| entry.variations.split('・').count() == 2 && entry.variations.split('・').all(|name| name == "R A" || name == "R B")));
    assert!(s.undo());
    assert_eq!(s.assignment_rows(&relay).len(), 4);
    assert!(s.redo());
    assert_eq!(s.assignment_rows(&relay).len(), 8);
}

#[test]
fn a_mass_start_class_spreads_competitors_over_the_variations_and_one_can_move_to_a_class_of_its_kind() {
    let (mut s, relay) = forked_relay_state();
    let course = s.event().competition_class(&relay).unwrap().relay_legs.as_ref().unwrap()[0].course_id.clone().unwrap();
    s.set_course_id(Some(course.clone()));
    let mass = s.add_class_named("M21E").unwrap();
    s.assign_class(&mass, Some(&course));
    s.build_assignments(&mass, 5);
    let rows = s.assignment_rows(&mass);
    assert_eq!(rows.iter().map(|row| row.name.clone()).collect::<Vec<_>>(), (1..=5).map(|number| format!("競技者 {number}")).collect::<Vec<_>>());
    let variations: std::collections::BTreeSet<String> = rows.iter().map(|row| row.variation.clone()).collect();
    assert_eq!(variations.len(), 2);

    let other = s.add_class_named("M35").unwrap();
    s.assign_class(&other, Some(&course));
    let first = rows[0].entrant.clone();
    assert!(matches!(first, Entrant::Competitor(_)));
    let destinations: Vec<String> = s.destinations(&first, &mass).into_iter().map(|found| found.name).collect();
    assert_eq!(destinations, vec!["M35".to_string()]);
    s.move_entrant(&first, &other);
    assert_eq!(s.assignment_rows(&mass).len(), 4);
    assert_eq!(s.event().competitors_of(&other).len(), 1);
}

#[test]
fn a_relay_class_finding_without_a_course_picks_the_class_and_leaves_the_current_course_and_goes_to_output() {
    use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
    use omstr_edit::press_rules::Stage;
    let (mut app, relay, _) = open_relay();
    let class = CompetitionClassID::new("r");
    let arrival = app.model.go_to(&FindingDestination { stage: Stage::Output, course: None, target: FindingTarget::RelayClass(class.clone()), location: None });
    assert_eq!(app.model.course_id(), Some(&relay));
    assert_eq!(app.model.stage(), Stage::Output);
    assert_eq!(arrival.assignment_class, Some(class));
}

#[test]
fn class_and_rule_set_edits_are_named_exactly_as_swift_names_them() {
    use omstr_model::event::RuleSetReference;
    let (mut s, relay) = forked_relay_state();
    let course = s.event().competition_class(&relay).unwrap().relay_legs.as_ref().unwrap()[0].course_id.clone().unwrap();
    s.set_course_id(Some(course.clone()));
    let added = s.add_class_named("M21E").unwrap();
    assert_eq!(s.undo_action_name(), Some("クラスを足す"));
    s.assign_class(&added, Some(&course));
    s.build_assignments(&added, 2);
    let other = s.add_class_named("M35").unwrap();
    s.assign_class(&other, Some(&course));
    let competitor = s.assignment_rows(&added)[0].entrant.clone();
    s.move_entrant(&competitor, &other);
    assert_eq!(s.undo_action_name(), Some("競技者のクラスを変える"));

    let (mut teams, relay) = forked_relay_state();
    teams.build_assignments(&relay, 2);
    let other_relay = teams.add_class_named("R2").unwrap();
    teams.set_relay_leg_count(2, &other_relay);
    let team = teams.assignment_rows(&relay)[0].entrant.clone();
    teams.move_entrant(&team, &other_relay);
    assert_eq!(teams.undo_action_name(), Some("チームのクラスを変える"));

    let mut event = forked_relay_event();
    event.rule_set = RuleSetReference::course_checks_version_one();
    let mut versions = state(event);
    versions.switch_rule_set(RuleSetReference::current());
    assert_eq!(versions.undo_action_name(), Some("規則セットを v2 に切り替える"));
}

#[test]
fn a_leg_finding_goes_to_stage_two_opens_the_leg_card_and_returns_its_point() {
    use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
    use omstr_edit::press_rules::Stage;
    let (mut app, relay, _) = open_relay();
    let from = placed(&app, &relay, "S1");
    let to = placed(&app, &relay, "31");
    app.model.set_stage(Stage::Output);
    let arrival = app.model.go_to(&FindingDestination {
        stage: Stage::Course,
        course: Some(relay.clone()),
        target: FindingTarget::Leg { from: from.clone(), to: to.clone() },
        location: Some(point(20.0, -15.0)),
    });
    assert_eq!(app.model.stage(), Stage::Course);
    assert_eq!(app.model.course_id(), Some(&relay));
    assert_eq!(app.model.selection(), Some(&Selection::Leg { from, to }));
    assert!(app.model.card().is_some());
    assert_eq!(arrival.focus, Some(point(20.0, -15.0)));
}
