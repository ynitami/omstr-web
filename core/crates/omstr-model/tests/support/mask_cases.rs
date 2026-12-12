#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::path::PathBuf;

use omstr_model::event::{CourseID, Event};
use omstr_path::Rect;
use serde_json::Value;

use super::swift_event::swift_event;

pub struct SwiftMaskCase {
    pub seed: u64,
    pub traits: Vec<String>,
    pub event: Event,
    pub course: CourseID,
    pub frame: Rect,
    pub record: Value,
}

impl SwiftMaskCase {
    pub fn course(&self) -> &omstr_model::event::Course {
        self.event.course(&self.course).expect("the case's course is in its event")
    }
}

pub fn mask_fixtures() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/mask")
}

pub fn read_file(name: &str) -> Value {
    let path = mask_fixtures().join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

pub fn rect(value: &Value) -> Rect {
    let numbers: Vec<f64> = value.as_array().expect("a rect is an array").iter().map(|n| n.as_f64().expect("a number")).collect();
    Rect::new(numbers[0], numbers[1], numbers[2], numbers[3])
}

pub fn case_of(record: &Value) -> SwiftMaskCase {
    SwiftMaskCase {
        seed: record["seed"].as_str().and_then(|seed| seed.parse().ok()).expect("a decimal seed"),
        traits: record["traits"].as_array().expect("traits").iter().map(|t| t.as_str().expect("a trait").to_owned()).collect(),
        event: swift_event(&record["event"]),
        course: CourseID::new(record["course"].as_str().expect("a course id")),
        frame: rect(&record["frame"]),
        record: record.clone(),
    }
}

pub fn cases(name: &str) -> Vec<SwiftMaskCase> {
    read_file(name)["cases"].as_array().expect("cases").iter().map(case_of).collect()
}

pub const RANDOM_COURSES: &str = "cases-4d41534b.json";
pub const RANDOM_EDITS: &str = "cases-4f505320.json";
pub const RANDOM_CORRIDORS: &str = "cases-c0771d0e.json";
