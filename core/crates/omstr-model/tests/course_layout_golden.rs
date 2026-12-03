#[path = "support/golden_shapes.rs"]
mod golden_shapes;
#[path = "support/mask_cases.rs"]
mod mask_cases;
#[path = "support/mask_ideal.rs"]
mod mask_ideal;
#[path = "support/mask_oracle.rs"]
mod mask_oracle;
#[path = "support/swift_event.rs"]
mod swift_event;
#[path = "support/layout_compare.rs"]
mod layout_compare;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code)]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use std::collections::{BTreeSet, HashMap};

use layout_compare::{
    box_difference, edge_differences, items_differences, number_differences, numbers_of, rect_of, EdgeCheck, COINCIDENT_BOUNDARY, NUMBER_PLACE,
};
use mask_cases::read_file;
use mask_ideal::{SwiftDeparture, EDGE_ENDS, EDGE_OFF};
use omstr_model::event::{CourseID, Event};
use omstr_model::number_glyphs::{number_path, number_size, GLYPH_ADVANCES, GLYPH_CHARACTERS, GLYPH_INK_BOXES, GLYPH_PAIR_KERNS};
use omstr_path::{AffineTransform, Path, Point, Rect};
use serde_json::Value;
use swift_event::swift_event;

const SWIFT_EDGE_DIFFERS: &[(&str, &str, &str, &SwiftDeparture)] = &[
    ("sample", "course-m", "section-corridor", &COINCIDENT_BOUNDARY),
    ("forking/sample", "course-m", "section-corridor", &COINCIDENT_BOUNDARY),
    ("mask/4d41534b/4", "course", "section-0", &EDGE_ENDS),
    ("mask/4d41534b/22", "course", "section-1", &EDGE_ENDS),
    ("mask/4d41534b/30", "course", "section-1", &EDGE_OFF),
    ("mask/4d41534b/32", "course", "section-0", &EDGE_OFF),
    ("mask/4d41534b/36", "course", "section-0", &EDGE_OFF),
    ("mask/4d41534b/38", "course", "section-0", &EDGE_OFF),
];

fn layouts() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-layout/layouts.json");
    serde_json::from_slice(&std::fs::read(&path).expect("layouts.json")).expect("JSON")
}

fn glyph_widths() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/number-glyphs/widths.json");
    serde_json::from_slice(&std::fs::read(&path).expect("widths.json")).expect("JSON")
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
        let mut differences = items_differences("items", &scene["items"], &layout.items);
        let check = EdgeCheck {
            scene: name,
            event: &event,
            course,
            frame: course.print_area.map(|area| Rect::new(area.min_x, area.min_y, area.width(), area.height())),
            undo: AffineTransform::IDENTITY,
            drawing: None,
            exceptions: SWIFT_EDGE_DIFFERS,
        };
        differences.extend(edge_differences(&check, &scene["items"], &layout.items));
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
