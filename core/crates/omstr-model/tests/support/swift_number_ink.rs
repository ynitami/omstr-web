#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::rc::Rc;

use omstr_model::number_glyphs::{NumberInk, GLYPH_ADVANCES, GLYPH_CHARACTERS, GLYPH_PAIR_KERNS};
use omstr_path::{Path, Point, Rect};
use serde_json::Value;

pub struct SwiftNumberInk {
    boxes: Vec<[f64; 4]>,
}

impl SwiftNumberInk {
    pub fn from_golden() -> Rc<dyn NumberInk> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/number-glyphs/widths.json");
        let golden: Value = serde_json::from_slice(&std::fs::read(&path).expect("widths.json")).expect("JSON");
        let characters: Vec<char> = golden["characters"].as_array().expect("characters").iter().map(|c| c.as_str().expect("a character").chars().next().expect("one")).collect();
        assert_eq!(characters, GLYPH_CHARACTERS);
        let boxes = golden["inkBoxes"]
            .as_array()
            .expect("inkBoxes")
            .iter()
            .map(|b| {
                let n: Vec<f64> = b.as_array().expect("a box").iter().map(|n| n.as_f64().expect("a number")).collect();
                [n[0], n[1], n[2], n[3]]
            })
            .collect();
        Rc::new(SwiftNumberInk { boxes })
    }
}

fn glyph_index(character: char) -> usize {
    GLYPH_CHARACTERS.iter().position(|known| *known == character).unwrap_or_else(|| panic!("Swift's ink box table has no {character:?}"))
}

impl NumberInk for SwiftNumberInk {
    fn number_path(&self, text: &str, digit_height: f64, center: Point) -> Path {
        let glyphs: Vec<usize> = text.chars().map(glyph_index).collect();
        let kern = |k: usize| glyphs.get(k + 1).map_or(0.0, |next| GLYPH_PAIR_KERNS[glyphs[k]][*next]);
        let width: f64 = (0..glyphs.len()).map(|k| GLYPH_ADVANCES[glyphs[k]] + kern(k)).sum();
        let origin = Point::new(center.x - digit_height * width / 2.0, center.y - digit_height / 2.0);
        let mut path = Path::new();
        let mut position = 0.0;
        for (k, glyph) in glyphs.iter().enumerate() {
            let [x, y, box_width, box_height] = self.boxes[*glyph];
            let left = position + x + GLYPH_ADVANCES[*glyph] / 2.0;
            path.add_rect(Rect::new(origin.x + digit_height * left, origin.y + digit_height * (y + 0.5), digit_height * box_width, digit_height * box_height));
            position += GLYPH_ADVANCES[*glyph] + kern(k);
        }
        path
    }
}
