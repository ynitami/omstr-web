use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;

use omstr_ocad::{OcadFile, OcadLineTextSymbol, OcadObject, OcadObjectType, OcadSymbol, OcadSymbolKind, OcadTextSymbol};
use omstr_path::Point;
use omstr_text::{BundledFace, FontLibrary, FontMeasures, FontMetrics, FontRequest, FontResolver, LineLayout, Measures, ResolvedFont, Script, Style, MAC_FONT_FAMILIES};

use crate::ocad_path_builder::OcadPathBuilder;
use crate::path_metrics::PathMetrics;

pub const FRAMING_NOT_DRAWN: &str = "text shadow or rectangle framing not drawn";
pub const LINE_TEXT_DRAWN_STRAIGHT: &str = "line text drawn straight from its first segment";
pub const COLOR_NOT_IN_TABLE: &str = "color number not in color table";

pub const BOLD_WEIGHT: i64 = 500;

pub trait FaceMeasures {
    fn for_face(&self, face: BundledFace) -> &dyn Measures;
}

pub struct BundledMeasures;

impl FaceMeasures for BundledMeasures {
    fn for_face(&self, _face: BundledFace) -> &dyn Measures {
        &FontMeasures
    }
}

#[derive(Clone, Copy)]
pub struct TextSetting<'a> {
    pub library: &'a FontLibrary,
    pub measures: &'a dyn FaceMeasures,
}

impl<'a> TextSetting<'a> {
    pub fn bundled(library: &'a FontLibrary) -> TextSetting<'a> {
        TextSetting { library, measures: &BundledMeasures }
    }

    pub fn metrics(&self, font: &ResolvedFont) -> FontMetrics {
        [font.face, font.face.with_script(Script::Latin)]
            .into_iter()
            .find_map(|face| self.library.metrics_with(face, font.size, self.measures.for_face(face)))
            .expect("the Latin faces are always loaded")
    }

    pub fn layout_line(&self, text: &str, font: &ResolvedFont) -> LineLayout {
        self.library.layout_line_with(text, font.face, font.size, self.measures.for_face(font.face))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub color: i64,
    pub lines: Vec<String>,
    pub font: ResolvedFont,
    pub anchor: Point,
    pub angle_degrees: f64,
    pub horizontal_alignment: i64,
    pub origin: Point,
    pub line_spacing: f64,
    pub outline_width: f64,
}

impl TextRun {
    pub fn style(&self) -> Style {
        self.font.face.style()
    }

    pub fn family(&self) -> &str {
        MAC_FONT_FAMILIES.iter().copied().find(|known| known.to_lowercase() == self.font.family.to_lowercase()).unwrap_or(&self.font.family)
    }

    pub fn alignment_factor(&self) -> f64 {
        alignment_factor(self.horizontal_alignment)
    }

    pub fn layout_lines(&self, setting: &TextSetting) -> Vec<LineLayout> {
        self.lines.iter().map(|line| setting.layout_line(line, &self.font)).collect()
    }
}

fn alignment_factor(horizontal_alignment: i64) -> f64 {
    match horizontal_alignment {
        1 => 0.5,
        2 => 1.0,
        _ => 0.0,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjectText {
    pub runs: Vec<TextRun>,
    pub notes: Vec<&'static str>,
}

pub fn text_runs(object: &OcadObject, symbol: &OcadSymbol, fonts: &mut FontResolver, setting: &TextSetting) -> ObjectText {
    let mut text = ObjectText::default();
    if object.coordinates.is_empty() {
        return text;
    }
    match &symbol.kind {
        OcadSymbolKind::Text(style) => add_text(&mut text, style, object, fonts, setting),
        OcadSymbolKind::LineText(style) => add_line_text(&mut text, style, object, fonts),
        _ => {}
    }
    text
}

fn millimetres(tenths_of_point: i64) -> f64 {
    tenths_of_point as f64 / 10.0 * 25.4 / 72.0
}

fn request(family: &str, size: f64, weight: i64, italic: bool) -> FontRequest<'_> {
    FontRequest { family, size, style: Style { bold: weight >= BOLD_WEIGHT, italic } }
}

fn text_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.replace("\r\n", "\n").split('\n').map(str::to_owned).collect();
    if lines.first().is_some_and(String::is_empty) {
        lines.remove(0);
    }
    lines
}

fn add_text(text: &mut ObjectText, style: &OcadTextSymbol, object: &OcadObject, fonts: &mut FontResolver, setting: &TextSetting) {
    let size = millimetres(style.font_size_tenths_point);
    let font = fonts.resolve(&request(&style.font_name, size, style.weight, style.italic));
    let lines = text_lines(&object.text);
    if lines.is_empty() {
        return;
    }
    let horizontal = if style.alignment % 4 == 3 { 0 } else { style.alignment % 4 };
    let metrics = setting.metrics(&font);
    let mut anchor = OcadPathBuilder::point(&object.coordinates[0]);
    let mut origin = Point::new(0.0, 0.0);
    if object.object_type == OcadObjectType::FormattedText.raw() && object.coordinates.len() >= 4 {
        anchor = OcadPathBuilder::point(&object.coordinates[3]);
        let right = OcadPathBuilder::point(&object.coordinates[2]);
        let width = (right.x - anchor.x).hypot(right.y - anchor.y);
        origin = Point::new(width * alignment_factor(horizontal), -metrics.ascent);
    } else {
        match style.alignment {
            4..=6 => origin.y = -metrics.cap_height / 2.0,
            8..=10 => origin.y = -metrics.ascent,
            _ => {}
        }
    }
    if style.framing_mode == 1 || style.framing_mode == 3 {
        text.notes.push(FRAMING_NOT_DRAWN);
    }
    let run = TextRun {
        color: style.font_color,
        lines,
        font,
        anchor,
        angle_degrees: object.angle_degrees(),
        horizontal_alignment: horizontal,
        origin,
        line_spacing: size * style.line_space_percent as f64 / 100.0,
        outline_width: 0.0,
    };
    if style.framing_mode == 2 && style.framing_width > 0 {
        text.runs.push(TextRun { color: style.framing_color, outline_width: style.framing_width as f64 / 100.0, ..run.clone() });
    }
    text.runs.push(run);
}

fn add_line_text(text: &mut ObjectText, style: &OcadLineTextSymbol, object: &OcadObject, fonts: &mut FontResolver) {
    text.notes.push(LINE_TEXT_DRAWN_STRAIGHT);
    let path = OcadPathBuilder::path(&object.coordinates, false);
    let Some(start) = PathMetrics::new(&path).location(0.0) else { return };
    let size = millimetres(style.font_size_tenths_point);
    let font = fonts.resolve(&request(&style.font_name, size, style.weight, style.italic));
    text.runs.push(TextRun {
        color: style.font_color,
        lines: vec![object.text.clone()],
        font,
        anchor: start.point,
        angle_degrees: start.angle * 180.0 / PI,
        horizontal_alignment: 0,
        origin: Point::new(0.0, 0.0),
        line_spacing: size,
        outline_width: 0.0,
    });
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextObject {
    pub index: usize,
    pub symbol: i64,
    pub runs: Vec<TextRun>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapText {
    pub objects: Vec<TextObject>,
    pub notes: BTreeMap<String, i64>,
    pub substitutions: BTreeMap<String, String>,
}

pub fn map_text(file: &OcadFile, setting: &TextSetting) -> MapText {
    let symbols = file.symbols_by_number();
    let mut colors: HashMap<i64, usize> = HashMap::new();
    for (position, color) in file.colors.iter().enumerate() {
        colors.entry(color.number).or_insert(position);
    }
    let mut fonts = FontResolver::new();
    let mut map = MapText::default();
    for (index, object) in file.visible_objects().into_iter().enumerate() {
        let Some(symbol) = symbols.get(&object.symbol) else { continue };
        if symbol.is_hidden() || !matches!(symbol.kind, OcadSymbolKind::Text(_) | OcadSymbolKind::LineText(_)) || object.coordinates.is_empty() {
            continue;
        }
        let text = text_runs(object, symbol, &mut fonts, setting);
        let mut notes: Vec<&str> = text.notes;
        let runs = text
            .runs
            .into_iter()
            .filter(|run| {
                let known = colors.contains_key(&run.color);
                if !known {
                    notes.push(COLOR_NOT_IN_TABLE);
                }
                known
            })
            .collect();
        for note in notes {
            *map.notes.entry(note.to_owned()).or_default() += 1;
        }
        map.objects.push(TextObject { index, symbol: object.symbol, runs });
    }
    map.substitutions = fonts.substitutions().clone();
    map
}

pub fn needs_japanese_font(file: &OcadFile) -> bool {
    let latin = FontLibrary::shared_latin();
    map_text(file, &TextSetting::bundled(latin))
        .objects
        .iter()
        .flat_map(|object| &object.runs)
        .any(|run| run.lines.iter().flat_map(|line| line.chars()).any(|character| latin.glyph_for(character, run.font.face).is_none()))
}

pub fn missing_characters(file: &OcadFile, setting: &TextSetting) -> usize {
    map_text(file, setting)
        .objects
        .iter()
        .flat_map(|object| &object.runs)
        .filter(|run| run.outline_width == 0.0)
        .flat_map(|run| run.layout_lines(setting))
        .map(|line| line.missing.len())
        .sum()
}
