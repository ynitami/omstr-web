#[path = "support/mask_cases.rs"]
mod mask_cases;
#[path = "support/swift_event.rs"]
mod swift_event;

use std::collections::HashMap;

use mask_cases::read_file;
use omstr_model::event::{CourseID, Event};
use omstr_model::layout_reuse::LayoutReuse;
use omstr_model::primitives::MapPoint;
use serde_json::Value;
use swift_event::swift_event;

fn golden_scenes() -> Vec<(String, Event, CourseID)> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-layout/layouts.json");
    let golden: Value = serde_json::from_slice(&std::fs::read(&path).expect("layouts.json")).expect("JSON");
    let mut mask_files: HashMap<String, Value> = HashMap::new();
    golden["scenes"]
        .as_array()
        .expect("scenes")
        .iter()
        .map(|scene| {
            let event = if scene["event"].is_object() {
                swift_event(&scene["event"])
            } else {
                let file = scene["source"]["mask"].as_str().expect("a mask file");
                let index = scene["source"]["index"].as_u64().expect("an index") as usize;
                let cases = mask_files.entry(file.to_owned()).or_insert_with(|| read_file(file));
                swift_event(&cases["cases"][index]["event"])
            };
            let name = scene["name"].as_str().expect("a name").to_owned();
            (name, event, CourseID::new(scene["course"].as_str().expect("a course id")))
        })
        .collect()
}

fn nudged(event: &Event, step: usize) -> Event {
    let mut nudged = event.clone();
    let count = nudged.controls.len();
    if count > 0 {
        let control = &mut nudged.controls[step % count];
        control.position = MapPoint::new(control.position.x + 0.7, control.position.y - 0.4);
    }
    for course in &mut nudged.courses {
        if let Some(leg) = course.legs.iter_mut().find(|leg| !leg.shape.is_empty()) {
            let segment = &mut leg.shape[0];
            segment.bend = segment.bend.map(|bend| MapPoint::new(bend.x + 0.3, bend.y + 0.5));
            segment.control1 = segment.control1.map(|point| MapPoint::new(point.x - 0.2, point.y + 0.1));
        }
    }
    nudged
}

#[test]
fn a_layout_reusing_earlier_layouts_is_exactly_a_fresh_layout_while_controls_and_bends_move() {
    let reuse = LayoutReuse::default();
    let mut differing = Vec::new();
    for (name, event, course_id) in golden_scenes() {
        let sequence = [event.clone(), nudged(&event, 0), nudged(&nudged(&event, 0), 1), event.clone()];
        for (step, event) in sequence.iter().enumerate() {
            let course = event.course(&course_id).expect("the scene's course");
            if event.layout_reusing(course, &reuse) != event.layout(course) {
                differing.push(format!("{name} {} step {step}", course_id.raw_value()));
            }
        }
    }
    assert!(differing.is_empty(), "{}", differing.join("\n"));
}
