use std::collections::{HashMap, HashSet};

use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::mask_texts::{length_unit_label, swift_g, LENGTH_UNITS};
use omstr_edit::north_line_texts::{NorthLineTexts, UnderlayNorthLineFacts};
use omstr_export::north_line_choice::{north_line_codes, north_line_options, NorthLineOption};
use omstr_model::course_mask::{LengthUnit, MapLength};
use omstr_model::event::{Underlay, UnderlayID};
use omstr_model::north_line_omission::UnderlayNorthLineSymbols;
use omstr_model::north_lines::{DrawnNorthLineExtent, DrawnNorthLines, NorthAngleReference, NorthLineSymbols, PurpleSide, RGBColor};
use omstr_model::symbology::CourseSymbolCatalog;
use wasm_bindgen::prelude::*;

use super::views::{ChoiceView, CourseNorthLinesView, DrawnNorthLinesView, NorthLineOptionView, NorthLineUnderlayView, NorthLinesPageView};
use super::white_page::{from_wire, length_view, wire_name, wire_unit};
use super::CanvasSession;

const EXTENTS: [(DrawnNorthLineExtent, &str); 4] = [
    (DrawnNorthLineExtent::Off, "引かない"),
    (DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, "下絵に無ければ白に"),
    (DrawnNorthLineExtent::WhiteArea, "白の中に引く"),
    (DrawnNorthLineExtent::WholeMap, "地図全体に引く"),
];
const REFERENCES: [(NorthAngleReference, &str); 2] = [(NorthAngleReference::MapUp, "地図の上"), (NorthAngleReference::TrueNorth, "真北")];
const PURPLE_SIDES: [(PurpleSide, &str); 2] = [(PurpleSide::BelowPurple, "紫の下"), (PurpleSide::AbovePurple, "紫の上")];
const MODES: [(&str, &str); 3] = [("automatic", "自動"), ("chosen", "記号を選ぶ"), ("none", "なし")];

pub(crate) struct LoadedFacts {
    pub(crate) underlay: Underlay,
    pub(crate) codes: Option<HashSet<String>>,
    pub(crate) labels: HashMap<String, String>,
    options: Vec<NorthLineOption>,
}

fn choices<T: serde::Serialize>(items: &[(T, &str)]) -> Vec<ChoiceView> {
    items.iter().map(|(value, title)| ChoiceView { value: wire_name(value), title: (*title).to_owned() }).collect()
}

fn mode_name(symbols: &NorthLineSymbols) -> &'static str {
    match symbols {
        NorthLineSymbols::Automatic => "automatic",
        NorthLineSymbols::Chosen(_) => "chosen",
        NorthLineSymbols::None => "none",
    }
}

fn hex(color: RGBColor) -> String {
    let channel = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", channel(color.red), channel(color.green), channel(color.blue))
}

fn parsed_hex(text: &str) -> Option<RGBColor> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let channel = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok().map(|value| f64::from(value) / 255.0);
    Some(RGBColor { red: channel(0)?, green: channel(2)?, blue: channel(4)? })
}

fn underlay_view(facts: &LoadedFacts) -> NorthLineUnderlayView {
    let symbols = &facts.underlay.north_line_symbols;
    let (note, options) = match symbols {
        NorthLineSymbols::Automatic => {
            let found: Vec<String> = facts.options.iter().filter(|option| option.detected).map(|option| format!("{} {}", option.code, option.description)).collect();
            (Some(if found.is_empty() { "自動では磁北線の記号が見つかりません".to_owned() } else { format!("自動で見つけた記号: {}", found.join("、")) }), Vec::new())
        }
        NorthLineSymbols::Chosen(codes) => (
            None,
            facts
                .options
                .iter()
                .map(|option| NorthLineOptionView {
                    code: option.code.clone(),
                    title: format!("{} {}{}", option.code, option.description, if option.detected { "（自動で見つかる記号）" } else { "" }),
                    on: codes.contains(&option.code),
                })
                .collect(),
        ),
        NorthLineSymbols::None => (Some("白の中に下絵の磁北線を描き直しません".to_owned()), Vec::new()),
    };
    NorthLineUnderlayView {
        id: facts.underlay.id.raw_value().to_owned(),
        name: omstr_model::north_line_omission::NorthLineOmission::name(&facts.underlay),
        mode: mode_name(symbols),
        modes: MODES.iter().map(|(value, title)| ChoiceView { value: (*value).to_owned(), title: (*title).to_owned() }).collect(),
        note,
        options,
    }
}

fn drawn_view(drawn: &DrawnNorthLines, omitted: Option<String>) -> DrawnNorthLinesView {
    DrawnNorthLinesView {
        extent: wire_name(&drawn.extent),
        extents: choices(&EXTENTS),
        omitted,
        drawn: drawn.extent != DrawnNorthLineExtent::Off,
        spacing: length_view("間隔", &drawn.spacing),
        line_width: length_view("太さ", &drawn.line_width),
        units: LENGTH_UNITS.iter().map(|unit| ChoiceView { value: wire_unit(*unit).to_owned(), title: length_unit_label(*unit).to_owned() }).collect(),
        angle: swift_g(drawn.angle_degrees),
        reference: wire_name(&drawn.angle_reference),
        references: choices(&REFERENCES),
        purple_side: wire_name(&drawn.purple_side),
        purple_sides: choices(&PURPLE_SIDES),
        color: hex(drawn.color),
    }
}

impl CanvasSession {
    pub(crate) fn north_line_facts(&self) -> Vec<LoadedFacts> {
        self.state
            .event()
            .underlays
            .iter()
            .map(|underlay| {
                let loaded = self.underlays.iter().find(|loaded| loaded.id == underlay.id);
                let options = loaded.map(north_line_options).unwrap_or_default();
                LoadedFacts {
                    underlay: underlay.clone(),
                    codes: loaded.map(|loaded| if loaded.is_ocad() { north_line_codes(&underlay.north_line_symbols, loaded) } else { HashSet::new() }),
                    labels: options.iter().map(|option| (option.code.clone(), option.description.clone())).collect(),
                    options,
                }
            })
            .collect()
    }

    pub(crate) fn underlay_north_line_symbols(&self) -> UnderlayNorthLineSymbols {
        let mut codes = HashMap::new();
        let mut used_codes = HashMap::new();
        for underlay in &self.state.event().underlays {
            let Some(loaded) = self.underlays.iter().find(|loaded| loaded.id == underlay.id) else { continue };
            let found = if loaded.is_ocad() { north_line_codes(&underlay.north_line_symbols, loaded) } else { HashSet::new() };
            let shown: HashSet<String> = loaded.symbols.iter().filter(|symbol| symbol.is_used && !symbol.is_hidden_in_ocad).map(|symbol| symbol.code.clone()).collect();
            used_codes.insert(underlay.id.clone(), found.intersection(&shown).cloned().collect());
            codes.insert(underlay.id.clone(), found);
        }
        UnderlayNorthLineSymbols { codes, used_codes }
    }

    pub(crate) fn north_lines_view(&self) -> Option<NorthLinesPageView> {
        if self.pages.page != SidebarPage::NorthLines {
            return None;
        }
        let loaded = self.north_line_facts();
        let facts: Vec<UnderlayNorthLineFacts> = loaded.iter().map(|each| UnderlayNorthLineFacts { underlay: &each.underlay, codes: each.codes.as_ref(), labels: &each.labels }).collect();
        let event = self.state.event();
        let course = self.state.course();
        let texts = NorthLineTexts { course, drawn: &event.drawn_north_lines, underlays: &facts };
        Some(NorthLinesPageView {
            drawing_hidden_notice: self.state.shows_drawing_hidden_notice().then(|| self.state.drawing_hidden_notice()),
            not_ocad: texts.not_ocad_sentence(),
            undetermined: texts.undetermined_warning(),
            course: course.map(|course| CourseNorthLinesView {
                omits: course.omits_north_lines,
                omitted_rows: if course.omits_north_lines { texts.omitted_rows() } else { Vec::new() },
                hidden: texts.hidden_sentence(),
            }),
            underlays: loaded.iter().filter(|each| self.underlays.iter().any(|underlay| underlay.id == each.underlay.id && underlay.is_ocad())).map(underlay_view).collect(),
            drawn: drawn_view(&event.drawn_north_lines, texts.drawn_omitted_sentence()),
        })
    }

    fn change_drawn_north_lines(&mut self, change: impl FnOnce(&mut DrawnNorthLines)) {
        let mut settings = self.state.event().drawn_north_lines;
        change(&mut settings);
        if settings != self.state.event().drawn_north_lines {
            self.state.set_drawn_north_lines(settings);
            self.after_change();
        }
    }

    fn drawn_length(&self, which: &str) -> Result<MapLength, JsError> {
        let drawn = self.state.event().drawn_north_lines;
        match which {
            "spacing" => Ok(drawn.spacing),
            "lineWidth" => Ok(drawn.line_width),
            _ => Err(JsError::new(&format!("磁北線の長さ {which} は無い"))),
        }
    }
}

fn set_length(settings: &mut DrawnNorthLines, which: &str, length: MapLength) {
    if which == "spacing" {
        settings.spacing = length;
    } else {
        settings.line_width = length;
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn set_omits_north_lines(&mut self, omits: bool) {
        let Some(course) = self.state.course().map(|course| course.id.clone()) else { return };
        self.state.set_omits_north_lines(omits, &course);
        self.after_change();
    }

    pub fn set_north_line_mode(&mut self, underlay: &str, mode: &str) -> Result<(), JsError> {
        let id = UnderlayID::new(underlay);
        let choice = match mode {
            "automatic" => NorthLineSymbols::Automatic,
            "none" => NorthLineSymbols::None,
            "chosen" => {
                let loaded = self.underlays.iter().find(|loaded| loaded.id == id);
                NorthLineSymbols::Chosen(loaded.map(north_line_options).unwrap_or_default().into_iter().filter(|option| option.detected).map(|option| option.code).collect())
            }
            _ => return Err(JsError::new(&format!("磁北線の記号の決め方 {mode} は無い"))),
        };
        self.state.set_north_line_symbols(choice, &id);
        self.after_change();
        Ok(())
    }

    pub fn set_north_line_code(&mut self, underlay: &str, code: &str, on: bool) {
        let id = UnderlayID::new(underlay);
        let Some(NorthLineSymbols::Chosen(codes)) = self.state.event().underlays.iter().find(|each| each.id == id).map(|each| each.north_line_symbols.clone()) else { return };
        let next: Vec<String> = if on { codes.iter().cloned().chain((!codes.iter().any(|each| each == code)).then(|| code.to_owned())).collect() } else { codes.iter().filter(|each| *each != code).cloned().collect() };
        self.state.set_north_line_symbols(NorthLineSymbols::Chosen(next), &id);
        self.after_change();
    }

    pub fn set_drawn_extent(&mut self, extent: &str) -> Result<(), JsError> {
        let extent: DrawnNorthLineExtent = from_wire(extent, "引く線")?;
        self.change_drawn_north_lines(|settings| settings.extent = extent);
        Ok(())
    }

    pub fn set_drawn_length(&mut self, which: &str, value: f64) -> Result<(), JsError> {
        if !(value > 0.0) {
            return Ok(());
        }
        let unit = self.drawn_length(which)?.unit;
        self.change_drawn_north_lines(|settings| set_length(settings, which, MapLength::new(value, unit)));
        Ok(())
    }

    pub fn set_drawn_unit(&mut self, which: &str, unit: &str) -> Result<(), JsError> {
        let unit: LengthUnit = from_wire(unit, "単位")?;
        let converted = self.state.converted(self.drawn_length(which)?, unit, CourseSymbolCatalog::isom2017_2());
        self.change_drawn_north_lines(|settings| set_length(settings, which, converted));
        Ok(())
    }

    pub fn set_drawn_angle(&mut self, degrees: f64) {
        if degrees.is_finite() {
            self.change_drawn_north_lines(|settings| settings.angle_degrees = degrees);
        }
    }

    pub fn set_drawn_reference(&mut self, reference: &str) -> Result<(), JsError> {
        let reference: NorthAngleReference = from_wire(reference, "基準")?;
        self.change_drawn_north_lines(|settings| settings.angle_reference = reference);
        Ok(())
    }

    pub fn set_drawn_purple_side(&mut self, side: &str) -> Result<(), JsError> {
        let side: PurpleSide = from_wire(side, "紫との順")?;
        self.change_drawn_north_lines(|settings| settings.purple_side = side);
        Ok(())
    }

    pub fn set_drawn_color(&mut self, color: &str) {
        if let Some(color) = parsed_hex(color) {
            self.change_drawn_north_lines(|settings| settings.color = color);
        }
    }
}
