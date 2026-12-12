#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_model::event::{Course, Event};
use omstr_model::leg_geometry::CourseLength;
use omstr_model::project_format::ProjectFormat;
use omstr_model::variations::VariationSummary;
use serde_json::{json, Value};

pub struct Scene {
    pub name: String,
    pub event: Event,
    pub round_trips: bool,
    pub golden: Value,
}

pub fn scenes() -> Vec<Scene> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/forking/scenes.json");
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let file: Value = serde_json::from_slice(&bytes).expect("valid JSON");
    file["scenes"]
        .as_array()
        .expect("an array of scenes")
        .iter()
        .map(|golden| {
            let name = golden["name"].as_str().expect("a name").to_string();
            let event_bytes = serde_json::to_vec(&golden["event"]).expect("serializable JSON");
            let event = ProjectFormat::decode(&event_bytes).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            Scene { name, event, round_trips: golden["roundTrips"].as_bool().expect("roundTrips"), golden: golden.clone() }
        })
        .collect()
}

pub struct MeasuredSummary {
    pub record: Value,
    pub legs: Vec<MeasuredLength>,
    pub total: MeasuredLength,
}

pub struct MeasuredLength {
    pub length: CourseLength,
    pub along_path: bool,
}

pub struct MeasuredCourse {
    pub record: Value,
    pub summaries: Vec<MeasuredSummary>,
}

pub fn measured_course(event: &Event, course: &Course) -> MeasuredCourse {
    let enumeration = event.variations(course).expect("enumerable course");
    let output = event.output_variations(course).expect("enumerable course");
    let mut record = json!({
        "course": course.id.raw_value(),
        "count": enumeration.variations.len(),
        "isTruncated": enumeration.is_truncated,
        "output": {
            "enumerationWasTruncated": output.enumeration_was_truncated,
            "variations": serde_json::to_value(&output.variations).expect("encodable variations"),
        },
    });
    if enumeration.is_truncated {
        record["codes"] = enumeration.variations.iter().map(|variation| event.variation_code(course, variation)).collect();
    } else {
        record["variations"] = enumeration
            .variations
            .iter()
            .map(|variation| {
                json!({
                    "code": event.variation_code(course, variation),
                    "name": event.variation_name(course, variation),
                    "variation": serde_json::to_value(variation).expect("encodable variation"),
                })
            })
            .collect();
    }
    let summaries = output
        .variations
        .iter()
        .map(|variation| measured_summary(event, &event.summary(course, variation).expect("a summary of an output variation")))
        .collect();
    MeasuredCourse { record, summaries }
}

fn measured_summary(event: &Event, found: &VariationSummary) -> MeasuredSummary {
    let along: Vec<bool> = event
        .legs_in_order(&found.course)
        .iter()
        .map(|(from, to)| event.leg(&from.control_id, &to.control_id, &found.course.id).is_some_and(|leg| leg.measures_along_path()))
        .collect();
    assert_eq!(along.len(), found.legs.len());
    let record = json!({
        "variation": serde_json::to_value(&found.variation).expect("encodable variation"),
        "name": found.name,
        "code": found.code,
        "course": serde_json::to_value(&found.course).expect("encodable course"),
        "controlCodes": found.control_codes,
        "numbers": found.numbers,
        "legs": found.legs.iter().map(|leg| json!({"from": leg.from, "to": leg.to})).collect::<Vec<_>>(),
    });
    MeasuredSummary {
        record,
        legs: found.legs.iter().zip(&along).map(|(leg, along_path)| MeasuredLength { length: leg.length, along_path: *along_path }).collect(),
        total: MeasuredLength { length: found.length, along_path: along.iter().any(|along_path| *along_path) },
    }
}

pub fn golden_without_lengths(golden: &Value) -> Value {
    let mut stripped = golden.clone();
    stripped.as_object_mut().expect("a course record").remove("summaries");
    stripped
}

pub fn golden_summary_without_lengths(golden: &Value) -> Value {
    let mut stripped = golden.clone();
    let fields = stripped.as_object_mut().expect("a summary");
    fields.remove("length");
    for leg in fields.get_mut("legs").and_then(Value::as_array_mut).expect("legs") {
        leg.as_object_mut().expect("a leg").remove("length");
    }
    stripped
}

#[derive(Default)]
pub struct LengthComparison {
    pub exact: usize,
    pub within_tolerance: usize,
}

impl LengthComparison {
    pub fn compare(&mut self, rust: &MeasuredLength, golden: &Value, path: &str) -> Result<(), String> {
        for (key, value) in [("millimetres", rust.length.millimetres), ("metres", rust.length.metres)] {
            let expected = golden[key].as_f64().ok_or_else(|| format!("{path}/{key} is not a number"))?;
            let same = if rust.along_path {
                (value - expected).abs() <= 1e-9 * value.abs().max(expected.abs())
            } else {
                value.to_bits() == expected.to_bits()
            };
            if !same {
                return Err(format!("{path}/{key}: {value} != {expected}"));
            }
            if rust.along_path {
                self.within_tolerance += 1;
            } else {
                self.exact += 1;
            }
        }
        Ok(())
    }
}
