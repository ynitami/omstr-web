#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::collections::BTreeSet;
use std::path::PathBuf;

use omstr_model::event::Event;
use omstr_model::primitives::AffineTransform2D;
use omstr_model::project_format::ProjectFormat;
use omstr_ocad::{OcadFile, OcadObjectStatus};
use omstr_rules::{FeatureOrigin, FeatureShape, FindingSubject, MapFeature, RuleFinding, UnderlayFeatures};
use serde_json::{json, Value};

pub fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/rules").join(name)
}

pub fn fixture(name: &str) -> Value {
    let text = std::fs::read_to_string(fixture_path(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"))
}

pub fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_else(|| panic!("a number: {value}"))
}

pub fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_else(|| panic!("a string: {value}"))
}

pub fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_else(|| panic!("an array: {value}"))
}

pub fn transform(value: &Value) -> AffineTransform2D {
    AffineTransform2D {
        a: number(&value["a"]),
        b: number(&value["b"]),
        c: number(&value["c"]),
        d: number(&value["d"]),
        tx: number(&value["tx"]),
        ty: number(&value["ty"]),
    }
}

pub fn status(name: &str) -> OcadObjectStatus {
    match name {
        "deleted" => OcadObjectStatus::Deleted,
        "normal" => OcadObjectStatus::Normal,
        "hidden" => OcadObjectStatus::Hidden,
        "deletedForUndo" => OcadObjectStatus::DeletedForUndo,
        other => panic!("unknown status {other}"),
    }
}

pub fn map_features(entry: &Value) -> Vec<MapFeature> {
    let bytes = std::fs::read(fixture_path(text(&entry["file"]))).expect("the synthetic map is in the fixtures");
    let mut file = OcadFile::parse(&bytes).expect("the synthetic map parses");
    for change in list(&entry["statusChanges"]) {
        let index = change["index"].as_u64().expect("an index") as usize;
        file.objects[index].status = status(text(&change["status"]));
    }
    let isom: BTreeSet<i64> = list(&entry["isomNumbers"]).iter().map(|n| n.as_i64().expect("an ISOM number")).collect();
    UnderlayFeatures::extract(&file, &isom, &transform(&entry["toReference"]))
}

pub fn scene_event(scene: &Value) -> Event {
    let bytes = serde_json::to_vec(&scene["event"]).expect("serializable JSON");
    ProjectFormat::decode(&bytes).unwrap_or_else(|error| panic!("{}: the event decodes: {error:?}", scene["name"]))
}

pub fn origin_value(origin: &FeatureOrigin) -> Value {
    match origin {
        FeatureOrigin::Underlay { isom, symbol } => json!({"underlay": {"isom": isom, "symbol": symbol}}),
        FeatureOrigin::Special { id, code } => json!({"special": {"id": id.raw_value(), "code": code}}),
    }
}

pub fn subject_value(subject: &FindingSubject) -> Value {
    match subject {
        FindingSubject::Leg { from, to, feature, kind } => {
            json!({"leg": {"from": from.raw_value(), "to": to.raw_value(), "feature": origin_value(feature), "kind": kind.name()}})
        }
        FindingSubject::Control(id) => json!({"control": id.raw_value()}),
        FindingSubject::RelayClass(id) => json!({"relayClass": id.raw_value()}),
        FindingSubject::Fork(id) => json!({"fork": id.raw_value()}),
    }
}

pub fn finding_value(finding: &RuleFinding) -> Value {
    json!({
        "ruleID": finding.rule_id,
        "severity": finding.severity.name(),
        "course": finding.course.raw_value(),
        "subject": subject_value(&finding.subject),
        "location": {"x": finding.location.x, "y": finding.location.y},
        "message": finding.message,
    })
}

pub fn feature_kind(feature: &MapFeature) -> &'static str {
    match feature.shape {
        FeatureShape::Line(_) => "line",
        FeatureShape::Area { .. } => "area",
    }
}

pub fn feature_rings(feature: &MapFeature) -> Vec<Vec<omstr_path::Point>> {
    match &feature.shape {
        FeatureShape::Line(line) => vec![line.points.clone()],
        FeatureShape::Area { rings } => rings.iter().map(|ring| ring.points.clone()).collect(),
    }
}

pub fn same_json(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same_json(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(key, p)| y.get(key).is_some_and(|q| same_json(p, q))),
        _ => a == b,
    }
}
