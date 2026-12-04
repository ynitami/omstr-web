use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use omstr_path::{Fill, Path, Point};
use omstr_text::{glyph_outline, BundledFace, FontLibrary};

const MISSING_JIS_CHARACTERS: &[char] = &[];
const OVERLAPPING_GLYPHS: &[(BundledFace, u16)] = &[
    (BundledFace::LatinRegular, 97), (BundledFace::LatinRegular, 98), (BundledFace::LatinRegular, 109), (BundledFace::LatinRegular, 229), (BundledFace::LatinRegular, 230), (BundledFace::LatinRegular, 240), (BundledFace::LatinRegular, 241), (BundledFace::LatinRegular, 246), (BundledFace::LatinRegular, 268), (BundledFace::LatinRegular, 339),
    (BundledFace::LatinBold, 97), (BundledFace::LatinBold, 98), (BundledFace::LatinBold, 109), (BundledFace::LatinBold, 229), (BundledFace::LatinBold, 230), (BundledFace::LatinBold, 240), (BundledFace::LatinBold, 241), (BundledFace::LatinBold, 245), (BundledFace::LatinBold, 246), (BundledFace::LatinBold, 268), (BundledFace::LatinBold, 310), (BundledFace::LatinBold, 311), (BundledFace::LatinBold, 339), (BundledFace::LatinBold, 340),
    (BundledFace::LatinItalic, 155), (BundledFace::LatinItalic, 159), (BundledFace::LatinItalic, 215), (BundledFace::LatinItalic, 228), (BundledFace::LatinItalic, 244), (BundledFace::LatinItalic, 249), (BundledFace::LatinItalic, 263), (BundledFace::LatinItalic, 303), (BundledFace::LatinItalic, 308),
    (BundledFace::LatinBoldItalic, 154), (BundledFace::LatinBoldItalic, 155), (BundledFace::LatinBoldItalic, 159), (BundledFace::LatinBoldItalic, 173), (BundledFace::LatinBoldItalic, 188), (BundledFace::LatinBoldItalic, 215), (BundledFace::LatinBoldItalic, 228), (BundledFace::LatinBoldItalic, 244), (BundledFace::LatinBoldItalic, 249), (BundledFace::LatinBoldItalic, 263), (BundledFace::LatinBoldItalic, 276), (BundledFace::LatinBoldItalic, 303), (BundledFace::LatinBoldItalic, 308), (BundledFace::LatinBoldItalic, 316),
];
const RANGES: [(&str, &str, usize); 3] = [("non-kanji", "非漢字", 524 + 7), ("level-1", "第 1 水準", 2965), ("level-2", "第 2 水準", 3390)];
const TWO_READINGS: [(&str, char, char); 7] = [
    ("1-29", '\u{2014}', '\u{2015}'),
    ("1-33", '\u{301C}', '\u{FF5E}'),
    ("1-34", '\u{2016}', '\u{2225}'),
    ("1-61", '\u{2212}', '\u{FF0D}'),
    ("1-81", '\u{00A2}', '\u{FFE0}'),
    ("1-82", '\u{00A3}', '\u{FFE1}'),
    ("2-44", '\u{00AC}', '\u{FFE2}'),
];

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn font_bytes(face: BundledFace) -> Vec<u8> {
    std::fs::read(repository().join("fonts").join(face.file_name())).expect("a bundled font")
}

fn full_library() -> FontLibrary {
    FontLibrary::with_japanese(font_bytes(BundledFace::JapaneseRegular), font_bytes(BundledFace::JapaneseBold)).expect("readable Japanese fonts")
}

fn jis_characters() -> BTreeMap<String, BTreeSet<char>> {
    let text = std::fs::read_to_string(repository().join("fonts/jis-x0208.txt")).expect("the JIS list");
    let mut ranges: BTreeMap<String, BTreeSet<char>> = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let columns: Vec<&str> = line.split(' ').collect();
        let code = u32::from_str_radix(columns[2].trim_start_matches("U+"), 16).expect("a code point");
        ranges.entry(columns[0].to_owned()).or_default().insert(char::from_u32(code).expect("a character"));
    }
    ranges
}

fn readme_count(label: &str) -> usize {
    let readme = std::fs::read_to_string(repository().join("fonts/README.md")).expect("fonts/README.md");
    let row = readme.lines().find(|line| line.starts_with(&format!("| {label} |"))).unwrap_or_else(|| panic!("no row {label} in fonts/README.md"));
    row.split('|').nth(2).expect("a count column").trim().parse().expect("a count")
}

#[test]
fn the_japanese_font_covers_jis_levels_one_and_two() {
    let ranges = jis_characters();
    let mut all = BTreeSet::new();
    for (range, label, count) in RANGES {
        let characters = &ranges[range];
        assert_eq!(characters.len(), count, "{range}");
        assert_eq!(readme_count(label), count, "{label} in fonts/README.md");
        all.extend(characters.iter().copied());
    }
    assert_eq!(all.len(), readme_count("和"));
    for (cell, euc_jp, cp932) in TWO_READINGS {
        assert!(ranges["non-kanji"].contains(&euc_jp) && ranges["non-kanji"].contains(&cp932), "{cell}");
    }
    let library = full_library();
    for face in [BundledFace::JapaneseRegular, BundledFace::JapaneseBold] {
        let font = library.font(face).expect("a loaded face");
        let missing: Vec<char> = all.iter().copied().filter(|c| font.glyph(*c).is_none()).collect();
        assert_eq!(missing, MISSING_JIS_CHARACTERS, "{face:?}");
    }
}

fn filled_area(path: &Path, fill: Fill) -> f64 {
    path.normalized(fill).flatten(fill.tolerance).iter().map(|line| signed_area(&line.points)).sum::<f64>().abs()
}

fn signed_area(polygon: &[Point]) -> f64 {
    let n = polygon.len();
    (0..n).map(|i| polygon[i].x * polygon[(i + 1) % n].y - polygon[(i + 1) % n].x * polygon[i].y).sum::<f64>() / 2.0
}

#[test]
fn no_bundled_glyph_has_overlapping_contours() {
    let library = full_library();
    let mut overlapping = Vec::new();
    for face in BundledFace::ALL {
        let font = library.font(face).expect("a loaded face");
        for glyph in 0..font.glyph_count() {
            let outline = glyph_outline(font, glyph, 1000.0, Point::ZERO);
            if outline.is_empty() {
                continue;
            }
            let even_odd = filled_area(&outline, Fill::EVEN_ODD.tolerance(0.01));
            let winding = filled_area(&outline, Fill::WINDING.tolerance(0.01));
            if (even_odd - winding).abs() > 1e-6 * winding.max(even_odd) {
                overlapping.push((face, glyph));
            }
        }
    }
    assert_eq!(overlapping, OVERLAPPING_GLYPHS);
}
