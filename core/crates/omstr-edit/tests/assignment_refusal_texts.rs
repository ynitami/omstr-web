mod support;

use omstr_edit::document_state::DocumentState;
use omstr_edit::map_press::PageMessage;
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::CourseID;
use support::{state, two_courses};

fn relay_state(legs: i64) -> (DocumentState, CompetitionClassID) {
    let mut s = state(two_courses());
    let id = s.add_class_named("リレー").unwrap();
    s.set_relay_leg_count(legs, &id);
    (s, id)
}

fn failure(s: &DocumentState) -> String {
    match s.message() {
        Some(PageMessage::Failure(text)) => text.clone(),
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[test]
fn an_individual_class_without_a_course_or_without_competitors_is_refused_in_swifts_words() {
    let mut s = state(two_courses());
    let id = s.add_class_named("M21").unwrap();
    s.assign_class(&id, None);
    assert_eq!(s.assignment_refusal_reasons(&id), vec!["クラスにコースが決まっていません"]);
    s.build_assignments(&id, 3);
    assert_eq!(failure(&s), "「競技者の割り当てを作る」はできませんでした: クラスにコースが決まっていません");

    let mut s = state(two_courses());
    let id = s.add_class_named("M21").unwrap();
    assert_eq!(s.assignment_refusal_reasons(&id), Vec::<String>::new());
    s.build_assignments(&id, 0);
    assert_eq!(failure(&s), "「競技者の割り当てを作る」はできませんでした: 競技者がいません");
}

#[test]
fn a_relay_class_without_a_leg_course_or_without_teams_is_refused_and_several_reasons_are_joined_by_newlines() {
    let (mut s, id) = relay_state(2);
    assert_eq!(s.assignment_refusal_reasons(&id), Vec::<String>::new());
    s.build_assignments(&id, 0);
    assert_eq!(failure(&s), "「チームの割り当てを作る」はできませんでした: チームがありません");

    s.set_relay_leg(1, &id, None);
    assert_eq!(s.assignment_refusal_reasons(&id), vec!["第 1 走のコースが決まっていません"]);
    s.build_assignments(&id, 3);
    assert_eq!(failure(&s), "「チームの割り当てを作る」はできませんでした: 第 1 走のコースが決まっていません");

    s.set_relay_leg(2, &id, None);
    assert_eq!(s.assignment_refusal_reasons(&id), vec!["第 1 走のコースが決まっていません", "第 2 走のコースが決まっていません"]);
    s.build_assignments(&id, 3);
    assert_eq!(failure(&s), "「チームの割り当てを作る」はできませんでした: 第 1 走のコースが決まっていません\n第 2 走のコースが決まっていません");
}

#[test]
fn a_class_whose_course_is_gone_is_refused_as_having_no_such_course() {
    let mut s = state(two_courses());
    let id = s.add_class_named("M21").unwrap();
    let mut event = s.event().clone();
    event.classes.iter_mut().find(|found| found.id == id).unwrap().course_id = Some(CourseID::new("gone"));
    let s = state(event);
    assert_eq!(s.assignment_refusal_reasons(&id), vec!["クラスのコースがありません"]);

    let (s, id) = relay_state(2);
    let mut event = s.event().clone();
    event.classes.iter_mut().find(|found| found.id == id).unwrap().relay_legs.as_mut().unwrap()[0].course_id = Some(CourseID::new("gone"));
    let s = state(event);
    assert_eq!(s.assignment_refusal_reasons(&id), vec!["第 1 走のコースがありません"]);
}
