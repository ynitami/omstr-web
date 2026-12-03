#[path = "support/golden_shapes.rs"]
mod golden_shapes;
#[path = "support/mask_cases.rs"]
mod mask_cases;
#[path = "support/mask_oracle.rs"]
mod mask_oracle;
#[path = "support/swift_event.rs"]
mod swift_event;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code)]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use std::collections::{BTreeSet, HashMap};

use golden_shapes::{line_difference, number_difference, outline, region_difference, swift_path, BOOLEAN_HAUSDORFF, PLAIN_HAUSDORFF};
use mask_cases::read_file;
use mask_oracle::MaskOracle;
use omstr_model::course_layout::{LayoutItem, LayoutOwner, LayoutShape, NumberLabel};
use omstr_model::event::{CourseID, Event};
use omstr_model::number_glyphs::{number_path, number_size, GLYPH_ADVANCES, GLYPH_CHARACTERS, GLYPH_INK_BOXES, GLYPH_PAIR_KERNS};
use omstr_path::{Path, Point, Rect};
use serde_json::{json, Value};
use swift_event::swift_event;

const NUMBER_PLACE: f64 = 1e-6;
const DASH: f64 = 0.001;
const IDEAL_BOUNDARY: f64 = 0.005;

const COINCIDENT_BOUNDARY: &str = "the corridor's circle and the kept-clear band of the normal leg into it share a radius of 6 mm, so the edge runs along a neighbour's boundary and whether it is cut there is decided by rounding: Swift keeps 6.7 mm more of it; not the W0b sliver or tail kind";
const EDGE_ENDS: &str = "Swift cuts the corridor edge with neighbours whose round caps and joins sit about 0.11 mm off the ideal boundary, so the edge ends move along it by up to 0.11 mm; not the W0b sliver or tail kind";

const SWIFT_EDGE_DIFFERS: &[(&str, &str, &str)] = &[
    ("sample", "course-m", COINCIDENT_BOUNDARY),
    ("forking/sample", "course-m", COINCIDENT_BOUNDARY),
    ("mask/4d41534b/4", "course", EDGE_ENDS),
    ("mask/4d41534b/22", "course", EDGE_ENDS),
    ("mask/4d41534b/30", "course", EDGE_ENDS),
    ("mask/4d41534b/32", "course", EDGE_ENDS),
    ("mask/4d41534b/36", "course", EDGE_ENDS),
    ("mask/4d41534b/38", "course", EDGE_ENDS),
];

fn layouts() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-layout/layouts.json");
    serde_json::from_slice(&std::fs::read(&path).expect("layouts.json")).expect("JSON")
}

fn glyph_widths() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/number-glyphs/widths.json");
    serde_json::from_slice(&std::fs::read(&path).expect("widths.json")).expect("JSON")
}

fn numbers_of(value: &Value) -> Vec<f64> {
    value.as_array().expect("an array of numbers").iter().map(|n| n.as_f64().expect("a number")).collect()
}

fn rect_of(value: &Value) -> Rect {
    let n = numbers_of(value);
    Rect::new(n[0], n[1], n[2], n[3])
}

fn owner_json(owner: &LayoutOwner) -> Value {
    match owner {
        LayoutOwner::Control(id) => json!({"kind": "control", "courseControl": id.raw_value()}),
        LayoutOwner::Number(id) => json!({"kind": "number", "courseControl": id.raw_value()}),
        LayoutOwner::Leg { from, to } => json!({"kind": "leg", "from": from.raw_value(), "to": to.raw_value()}),
        LayoutOwner::Special(id) => json!({"kind": "special", "special": id.raw_value()}),
        LayoutOwner::CorridorEdge(id) => json!({"kind": "corridorEdge", "section": id.raw_value()}),
    }
}

fn box_difference(name: &str, swift: Rect, rust: Option<Rect>) -> Option<String> {
    let Some(rust) = rust else { return Some(format!("{name}: Rust has no box")) };
    let pairs = [(swift.x, rust.x), (swift.y, rust.y), (swift.width, rust.width), (swift.height, rust.height)];
    pairs.iter().any(|(a, b)| (a - b).abs() > NUMBER_PLACE).then(|| format!("{name}: box {rust:?} against Swift {swift:?}"))
}

fn edge_off_the_ideal(event: &Event, course: &omstr_model::event::Course, item: &LayoutItem) -> Option<String> {
    let (LayoutOwner::CorridorEdge(id), LayoutShape::Stroke(stroke)) = (&item.owner, &item.shape) else { return None };
    let area = course.print_area.expect("a print area");
    let oracle = MaskOracle::new(event, course, Rect::new(area.min_x, area.min_y, area.width(), area.height()));
    let mask = course.mask.as_ref().expect("a mask");
    let index = mask.sections.iter().position(|section| &section.id == id).expect("the edge's section");
    let distance = outline(&stroke.path)
        .iter()
        .flat_map(|line| line.points.iter())
        .map(|p| oracle.margin(*p, &oracle.sections[index]).abs())
        .fold(0.0, f64::max);
    (distance > IDEAL_BOUNDARY).then(|| format!("Rust's corridor edge {} is {distance} off the ideal boundary", id.raw_value()))
}

fn item_differences(label: &str, swift: &Value, rust: &LayoutItem) -> Vec<String> {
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
            let limit = if from_booleans || clipped { BOOLEAN_HAUSDORFF } else { PLAIN_HAUSDORFF };
            differences.extend(line_difference(&swift_path(&shape["path"]), &stroke.path, limit).map(|d| format!("{label}: path {d}")));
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
                differences.extend(box_difference(label, rect_of(&shape["boundingBox"]), path.bounding_box()));
            } else {
                let limit = if from_booleans { BOOLEAN_HAUSDORFF } else { PLAIN_HAUSDORFF };
                differences.extend(region_difference(&swift_path(&shape["path"]), path, limit).map(|d| format!("{label}: fill {d}")));
            }
        }
        (_, kind) => differences.push(format!("{label}: shape kind differs from Swift {kind:?}")),
    }
    differences
}

fn items_differences(label: &str, swift: &Value, rust: &[LayoutItem]) -> Vec<String> {
    let swift = swift.as_array().expect("items");
    if swift.len() != rust.len() {
        return vec![format!("{label}: {} items against Swift {}", rust.len(), swift.len())];
    }
    swift.iter().zip(rust).enumerate().flat_map(|(k, (s, r))| item_differences(&format!("{label}[{k}]"), s, r)).collect()
}

fn number_differences(swift: &Value, rust: &[NumberLabel]) -> Vec<String> {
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

#[test]
fn every_swift_course_layout_matches() {
    let golden = layouts();
    let scenes = golden["scenes"].as_array().expect("scenes");
    assert_eq!(scenes.len(), 52);
    let mut mask_files: HashMap<String, Value> = HashMap::new();
    let mut failures = Vec::new();
    for scene in scenes {
        let name = scene["name"].as_str().expect("a name");
        let event: Event = if scene["event"].is_object() {
            swift_event(&scene["event"])
        } else {
            let file = scene["source"]["mask"].as_str().expect("a mask file");
            let index = scene["source"]["index"].as_u64().expect("an index") as usize;
            let cases = mask_files.entry(file.to_owned()).or_insert_with(|| read_file(file));
            swift_event(&cases["cases"][index]["event"])
        };
        let id = CourseID::new(scene["course"].as_str().expect("a course id"));
        let course = event.course(&id).expect("the scene's course");
        let label = format!("{name} {}", id.raw_value());
        let layout = match event.layout(course) {
            Ok(layout) => layout,
            Err(error) => {
                failures.push(format!("{label}: {error:?}"));
                continue;
            }
        };
        let excepted = SWIFT_EDGE_DIFFERS.iter().any(|(n, c, _)| *n == name && *c == id.raw_value());
        let mut differences = items_differences("items", &scene["items"], &layout.items);
        if excepted {
            let edges: Vec<&LayoutItem> = layout.items.iter().filter(|item| matches!(item.owner, LayoutOwner::CorridorEdge(_))).collect();
            assert!(differences.iter().any(|d| d.contains("path")), "{label} is listed as an exception but matches Swift");
            let only_edges = differences.iter().all(|d| {
                let index: usize = d.trim_start_matches("items[").split(']').next().and_then(|k| k.parse().ok()).unwrap_or(usize::MAX);
                layout.items.get(index).is_some_and(|item| matches!(item.owner, LayoutOwner::CorridorEdge(_))) && d.contains(": path ")
            });
            differences = if only_edges { Vec::new() } else { differences };
            differences.extend(edges.into_iter().filter_map(|item| edge_off_the_ideal(&event, course, item)));
        }
        differences.extend(items_differences("pickOnlyItems", &scene["pickOnlyItems"], &layout.pick_only_items));
        differences.extend(number_differences(&scene["numbers"], &layout.numbers));
        if !differences.is_empty() {
            failures.push(format!("{label}: {}", differences.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{} layouts differ:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn the_number_glyph_table_gives_the_swift_widths_and_boxes() {
    let golden = glyph_widths();
    let characters: Vec<char> =
        golden["characters"].as_array().expect("characters").iter().map(|c| c.as_str().expect("a character").chars().next().expect("one")).collect();
    assert_eq!(characters, GLYPH_CHARACTERS.to_vec());
    assert_eq!(numbers_of(&golden["advances"]), GLYPH_ADVANCES.to_vec());
    let boxes: Vec<Vec<f64>> = golden["inkBoxes"].as_array().expect("inkBoxes").iter().map(numbers_of).collect();
    assert_eq!(boxes, GLYPH_INK_BOXES.iter().map(|b| b.to_vec()).collect::<Vec<_>>());
    let pairs = golden["pairs"].as_array().expect("pairs");
    assert_eq!(pairs.len(), 121);
    for pair in pairs {
        let text: Vec<usize> =
            pair["text"].as_str().expect("a pair").chars().map(|c| GLYPH_CHARACTERS.iter().position(|k| *k == c).expect("a known character")).collect();
        let kern = pair["width"].as_f64().expect("a width") - GLYPH_ADVANCES[text[0]] - GLYPH_ADVANCES[text[1]];
        assert_eq!(GLYPH_PAIR_KERNS[text[0]][text[1]], kern, "{}", pair["text"]);
    }
    let strings = golden["strings"].as_array().expect("strings");
    let mut seen = BTreeSet::new();
    for string in strings {
        let text = string["text"].as_str().expect("a text");
        let digit_height = string["digitHeight"].as_f64().expect("a digit height");
        seen.insert(text.to_owned());
        let width = number_size(text, digit_height).width;
        assert!((width - string["width"].as_f64().expect("a width")).abs() <= NUMBER_PLACE, "{text} width {width}");
        let path: Path = number_path(text, digit_height, Point::ZERO);
        assert_eq!(box_difference(text, rect_of(&string["box"]), path.bounding_box()), None);
    }
    assert!(seen.len() > 10, "{seen:?}");
}

#[test]
fn a_character_outside_the_table_has_no_width_and_no_ink() {
    assert_eq!(number_size("?", 6.0).width, 0.0);
    assert!(number_path("?", 6.0, Point::ZERO).bounding_box().is_none());
    assert_eq!(number_size("1?2", 6.0).width, number_size("12", 6.0).width);
}
