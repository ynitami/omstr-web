pub mod version_eight;
pub mod version_five;
pub mod version_four;
pub mod version_nine;
pub mod version_ten;
pub mod version_one;
pub mod version_seven;
pub mod version_six;
pub mod version_three;
pub mod version_two;

use serde_json::{Map, Value};

use crate::project_format::ProjectObject;

pub(crate) fn as_int(value: &Value) -> Option<i64> {
    if let Some(integer) = value.as_i64() {
        return Some(integer);
    }
    if value.is_u64() {
        return None;
    }
    let float = value.as_f64()?;
    let in_range = (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&float);
    (float.fract() == 0.0 && in_range).then_some(float as i64)
}

pub(crate) fn object_at(object: &ProjectObject, key: &str) -> Map<String, Value> {
    object.get(key).and_then(Value::as_object).cloned().unwrap_or_default()
}

pub(crate) fn objects_at(object: &ProjectObject, key: &str) -> Vec<Map<String, Value>> {
    let Some(Value::Array(items)) = object.get(key) else { return Vec::new() };
    items.iter().map(|item| item.as_object().cloned()).collect::<Option<Vec<_>>>().unwrap_or_default()
}

pub(crate) fn objects_value(items: Vec<Map<String, Value>>) -> Value {
    Value::Array(items.into_iter().map(Value::Object).collect())
}

pub(crate) fn update_event(object: &mut ProjectObject, update: impl FnOnce(&mut Map<String, Value>)) {
    let mut event = object_at(object, "event");
    update(&mut event);
    object.insert("event".to_string(), Value::Object(event));
}
