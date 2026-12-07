use std::collections::{BTreeSet, HashMap, HashSet};

use omstr_edit::swift_text::canonical;
use omstr_model::event::{PurpleBlend, Underlay, UnderlayID, UnderlayKind};
use omstr_model::north_lines::RGBColor;
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, MapSymbolShape};
use omstr_ocad::{OcadFile, OcadSymbolKind};
use omstr_path::Rect;
use omstr_symbolize::color::naive_rgb;

use crate::north_line_detector::NorthLineDetector;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineSymbolEntry {
    pub number: i64,
    pub code: String,
    pub description: String,
    pub is_hidden: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoadedUnderlay {
    pub id: UnderlayID,
    pub kind: UnderlayKind,
    pub generation: u64,
    pub reference_bounds: Rect,
    pub color_table_count: i64,
    pub purple_blend: PurpleBlend,
    pub lower_purple_position: Option<i64>,
    pub symbols: Vec<MapSymbolEntry>,
    pub line_symbols: Vec<LineSymbolEntry>,
    pub detected_north_lines: BTreeSet<i64>,
}

impl LoadedUnderlay {
    pub fn raster(underlay: &Underlay, reference_bounds: Rect, generation: u64) -> LoadedUnderlay {
        LoadedUnderlay {
            id: underlay.id.clone(),
            kind: underlay.kind,
            generation,
            reference_bounds,
            color_table_count: 0,
            purple_blend: underlay.purple_blend,
            lower_purple_position: underlay.lower_purple_position,
            symbols: Vec::new(),
            line_symbols: Vec::new(),
            detected_north_lines: BTreeSet::new(),
        }
    }

    pub fn ocad(underlay: &Underlay, file: &OcadFile, reference_bounds: Rect, generation: u64) -> LoadedUnderlay {
        LoadedUnderlay {
            color_table_count: file.colors.len() as i64,
            symbols: symbol_entries(file),
            line_symbols: line_symbols(file),
            detected_north_lines: NorthLineDetector::default().north_line_symbols(file).into_iter().collect(),
            ..LoadedUnderlay::raster(underlay, reference_bounds, generation)
        }
    }

    pub fn supports_purple_insertion(&self) -> bool {
        self.kind == UnderlayKind::Ocad
    }

    pub fn is_ocad(&self) -> bool {
        self.kind == UnderlayKind::Ocad
    }

    pub fn symbol_numbers(&self, codes: &HashSet<String>) -> BTreeSet<i64> {
        let wanted: HashSet<String> = codes.iter().map(|code| canonical(code)).collect();
        self.symbols.iter().filter(|symbol| wanted.contains(&canonical(&symbol.code))).map(|symbol| symbol.number).collect()
    }

    pub fn codes(&self, numbers: &BTreeSet<i64>) -> HashSet<String> {
        self.symbols.iter().filter(|symbol| numbers.contains(&symbol.number)).map(|symbol| symbol.code.clone()).collect()
    }
}

pub fn symbol_entries(file: &OcadFile) -> Vec<MapSymbolEntry> {
    let used: HashSet<i64> = file.objects.iter().map(|object| object.symbol).collect();
    let mut colors = HashMap::new();
    for color in &file.colors {
        colors.entry(color.number).or_insert(color);
    }
    file.symbols
        .iter()
        .map(|symbol| {
            let swatch = symbol.colors_used.first().copied().or_else(|| main_color(&symbol.kind)).and_then(|number| colors.get(&number));
            MapSymbolEntry {
                number: symbol.number,
                code: symbol.code(),
                name: symbol.description.clone(),
                is_hidden_in_ocad: symbol.is_hidden(),
                is_used: used.contains(&symbol.number),
                shape: swatch_shape(&symbol.kind),
                color: swatch.map(|color| swatch_color(naive_rgb(&color.cmyk))),
            }
        })
        .collect()
}

pub fn swatch_color(rgb: [f64; 3]) -> RGBColor {
    let [red, green, blue] = rgb.map(|component| (component * 255.0).round() / 255.0);
    RGBColor { red, green, blue }
}

fn swatch_shape(kind: &OcadSymbolKind) -> MapSymbolShape {
    match kind {
        OcadSymbolKind::Point(_) => MapSymbolShape::Point,
        OcadSymbolKind::Line(_) | OcadSymbolKind::Rectangle(_) => MapSymbolShape::Line,
        OcadSymbolKind::Area(_) => MapSymbolShape::Area,
        OcadSymbolKind::Text(_) | OcadSymbolKind::LineText(_) => MapSymbolShape::Text,
    }
}

fn main_color(kind: &OcadSymbolKind) -> Option<i64> {
    match kind {
        OcadSymbolKind::Point(elements) => elements.first().map(|element| element.color),
        OcadSymbolKind::Line(line) => Some(line.line_color),
        OcadSymbolKind::Area(area) => Some(area.fill_color),
        OcadSymbolKind::Text(text) => Some(text.font_color),
        OcadSymbolKind::LineText(_) | OcadSymbolKind::Rectangle(_) => None,
    }
}

fn line_symbols(file: &OcadFile) -> Vec<LineSymbolEntry> {
    file.symbols
        .iter()
        .filter(|symbol| matches!(symbol.kind, OcadSymbolKind::Line(_)))
        .map(|symbol| LineSymbolEntry { number: symbol.number, code: symbol.code(), description: symbol.description.clone(), is_hidden: symbol.is_hidden() })
        .collect()
}
