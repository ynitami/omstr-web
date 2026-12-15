use omstr_model::project_format::ProjectFormat;
use omstr_wasm::check_every_course;
use serde_json::{json, Value};

fn repository(path: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn sample() -> Value {
    serde_json::from_slice(&repository("fixtures/project-format/input/format-v9/sample.omstr/project.json")).unwrap()
}

fn control(id: &str, code: &str, kind: &str, x: f64, y: f64) -> Value {
    json!({ "code": code, "description": {}, "id": id, "kind": kind, "position": { "x": x, "y": y }, "similarFeature": false })
}

fn course(id: &str, name: &str, controls: &[&str]) -> Value {
    let elements: Vec<Value> = controls.iter().enumerate().map(|(index, control)| json!({ "control": { "circleGaps": [], "controlID": control, "id": format!("{id}-{index}") } })).collect();
    json!({ "elements": elements, "id": id, "kind": "individual", "legs": [], "name": name, "omitsNorthLines": false, "printScale": 10000, "symbolHiding": [] })
}

fn two_courses(name: &str, extra: Value) -> Vec<u8> {
    let mut project = sample();
    let event = project["event"].as_object_mut().unwrap();
    event.insert("name".into(), json!(name));
    event.insert(
        "controls".into(),
        json!([control("control-s", "S1", "start", 0.0, 0.0), control("control-31", "31", "control", 40.0, -10.0), control("control-32", "32", "control", 80.0, 0.0), control("control-f", "F1", "finish", 100.0, -30.0)]),
    );
    event.insert("courses".into(), json!([course("course-a", "A", &["control-s", "control-31", "control-32", "control-f"]), course("course-b", "B", &["control-s", "control-32", "control-f"])]));
    for key in ["underlays", "forks", "sheets", "specialSymbols", "classes", "teams", "competitors"] {
        event.insert(key.into(), json!([]));
    }
    event.insert("assignments".into(), json!({ "competitors": [], "teamLegs": [] }));
    event.insert("custom".into(), json!({ "colors": [], "objects": [], "symbols": [] }));
    event.remove("referenceUnderlayID");
    for (key, value) in extra.as_object().unwrap() {
        event.insert(key.clone(), value.clone());
    }
    serde_json::to_vec(&project).unwrap()
}

fn merged_findings(checked: &Value) -> &Vec<Value> {
    checked["lists"]["every_course"].as_array().unwrap()
}

fn report(project: &[u8], japanese: bool) -> Value {
    let (regular, bold) = if japanese { (Some(repository("fonts/BIZUDGothic-Regular.ttf")), Some(repository("fonts/BIZUDGothic-Bold.ttf"))) } else { (None, None) };
    serde_json::from_str(&check_every_course(project, regular, bold).unwrap()).unwrap()
}

#[test]
fn a_control_shared_by_two_courses_is_counted_once() {
    let checked = report(&two_courses("Two", json!({})), false);
    assert_eq!(merged_findings(&checked).len(), 2);
    assert_eq!(merged_findings(&checked).iter().filter(|merged| merged["findings"][0]["severity"] == "warning").count(), 2);
    assert_eq!(
        checked["stages"],
        json!([
            { "number": 1, "warnings": 0, "complete": false },
            { "number": 2, "warnings": 2, "complete": false },
            { "number": 3, "warnings": 0, "complete": null },
            { "number": 4, "warnings": 0, "complete": true },
        ])
    );
}

#[test]
fn the_map_stage_is_done_only_with_a_georeferenced_reference_underlay() {
    let photo = sample()["event"]["underlays"][1].clone();
    let unplaced = report(&two_courses("Two", json!({ "underlays": [photo.clone()], "referenceUnderlayID": "underlay-photo", "georeferencing": { "manualPoints": [], "mode": "manual" } })), false);
    assert_eq!(unplaced["stages"][0]["complete"], false);
    let points = sample()["event"]["georeferencing"].clone();
    let placed = report(&two_courses("Two", json!({ "underlays": [photo], "referenceUnderlayID": "underlay-photo", "georeferencing": points })), false);
    assert_eq!(placed["stages"][0]["complete"], true);
}

#[test]
fn a_japanese_title_runs_off_the_paper_only_when_measured_with_the_japanese_font() {
    let sheet = json!({ "drawsCutLines": false, "drawsTitle": true, "id": "sheet-title", "name": "題", "paper": { "orientation": "landscape", "size": "a4" }, "titlePosition": { "x": 200, "y": 20 }, "windows": [{ "course": "course-a", "id": "window-a", "paperCenter": { "x": 90, "y": 105 }, "rotationDegrees": 0, "shape": "circle" }] });
    let mut project: Value = serde_json::from_slice(&two_courses("Two", json!({ "sheets": [sheet] }))).unwrap();
    let short = serde_json::to_vec(&project).unwrap();
    project["event"]["courses"][0]["name"] = json!("日本語のとても長いコースの名前は紙の右の端から外へはみ出す");
    let long = serde_json::to_vec(&project).unwrap();
    let sheet_notices = |checked: Value| checked["lists"]["sheet_notices"].as_array().unwrap().len();
    assert_eq!(sheet_notices(report(&short, true)), 0);
    assert_eq!(sheet_notices(report(&long, false)), 0);
    assert_eq!(sheet_notices(report(&long, true)), 1);
}

#[test]
fn characters_needing_the_japanese_font_are_counted_from_the_document() {
    let decoded = |name: &str| ProjectFormat::decode(&two_courses(name, json!({}))).unwrap();
    assert_eq!(omstr_wasm::CanvasSession::open(decoded("Two"), omstr_wasm::counting_ids()).characters_needing_japanese(), 0);
    assert_eq!(omstr_wasm::CanvasSession::open(decoded("日本 語"), omstr_wasm::counting_ids()).characters_needing_japanese(), 3);
}
