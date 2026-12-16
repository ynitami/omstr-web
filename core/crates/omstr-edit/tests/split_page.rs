mod support;

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::picking::Selection;
use omstr_edit::map_press::CardSubject;
use omstr_edit::split_editing::{insert_split, SplitMoveDirection};
use omstr_model::event::{ControlKind, CourseControlID, Event};
use std::collections::HashMap;
use support::{ids, point, App};

struct Flip {
    app: App,
    placed: Vec<CourseControlID>,
}

fn flip(visits: &[&str], split_after: &[usize]) -> Flip {
    let spots = [("S1", ControlKind::Start, 10.0, -10.0), ("31", ControlKind::Control, 30.0, -15.0), ("32", ControlKind::Control, 50.0, -20.0), ("M1", ControlKind::MapExchange, 60.0, -40.0), ("33", ControlKind::Control, 40.0, -50.0), ("F1", ControlKind::Finish, 20.0, -60.0)];
    let mut event = Event::new("Split", 10000);
    let course = add_course(&mut event, "フリップ練習", 10000, &mut ids);
    let controls: HashMap<&str, _> = spots.iter().map(|(code, kind, x, y)| (*code, add_control(&mut event, *kind, point(*x, *y), Some(code), &mut ids))).collect();
    let placed: Vec<CourseControlID> = visits.iter().map(|code| insert_into(&mut event, &controls[code], &course, None, &mut ids).unwrap()).collect();
    for index in split_after {
        insert_split(&mut event, &placed[*index], &course).unwrap();
    }
    let mut app = App::with(event);
    app.model.set_course_id(Some(course.clone()));
    Flip { app, placed }
}

const FLIP: [&str; 7] = ["S1", "31", "32", "M1", "33", "31", "F1"];

#[test]
fn the_splits_page_rows_read_as_the_swift_source() {
    let flip = flip(&FLIP, &[2]);
    let state = &flip.app.model;
    assert_eq!(state.split_range_rows().iter().map(|row| row.ends.as_str()).collect::<Vec<_>>(), ["S〜2", "2〜F"]);
    let points = state.split_points();
    assert_eq!(points.iter().map(|point| point.title.as_str()).collect::<Vec<_>>(), ["2（32）"]);
    assert!(state.split_summary_line().starts_with("フリップ練習・2 つ・コース全体 "));
    assert!(state.split_summary_line().ends_with(" km"));
    assert_eq!(state.split_end_note(&points[0]), "分割範囲 1 の終わりの 2 は、どちらでも番号つきの円で描きます");
    assert_eq!(state.split_numbering_note(&points[0]), "1 から振るのは窓の中だけです。定義表とコースの PDF は 3 からのままです");
    assert_eq!(state.split_move_title(&points[0], SplitMoveDirection::Backward).as_deref(), Some("1（31）"));
    assert_eq!(state.split_move_title(&points[0], SplitMoveDirection::Forward).as_deref(), Some("M1（地図交換）"));
    assert_eq!(state.split_move_refusal_of(&points[0], SplitMoveDirection::Forward), None);
}

#[test]
fn a_map_exchange_split_names_its_visit_and_draws_its_end_without_a_number() {
    let flip = flip(&["S1", "M1", "31", "M1", "F1"], &[3]);
    let state = &flip.app.model;
    let points = state.split_points();
    assert_eq!(points[0].title, "M1（地図交換・2 回目）");
    assert_eq!(state.split_end_note(&points[0]), "分割範囲 1 の終わりの M1 は、どちらでも番号の無い円で描きます");
    assert_eq!(state.split_numbering_note(&points[0]), "1 から振るのは窓の中だけです。定義表とコースの PDF は全体の番号のままです");
}

#[test]
fn a_repeated_control_names_its_order_and_a_repeated_map_exchange_its_second_visit_in_the_card_title() {
    let flip = flip(&FLIP, &[]);
    let title = |index: usize| flip.app.model.card_title(&CardSubject::Selection(Selection::Control(flip.placed[index].clone())));
    assert_eq!(title(1), "コントロール 31（順 1）");
    assert_eq!(title(5), "コントロール 31（順 4）");
    assert_eq!(title(2), "コントロール 32");
    let exchange = flip_with_exchange();
    let title = |index: usize| exchange.app.model.card_title(&CardSubject::Selection(Selection::Control(exchange.placed[index].clone())));
    assert_eq!(title(1), "地図交換 M1");
    assert_eq!(title(3), "地図交換 M1（2 回目）");
}

fn flip_with_exchange() -> Flip {
    flip(&["S1", "M1", "31", "M1", "F1"], &[])
}

#[test]
fn the_insertion_mark_names_the_range_it_starts_only_right_after_a_split() {
    let mut flip = flip(&FLIP, &[2]);
    let split = flip.placed[2].clone();
    flip.app.model.open_card_on(Selection::Control(split));
    assert_eq!(flip.app.model.insertion_mark_title(), "32 の後（分割範囲 2 の始め）");
    flip.app.model.open_card_on(Selection::Control(flip.placed[4].clone()));
    assert_eq!(flip.app.model.insertion_mark_title(), flip.app.model.insertion_target_title());
}
