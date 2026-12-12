#[path = "support/golden_shapes.rs"]
mod golden_shapes;
#[path = "support/number_expectations.rs"]
mod number_expectations;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use golden_shapes::{area, line_hausdorff, swift_path};
use number_expectations::{box_limits, expected_for_text, ExpectedDifference, NUMBER_MARGIN, SYMMETRIC_MARGIN};
use omstr_model::number_glyphs::{number_path, number_size, DIGIT_HEIGHT_PER_EM};
use omstr_path::region::subtract;
use omstr_path::{AffineTransform, Fill, Path, Point, Rect};
use serde_json::Value;

const BUNDLED_HAUSDORFF: f64 = 0.001;
const UNVERIFIED_OUTLINES: &[(&str, &str)] = &[];
const BUNDLED_CHARACTERS: [(char, &str); 17] = [
    ('0', "digit-0"),
    ('1', "digit-1"),
    ('2', "digit-2"),
    ('3', "digit-3"),
    ('4', "digit-4"),
    ('5', "digit-5"),
    ('6', "digit-6"),
    ('7', "digit-7"),
    ('8', "digit-8"),
    ('9', "digit-9"),
    ('/', "slash"),
    ('A', "upper-a"),
    ('a', "lower-a"),
    ('S', "upper-s"),
    ('-', "hyphen"),
    ('.', "period"),
    (' ', "space"),
];

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures")
}

fn svg_path(svg: &str) -> Path {
    let mut path = Path::new();
    for d in svg.split("d=\"").skip(1).map(|rest| rest.split('"').next().expect("a closing quote")) {
        let spaced: String = d.chars().map(|c| if c == ',' { ' '.to_string() } else if c.is_ascii_alphabetic() { format!(" {c} ") } else { c.to_string() }).collect();
        let mut tokens = spaced.split_whitespace();
        let point = |tokens: &mut std::str::SplitWhitespace| {
            let mut number = || tokens.next().expect("a coordinate").parse::<f64>().expect("a number");
            Point::new(number(), number())
        };
        while let Some(command) = tokens.next() {
            match command {
                "M" => path.move_to(point(&mut tokens)),
                "L" => path.line_to(point(&mut tokens)),
                "Q" => {
                    let control = point(&mut tokens);
                    path.quad_to(control, point(&mut tokens))
                }
                "Z" => path.close(),
                other => panic!("unexpected SVG command {other}"),
            };
        }
    }
    path
}

fn bundled_outline(character: char, name: &str) -> Path {
    let svg = std::fs::read_to_string(fixtures().join("number-glyphs/bundled").join(format!("{name}.svg"))).expect("a bundled outline");
    let scale = 1.0 / DIGIT_HEIGHT_PER_EM / 2048.0;
    let width = number_size(&character.to_string(), 1.0).width;
    let place = AffineTransform::scale(scale, scale).concatenating(&AffineTransform::translation(-width / 2.0, -0.5));
    svg_path(&svg).transformed(&place)
}

#[test]
fn every_bundled_number_outline_matches() {
    let mut failures = Vec::new();
    for (character, name) in BUNDLED_CHARACTERS {
        let bundled = bundled_outline(character, name);
        let rust = number_path(&character.to_string(), 1.0, Point::ZERO);
        if bundled.is_empty() || rust.is_empty() {
            if bundled.is_empty() != rust.is_empty() {
                failures.push(format!("{character:?}: ink present {} against the bundled font {}", !rust.is_empty(), !bundled.is_empty()));
            }
            continue;
        }
        let distance = line_hausdorff(&bundled, &rust);
        if distance > BUNDLED_HAUSDORFF {
            failures.push(format!("{character:?}: Hausdorff distance {distance} over {BUNDLED_HAUSDORFF}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

struct Measured {
    sides: [f64; 4],
    hausdorff: f64,
    symmetric: f64,
}

fn sides(rect: Rect) -> [f64; 4] {
    [rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()]
}

fn measure(swift: &Path, rust: &Path, swift_box: Rect) -> Measured {
    let rust_box = rust.bounding_box().expect("Rust ink");
    let (swift_sides, rust_sides) = (sides(swift_box), sides(rust_box));
    let (swift, rust) = (swift.normalized(Fill::EVEN_ODD), rust.normalized(Fill::EVEN_ODD));
    let apart = area(&subtract(&swift, &rust)) + area(&subtract(&rust, &swift));
    Measured {
        sides: [0, 1, 2, 3].map(|side| (swift_sides[side] - rust_sides[side]).abs()),
        hausdorff: line_hausdorff(&swift, &rust),
        symmetric: apart / area(&swift),
    }
}

fn over_expectation(text: &str, measured: &Measured, expected: &ExpectedDifference) -> Vec<String> {
    let mut over = Vec::new();
    let limits = box_limits(text, 1.0);
    for ((name, off), limit) in ["left", "bottom", "right", "top"].iter().zip(measured.sides).zip(limits) {
        if off > limit {
            over.push(format!("{name} side off {off} over {limit}"));
        }
    }
    if measured.hausdorff > expected.hausdorff + NUMBER_MARGIN {
        over.push(format!("Hausdorff distance {} over {}", measured.hausdorff, expected.hausdorff + NUMBER_MARGIN));
    }
    if measured.symmetric > expected.symmetric + SYMMETRIC_MARGIN {
        over.push(format!("symmetric difference {} over {}", measured.symmetric, expected.symmetric + SYMMETRIC_MARGIN));
    }
    over
}

#[test]
fn every_swift_number_outline_matches() {
    let golden: Value = serde_json::from_slice(&std::fs::read(fixtures().join("sheet-title/number-outlines.json")).expect("number-outlines.json")).expect("JSON");
    assert_eq!(golden["font"], "ArialMT");
    assert_eq!(golden["digitHeight"].as_f64(), Some(1.0));
    assert!((golden["digitHeightPerEm"].as_f64().expect("digitHeightPerEm") - DIGIT_HEIGHT_PER_EM).abs() <= 1e-12);
    let outlines = golden["outlines"].as_array().expect("outlines");
    let mut failures = Vec::new();
    let mut compared = 0;
    for outline in outlines {
        let text = outline["text"].as_str().expect("a text");
        let swift_width = outline["width"].as_f64().expect("a width");
        let rust_width = number_size(text, 1.0).width;
        if (swift_width - rust_width).abs() > 1e-6 {
            failures.push(format!("{text:?}: width {rust_width} against Swift {swift_width}"));
        }
        let rust = number_path(text, 1.0, Point::ZERO);
        let Some(swift_box) = outline["box"].as_array().map(|n| Rect::new(n[0].as_f64().unwrap(), n[1].as_f64().unwrap(), n[2].as_f64().unwrap(), n[3].as_f64().unwrap())) else {
            if !rust.is_empty() {
                failures.push(format!("{text:?}: Rust has ink where Swift has none"));
            }
            continue;
        };
        compared += 1;
        let measured = measure(&swift_path(&outline["path"]), &rust, swift_box);
        if std::env::var_os("OMSTR_PRINT_NUMBERS").is_some() {
            eprintln!("number {text:?} sides {:?} hausdorff {} symmetric {}", measured.sides, measured.hausdorff, measured.symmetric);
        }
        let over = over_expectation(text, &measured, &expected_for_text(text));
        if !over.is_empty() && !UNVERIFIED_OUTLINES.iter().any(|(t, _)| *t == text) {
            failures.push(format!("{text:?}: {}", over.join("; ")));
        }
    }
    assert_eq!(compared, outlines.len() - 1);
    assert!(UNVERIFIED_OUTLINES.len() * 10 <= compared, "{} unverified outlines of {compared}", UNVERIFIED_OUTLINES.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
