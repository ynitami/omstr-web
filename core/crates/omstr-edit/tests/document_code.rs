mod support;

use omstr_edit::control_code::CodeRefusal;
use omstr_edit::map_press::CardSubject;
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::project_format::ProjectFormat;
use support::{point, App};

fn shared() -> ControlID {
    ControlID::new("a")
}

fn open_the_shared_control() -> App {
    let mut event = Event::new("Jynkänvuori のコース設定", 10000);
    let start = Control::new(ControlID::new("s"), "S1", ControlKind::Start, point(0.0, 0.0));
    let control = Control::new(shared(), "31", ControlKind::Control, point(40.0, 0.0));
    let other = Control::new(ControlID::new("b"), "32", ControlKind::Control, point(40.0, -30.0));
    event.controls = vec![start.clone(), control.clone(), other.clone()];
    event.courses = ["A", "B"]
        .iter()
        .map(|name| {
            let mut course = Course::new(CourseID::new(*name), *name, 10000);
            course.elements = [&start, &control, &other]
                .iter()
                .map(|placed| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{name}-{}", placed.code)), placed.id.clone())))
                .collect();
            course
        })
        .collect();
    let mut app = App::with(event);
    app.model.set_course_id(Some(CourseID::new("A")));
    app.model.set_stage(Stage::Course);
    app.model.open_card_on(Selection::Control(CourseControlID::new("A-31")));
    app
}

#[test]
fn the_code_is_changed_on_the_card_for_every_course_and_can_be_undone() {
    let mut app = open_the_shared_control();
    assert_eq!(app.model.event().control(&shared()).unwrap().code, "31");
    assert_eq!(app.model.code_sharing_note(&shared()).as_deref(), Some("コース B のコードも変わります"));
    assert_eq!(app.model.set_code(" 101 ", &shared()), None);
    assert_eq!(app.model.event().control(&shared()).unwrap().code, "101");
    assert_eq!(app.model.undo_action_name(), Some("コードを変える"));
    assert_eq!(app.model.card_title(&CardSubject::Selection(Selection::Control(CourseControlID::new("A-31")))), "コントロール 101");
    app.model.set_course_id(Some(CourseID::new("B")));
    assert_eq!(app.model.label_of(&CourseControlID::new("B-31")), "101");
    assert!(app.model.undo());
    assert_eq!(app.model.event().control(&shared()).unwrap().code, "31");
}

#[test]
fn an_empty_or_taken_code_is_refused_with_the_reason_and_changes_nothing() {
    let mut app = open_the_shared_control();
    let before = app.model.event().clone();
    assert_eq!(app.model.set_code("32", &shared()), Some(CodeRefusal::UsedBy("32".to_string())));
    assert_eq!(app.model.event(), &before);
    assert_eq!(app.model.set_code("  ", &shared()), Some(CodeRefusal::Empty));
    assert_eq!(app.model.event(), &before);
    assert_eq!(app.model.undo_count(), 0);
    assert_eq!(app.model.set_code("33", &shared()), None);
    assert_eq!(app.model.event().control(&shared()).unwrap().code, "33");
}

#[test]
fn a_new_code_is_saved_reopened_and_written_to_iofxml() {
    let mut app = open_the_shared_control();
    app.model.set_code("101", &shared());
    let reopened = ProjectFormat::decode(&ProjectFormat::encode(app.model.event()).unwrap()).unwrap();
    assert_eq!(reopened.control(&shared()).unwrap().code, "101");
}

#[test]
fn the_sharing_note_is_absent_when_no_other_course_uses_the_control() {
    let mut app = open_the_shared_control();
    let mut event = app.model.event().clone();
    event.courses.truncate(1);
    app = App::with(event);
    app.model.set_course_id(Some(CourseID::new("A")));
    assert_eq!(app.model.code_sharing_note(&shared()), None);
    let mut three = open_the_shared_control().model.event().clone();
    let mut extra = three.courses[1].clone();
    extra.id = CourseID::new("C");
    extra.name = "C".to_string();
    three.courses.push(extra);
    let mut app = App::with(three);
    app.model.set_course_id(Some(CourseID::new("A")));
    assert_eq!(app.model.code_sharing_note(&shared()).as_deref(), Some("コース B・C のコードも変わります"));
    assert_eq!(app.model.courses_using_pool_control(&shared()), 3);
}

#[test]
fn the_leg_metres_are_read_from_the_shown_course() {
    let app = open_the_shared_control();
    assert_eq!(app.model.leg_metres(&CourseControlID::new("A-S1")), None);
    let metres = app.model.leg_metres(&CourseControlID::new("A-31")).unwrap();
    assert!((metres - 400.0).abs() < 1e-9);
    let metres = app.model.leg_metres(&CourseControlID::new("A-32")).unwrap();
    assert!((metres - 300.0).abs() < 1e-9);
}
