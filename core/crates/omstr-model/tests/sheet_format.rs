mod support;

use omstr_model::event::Event;
use omstr_model::sheet::{SheetAngle, SheetName, SheetWindowID, WindowShape};
use serde_json::{json, Value};
use support::*;

fn decode_sheets(sheets: Vec<Value>) -> Event {
    let mut object = encoded_object(&sample("format-v5"));
    event_of(&mut object).insert("sheets".to_string(), Value::Array(sheets));
    decode_object(&object)
}

fn window(id: &str, course: &str, rotation: f64, manual: Option<Value>) -> Value {
    let mut window = json!({"id": id, "course": course, "shape": "circle", "paperCenter": {"x": 50, "y": 60}, "rotationDegrees": rotation});
    if let Some(manual) = manual {
        window["manualFrame"] = manual;
    }
    window
}

fn rotated(id: &str, rotation: f64) -> Value {
    window(id, "course-a", rotation, None)
}

fn sheet(id: &str, name: &str, windows: Vec<Value>) -> Value {
    json!({"id": id, "name": name, "paper": {"size": "a4", "orientation": "landscape"}, "drawsTitle": true, "drawsCutLines": false, "windows": windows})
}

fn named(names: &[&str]) -> Vec<Value> {
    names.iter().enumerate().map(|(index, name)| sheet(&format!("sheet-{index}"), name, vec![])).collect()
}

#[test]
fn the_version_five_sample_opens_without_sheets() {
    let opened = sample("format-v5");
    assert!(opened.sheets.is_empty());
    assert_eq!(opened, swift_decoded("format-v5"));
}

#[test]
fn the_version_six_sample_has_every_kind_of_window() {
    let event = sample("format-v6");
    let windows: Vec<_> = event.sheets.iter().flat_map(|sheet| &sheet.windows).collect();
    assert!(windows.iter().any(|window| window.shape == WindowShape::Circle));
    assert!(windows.iter().any(|window| window.shape == WindowShape::Rectangle));
    assert!(windows.iter().any(|window| window.rotation_degrees != 0.0));
    assert!(windows.iter().any(|window| window.manual_frame.is_some()));
    assert!(event.sheets.iter().any(|sheet| sheet.title_position.is_some()));
}

#[test]
fn angles_are_kept_between_zero_and_three_hundred_sixty_without_negative_zero() {
    let event = decode_sheets(vec![sheet(
        "sheet-angles",
        "角度",
        vec![rotated("w1", -60.0), rotated("w2", 360.0), rotated("w3", -360.0), rotated("w4", 725.0)],
    )]);
    let angles: Vec<f64> = event.sheets[0].windows.iter().map(|window| window.rotation_degrees).collect();
    assert_eq!(angles, [300.0, 0.0, 0.0, 5.0]);
    assert!(angles.iter().all(|angle| !angle.is_sign_negative()));
    let written = encoded_object(&event);
    let stored = written["event"]["sheets"][0]["windows"].as_array().unwrap();
    assert!(stored.iter().all(|window| !window["rotationDegrees"].as_f64().unwrap().is_sign_negative()));
    assert!(!SheetAngle::normalized(-0.0).is_sign_negative());
}

#[test]
fn a_circle_keeps_its_height_equal_to_its_width() {
    let manual = json!({"mapCenter": {"x": 1, "y": 2}, "width": 40, "height": 70});
    let event = decode_sheets(vec![sheet("sheet-circle", "円", vec![window("w1", "course-a", 0.0, Some(manual))])]);
    assert_eq!(event.sheets[0].windows[0].manual_frame.as_ref().map(|frame| frame.height), Some(40.0));
}

#[test]
fn windows_of_missing_courses_are_dropped_on_opening() {
    let event = decode_sheets(vec![sheet(
        "sheet-gone",
        "消えたコース",
        vec![window("w1", "course-a", 0.0, None), window("w2", "course-gone", 0.0, None)],
    )]);
    let ids: Vec<&SheetWindowID> = event.sheets[0].windows.iter().map(|window| &window.id).collect();
    assert_eq!(ids, [&SheetWindowID::new("w1")]);
}

#[test]
fn duplicate_and_empty_names_are_made_distinct() {
    let event = decode_sheets(named(&["練習", "練習", "練習（2）", "", "シート 1", "Practice", "practice", "ガ", "カ\u{3099}"]));
    let names: Vec<&str> = event.sheets.iter().map(|sheet| sheet.name.as_str()).collect();
    assert_eq!(names, ["練習", "練習（2）", "練習（2）（2）", "シート 2", "シート 1", "Practice", "practice（2）", "ガ", "カ\u{3099}（2）"]);
}

#[test]
fn collision_keys_follow_the_file_name() {
    assert_eq!(SheetName::collision_key("A/B"), SheetName::collision_key("a-b"));
    assert_eq!(SheetName::collision_key("ガ"), SheetName::collision_key("カ\u{3099}"));
    assert_eq!(SheetName::file_name("1:2/3"), "1-2-3");
}

#[test]
#[ignore = "reads the real projects listed in OMSTR_M6B_PROJECTS"]
fn the_subject_projects_reopen_to_the_same_event_after_saving_in_the_current_version() {
    assert_reopens_after_saving_in_the_current_version("OMSTR_M6B_PROJECTS");
}

#[test]
fn a_sheet_name_of_only_zero_width_spaces_gets_a_default_name() {
    let event = decode_sheets(named(&["\u{200B}", "\u{200B}練習\u{200B}", " \u{200B}\n"]));
    let names: Vec<&str> = event.sheets.iter().map(|sheet| sheet.name.as_str()).collect();
    assert_eq!(names, ["シート 1", "\u{200B}練習\u{200B}", "シート 2"]);
}

#[test]
fn a_final_capital_sigma_makes_the_same_collision_key_as_swift() {
    assert!(SheetName::collision_key("ΟΔΟΣ").ends_with('σ'));
    assert_eq!(SheetName::collision_key("ΟΔΟΣ"), SheetName::collision_key("οδοσ"));
    assert_ne!(SheetName::collision_key("ΟΔΟΣ"), SheetName::collision_key("οδος"));
}
