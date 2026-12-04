use std::collections::BTreeMap;

use omstr_path::{Path, Point};

use crate::face::{BundledFace, FontData};
use crate::library::FontLibrary;
use crate::metrics::FontMetrics;
use crate::outline::glyph_outline;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedGlyph {
    pub character: char,
    pub utf16_index: usize,
    pub face: BundledFace,
    pub glyph: u16,
    pub x: f64,
    pub advance: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineLayout {
    pub glyphs: Vec<PlacedGlyph>,
    pub width: f64,
    pub size: f64,
    pub missing: Vec<char>,
}

pub trait Measures {
    fn advance(&self, font: &FontData, glyph: u16, character: char) -> f64;
    fn kerning(&self, font: &FontData, left: (u16, char), right: (u16, char)) -> f64;
    fn metrics(&self, font: &FontData) -> FontMetrics;
}

pub struct FontMeasures;

impl Measures for FontMeasures {
    fn advance(&self, font: &FontData, glyph: u16, _character: char) -> f64 {
        font.advance(glyph)
    }

    fn kerning(&self, font: &FontData, left: (u16, char), right: (u16, char)) -> f64 {
        crate::kerning::pair(font, left.0, right.0)
    }

    fn metrics(&self, font: &FontData) -> FontMetrics {
        font.metrics()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableMeasures {
    pub advances: BTreeMap<char, f64>,
    pub kerning: BTreeMap<(char, char), f64>,
    pub metrics: Option<FontMetrics>,
}

impl Measures for TableMeasures {
    fn advance(&self, font: &FontData, glyph: u16, character: char) -> f64 {
        self.advances.get(&character).copied().unwrap_or_else(|| font.advance(glyph))
    }

    fn kerning(&self, font: &FontData, left: (u16, char), right: (u16, char)) -> f64 {
        if self.advances.contains_key(&left.1) && self.advances.contains_key(&right.1) {
            return self.kerning.get(&(left.1, right.1)).copied().unwrap_or(0.0);
        }
        FontMeasures.kerning(font, left, right)
    }

    fn metrics(&self, font: &FontData) -> FontMetrics {
        self.metrics.unwrap_or_else(|| font.metrics())
    }
}

impl FontLibrary {
    pub fn layout_line(&self, text: &str, face: BundledFace, size: f64) -> LineLayout {
        self.layout_line_with(text, face, size, &FontMeasures)
    }

    pub fn layout_line_with(&self, text: &str, face: BundledFace, size: f64, measures: &dyn Measures) -> LineLayout {
        let mut glyphs: Vec<PlacedGlyph> = Vec::new();
        let mut missing = Vec::new();
        let mut x = 0.0;
        let mut utf16_index = 0;
        for character in text.chars() {
            let index = utf16_index;
            utf16_index += character.len_utf16();
            let Some((found, glyph)) = self.glyph_for(character, face) else {
                missing.push(character);
                continue;
            };
            let font = self.font(found).expect("glyph_for only returns loaded faces");
            if let Some(previous) = glyphs.last() {
                if previous.face == found {
                    x += size * measures.kerning(font, (previous.glyph, previous.character), (glyph, character));
                }
            }
            let advance = size * measures.advance(font, glyph, character);
            glyphs.push(PlacedGlyph { character, utf16_index: index, face: found, glyph, x, advance });
            x += advance;
        }
        LineLayout { glyphs, width: x, size, missing }
    }

    pub fn metrics(&self, face: BundledFace, size: f64) -> Option<FontMetrics> {
        self.metrics_with(face, size, &FontMeasures)
    }

    pub fn metrics_with(&self, face: BundledFace, size: f64, measures: &dyn Measures) -> Option<FontMetrics> {
        self.font(face).map(|font| measures.metrics(font).scaled(size))
    }

    pub fn line_outline(&self, line: &LineLayout, origin: Point) -> Path {
        let mut path = Path::new();
        for placed in &line.glyphs {
            let font = self.font(placed.face).expect("a laid out glyph has a loaded face");
            path.add_path(&glyph_outline(font, placed.glyph, line.size, Point::new(origin.x + placed.x, origin.y)));
        }
        path
    }
}
