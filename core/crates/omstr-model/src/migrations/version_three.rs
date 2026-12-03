use serde_json::{json, Value};

use super::{objects_at, objects_value, update_event};
use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 3, upgrade };

pub fn drawn_north_lines() -> Value {
    json!({
        "extent": "whiteAreaWhenUnderlayHasNone",
        "angleDegrees": 0,
        "angleReference": "mapUp",
        "spacing": {"value": 30, "unit": "mapMillimetres"},
        "lineWidth": {"value": 0.25, "unit": "printMillimetres"},
        "color": {"red": 0, "green": 0, "blue": 0},
        "purpleSide": "belowPurple",
    })
}

fn upgrade(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    update_event(object, |event| {
        let underlays = objects_at(event, "underlays")
            .into_iter()
            .map(|mut underlay| {
                underlay.insert("northLineSymbols".to_string(), json!({"automatic": {}}));
                underlay
            })
            .collect();
        event.insert("underlays".to_string(), objects_value(underlays));
        event.insert("drawnNorthLines".to_string(), drawn_north_lines());
        event.insert("custom".to_string(), json!({"colors": [], "symbols": [], "objects": []}));
    });
    Ok(())
}
