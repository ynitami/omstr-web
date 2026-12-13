use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
use omstr_edit::press_rules::Stage;
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::course_mask::MaskEditID;
use omstr_model::event::{CourseControlID, CourseID};
use omstr_model::forking::ForkID;
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{SheetID, SheetWindowID};
use serde_json::{json, Value};

use crate::canvas::editor::stage_number;

fn target_json(target: &FindingTarget) -> Value {
    match target {
        FindingTarget::Control(id) => json!({ "kind": "control", "id": id.raw_value() }),
        FindingTarget::Leg { from, to } => json!({ "kind": "leg", "from": from.raw_value(), "to": to.raw_value() }),
        FindingTarget::Fork(id) => json!({ "kind": "fork", "id": id.raw_value() }),
        FindingTarget::RelayClass(id) => json!({ "kind": "relayClass", "id": id.raw_value() }),
        FindingTarget::MaskEdit(id) => json!({ "kind": "maskEdit", "id": id.raw_value() }),
        FindingTarget::SheetWindow(sheet, window) => json!({ "kind": "sheetWindow", "sheet": sheet.raw_value(), "window": window.as_ref().map(|id| id.raw_value()) }),
        FindingTarget::SplitRanges(course) => json!({ "kind": "splitRanges", "course": course.raw_value() }),
        FindingTarget::PrintArea(course) => json!({ "kind": "printArea", "course": course.raw_value() }),
    }
}

pub fn destination_json(destination: &FindingDestination) -> Value {
    json!({
        "stage": stage_number(destination.stage),
        "course": destination.course.as_ref().map(|course| course.raw_value()),
        "target": target_json(&destination.target),
        "location": destination.location.map(|point| [point.x, point.y]),
    })
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value[key].as_str().ok_or_else(|| format!("所見の行き先に {key} が無い"))
}

fn target_of(value: &Value) -> Result<FindingTarget, String> {
    Ok(match text(value, "kind")? {
        "control" => FindingTarget::Control(CourseControlID::new(text(value, "id")?)),
        "leg" => FindingTarget::Leg { from: CourseControlID::new(text(value, "from")?), to: CourseControlID::new(text(value, "to")?) },
        "fork" => FindingTarget::Fork(ForkID::new(text(value, "id")?)),
        "relayClass" => FindingTarget::RelayClass(CompetitionClassID::new(text(value, "id")?)),
        "maskEdit" => FindingTarget::MaskEdit(MaskEditID::new(text(value, "id")?)),
        "sheetWindow" => FindingTarget::SheetWindow(SheetID::new(text(value, "sheet")?), value["window"].as_str().map(SheetWindowID::new)),
        "splitRanges" => FindingTarget::SplitRanges(CourseID::new(text(value, "course")?)),
        "printArea" => FindingTarget::PrintArea(CourseID::new(text(value, "course")?)),
        other => return Err(format!("所見の的 {other} は無い")),
    })
}

pub fn destination_of(json: &str) -> Result<FindingDestination, String> {
    let value: Value = serde_json::from_str(json).map_err(|error| error.to_string())?;
    let stage = match value["stage"].as_u64() {
        Some(1) => Stage::Map,
        Some(2) => Stage::Course,
        Some(3) => Stage::WhiteAndSpecial,
        Some(4) => Stage::Output,
        _ => return Err("所見の行き先の段階が無い".to_string()),
    };
    let location = match value["location"].as_array().map(Vec::as_slice) {
        Some([x, y]) => Some(MapPoint::new(x.as_f64().unwrap_or_default(), y.as_f64().unwrap_or_default())),
        _ => None,
    };
    Ok(FindingDestination { stage, course: value["course"].as_str().map(CourseID::new), target: target_of(&value["target"])?, location })
}
