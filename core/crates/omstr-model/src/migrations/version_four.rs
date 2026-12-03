use serde_json::{json, Value};

use super::{objects_at, objects_value, update_event};
use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 4, upgrade };

fn upgrade(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    update_event(object, |event| {
        let courses = objects_at(event, "courses")
            .into_iter()
            .map(|mut course| {
                course.insert("symbolHiding".to_string(), json!([]));
                if let Some(Value::Object(mask)) = course.get_mut("mask") {
                    mask.insert("whiteContent".to_string(), json!("white"));
                }
                course
            })
            .collect();
        event.insert("courses".to_string(), objects_value(courses));
    });
    Ok(())
}
