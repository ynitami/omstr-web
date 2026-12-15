mod support;

use omstr_model::event::CourseID;
use omstr_model::migrations;
use serde_json::{json, Value};
use support::*;

#[test]
fn the_frozen_version_nine_sample_opens_with_every_course_hiding_inside_circles_too() {
    let raw = object(&sample_bytes("format-v9"));
    assert_eq!(raw["formatVersion"].as_i64(), Some(9));
    let opened = sample("format-v9");
    assert_eq!(opened, swift_decoded("format-v9"));
    assert!(!opened.courses.is_empty());
    assert!(opened.courses.iter().all(|course| !course.draws_whole_map_in_circles));
}

#[test]
fn the_version_nine_to_ten_migration_writes_false_into_every_course() {
    let Value::Object(mut object) = json!({"formatVersion": 9, "event": {"courses": [{"id": "a"}, {"id": "b", "omitsNorthLines": true}]}}) else { unreachable!() };
    (migrations::version_nine::MIGRATION.upgrade)(&mut object).unwrap();
    let written: Vec<Option<bool>> = object["event"]["courses"].as_array().unwrap().iter().map(|course| course["drawsWholeMapInCircles"].as_bool()).collect();
    assert_eq!(written, [Some(false), Some(false)]);
}

#[test]
fn the_version_nine_to_ten_migration_keeps_an_empty_course_list_where_the_event_or_its_courses_cannot_be_read() {
    for project in [json!({"formatVersion": 9}), json!({"formatVersion": 9, "event": {"courses": [{"id": "a"}, 3]}})] {
        let Value::Object(mut object) = project else { unreachable!() };
        (migrations::version_nine::MIGRATION.upgrade)(&mut object).unwrap();
        assert_eq!(object["event"]["courses"], json!([]));
    }
}

#[test]
fn the_version_ten_sample_opens_with_course_a_drawing_the_whole_map_in_its_circles() {
    let opened = sample("format-v10");
    assert_eq!(opened, swift_decoded("format-v10"));
    let draws = |id: &str| opened.course(&CourseID::new(id)).map(|course| course.draws_whole_map_in_circles);
    assert_eq!(draws("course-a"), Some(true));
    assert_eq!(draws("course-b"), Some(false));
}

#[test]
fn every_course_writes_the_setting_even_when_it_is_off() {
    let raw = encoded_object(&current_sample());
    let courses = raw["event"]["courses"].as_array().unwrap();
    assert!(courses.iter().all(|course| course["drawsWholeMapInCircles"].is_boolean()));
    let draws = |id: &str| courses.iter().find(|course| course["id"] == id).and_then(|course| course["drawsWholeMapInCircles"].as_bool());
    assert_eq!(draws("course-a"), Some(true));
    assert_eq!(draws("course-b"), Some(false));
}

#[test]
fn a_version_ten_course_without_the_setting_is_refused() {
    let mut project = object(&sample_bytes("format-v10"));
    let courses = array_of(event_of(&mut project), "courses");
    courses[0].as_object_mut().unwrap().remove("drawsWholeMapInCircles");
    assert!(omstr_model::project_format::ProjectFormat::decode(&bytes(&project)).is_err());
}
