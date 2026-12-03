use serde_json::json;

use super::update_event;
use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 5, upgrade };

fn upgrade(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    update_event(object, |event| {
        event.insert("sheets".to_string(), json!([]));
    });
    Ok(())
}
