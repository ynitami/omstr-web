use serde_json::json;

use super::update_event;
use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 2, upgrade };

fn upgrade(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    update_event(object, |event| {
        event.insert("forks".to_string(), json!([]));
        event.insert("teams".to_string(), json!([]));
        event.insert("competitors".to_string(), json!([]));
        event.insert("assignments".to_string(), json!({"teamLegs": [], "competitors": []}));
    });
    Ok(())
}
