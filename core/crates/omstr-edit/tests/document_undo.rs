mod support;

use omstr_edit::event_editing::{add_control, move_control, EditError};
use omstr_edit::document_state::trace::TraceDraft;
use omstr_edit::map_press::{MapCard, PageMessage, PendingPress, PressInput};
use omstr_edit::press_rules::PressTarget;
use omstr_edit::tool::Tool;
use omstr_edit::trace_target::TraceStartRefusal;
use omstr_edit::undo_history::{UndoHistory, UNDO_LIMIT};
use omstr_model::event::{ControlKind, Event};
use support::{point, state, two_courses, HARNESS_TOLERANCE};

fn moved(event: &Event, x: f64) -> Event {
    let mut edited = event.clone();
    let id = edited.controls[0].id.clone();
    move_control(&mut edited, &id, point(x, 0.0)).unwrap();
    edited
}

#[test]
fn the_limit_is_one_hundred_steps() {
    assert_eq!(UNDO_LIMIT, 100);
}

#[test]
fn a_failed_change_records_nothing_and_says_why() {
    let mut model = state(two_courses());
    let before = model.event().clone();
    model.perform("名前を変える", |event, _| {
        event.name = "変えた".to_string();
        Err(EditError::NoSuchCourse)
    });
    assert_eq!(model.event(), &before);
    assert_eq!(model.undo_count(), 0);
    assert_eq!(model.message(), Some(&PageMessage::Failure("「名前を変える」はできませんでした: noSuchCourse".to_string())));
}

#[test]
fn explain_replaces_the_reason_and_attempt_returns_the_error_without_a_message() {
    let mut model = state(two_courses());
    model.perform_explaining("区間を動かす", |_| Some("区間 1 と重なります".to_string()), |_, _| Err(EditError::NoSuchCourse));
    assert_eq!(model.message(), Some(&PageMessage::Failure("「区間を動かす」はできませんでした: 区間 1 と重なります".to_string())));
    model.clear_message();
    assert_eq!(model.attempt("区間を動かす", |_, _| Err(EditError::NoSuchBend)), Some(EditError::NoSuchBend));
    assert_eq!(model.message(), None);
}

#[test]
fn an_unchanged_event_records_nothing() {
    let mut model = state(two_courses());
    model.perform("何もしない", |_, _| Ok(()));
    assert_eq!(model.undo_count(), 0);
}

#[test]
fn a_change_records_one_step_under_its_name_and_undo_and_redo_swap_it() {
    let mut model = state(two_courses());
    let before = model.event().clone();
    model.perform("足す", |event, random_bytes| {
        add_control(event, ControlKind::Control, point(5.0, 5.0), None, random_bytes);
        Ok(())
    });
    let after = model.event().clone();
    assert_ne!(after, before);
    assert_eq!(after.controls.len(), before.controls.len() + 1);
    assert_eq!(model.undo_action_name(), Some("足す"));
    assert!(model.undo());
    assert_eq!(model.event(), &before);
    assert_eq!(model.redo_action_name(), Some("足す"));
    assert!(model.redo());
    assert_eq!(model.event(), &after);
    assert!(!model.redo());
}

#[test]
fn a_new_step_clears_redo() {
    let mut model = state(two_courses());
    model.perform("一", |event, _| {
        event.name = "1".to_string();
        Ok(())
    });
    model.undo();
    assert_eq!(model.redo_count(), 1);
    model.perform("二", |event, _| {
        event.name = "2".to_string();
        Ok(())
    });
    assert_eq!(model.redo_count(), 0);
}

#[test]
fn preview_records_nothing_until_commit_which_records_one_step_only_when_something_changed() {
    let mut model = state(two_courses());
    let origin = model.event().clone();
    model.preview(moved(&origin, 1.0));
    assert_eq!(model.event(), &origin);
    model.begin_preview();
    model.preview(moved(&origin, 1.0));
    model.preview(moved(&origin, 2.0));
    assert_eq!(model.undo_count(), 0);
    assert_eq!(model.event().controls[0].position, point(2.0, 0.0));
    model.commit_preview("動かす");
    assert_eq!(model.undo_count(), 1);
    assert_eq!(model.undo_action_name(), Some("動かす"));
    model.undo();
    assert_eq!(model.event(), &origin);

    model.begin_preview();
    model.preview(moved(&origin, 3.0));
    model.preview(origin.clone());
    model.commit_preview("動かす");
    assert_eq!(model.undo_count(), 0);
}

#[test]
fn replacing_without_undo_records_nothing() {
    let mut model = state(two_courses());
    let edited = moved(model.event(), 9.0);
    model.replace_without_undo(edited.clone());
    assert_eq!(model.event(), &edited);
    assert_eq!(model.undo_count(), 0);
}

#[test]
fn beyond_one_hundred_steps_the_oldest_is_dropped() {
    let mut model = state(two_courses());
    for step in 0..=100 {
        model.perform("名前", |event, _| {
            event.name = format!("{step}");
            Ok(())
        });
    }
    assert_eq!(model.undo_count(), 100);
    while model.undo() {}
    assert_eq!(model.event().name, "0");
    assert_eq!(model.redo_count(), 100);
}

#[test]
fn records_inside_one_operation_become_one_step_named_after_the_last() {
    let mut history = UndoHistory::new();
    let first = Event::new("first", 10000);
    history.begin_operation();
    history.record(first.clone(), "一");
    history.record(Event::new("second", 10000), "二");
    history.end_operation();
    assert_eq!(history.undo_count(), 1);
    assert_eq!(history.undo_action_name(), Some("二"));
    assert_eq!(history.take_undo(Event::new("now", 10000)).unwrap().event(), &first);
}

#[test]
fn adding_a_course_is_one_step_and_undo_falls_back_to_the_first_course() {
    let mut model = state(two_courses());
    let first = model.event().courses[0].id.clone();
    model.add_course();
    assert_eq!(model.event().courses.len(), 3);
    assert_eq!(model.course().unwrap().name, "コース 3");
    assert_eq!(model.undo_action_name(), Some("コースを足す"));
    assert_eq!(model.undo_count(), 1);
    model.undo();
    assert_eq!(model.course_id(), Some(&first));
}

#[test]
fn undo_closes_the_trace_card_and_drops_the_kept_trace() {
    let mut model = state(two_courses());
    model.perform("名前", |event, _| {
        event.name = "x".to_string();
        Ok(())
    });
    model.set_tool(Tool::Curve);
    model.press_down(&PressInput::new(point(0.0, 0.0), HARNESS_TOLERANCE));
    for step in 1..=40 {
        let t = step as f64 / 40.0;
        model.press_moved(point(40.0 * t, -10.0 * t + 6.0 * (t * std::f64::consts::PI).sin()));
    }
    model.press_up();
    assert_eq!(model.card(), Some(&MapCard::Trace));
    assert!(model.traced().is_some());
    model.set_kept_trace_for_test(Some(TraceDraft {
        pending: PendingPress::new(&PressInput::new(point(0.0, 0.0), HARNESS_TOLERANCE), PressTarget::Empty),
        start: Err(TraceStartRefusal::NotInCourse),
        circle: None,
        points: vec![point(0.0, 0.0)],
        map_per_point: 1.0,
        target: None,
        target_tag: None,
    }));
    model.undo();
    assert_eq!(model.card(), None);
    assert_eq!(model.traced(), None);
    assert_eq!(model.kept_trace(), None);
}

#[test]
fn two_performs_in_one_operation_undo_together_under_the_last_name() {
    let mut model = state(two_courses());
    let before = model.event().clone();
    model.in_one_operation(|model| {
        model.perform("色を足す", |event, _| {
            event.name = "色".to_string();
            Ok(())
        });
        model.perform("記号を足す", |event, _| {
            event.map_scale = 15000;
            Ok(())
        });
    });
    assert_eq!(model.undo_count(), 1);
    assert_eq!(model.undo_action_name(), Some("記号を足す"));
    model.undo();
    assert_eq!(model.event(), &before);
}
