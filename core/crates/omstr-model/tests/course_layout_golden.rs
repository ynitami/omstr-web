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
#[path = "support/number_expectations.rs"]
mod number_expectations;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use std::collections::{BTreeSet, HashMap};

use layout_compare::{
    box_difference, edge_differences, items_differences, number_differences, numbers_of, rect_of, EdgeCheck, NUMBER_PLACE, SWIFT_EDGE_DIFFERS,
};
use mask_cases::read_file;
use omstr_model::course_layout::NumberLabel;
use omstr_model::event::{CourseID, Event};
use omstr_model::number_glyphs::{number_path, number_size, DIGIT_HEIGHT_PER_EM, GLYPH_ADVANCES, GLYPH_CHARACTERS, GLYPH_PAIR_KERNS};
use omstr_path::{AffineTransform, Path, Point, Rect};
use serde_json::Value;
use swift_event::swift_event;

fn layouts() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-layout/layouts.json");
    serde_json::from_slice(&std::fs::read(&path).expect("layouts.json")).expect("JSON")
}

fn glyph_widths() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/number-glyphs/widths.json");
    serde_json::from_slice(&std::fs::read(&path).expect("widths.json")).expect("JSON")
}

struct RoundingTie {
    scene: &'static str,
    course: &'static str,
    item: &'static str,
    control: &'static str,
    other_center: [f64; 2],
    reason: &'static str,
}

const ROUNDING_TIES: &[RoundingTie] = &[RoundingTie {
    scene: "mask/4d41534b/18",
    course: "course",
    item: "items[12]",
    control: "cc1",
    other_center: [112.3817253659586, -151.96083208907885],
    reason: "the candidates at 2.2907 rad and 5.4323 rad are both 6.4917 mm from the nearest obstacle and differ only in the last bits, so which one wins is decided by the platform's sin and cos: on macOS it is Swift's, on Linux the other one",
}];

fn is_the_other_side_of_a_tie(tie: &RoundingTie, numbers: &[NumberLabel]) -> bool {
    numbers.iter().any(|number| {
        number.course_control.raw_value() == tie.control
            && (number.center.x - tie.other_center[0]).abs() <= NUMBER_PLACE
            && (number.center.y - tie.other_center[1]).abs() <= NUMBER_PLACE
    })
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
        let mut differences = items_differences("items", &scene["items"], &layout.items, &layout.numbers);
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
        differences.extend(items_differences("pickOnlyItems", &scene["pickOnlyItems"], &layout.pick_only_items, &layout.numbers));
        differences.extend(number_differences(&scene["numbers"], &layout.numbers));
        if let Some(tie) = ROUNDING_TIES.iter().find(|tie| tie.scene == name && tie.course == id.raw_value()) {
            if is_the_other_side_of_a_tie(tie, &layout.numbers) {
                println!("{label}: {}", tie.reason);
                let item = format!("{}:", tie.item);
                let number = format!("number {} ", tie.control);
                differences.retain(|difference| !difference.starts_with(&item) && !difference.starts_with(&number));
            }
        }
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
    let boxes: Vec<Rect> = golden["inkBoxes"].as_array().expect("inkBoxes").iter().map(rect_of).collect();
    for (character, swift_box) in GLYPH_CHARACTERS.iter().zip(boxes) {
        let text = character.to_string();
        assert_eq!(box_difference(&text, &text, 1.0, swift_box, number_path(&text, 1.0, Point::ZERO).bounding_box()), None);
    }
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
        assert_eq!(box_difference(text, text, digit_height, rect_of(&string["box"]), path.bounding_box()), None);
    }
    assert!(seen.len() > 10, "{seen:?}");
}

#[test]
fn a_character_outside_the_table_takes_the_advance_and_ink_of_the_bundled_font() {
    let question_mark = 1139.0 / 2048.0 / DIGIT_HEIGHT_PER_EM * 6.0;
    assert!((number_size("?", 6.0).width - question_mark).abs() <= NUMBER_PLACE);
    assert!(number_path("?", 6.0, Point::ZERO).bounding_box().is_some());
    assert!((number_size("1?2", 6.0).width - number_size("12", 6.0).width - question_mark).abs() <= NUMBER_PLACE);
}
