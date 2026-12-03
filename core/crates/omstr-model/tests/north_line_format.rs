mod support;

use omstr_model::migrations;
use omstr_model::project_format::ProjectFormat;
use serde_json::{json, Value};
use support::*;

#[test]
fn the_version_seven_sample_opens_with_every_course_drawing_north_lines() {
    let opened = sample("format-v7");
    assert_eq!(opened, swift_decoded("format-v7"));
    assert!(!opened.courses.is_empty());
    assert!(opened.courses.iter().all(|course| !course.omits_north_lines));
}

#[test]
fn the_version_eight_sample_has_a_course_that_draws_and_a_course_that_omits() {
    let courses = current_sample().courses;
    assert!(courses.iter().any(|course| course.omits_north_lines));
    assert!(courses.iter().any(|course| !course.omits_north_lines));
}

#[test]
fn every_course_writes_its_value_even_when_it_draws() {
    let raw = encoded_object(&current_sample());
    let courses = raw["event"]["courses"].as_array().unwrap();
    assert!(courses.iter().all(|course| course["omitsNorthLines"].is_boolean()));
    let omits = |id: &str| courses.iter().find(|course| course["id"] == id).and_then(|course| course["omitsNorthLines"].as_bool());
    assert_eq!(omits("course-b"), Some(true));
    assert_eq!(omits("course-a"), Some(false));
}

#[test]
fn version_seven_to_eight_writes_false_into_every_course() {
    let Value::Object(mut object) = json!({"formatVersion": 7, "event": {"courses": [{"id": "a"}, {"id": "b"}]}}) else { unreachable!() };
    (migrations::version_seven::MIGRATION.upgrade)(&mut object).unwrap();
    let written: Vec<Option<bool>> = object["event"]["courses"].as_array().unwrap().iter().map(|course| course["omitsNorthLines"].as_bool()).collect();
    assert_eq!(written, [Some(false), Some(false)]);
}

#[test]
fn the_version_eight_sample_survives_a_round_trip() {
    let event = current_sample();
    assert_eq!(ProjectFormat::decode(&ProjectFormat::encode(&event).unwrap()).unwrap(), event);
}

#[test]
#[ignore = "reads the real projects listed in OMSTR_M6D_PROJECTS"]
fn the_subject_projects_reopen_to_the_same_event_after_saving_in_the_current_version() {
    assert_reopens_after_saving_in_the_current_version("OMSTR_M6D_PROJECTS");
}
