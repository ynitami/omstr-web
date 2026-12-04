#[path = "support/text_expectations.rs"]
mod text_expectations;
#[path = "../../omstr-model/tests/support/swift_text_measures.rs"]
mod swift_text_measures;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use omstr_ocad::OcadFile;
use omstr_symbolize::text_run::{map_text, FaceMeasures, TextRun, TextSetting};
use omstr_text::{postscript_face, BundledFace, FontLibrary, FontMeasures, Measures, Style, TableMeasures};
use serde_json::Value;
use swift_text_measures::{swift_glyphs, swift_metrics, swift_table, SwiftGlyph, SAME_ADVANCE};
use text_expectations::{ExpectedLineDifference, EXPECTED_TEXT_DIFFERENCES};

const PLACE: f64 = 1e-6;
const MAPS: [(&str, usize); 2] = [("text-points", 48), ("text-lines", 2)];
const RUNS: usize = 51;
const LINES: usize = 53;
const GLYPHS: usize = 478;
const LATIN_LIMIT: f64 = 0.5;
const JAPANESE_LIMIT: f64 = 6.0;
const LATIN_RESIDUAL_LIMIT: f64 = 0.05;
const SCENES: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Script {
    Latin,
    Japanese,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Compared {
    OriginY,
    GlyphX,
    LineWidth,
}

const MEASURED: [((Script, Compared), f64); 6] = [
    ((Script::Latin, Compared::OriginY), 0.04995388),
    ((Script::Latin, Compared::GlyphX), 3.552714e-15),
    ((Script::Latin, Compared::LineWidth), 7.105427e-15),
    ((Script::Japanese, Compared::OriginY), 0.001522732),
    ((Script::Japanese, Compared::GlyphX), 3.641609),
    ((Script::Japanese, Compared::LineWidth), 3.897387),
];

struct Unverified {
    scene: &'static str,
    script: Script,
    compared: Compared,
    difference: f64,
    reason: &'static str,
}

const UNVERIFIED: &[Unverified] = &[];

fn limit(script: Script) -> f64 {
    match script {
        Script::Latin => LATIN_LIMIT,
        Script::Japanese => JAPANESE_LIMIT,
    }
}

fn tolerance(script: Script, compared: Compared) -> f64 {
    let measured = MEASURED.iter().find(|(key, _)| *key == (script, compared)).expect("every compared value has a measured maximum").1;
    (measured * 1.1).min(limit(script))
}

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/text").join(name)
}

fn runs_fixture() -> Value {
    serde_json::from_slice(&std::fs::read(fixture_path("runs.json")).expect("runs.json")).expect("JSON")
}

fn map_file(name: &str) -> OcadFile {
    OcadFile::parse(&std::fs::read(fixture_path(&format!("{name}.ocd"))).expect("a text map")).expect("a readable text map")
}

fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_else(|| panic!("a number: {value}"))
}

fn array(value: &Value) -> &Vec<Value> {
    value.as_array().unwrap_or_else(|| panic!("an array: {value}"))
}

fn swift_objects(map: &Value) -> impl Iterator<Item = &Value> {
    array(&map["objects"]).iter()
}

fn swift_runs(object: &Value) -> impl Iterator<Item = &Value> {
    array(&object["runs"]).iter()
}

fn run_face(run: &Value) -> BundledFace {
    postscript_face(run["postScriptName"].as_str().expect("a PostScript name")).expect("a bundled face for every Swift run")
}

struct SwiftMeasures {
    tables: BTreeMap<BundledFace, TableMeasures>,
}

impl FaceMeasures for SwiftMeasures {
    fn for_face(&self, face: BundledFace) -> &dyn Measures {
        self.tables.get(&face).map_or(&FontMeasures as &dyn Measures, |table| table as &dyn Measures)
    }
}

fn swift_measures(fixture: &Value, library: &FontLibrary) -> SwiftMeasures {
    let mut lines: BTreeMap<BundledFace, Vec<(Vec<SwiftGlyph>, f64)>> = BTreeMap::new();
    let mut metrics: BTreeMap<BundledFace, omstr_text::FontMetrics> = BTreeMap::new();
    for map in array(&fixture["maps"]) {
        for object in swift_objects(map) {
            for run in swift_runs(object) {
                let face = run_face(run);
                let font = swift_metrics(&fixture["fonts"][run["font"].as_str().expect("a font key")]);
                let recorded = *metrics.entry(face).or_insert(font);
                for (a, b) in [(recorded.ascent, font.ascent), (recorded.cap_height, font.cap_height)] {
                    assert!((a - b).abs() <= SAME_ADVANCE, "{face:?} metrics differ between sizes");
                }
                for line in array(&run["lines"]) {
                    lines.entry(face).or_default().push((swift_glyphs(line), number(&run["sizeMm"])));
                }
            }
        }
    }
    let tables = lines.iter().map(|(face, lines)| (*face, swift_table(lines, *face, library, Some(metrics[face])))).collect();
    SwiftMeasures { tables }
}

fn script_of(run: &Value) -> Script {
    if run["familyName"] == "Arial" {
        Script::Latin
    } else {
        Script::Japanese
    }
}

fn face_name(style: Style) -> &'static str {
    match (style.bold, style.italic) {
        (false, false) => "Regular",
        (true, false) => "Bold",
        (false, true) => "Italic",
        (true, true) => "BoldItalic",
    }
}

fn expected_origin_y(run: &Value, swift_object: &Value) -> f64 {
    let style = Style { bold: run["bold"].as_bool().expect("bold"), italic: run["italic"].as_bool().expect("italic") };
    let metrics = EXPECTED_TEXT_DIFFERENCES.metrics.iter().find(|m| m.face == face_name(style)).expect("expected metrics for the face");
    let size = number(&run["sizeMm"]);
    let alignment = swift_object["textSymbol"]["alignment"].as_i64().expect("alignment");
    let formatted = swift_object["objectType"] == 5 && array(&swift_object["coordinates"]).len() >= 4;
    if swift_object["textSymbol"]["kind"] == "lineText" {
        0.0
    } else if formatted || (8..=10).contains(&alignment) {
        -metrics.ascent * size
    } else if (4..=6).contains(&alignment) {
        -metrics.cap_height / 2.0 * size
    } else {
        0.0
    }
}

fn expected_line(run: &Value, text: &str) -> &'static ExpectedLineDifference {
    let style = Style { bold: run["bold"].as_bool().expect("bold"), italic: run["italic"].as_bool().expect("italic") };
    EXPECTED_TEXT_DIFFERENCES
        .lines
        .iter()
        .find(|line| line.face == face_name(style) && line.text == text)
        .unwrap_or_else(|| panic!("an expected difference for {text:?}"))
}

#[derive(Default)]
struct Differences {
    failures: RefCell<Vec<String>>,
    largest: RefCell<BTreeMap<(Script, Compared), f64>>,
    largest_residual: RefCell<BTreeMap<Compared, f64>>,
}

impl Differences {
    fn exact<T: PartialEq + std::fmt::Debug>(&self, label: &str, swift: T, rust: T) {
        if swift != rust {
            self.failures.borrow_mut().push(format!("{label}: Swift {swift:?}, Rust {rust:?}"));
        }
    }

    fn near(&self, label: &str, swift: f64, rust: f64, tolerance: f64) {
        if (swift - rust).abs() > tolerance {
            self.failures.borrow_mut().push(format!("{label}: Swift {swift}, Rust {rust}, difference {:.3e} over {tolerance:.3e}", (swift - rust).abs()));
        }
    }

    fn bundled(&self, label: &str, script: Script, compared: Compared, swift: f64, rust: f64, expected: f64) {
        let difference = (swift - rust).abs();
        {
            let mut largest = self.largest.borrow_mut();
            let entry = largest.entry((script, compared)).or_insert(0.0);
            *entry = entry.max(difference);
        }
        if UNVERIFIED.iter().any(|row| label.starts_with(row.scene) && row.script == script && row.compared == compared) {
            return;
        }
        self.near(label, swift, rust, tolerance(script, compared));
        if script == Script::Latin {
            let residual = ((swift - rust) - expected).abs();
            let mut largest = self.largest_residual.borrow_mut();
            let entry = largest.entry(compared).or_insert(0.0);
            *entry = entry.max(residual);
            if residual > LATIN_RESIDUAL_LIMIT {
                self.failures.borrow_mut().push(format!("{label}: Latin residual {residual:.4} after the expected {expected:.4} is over {LATIN_RESIDUAL_LIMIT}"));
            }
        }
    }

    fn check(&self, what: &str) {
        if std::env::var_os("OMSTR_PRINT_TEXT_DIFFERENCES").is_some() {
            for ((script, compared), largest) in self.largest.borrow().iter() {
                eprintln!("{what} {script:?} {compared:?} largest {largest:.6e}");
            }
            for (compared, largest) in self.largest_residual.borrow().iter() {
                eprintln!("{what} Latin {compared:?} largest residual {largest:.6e}");
            }
        }
        let failures = self.failures.borrow();
        assert!(failures.is_empty(), "{what}: {} differences\n{}", failures.len(), failures.join("\n"));
    }
}

struct Paths {
    library: FontLibrary,
    swift: SwiftMeasures,
    fixture: Value,
}

impl Paths {
    fn new() -> Paths {
        let library = japanese_library();
        let fixture = runs_fixture();
        let swift = swift_measures(&fixture, &library);
        Paths { library, swift, fixture }
    }

    fn each(&self, mut compare: impl FnMut(&Differences, &TextSetting, bool)) {
        let with_swift = Differences::default();
        compare(&with_swift, &TextSetting { library: &self.library, measures: &self.swift }, false);
        with_swift.check("Swift measures");
        let with_bundled = Differences::default();
        compare(&with_bundled, &TextSetting::bundled(&self.library), true);
        with_bundled.check("bundled fonts");
    }
}

fn paired<'a>(swift_object: &'a Value, rust_runs: &'a [TextRun], differences: &Differences, label: &str) -> Vec<(&'a Value, &'a TextRun)> {
    let swift: Vec<&Value> = swift_runs(swift_object).collect();
    differences.exact(&format!("{label} run count"), swift.len(), rust_runs.len());
    swift
        .into_iter()
        .filter_map(|run| {
            let color = run["color"].as_i64().expect("color");
            let outline = number(&run["outlineWidth"]);
            let found = rust_runs.iter().find(|rust| rust.color == color && (rust.outline_width - outline).abs() <= 1e-9);
            if found.is_none() {
                differences.exact(&format!("{label} run of color {color} outline {outline}"), true, false);
            }
            found.map(|rust| (run, rust))
        })
        .collect()
}

fn each_object(fixture: &Value, setting: &TextSetting, differences: &Differences, mut compare: impl FnMut(&str, &Value, &[TextRun])) -> usize {
    let maps = array(&fixture["maps"]);
    assert_eq!(maps.len(), MAPS.len());
    let mut runs = 0;
    for (swift_map, (name, objects)) in maps.iter().zip(MAPS) {
        assert_eq!(swift_map["name"], name);
        let rust = map_text(&map_file(name), setting);
        let swift: Vec<&Value> = swift_objects(swift_map).collect();
        assert_eq!(swift.len(), objects, "{name}");
        assert_eq!(rust.objects.len(), objects, "{name}");
        let notes: BTreeMap<String, i64> = swift_map["notes"].as_object().expect("notes").iter().map(|(k, v)| (k.clone(), v.as_i64().expect("count"))).collect();
        differences.exact(&format!("{name} notes"), notes, rust.notes.clone());
        let substitutions: BTreeMap<String, String> =
            swift_map["substitutedFonts"].as_object().expect("substitutions").iter().map(|(k, v)| (k.clone(), v.as_str().expect("name").to_owned())).collect();
        differences.exact(&format!("{name} substitutions"), substitutions, rust.substitutions.clone());
        for (swift_object, rust_object) in swift.iter().zip(&rust.objects) {
            let label = format!("{name} object {}", swift_object["index"]);
            differences.exact(&format!("{label} index"), swift_object["index"].as_u64().expect("index") as usize, rust_object.index);
            differences.exact(&format!("{label} symbol"), swift_object["symbol"].as_i64().expect("symbol"), rust_object.symbol);
            runs += rust_object.runs.len();
            compare(&label, swift_object, &rust_object.runs);
        }
    }
    runs
}

#[test]
fn every_swift_text_run_matches() {
    let paths = Paths::new();
    paths.each(|differences, setting, bundled| {
        let runs = each_object(&paths.fixture, setting, differences, |label, swift_object, rust_runs| {
            for (swift, rust) in paired(swift_object, rust_runs, differences, label) {
                let at = format!("{label} color {}", rust.color);
                let lines: Vec<&str> = array(&swift["lines"]).iter().map(|line| line["text"].as_str().expect("text")).collect();
                differences.exact(&format!("{at} lines"), lines, rust.lines.iter().map(String::as_str).collect());
                differences.exact(&format!("{at} family"), swift["familyName"].as_str().expect("family"), rust.family());
                differences.near(&format!("{at} size"), number(&swift["sizeMm"]), rust.font.size, PLACE);
                differences.exact(&format!("{at} bold"), swift["bold"].as_bool().expect("bold"), rust.style().bold);
                differences.exact(&format!("{at} italic"), swift["italic"].as_bool().expect("italic"), rust.style().italic);
                differences.exact(&format!("{at} face"), run_face(swift), rust.font.face);
                differences.near(&format!("{at} anchor x"), number(&swift["anchor"][0]), rust.anchor.x, PLACE);
                differences.near(&format!("{at} anchor y"), number(&swift["anchor"][1]), rust.anchor.y, PLACE);
                differences.near(&format!("{at} angle"), number(&swift["angleDegrees"]), rust.angle_degrees, PLACE);
                differences.exact(&format!("{at} alignment"), swift["horizontalAlignment"].as_i64().expect("alignment"), rust.horizontal_alignment);
                differences.near(&format!("{at} origin x"), number(&swift["origin"][0]), rust.origin.x, PLACE);
                if bundled {
                    let expected = expected_origin_y(swift, swift_object);
                    differences.bundled(&format!("{at} origin y"), script_of(swift), Compared::OriginY, number(&swift["origin"][1]), rust.origin.y, expected);
                } else {
                    differences.near(&format!("{at} origin y"), number(&swift["origin"][1]), rust.origin.y, PLACE);
                }
                differences.near(&format!("{at} line spacing"), number(&swift["lineSpacing"]), rust.line_spacing, PLACE);
                differences.near(&format!("{at} outline width"), number(&swift["outlineWidth"]), rust.outline_width, PLACE);
            }
        });
        assert_eq!(runs, RUNS);
    });
}

#[test]
fn every_swift_glyph_position_is_within_tolerance() {
    let paths = Paths::new();
    paths.each(|differences, setting, bundled| {
        let mut lines = 0;
        let mut glyphs = 0;
        each_object(&paths.fixture, setting, differences, |label, swift_object, rust_runs| {
            for (swift, rust) in paired(swift_object, rust_runs, differences, label) {
                let script = script_of(swift);
                for (index, (swift_line, rust_line)) in array(&swift["lines"]).iter().zip(rust.layout_lines(setting)).enumerate() {
                    let at = format!("{label} color {} line {index}", rust.color);
                    lines += 1;
                    let text = swift_line["text"].as_str().expect("text");
                    differences.exact(&format!("{at} missing"), Vec::<char>::new(), rust_line.missing.clone());
                    let swift_glyphs = swift_glyphs(swift_line);
                    differences.exact(&format!("{at} glyph count"), swift_glyphs.len(), rust_line.glyphs.len());
                    let expected = (bundled && script == Script::Latin).then(|| expected_line(swift, text));
                    let size = rust.font.size;
                    for (position, (swift_glyph, rust_glyph)) in swift_glyphs.iter().zip(&rust_line.glyphs).enumerate() {
                        glyphs += 1;
                        differences.exact(&format!("{at} glyph {position} character"), swift_glyph.character, rust_glyph.character);
                        let name = format!("{at} glyph {position} {:?} x", swift_glyph.character);
                        if bundled {
                            let expected = expected.map_or(0.0, |line| line.glyph_x[position] * size);
                            differences.bundled(&name, script, Compared::GlyphX, swift_glyph.x, rust_glyph.x, expected);
                        } else {
                            differences.near(&name, swift_glyph.x, rust_glyph.x, PLACE);
                        }
                    }
                    let name = format!("{at} width");
                    if bundled {
                        differences.bundled(&name, script, Compared::LineWidth, number(&swift_line["width"]), rust_line.width, expected.map_or(0.0, |line| line.width * size));
                    } else {
                        differences.near(&name, number(&swift_line["width"]), rust_line.width, PLACE);
                    }
                }
            }
        });
        assert_eq!(lines, LINES);
        assert_eq!(glyphs, GLYPHS);
    });
}

#[test]
fn unverified_rows_are_bundled_font_differences_within_the_limits() {
    assert!(UNVERIFIED.len() * 10 <= SCENES, "{} unverified rows for {SCENES} scenes", UNVERIFIED.len());
    for row in UNVERIFIED {
        assert!(row.difference <= limit(row.script), "{}: {}", row.scene, row.difference);
        assert!(!row.reason.is_empty(), "{}", row.scene);
    }
    for ((script, compared), measured) in MEASURED {
        assert!(measured <= limit(script), "{script:?} {compared:?} measured {measured}");
    }
}
