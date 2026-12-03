use serde_json::{json, Value};

use super::{as_int, object_at, objects_at, objects_value};
use crate::event::RuleSetReference;
use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 1, upgrade };

fn upgrade(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    let mut event = object_at(object, "event");
    let crossing = RuleSetReference::crossing_only();
    let rule_set = object_at(&event, "ruleSet");
    let is_crossing = rule_set.get("id").and_then(Value::as_str) == Some(crossing.id.as_str())
        && rule_set.get("version").and_then(as_int) == Some(crossing.version);
    if event.get("ruleSet").is_some_and(Value::is_object) && is_crossing {
        let replacement = RuleSetReference::course_checks_version_one();
        event.insert("ruleSet".to_string(), json!({"id": replacement.id, "version": replacement.version}));
    }
    event.insert("georeferencing".to_string(), json!({"mode": "automatic", "manualPoints": []}));
    event.insert("classes".to_string(), json!([]));
    let mut controls = Vec::new();
    for mut control in objects_at(&event, "controls") {
        if let Some(Value::Array(legacy)) = control.get("description") {
            if !legacy.is_empty() {
                let control_code = control.get("code").and_then(Value::as_str).unwrap_or("").to_string();
                return Err(ProjectFormatError::UnconvertibleDescription { control_code });
            }
        }
        control.insert("description".to_string(), json!({}));
        controls.push(control);
    }
    event.insert("controls".to_string(), objects_value(controls));
    object.insert("event".to_string(), Value::Object(event));
    Ok(())
}
