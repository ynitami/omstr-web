#[path = "support/swift_event.rs"]
mod swift_event;
#[path = "support/swift_text_measures.rs"]
mod swift_text_measures;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use omstr_model::sheet_title::{SheetTitle, SheetTitleLayout, TitleMeasures};
use omstr_text::{postscript_face, BundledFace, FontLibrary, TableMeasures};
use serde_json::Value;
use swift_event::swift_event;
use swift_text_measures::{swift_glyphs, swift_table, SwiftGlyph};

const PLACE: f64 = 1e-6;
const SCENES: usize = 2;
const SHEETS: [(&str, usize); 2] = [("sample", 3), ("built", 6)];
const LINES: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Compared {
    OriginX,
    Width,
    BadgeX,
    BoundsX,
    BoundsWidth,
}

const MEASURED: [(Compared, f64); 5] = [
    (Compared::OriginX, 3.471758),
    (Compared::Width, 3.63584),
    (Compared::BadgeX, 3.471758),
    (Compared::BoundsX, 3.471758),
    (Compared::BoundsWidth, 3.471758),
];

const JAPANESE_LIMIT: f64 = 6.0;

fn tolerance(compared: Compared) -> f64 {
    let measured = MEASURED.iter().find(|(what, _)| *what == compared).expect("every compared value has a measured maximum").1;
    (measured * 1.1).min(JAPANESE_LIMIT)
}

fn fixture() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/sheet-title/layouts.json");
    serde_json::from_slice(&std::fs::read(&path).expect("layouts.json")).expect("JSON")
}

fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_else(|| panic!("a number: {value}"))
}

fn postscript_name(line: &Value) -> &str {
    line["font"].as_str().expect("a font key").split('@').next().expect("a PostScript name")
}

fn swift_measures(layouts: &Value, library: &FontLibrary) -> (TableMeasures, TableMeasures) {
    let mut by_name: BTreeMap<&str, Vec<(Vec<SwiftGlyph>, f64)>> = BTreeMap::new();
    for scene in layouts["scenes"].as_array().expect("scenes") {
        for sheet in scene["sheets"].as_array().expect("sheets") {
            for line in sheet["lines"].as_array().expect("lines") {
                by_name.entry(postscript_name(line)).or_default().push((swift_glyphs(line), number(&line["fontSize"])));
            }
        }
    }
    let table = |name: &str| swift_table(&by_name[name], postscript_face(name).expect("a bundled title face"), library, None);
    (table(SheetTitle::REGULAR_FONT_NAME), table(SheetTitle::BOLD_FONT_NAME))
}

struct Differences {
    failures: RefCell<Vec<String>>,
    largest: RefCell<BTreeMap<Compared, f64>>,
}

impl Differences {
    fn new() -> Differences {
        Differences { failures: RefCell::new(Vec::new()), largest: RefCell::new(BTreeMap::new()) }
    }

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

    fn bundled(&self, label: &str, compared: Compared, swift: f64, rust: f64) {
        let difference = (swift - rust).abs();
        let mut largest = self.largest.borrow_mut();
        let entry = largest.entry(compared).or_insert(0.0);
        *entry = entry.max(difference);
        drop(largest);
        self.near(label, swift, rust, tolerance(compared));
    }

    fn check(&self, what: &str) {
        if std::env::var_os("OMSTR_PRINT_TEXT_DIFFERENCES").is_some() {
            for (compared, largest) in self.largest.borrow().iter() {
                eprintln!("{what} {compared:?} largest {largest:.6}");
            }
        }
        let failures = self.failures.borrow();
        assert!(failures.is_empty(), "{what}: {} differences\n{}", failures.len(), failures.join("\n"));
    }
}

fn compare_sheet(differences: &Differences, label: &str, swift: &Value, rust: &SheetTitleLayout, bundled: bool) {
    let lines = swift["lines"].as_array().expect("lines");
    differences.exact(&format!("{label} line count"), lines.len(), rust.lines.len());
    let place = |name: &str, compared: Compared, swift: f64, rust: f64| {
        if bundled {
            differences.bundled(name, compared, swift, rust);
        } else {
            differences.near(name, swift, rust, PLACE);
        }
    };
    for (index, (swift_line, rust_line)) in lines.iter().zip(&rust.lines).enumerate() {
        let at = format!("{label} line {index}");
        differences.exact(&format!("{at} text"), swift_line["text"].as_str().expect("text"), rust_line.text.as_str());
        differences.exact(&format!("{at} size"), number(&swift_line["fontSize"]), rust_line.font_size);
        differences.exact(&format!("{at} bold"), swift_line["bold"].as_bool().expect("bold"), rust_line.bold);
        differences.exact(&format!("{at} face"), postscript_face(postscript_name(swift_line)), Some(rust_line.face));
        differences.exact(&format!("{at} missing"), Vec::<char>::new(), rust_line.glyphs.missing.clone());
        place(&format!("{at} origin x"), Compared::OriginX, number(&swift_line["baselineOrigin"][0]), rust_line.baseline_origin.x);
        differences.near(&format!("{at} origin y"), number(&swift_line["baselineOrigin"][1]), rust_line.baseline_origin.y, PLACE);
        place(&format!("{at} width"), Compared::Width, number(&swift_line["width"]), rust_line.width);
        match (swift_line["badge"].is_null(), rust_line.badge) {
            (true, None) => {}
            (false, Some(badge)) => {
                differences.exact(&format!("{at} badge number"), swift_line["badge"]["number"].as_u64().expect("number") as usize, badge.number);
                differences.exact(&format!("{at} badge diameter"), number(&swift_line["badge"]["diameter"]), badge.diameter);
                place(&format!("{at} badge x"), Compared::BadgeX, number(&swift_line["badge"]["center"][0]), badge.center.x);
                differences.near(&format!("{at} badge y"), number(&swift_line["badge"]["center"][1]), badge.center.y, PLACE);
            }
            (swift_missing, rust_badge) => differences.exact(&format!("{at} badge"), !swift_missing, rust_badge.is_some()),
        }
        if !bundled {
            let glyphs = swift_glyphs(swift_line);
            differences.exact(&format!("{at} glyph count"), glyphs.len(), rust_line.glyphs.glyphs.len());
            for (swift_glyph, rust_glyph) in glyphs.iter().zip(&rust_line.glyphs.glyphs) {
                differences.near(&format!("{at} glyph {:?} x", swift_glyph.character), swift_glyph.x, rust_glyph.x, PLACE);
            }
        }
    }
    let bounds = &swift["bounds"];
    place(&format!("{label} bounds x"), Compared::BoundsX, number(&bounds[0]), rust.bounds.x);
    differences.near(&format!("{label} bounds y"), number(&bounds[1]), rust.bounds.y, PLACE);
    place(&format!("{label} bounds width"), Compared::BoundsWidth, number(&bounds[2]), rust.bounds.width);
    differences.near(&format!("{label} bounds height"), number(&bounds[3]), rust.bounds.height, PLACE);
}

#[test]
fn every_swift_title_layout_matches() {
    let layouts = fixture();
    let library = japanese_library();
    let (regular, bold) = swift_measures(&layouts, &library);
    let swift_tables = TitleMeasures { regular: &regular, bold: &bold };
    let with_swift_measures = Differences::new();
    let with_bundled_fonts = Differences::new();
    let scenes = layouts["scenes"].as_array().expect("scenes");
    assert_eq!(scenes.len(), SCENES);
    let mut lines = 0;
    for (scene, (name, sheet_count)) in scenes.iter().zip(SHEETS) {
        assert_eq!(scene["name"], name);
        let event = swift_event(&scene["event"]);
        let sheets = scene["sheets"].as_array().expect("sheets");
        assert_eq!(sheets.len(), sheet_count, "{name}");
        for swift in sheets {
            let index = swift["index"].as_u64().expect("index") as usize;
            let sheet = &event.sheets[index];
            assert_eq!(swift["name"].as_str(), Some(sheet.name.as_str()));
            let label = format!("{name} sheet-{index}");
            compare_sheet(&with_swift_measures, &label, swift, &SheetTitle::layout(&event, sheet, &library, &swift_tables), false);
            compare_sheet(&with_bundled_fonts, &label, swift, &SheetTitle::layout(&event, sheet, &library, &TitleMeasures::BUNDLED), true);
            lines += swift["lines"].as_array().expect("lines").len();
        }
    }
    assert_eq!(lines, LINES);
    with_swift_measures.check("Swift measures");
    with_bundled_fonts.check("bundled fonts");
}

#[test]
fn every_title_tolerance_stays_under_the_japanese_limit() {
    for (compared, measured) in MEASURED {
        assert!(measured * 1.1 <= JAPANESE_LIMIT, "{compared:?} measured {measured}");
    }
}
