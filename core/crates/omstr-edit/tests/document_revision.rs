mod support;

use omstr_model::event::Event;
use support::{state, two_courses};

fn moved(event: &Event, dx: f64) -> Event {
    let mut edited = event.clone();
    edited.controls[1].position.x += dx;
    edited
}

#[test]
fn a_drag_in_progress_never_counts_and_its_commit_counts_once() {
    let mut app = state(two_courses());
    let origin = app.event().clone();
    app.begin_preview();
    for dx in [1.0, 2.0, 3.0] {
        app.preview(moved(&origin, dx));
        assert_eq!(app.revision(), 0);
        assert_eq!(app.committed_event(), &origin);
    }
    app.commit_preview("動かす");
    assert_eq!(app.revision(), 1);
    assert_eq!(app.committed_event(), &moved(&origin, 3.0));
}

#[test]
fn a_drag_that_ends_where_it_began_does_not_count() {
    let mut app = state(two_courses());
    let origin = app.event().clone();
    app.begin_preview();
    app.preview(moved(&origin, 5.0));
    app.preview(origin.clone());
    app.commit_preview("動かす");
    assert_eq!(app.revision(), 0);
}

#[test]
fn every_confirmed_edit_undo_and_redo_counts_once() {
    let mut app = state(two_courses());
    app.perform("名前を替える", |event, _| {
        event.name = "Renamed".to_string();
        Ok(())
    });
    assert_eq!(app.revision(), 1);
    app.perform("同じ名前にする", |event, _| {
        event.name = "Renamed".to_string();
        Ok(())
    });
    assert_eq!(app.revision(), 1);
    assert!(app.undo());
    assert_eq!(app.revision(), 2);
    assert!(app.redo());
    assert_eq!(app.revision(), 3);
    assert!(!app.redo());
    assert_eq!(app.revision(), 3);
}

#[test]
fn replacing_without_undo_counts_only_a_change() {
    let mut app = state(two_courses());
    let same = app.event().clone();
    app.replace_without_undo(same.clone());
    assert_eq!(app.revision(), 0);
    app.replace_without_undo(moved(&same, 1.0));
    assert_eq!(app.revision(), 1);
    assert_eq!(app.undo_count(), 0);
}

#[test]
fn reverting_to_the_saved_event_empties_the_history_and_counts_once() {
    let mut app = state(two_courses());
    let saved = app.event().clone();
    app.replace_without_undo(moved(&saved, 1.0));
    app.perform("動かす", |event, _| {
        *event = moved(event, 2.0);
        Ok(())
    });
    let before = app.revision();
    assert_eq!(app.undo_count(), 1);
    app.revert_to(saved.clone());
    assert_eq!(app.event(), &saved);
    assert_eq!(app.undo_count(), 0);
    assert!(!app.undo());
    assert_eq!(app.event(), &saved);
    assert_eq!(app.revision(), before + 1);
    app.revert_to(saved.clone());
    assert_eq!(app.revision(), before + 1);
}
