#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_model::event::Event;
use omstr_model::project_format::ProjectFormat;
use serde_json::Value;

pub fn swift_event(envelope: &Value) -> Event {
    let mut halved = envelope.clone();
    for section in mask_sections(&mut halved) {
        if let Some(value) = section.pointer_mut("/radius/value") {
            let diameter = value.as_f64().expect("a section radius is a number");
            *value = Value::from(diameter / 2.0);
        }
    }
    let bytes = serde_json::to_vec(&halved).expect("serializable JSON");
    ProjectFormat::decode(&bytes).unwrap_or_else(|error| panic!("a Swift event decodes: {error:?}"))
}

fn mask_sections(envelope: &mut Value) -> Vec<&mut Value> {
    let Some(courses) = envelope.pointer_mut("/event/courses").and_then(Value::as_array_mut) else { return Vec::new() };
    courses
        .iter_mut()
        .filter_map(|course| course.pointer_mut("/mask/sections").and_then(Value::as_array_mut))
        .flat_map(|sections| sections.iter_mut())
        .collect()
}
