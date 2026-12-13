use serde_json::json;

use super::{objects_at, objects_value, update_event};
use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 9, upgrade };

fn upgrade(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    update_event(object, |event| {
        let courses = objects_at(event, "courses")
            .into_iter()
            .map(|mut course| {
                course.insert("drawsWholeMapInCircles".to_string(), json!(false));
                course
            })
            .collect();
        event.insert("courses".to_string(), objects_value(courses));
    });
    Ok(())
}
