mod support;

use std::collections::HashSet;

use omstr_model::course_splits::{SplitNumbering, SplitRangeReference, SplitStartMark};
use omstr_model::event::{CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::project_format::ProjectFormat;
use omstr_model::sheet::SheetWindowID;
use serde_json::{json, Map, Value};
use support::*;

fn version_seven() -> Event {
    sample("format-v7")
}

fn decode_seven(change: impl FnOnce(&mut Map<String, Value>)) -> Event {
    let mut object = encoded_object(&version_seven());
    change(event_of(&mut object));
    decode_object(&object)
}

fn continuing() -> Value {
    json!({"startMark": "start", "numbering": "continuing"})
}

fn set_split(split: &Value, course_control: &str, elements: &mut [Value]) {
    for element in elements {
        if let Some(control) = element.get_mut("control").and_then(Value::as_object_mut) {
            if control.get("id").and_then(Value::as_str) == Some(course_control) {
                put_split(control, split);
            }
        }
        if let Some(found) = element.get_mut("loop").and_then(Value::as_object_mut) {
            if let Some(center) = found.get_mut("center").and_then(Value::as_object_mut) {
                if center.get("id").and_then(Value::as_str) == Some(course_control) {
                    put_split(center, split);
                }
            }
            for branch in found.get_mut("branches").and_then(Value::as_array_mut).into_iter().flatten() {
                set_split(split, course_control, array_of(branch.as_object_mut().unwrap(), "elements"));
            }
        }
    }
}

fn put_split(control: &mut Map<String, Value>, split: &Value) {
    if split.is_null() {
        control.remove("split");
    } else {
        control.insert("split".to_string(), split.clone());
    }
}

fn change_course(id: &str, event: &mut Map<String, Value>, split: &Value, course_controls: &[&str]) {
    let course = with_id(array_of(event, "courses"), id);
    for course_control in course_controls {
        set_split(split, course_control, array_of(course, "elements"));
    }
}

fn change_window(id: &str, event: &mut Map<String, Value>, range: Value) {
    for sheet in array_of(event, "sheets") {
        for window in array_of(sheet.as_object_mut().unwrap(), "windows") {
            if window["id"] == id {
                window["range"] = range.clone();
            }
        }
    }
}

fn controls(elements: &[CourseElement], found: &mut Vec<CourseControl>) {
    for element in elements {
        match element {
            CourseElement::Control(control) => found.push(control.clone()),
            CourseElement::Fork(_) => {}
            CourseElement::Loop(found_loop) => {
                found.push(found_loop.center.clone());
                for branch in &found_loop.branches {
                    controls(&branch.elements, found);
                }
            }
        }
    }
}

fn split_ids(event: &Event) -> HashSet<CourseControlID> {
    let mut all = Vec::new();
    for course in &event.courses {
        controls(&course.elements, &mut all);
    }
    for fork in event.forks() {
        for branch in &fork.branches {
            controls(&branch.elements, &mut all);
        }
    }
    all.into_iter().filter(|control| control.split.is_some()).map(|control| control.id).collect()
}

fn range_of(window: &str, event: &Event) -> Option<SplitRangeReference> {
    event.sheets.iter().flat_map(|sheet| &sheet.windows).find(|found| found.id == SheetWindowID::new(window)).and_then(|found| found.range.clone())
}

#[test]
fn the_version_six_sample_opens_without_splits_and_with_every_window_showing_the_whole_course() {
    let opened = sample("format-v6");
    assert_eq!(opened, swift_decoded("format-v6"));
    assert!(!opened.courses.iter().any(|course| course.has_splits()));
    assert!(opened.sheets.iter().flat_map(|sheet| &sheet.windows).all(|window| window.range.is_none()));
}

#[test]
fn the_version_seven_sample_has_both_marks_both_numberings_and_every_kind_of_range() {
    let event = version_seven();
    let course = event.course(&CourseID::new("course-m")).unwrap();
    let splits: Vec<_> = course.split_controls().into_iter().filter_map(|control| control.split).collect();
    let marks: HashSet<SplitStartMark> = splits.iter().map(|split| split.start_mark).collect();
    assert_eq!(marks, HashSet::from([SplitStartMark::Start, SplitStartMark::MapExchange]));
    let numberings: HashSet<SplitNumbering> = splits.iter().map(|split| split.numbering).collect();
    assert_eq!(numberings, HashSet::from([SplitNumbering::Continuing, SplitNumbering::Restarting]));
    let ranges: Vec<Option<SplitRangeReference>> = event
        .sheets
        .iter()
        .flat_map(|sheet| &sheet.windows)
        .filter(|window| window.course == CourseID::new("course-m"))
        .map(|window| window.range.clone())
        .collect();
    assert!(ranges.contains(&None));
    assert!(ranges.contains(&Some(SplitRangeReference::FIRST)));
    assert!(ranges.iter().any(|range| range.as_ref().is_some_and(|range| range.after.is_some())));
    assert_eq!(ProjectFormat::decode(&ProjectFormat::encode(&event).unwrap()).unwrap(), event);
}

fn course_control<'a>(course: &'a Value, id: &str) -> &'a Value {
    course["elements"].as_array().unwrap().iter().find(|element| element["control"]["id"] == id).map(|element| &element["control"]).unwrap()
}

#[test]
fn the_saved_shape_of_splits_and_ranges() {
    let raw = encoded_object(&version_seven());
    let course = raw["event"]["courses"].as_array().unwrap().iter().find(|course| course["id"] == "course-m").unwrap();
    assert_eq!(course_control(course, "cc-m-32")["split"], json!({"numbering": "continuing", "startMark": "start"}));
    assert_eq!(course_control(course, "cc-m-33")["split"], json!({"numbering": "restarting", "startMark": "mapExchange"}));
    let sheet = raw["event"]["sheets"].as_array().unwrap().iter().find(|sheet| sheet["id"] == "sheet-splits").unwrap();
    let window = |id: &str| sheet["windows"].as_array().unwrap().iter().find(|window| window["id"] == id).unwrap();
    assert!(window("window-whole").get("range").is_none());
    assert_eq!(window("window-range-first")["range"], json!({}));
    assert_eq!(window("window-range-third")["range"]["after"], json!("cc-m-33"));
}

#[test]
fn opening_drops_splits_that_cannot_stand() {
    let cases = [
        ("the first element", "cc-m-s1", "course-m", false),
        ("the last element", "cc-m-f1", "course-m", false),
        ("a top-level control of a forked course", "cc-r-31", "course-r", false),
        ("a loop centre", "cc-r-33", "course-r", false),
        ("a control in a loop branch", "cc-y1-32", "course-r", false),
        ("a middle control of a plain course", "cc-m-34", "course-m", true),
    ];
    for (name, id, course, kept) in cases {
        let event = decode_seven(|event| change_course(course, event, &continuing(), &[id]));
        assert_eq!(split_ids(&event).contains(&CourseControlID::new(id)), kept, "{name}");
    }
}

#[test]
fn opening_drops_splits_inside_fork_branches() {
    let event = decode_seven(|event| {
        let fork = array_of(event, "forks")[0].as_object_mut().unwrap();
        let branch = array_of(fork, "branches")[0].as_object_mut().unwrap();
        set_split(&continuing(), "cc-x1-32", array_of(branch, "elements"));
    });
    assert!(!split_ids(&event).contains(&CourseControlID::new("cc-x1-32")));
    assert_eq!(split_ids(&event), HashSet::from([CourseControlID::new("cc-m-32"), CourseControlID::new("cc-m-33")]));
}

#[test]
fn opening_clears_ranges_that_do_not_point_at_a_split_range() {
    let cases = [
        ("a control that is not a split", json!({"after": "cc-m-34"}), None),
        ("a control of another course", json!({"after": "cc-a-31"}), None),
        ("the first range", json!({}), Some(SplitRangeReference::FIRST)),
        ("a split", json!({"after": "cc-m-32"}), Some(SplitRangeReference { after: Some(CourseControlID::new("cc-m-32")) })),
    ];
    for (name, range, expected) in cases {
        let event = decode_seven(|event| change_window("window-range-third", event, range));
        assert_eq!(range_of("window-range-third", &event), expected, "{name}");
    }
}

#[test]
fn an_empty_range_on_a_course_without_splits_means_the_whole_course() {
    let event = decode_seven(|event| change_window("window-north", event, json!({})));
    assert_eq!(range_of("window-north", &event), None);
    assert_eq!(ProjectFormat::encode(&event).unwrap(), ProjectFormat::encode(&version_seven()).unwrap());
}

#[test]
fn ranges_are_cleared_when_their_split_was_dropped_on_opening() {
    let event = decode_seven(|event| change_course("course-m", event, &Value::Null, &["cc-m-32", "cc-m-33"]));
    assert!(event.sheets.iter().flat_map(|sheet| &sheet.windows).all(|window| window.range.is_none()));
}

#[test]
#[ignore = "reads the real projects listed in OMSTR_M6C_PROJECTS"]
fn the_subject_projects_reopen_to_the_same_event_after_saving_in_the_current_version() {
    assert_reopens_after_saving_in_the_current_version("OMSTR_M6C_PROJECTS");
}
