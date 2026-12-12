#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_model::course_layout::{LayoutItem, LayoutOwner, LayoutShape, NumberLabel};
use omstr_model::event::{Course, Event};
use omstr_model::split_ranges::SplitRangeDrawing;
use omstr_path::{AffineTransform, Rect};
use serde_json::{json, Value};

use crate::golden_shapes::{closed_loops, line_difference, line_hausdorff, number_difference, region_difference, swift_path, BOOLEAN_HAUSDORFF, PLAIN_HAUSDORFF};
use crate::mask_ideal::{departure_differences, edge_ends_off_the_neighbours, edge_ideal_differences, edge_off_its_section, SwiftDeparture, SwiftSide, EDGE_ENDS, EDGE_OFF};
use crate::mask_oracle::MaskOracle;
use crate::number_expectations::box_limits;

pub const NUMBER_PLACE: f64 = 1e-6;
pub const DASH: f64 = 0.001;

pub const COINCIDENT_BOUNDARY: SwiftDeparture = SwiftDeparture {
    limit: 6.75,
    swift_off_the_ideal: (0.06, 0.063),
    measured_on: SwiftSide::EdgeBody,
    reason: "the corridor's circle and the kept-clear band of the normal leg into it share a radius of 6 mm, so the edge runs along a neighbour's boundary and whether it is cut there is decided by rounding: Swift keeps 6.749 mm more of it, along the neighbour's ideal boundary, and its edge runs up to 0.062 mm off the section's ideal boundary; cause of the 0.062 mm not confirmed",
};

pub type EdgeException<'a> = (&'a str, &'a str, &'a str, &'a SwiftDeparture);

pub const SWIFT_EDGE_DIFFERS: &[(&str, &str, &str, &SwiftDeparture)] = &[
    ("sample", "course-m", "section-corridor", &COINCIDENT_BOUNDARY),
    ("forking/sample", "course-m", "section-corridor", &COINCIDENT_BOUNDARY),
    ("mask/4d41534b/4", "course", "section-0", &EDGE_ENDS),
    ("mask/4d41534b/22", "course", "section-1", &EDGE_ENDS),
    ("mask/4d41534b/30", "course", "section-1", &EDGE_OFF),
    ("mask/4d41534b/32", "course", "section-0", &EDGE_OFF),
    ("mask/4d41534b/36", "course", "section-0", &EDGE_OFF),
    ("mask/4d41534b/38", "course", "section-0", &EDGE_OFF),
];

pub fn numbers_of(value: &Value) -> Vec<f64> {
    value.as_array().expect("an array of numbers").iter().map(|n| n.as_f64().expect("a number")).collect()
}

pub fn rect_of(value: &Value) -> Rect {
    let n = numbers_of(value);
    Rect::new(n[0], n[1], n[2], n[3])
}

pub fn owner_json(owner: &LayoutOwner) -> Value {
    match owner {
        LayoutOwner::Control(id) => json!({"kind": "control", "courseControl": id.raw_value()}),
        LayoutOwner::Number(id) => json!({"kind": "number", "courseControl": id.raw_value()}),
        LayoutOwner::Leg { from, to } => json!({"kind": "leg", "from": from.raw_value(), "to": to.raw_value()}),
        LayoutOwner::Special(id) => json!({"kind": "special", "special": id.raw_value()}),
        LayoutOwner::CorridorEdge(id) => json!({"kind": "corridorEdge", "section": id.raw_value()}),
    }
}

pub fn box_sides(rect: Rect) -> [f64; 4] {
    [rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()]
}

pub fn number_box_off(swift: Rect, rust: Rect) -> [f64; 4] {
    let (swift, rust) = (box_sides(swift), box_sides(rust));
    [0, 1, 2, 3].map(|side| (swift[side] - rust[side]).abs())
}

pub fn box_difference(name: &str, text: &str, digit_height: f64, swift: Rect, rust: Option<Rect>) -> Option<String> {
    let Some(rust) = rust else { return Some(format!("{name}: Rust has no box")) };
    let off = number_box_off(swift, rust);
    let limits = box_limits(text, digit_height);
    off.iter()
        .zip(limits)
        .any(|(off, limit)| *off > limit)
        .then(|| format!("{name}: box {rust:?} against Swift {swift:?}, sides off {off:?} over {limits:?}"))
}

pub fn number_label<'a>(owner: &LayoutOwner, numbers: &'a [NumberLabel]) -> Option<&'a NumberLabel> {
    let LayoutOwner::Number(id) = owner else { return None };
    numbers.iter().find(|number| &number.course_control == id)
}

pub struct EdgeCheck<'a> {
    pub scene: &'a str,
    pub event: &'a Event,
    pub course: &'a Course,
    pub frame: Option<Rect>,
    pub undo: AffineTransform,
    pub drawing: Option<&'a SplitRangeDrawing>,
    pub exceptions: &'a [EdgeException<'a>],
}

pub fn edge_differences(check: &EdgeCheck, swift: &Value, rust: &[LayoutItem]) -> Vec<String> {
    let Some(frame) = check.frame else { return Vec::new() };
    if !rust.iter().any(|item| matches!(item.owner, LayoutOwner::CorridorEdge(_))) || swift.as_array().map_or(0, Vec::len) != rust.len() {
        return Vec::new();
    }
    let course = check.course;
    let oracle = MaskOracle::drawn(check.event, course, frame, check.drawing);
    let mask = course.mask.as_ref().expect("a mask");
    let mut differences = Vec::new();
    for (swift_item, item) in swift.as_array().expect("items").iter().zip(rust) {
        let (LayoutOwner::CorridorEdge(id), LayoutShape::Stroke(stroke)) = (&item.owner, &item.shape) else { continue };
        let part = id.raw_value();
        let section = mask.sections.iter().position(|s| &s.id == id).expect("the edge's section");
        let swift_edge = swift_path(&swift_item["shape"]["path"]);
        differences.extend(edge_ideal_differences(&oracle, section, part, &stroke.path.transformed(&check.undo)));
        if closed_loops(&stroke.path) != closed_loops(&swift_edge) {
            differences.push(format!("{part}: {} closed loops against Swift {}", closed_loops(&stroke.path), closed_loops(&swift_edge)));
        }
        let distance = line_hausdorff(&swift_edge, &stroke.path);
        let listed = check.exceptions.iter().find(|(n, c, p, _)| *n == check.scene && *c == course.id.raw_value() && *p == part);
        match listed {
            None if distance > BOOLEAN_HAUSDORFF => {
                differences.push(format!("corridor edge {part}: Hausdorff distance {distance} over {BOOLEAN_HAUSDORFF}"))
            }
            None => {}
            Some((_, _, _, departure)) => {
                let undone = swift_edge.transformed(&check.undo);
                let swift_off = match departure.measured_on {
                    SwiftSide::EdgeEnds => edge_ends_off_the_neighbours(&oracle, section, &undone),
                    _ => edge_off_its_section(&oracle, section, &undone),
                };
                differences.extend(departure_differences(part, departure, distance > BOOLEAN_HAUSDORFF, distance, swift_off));
            }
        }
    }
    differences
}

pub fn item_differences(label: &str, swift: &Value, rust: &LayoutItem, numbers: &[NumberLabel]) -> Vec<String> {
    let mut differences = Vec::new();
    let symbol = serde_json::to_value(rust.symbol).expect("a symbol name");
    let layer = serde_json::to_value(rust.layer).expect("a layer name");
    let owner = owner_json(&rust.owner);
    if symbol != swift["symbol"] || layer != swift["layer"] || owner != swift["owner"] {
        differences.push(format!("{label}: {symbol} {layer} {owner} against Swift {} {} {}", swift["symbol"], swift["layer"], swift["owner"]));
        return differences;
    }
    let shape = &swift["shape"];
    let from_booleans = matches!(rust.owner, LayoutOwner::CorridorEdge(_));
    match (&rust.shape, shape["kind"].as_str()) {
        (LayoutShape::Stroke(stroke), Some("stroke")) => {
            let clipped = !shape["clip"].is_null();
            if !from_booleans {
                let limit = if clipped { BOOLEAN_HAUSDORFF } else { PLAIN_HAUSDORFF };
                differences.extend(line_difference(&swift_path(&shape["path"]), &stroke.path, limit).map(|d| format!("{label}: path {d}")));
            }
            differences.extend(number_difference("width", shape["width"].as_f64().expect("a width"), stroke.width).map(|d| format!("{label}: {d}")));
            let dash = numbers_of(&shape["dash"]);
            if dash.len() != stroke.dash.len() || dash.iter().zip(&stroke.dash).any(|(a, b)| (a - b).abs() > DASH) {
                differences.push(format!("{label}: dash {:?} against Swift {dash:?}", stroke.dash));
            }
            match (&stroke.clip, clipped) {
                (None, false) => {}
                (Some(clip), true) => {
                    differences.extend(region_difference(&swift_path(&shape["clip"]), clip, BOOLEAN_HAUSDORFF).map(|d| format!("{label}: clip {d}")));
                }
                _ => differences.push(format!("{label}: clip present {} against Swift {clipped}", stroke.clip.is_some())),
            }
        }
        (LayoutShape::Fill(path), Some("fill")) => {
            if matches!(rust.owner, LayoutOwner::Number(_)) {
                match number_label(&rust.owner, numbers) {
                    Some(number) => differences.extend(box_difference(label, &number.text, number.digit_height, rect_of(&shape["boundingBox"]), path.bounding_box())),
                    None => differences.push(format!("{label}: no number label for {}", owner_json(&rust.owner))),
                }
            } else {
                let limit = if from_booleans { BOOLEAN_HAUSDORFF } else { PLAIN_HAUSDORFF };
                differences.extend(region_difference(&swift_path(&shape["path"]), path, limit).map(|d| format!("{label}: fill {d}")));
            }
        }
        (_, kind) => differences.push(format!("{label}: shape kind differs from Swift {kind:?}")),
    }
    differences
}

pub fn items_differences(label: &str, swift: &Value, rust: &[LayoutItem], numbers: &[NumberLabel]) -> Vec<String> {
    let swift = swift.as_array().expect("items");
    if swift.len() != rust.len() {
        return vec![format!("{label}: {} items against Swift {}", rust.len(), swift.len())];
    }
    swift.iter().zip(rust).enumerate().flat_map(|(k, (s, r))| item_differences(&format!("{label}[{k}]"), s, r, numbers)).collect()
}

pub fn number_differences(swift: &Value, rust: &[NumberLabel]) -> Vec<String> {
    let swift = swift.as_array().expect("numbers");
    if swift.len() != rust.len() {
        return vec![format!("{} numbers against Swift {}", rust.len(), swift.len())];
    }
    let mut differences = Vec::new();
    for (s, r) in swift.iter().zip(rust) {
        let center = numbers_of(&s["center"]);
        let same = s["courseControl"] == r.course_control.raw_value()
            && s["text"] == r.text.as_str()
            && (center[0] - r.center.x).abs() <= NUMBER_PLACE
            && (center[1] - r.center.y).abs() <= NUMBER_PLACE
            && (s["digitHeight"].as_f64().expect("a digit height") - r.digit_height).abs() <= 1e-9;
        if !same {
            differences.push(format!("number {} {:?} at {:?} against Swift {s}", r.course_control.raw_value(), r.text, r.center));
        }
    }
    differences
}
