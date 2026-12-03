mod support;

use omstr_model::event::{CourseID, Event, UnderlayID};
use omstr_model::migrations;
use omstr_model::project_format::ProjectFormat;
use omstr_model::symbol_hiding::{UnderlaySymbolHiding, WhiteContent};
use serde_json::{json, Value};
use support::*;

fn map() -> UnderlayID {
    UnderlayID::new("underlay-map")
}

fn photo() -> UnderlayID {
    UnderlayID::new("underlay-photo")
}

fn hiding(underlay: UnderlayID, everywhere: &[&str], in_white: &[&str]) -> UnderlaySymbolHiding {
    UnderlaySymbolHiding {
        underlay,
        hidden_everywhere: everywhere.iter().map(|code| code.to_string()).collect(),
        hidden_in_white: in_white.iter().map(|code| code.to_string()).collect(),
    }
}

fn encoded(entries: Vec<UnderlaySymbolHiding>) -> (Event, Vec<u8>) {
    let mut event = sample("format-v5");
    let order = event.underlay_order();
    let index = event.courses.iter().position(|course| course.id == CourseID::new("course-a")).unwrap();
    for entry in entries {
        event.courses[index].set_symbol_hiding(entry, &order);
    }
    let written = ProjectFormat::encode(&event).unwrap();
    (event, written)
}

fn course_a_hiding(event: &Event) -> &[UnderlaySymbolHiding] {
    &event.course(&CourseID::new("course-a")).unwrap().symbol_hiding
}

#[test]
fn version_four_samples_open_with_nothing_hidden_and_white_painted_white() {
    for folder in ["format-v4", "format-v4-m4a"] {
        let event = sample(folder);
        assert!(event.courses.iter().all(|course| course.symbol_hiding.is_empty()), "{folder}");
        assert!(event.courses.iter().filter_map(|course| course.mask.as_ref()).all(|mask| mask.white_content == WhiteContent::White), "{folder}");
        assert!(event.courses.iter().all(|course| course.hides_nothing()), "{folder}");
    }
}

#[test]
fn the_version_four_to_five_migration_adds_hiding_to_every_course_and_white_content_only_to_masks() {
    let Value::Object(mut object) = json!({"formatVersion": 4, "event": {"courses": [{"id": "a"}, {"id": "b", "mask": {"sections": []}}]}}) else {
        unreachable!()
    };
    (migrations::version_four::MIGRATION.upgrade)(&mut object).unwrap();
    let courses = object["event"]["courses"].as_array().unwrap();
    let counts: Vec<Option<usize>> = courses.iter().map(|course| course["symbolHiding"].as_array().map(Vec::len)).collect();
    assert_eq!(counts, [Some(0), Some(0)]);
    assert!(courses[0].get("mask").is_none());
    assert_eq!(courses[1]["mask"]["whiteContent"].as_str(), Some("white"));
}

#[test]
fn the_version_five_sample_carries_both_lists_and_the_reduced_map_white() {
    let event = sample("format-v5");
    let course = event.course(&CourseID::new("course-m")).unwrap();
    assert_eq!(course.white_content(), WhiteContent::MapWithoutHiddenSymbols);
    assert!(!course.symbol_hiding_for(&map()).hidden_everywhere.is_empty());
    assert!(!course.symbol_hiding_for(&map()).hidden_in_white.is_empty());
}

#[test]
fn the_same_choice_in_any_order_gives_the_same_event_and_json() {
    let one = encoded(vec![hiding(map(), &["501.0", "401.0"], &["601.0", "401.0"]), hiding(photo(), &["999.0"], &[])]);
    let other = encoded(vec![hiding(photo(), &["999.0"], &[]), hiding(map(), &["401.0", "501.0", "401.0"], &["601.0"])]);
    assert_eq!(one.0, other.0);
    assert_eq!(one.1, other.1);
    let entries = course_a_hiding(&one.0);
    assert_eq!(entries.iter().map(|entry| entry.underlay.clone()).collect::<Vec<_>>(), [map(), photo()]);
    let course = one.0.course(&CourseID::new("course-a")).unwrap();
    assert_eq!(course.symbol_hiding_for(&map()).hidden_everywhere, ["401.0", "501.0"]);
    assert_eq!(course.symbol_hiding_for(&map()).hidden_in_white, ["601.0"]);
}

#[test]
fn an_entry_that_becomes_empty_is_removed() {
    let (event, _) = encoded(vec![UnderlaySymbolHiding::new(map())]);
    assert!(course_a_hiding(&event).is_empty());
}

#[test]
fn an_out_of_order_version_five_file_opens_in_the_normal_form() {
    let mut object = encoded_object(&sample("format-v5"));
    let courses = array_of(event_of(&mut object), "courses");
    with_id(courses, "course-a").insert(
        "symbolHiding".to_string(),
        json!([
            {"underlay": "underlay-gone", "hiddenEverywhere": ["2.0"], "hiddenInWhite": []},
            {"underlay": "underlay-another-gone", "hiddenEverywhere": ["3.0"], "hiddenInWhite": []},
            {"underlay": "underlay-photo", "hiddenEverywhere": [], "hiddenInWhite": []},
            {"underlay": "underlay-map", "hiddenEverywhere": ["501.0", "401.0"], "hiddenInWhite": ["401.0", "203.0"]},
        ]),
    );
    let opened = decode_object(&object);
    assert_eq!(
        course_a_hiding(&opened),
        [
            hiding(map(), &["401.0", "501.0"], &["203.0"]),
            hiding(UnderlayID::new("underlay-another-gone"), &["3.0"], &[]),
            hiding(UnderlayID::new("underlay-gone"), &["2.0"], &[]),
        ]
    );
    assert_eq!(ProjectFormat::decode(&ProjectFormat::encode(&opened).unwrap()).unwrap(), opened);
}

#[test]
fn removing_an_underlay_drops_its_hiding_from_every_course() {
    let mut event = sample("format-v5");
    event.remove_underlay(&map());
    assert!(event.courses.iter().all(|course| course.symbol_hiding.iter().all(|entry| entry.underlay != map())));
    assert_eq!(event.reference_underlay_id, Some(photo()));
}

#[test]
#[ignore = "reads the real projects listed in OMSTR_M6A_PROJECTS"]
fn the_subject_projects_reopen_to_the_same_event_after_saving_in_the_current_version() {
    assert_reopens_after_saving_in_the_current_version("OMSTR_M6A_PROJECTS");
}
