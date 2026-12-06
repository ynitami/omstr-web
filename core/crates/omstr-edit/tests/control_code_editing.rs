mod support;

use omstr_edit::control_code::{code_refusal, normalized_code, set_code, CodeRefusal};
use omstr_edit::event_editing::{add_control, insert_into, EditError};
use omstr_edit::finish_conversion::courses_using;
use omstr_model::event::{ControlID, ControlKind, Course, CourseID, Event};
use omstr_model::project_format::ProjectFormat;
use support::{ids, point};

struct Fixture {
    event: Event,
    first: ControlID,
    second: ControlID,
}

fn fixture() -> Fixture {
    let mut event = Event::new("Jynkänvuori のコース設定", 10000);
    let first = add_control(&mut event, ControlKind::Control, point(10.0, -10.0), None, &mut ids);
    let second = add_control(&mut event, ControlKind::Control, point(40.0, -10.0), None, &mut ids);
    event.courses = vec![Course::new(CourseID::new("a"), "A", 10000), Course::new(CourseID::new("b"), "B", 10000)];
    for course in [CourseID::new("a"), CourseID::new("b")] {
        insert_into(&mut event, &first, &course, None, &mut ids).unwrap();
    }
    Fixture { event, first, second }
}

#[test]
fn a_code_is_trimmed_and_shared_by_every_course_that_uses_the_control() {
    let mut f = fixture();
    set_code(&mut f.event, "  101 ", &f.first).unwrap();
    assert_eq!(f.event.control(&f.first).unwrap().code, "101");
    assert_eq!(courses_using(&f.event, &f.first, None).len(), 2);
}

#[test]
fn an_empty_code_or_one_used_by_another_control_is_refused_with_a_reason() {
    let mut f = fixture();
    let used = f.event.control(&f.second).unwrap().code.clone();
    assert_eq!(code_refusal(&f.event, " ", &f.first), Some(CodeRefusal::Empty));
    assert_eq!(code_refusal(&f.event, &used, &f.first), Some(CodeRefusal::UsedBy(used.clone())));
    assert_eq!(code_refusal(&f.event, &used, &f.second), None);
    assert_eq!(CodeRefusal::Empty.reason(), "コードを空にはできません");
    assert_eq!(CodeRefusal::UsedBy("32".to_string()).reason(), "コード 32 はほかのコントロールで使っています");
    let before = f.event.clone();
    assert_eq!(set_code(&mut f.event, "", &f.first), Err(EditError::RefusedCode(CodeRefusal::Empty)));
    assert_eq!(set_code(&mut f.event, &used, &f.first), Err(EditError::RefusedCode(CodeRefusal::UsedBy(used.clone()))));
    assert_eq!(f.event, before);
}

#[test]
fn a_new_code_survives_saving_and_reopening() {
    let mut f = fixture();
    set_code(&mut f.event, "99", &f.first).unwrap();
    let reopened = ProjectFormat::decode(&ProjectFormat::encode(&f.event).unwrap()).unwrap();
    assert_eq!(reopened.control(&f.first).unwrap().code, "99");
}

#[test]
fn a_code_drops_surrounding_newlines_and_zero_width_spaces_like_swift() {
    assert_eq!(normalized_code("\u{200B}\n 42\t\u{3000}\r\n"), "42");
    assert_eq!(normalized_code("4 2"), "4 2");
    let mut f = fixture();
    set_code(&mut f.event, "\u{200B}77\n", &f.first).unwrap();
    assert_eq!(f.event.control(&f.first).unwrap().code, "77");
}

#[test]
fn a_canonically_equivalent_code_counts_as_used() {
    let mut f = fixture();
    set_code(&mut f.event, "\u{304C}", &f.second).unwrap();
    let decomposed = "\u{304B}\u{3099}";
    assert_eq!(code_refusal(&f.event, decomposed, &f.first), Some(CodeRefusal::UsedBy(decomposed.to_string())));
    let before = f.event.clone();
    assert!(set_code(&mut f.event, decomposed, &f.first).is_err());
    assert_eq!(f.event, before);
}
