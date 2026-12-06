mod support;

use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use omstr_model::relay::RelayLeg;
use support::{ids, point, print_area, state, App};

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

fn plain_event_with_print_area() -> Event {
    let mut event = forked_relay_event();
    event.courses[0].print_area = Some(print_area());
    event.courses[0].elements = event.shown_course(&event.courses[0]).elements;
    event
}

#[test]
fn clicking_a_row_selects_that_control_and_brings_it_into_view() {
    let mut app = App::with(plain_event_with_print_area());
    let rows = app.model.control_list();
    assert_eq!(rows.iter().map(|row| row.order.as_str()).collect::<Vec<_>>(), vec!["スタート", "1", "2", "ゴール"]);
    app.model.select_control_list_row(&rows[2]);
    assert_eq!(app.model.selection(), Some(&Selection::Control(rows[2].id.clone())));
    assert!(app.model.is_control_list_row_selected(&rows[2]));
    assert!(!app.model.is_control_list_row_selected(&rows[1]));
}

#[test]
fn picking_a_control_on_the_map_marks_its_row() {
    let mut app = App::with(plain_event_with_print_area());
    app.model.enter(Stage::Course);
    app.model.set_tool(Tool::Select);
    app.click(20.0, -10.0);
    let marked: Vec<String> = app.model.control_list().into_iter().filter(|row| app.model.is_control_list_row_selected(row)).map(|row| row.code).collect();
    assert_eq!(marked, vec!["31"]);
}

#[test]
fn a_forked_course_lists_the_shown_variation_and_measures_it() {
    let model = state(forked_relay_event());
    assert_eq!(model.control_list().iter().map(|row| row.code.as_str()).collect::<Vec<_>>(), vec!["S1", "31", "33", "F1"]);
}
