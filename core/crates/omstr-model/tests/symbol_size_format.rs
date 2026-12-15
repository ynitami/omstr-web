mod support;

use omstr_model::event::CourseID;
use omstr_model::migrations;
use omstr_model::project_format::ProjectFormat;
use serde_json::{json, Value};
use support::*;

#[test]
fn the_frozen_version_ten_sample_opens_with_every_course_at_full_symbol_size() {
    let raw = object(&sample_bytes("format-v10"));
    assert_eq!(raw["formatVersion"].as_i64(), Some(10));
    let opened = sample("format-v10");
    assert_eq!(opened, swift_decoded("format-v10"));
    assert!(!opened.courses.is_empty());
    assert!(opened.courses.iter().all(|course| course.symbol_size_percent == 100));
}

#[test]
fn the_version_ten_to_eleven_migration_writes_one_hundred_into_every_course() {
    let Value::Object(mut object) = json!({"formatVersion": 10, "event": {"courses": [{"id": "a"}, {"id": "b", "printScale": 10000}]}}) else { unreachable!() };
    (migrations::version_ten::MIGRATION.upgrade)(&mut object).unwrap();
    let written: Vec<Option<i64>> = object["event"]["courses"].as_array().unwrap().iter().map(|course| course["symbolSizePercent"].as_i64()).collect();
    assert_eq!(written, [Some(100), Some(100)]);
}

#[test]
fn the_version_eleven_sample_shrinks_only_course_b_and_writes_back_to_the_swift_file() {
    let opened = sample("format-v11");
    assert_eq!(opened, swift_decoded("format-v11"));
    let percent = |id: &str| opened.course(&CourseID::new(id)).map(|course| course.symbol_size_percent);
    assert_eq!(percent("course-b"), Some(80));
    assert!(opened.courses.iter().filter(|course| course.id != CourseID::new("course-b")).all(|course| course.symbol_size_percent == 100));
    assert_eq!(opened.course(&CourseID::new("course-a")).map(|course| course.draws_whole_map_in_circles), Some(true));
    let written: Value = serde_json::from_slice(&ProjectFormat::encode(&opened).unwrap()).unwrap();
    assert_eq!(written["formatVersion"], json!(11));
    let swift: Value = serde_json::from_slice(&sample_bytes("format-v11")).unwrap();
    assert!(same_normalized_json(&written, &swift), "{:?}", first_difference(&written, &swift, ""));
}

#[test]
fn a_version_eleven_course_without_a_symbol_size_does_not_open() {
    let mut project = object(&sample_bytes("format-v11"));
    for course in array_of(event_of(&mut project), "courses") {
        course.as_object_mut().unwrap().remove("symbolSizePercent");
    }
    assert!(ProjectFormat::decode(&bytes(&project)).is_err());
}

#[test]
fn every_version_before_eleven_opens_at_full_symbol_size() {
    for folder in input_folders().into_iter().filter(|folder| folder != "format-v0" && folder != "format-v11") {
        let opened = sample(&folder);
        assert!(opened.courses.iter().all(|course| course.symbol_size_percent == 100), "{folder}");
    }
}
