#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::collections::BTreeMap;

use omstr_text::{BundledFace, FontLibrary, FontMetrics, TableMeasures};
use serde_json::Value;

pub const SAME_ADVANCE: f64 = 1e-9;

#[derive(Clone, Debug, PartialEq)]
pub struct SwiftGlyph {
    pub character: char,
    pub x: f64,
    pub advance: f64,
}

pub fn swift_glyphs(line: &Value) -> Vec<SwiftGlyph> {
    let text = line["text"].as_str().expect("a line has text");
    let mut by_index: BTreeMap<usize, char> = BTreeMap::new();
    let mut index = 0;
    for character in text.chars() {
        by_index.insert(index, character);
        index += character.len_utf16();
    }
    let glyphs: Vec<SwiftGlyph> = line["runs"]
        .as_array()
        .expect("runs")
        .iter()
        .flat_map(|run| run["glyphs"].as_array().expect("glyphs").iter())
        .map(|glyph| {
            let string_index = glyph["stringIndex"].as_u64().expect("a string index") as usize;
            SwiftGlyph {
                character: by_index[&string_index],
                x: glyph["position"][0].as_f64().expect("x"),
                advance: glyph["advance"][0].as_f64().expect("advance"),
            }
        })
        .collect();
    assert_eq!(glyphs.iter().map(|glyph| glyph.character).collect::<String>(), text, "one Swift glyph per character, in order");
    glyphs
}

pub fn swift_metrics(font: &Value) -> FontMetrics {
    let size = font["size"].as_f64().expect("size");
    let em = |key: &str| font[key].as_f64().unwrap_or_else(|| panic!("{key}")) / size;
    FontMetrics { ascent: em("ascent"), descent: em("descent"), leading: em("leading"), cap_height: em("capHeight"), x_height: em("xHeight") }
}

pub fn swift_table(lines: &[(Vec<SwiftGlyph>, f64)], face: BundledFace, library: &FontLibrary, metrics: Option<FontMetrics>) -> TableMeasures {
    let glyph_face = |character: char| library.glyph_for(character, face).map(|(found, _)| found);
    let kerned = |left: char, right: char| glyph_face(left).is_some() && glyph_face(left) == glyph_face(right);
    let mut advances: BTreeMap<char, f64> = BTreeMap::new();
    for (glyphs, size) in lines {
        for (index, glyph) in glyphs.iter().enumerate() {
            let unkerned = glyphs.get(index + 1).is_none_or(|next| !kerned(glyph.character, next.character));
            if unkerned {
                agree(&mut advances, glyph.character, glyph.advance / size, "an advance with no kerning after it");
            }
        }
    }
    for (glyphs, size) in lines {
        for glyph in glyphs {
            advances.entry(glyph.character).or_insert(glyph.advance / size);
        }
    }
    let mut kerning: BTreeMap<(char, char), f64> = BTreeMap::new();
    for (glyphs, size) in lines {
        for pair in glyphs.windows(2) {
            if kerned(pair[0].character, pair[1].character) {
                let kern = pair[0].advance / size - advances[&pair[0].character];
                agree(&mut kerning, (pair[0].character, pair[1].character), kern, "a kerning pair");
            }
        }
    }
    TableMeasures { advances, kerning, metrics }
}

fn agree<K: Ord + Copy + std::fmt::Debug>(table: &mut BTreeMap<K, f64>, key: K, value: f64, what: &str) {
    let recorded = *table.entry(key).or_insert(value);
    assert!((recorded - value).abs() <= SAME_ADVANCE, "{what} {key:?}: {recorded} and {value}");
}
