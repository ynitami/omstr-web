use std::collections::{HashMap, HashSet};

use omstr_edit::course_checks::CourseChecks;
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_export::north_line_choice::north_line_codes;
use omstr_model::event::UnderlayID;
use omstr_model::north_line_omission::UnderlayNorthLineSymbols;
use omstr_ocad::OcadFile;
use omstr_rules::map_feature::{MapFeature, UnderlayFeatures};
use omstr_rules::rule_set::RuleSet;
use omstr_symbolize::omstr_path::Rect;
use omstr_edit::every_course_notices::{notices_of_every_course, EveryCourseNotices};
use omstr_edit::finding_stages::{progress_of, stage_warnings};
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_notices::SheetNoticeContext;
use omstr_model::event::Event;
use omstr_model::project_format::ProjectFormat;
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_text::{BundledFace, FontLibrary};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use crate::canvas::editor::stage_number;
use crate::dock::event_is_georeferenced;
use crate::finding_json::destination_json;
use omstr_rules::Severity;

#[wasm_bindgen]
#[derive(Default)]
pub struct CheckUnderlays {
    files: HashMap<UnderlayID, Option<OcadFile>>,
}

#[wasm_bindgen]
impl CheckUnderlays {
    #[wasm_bindgen(constructor)]
    pub fn new() -> CheckUnderlays {
        CheckUnderlays::default()
    }

    pub fn add_ocad(&mut self, id: &str, bytes: &[u8]) -> Result<(), JsError> {
        let file = OcadFile::parse(bytes).map_err(|error| JsError::new(&format!("下絵を読めない: {error}")))?;
        self.files.insert(UnderlayID::new(id), Some(file));
        Ok(())
    }

    pub fn add_other(&mut self, id: &str) {
        self.files.insert(UnderlayID::new(id), None);
    }

    pub fn check(&self, project_json: &[u8], regular: Option<Vec<u8>>, bold: Option<Vec<u8>>) -> Result<String, JsError> {
        let event = ProjectFormat::decode(project_json).map_err(|error| JsError::new(&format!("文書を読めない: {error:?}")))?;
        let fonts = match (regular, bold) {
            (Some(regular), Some(bold)) => FontLibrary::with_japanese(regular, bold).map_err(|error| JsError::new(&format!("{error:?}")))?,
            _ => FontLibrary::latin_only(),
        };
        Ok(every_course_report_with(&event, &fonts, self).to_string())
    }
}

impl CheckUnderlays {
    pub fn features(&self, event: &Event) -> Vec<MapFeature> {
        let isom_numbers = RuleSet::bundled(&event.rule_set).map(|rules| rules.underlay_symbols()).unwrap_or_default();
        event
            .underlays
            .iter()
            .filter_map(|underlay| Some((underlay, self.files.get(&underlay.id)?.as_ref()?)))
            .flat_map(|(underlay, file)| UnderlayFeatures::extract(file, &isom_numbers, &underlay.to_reference))
            .collect()
    }

    pub fn north_line_symbols(&self, event: &Event) -> UnderlayNorthLineSymbols {
        let mut codes = HashMap::new();
        let mut used_codes = HashMap::new();
        for underlay in &event.underlays {
            let Some(file) = self.files.get(&underlay.id) else { continue };
            let (found, used) = match file {
                Some(file) => {
                    let loaded = LoadedUnderlay::ocad(underlay, file, Rect::new(0.0, 0.0, 0.0, 0.0), 0);
                    let found = north_line_codes(&underlay.north_line_symbols, &loaded);
                    let shown: HashSet<String> = loaded.symbols.iter().filter(|symbol| symbol.is_used && !symbol.is_hidden_in_ocad).map(|symbol| symbol.code.clone()).collect();
                    let used = found.intersection(&shown).cloned().collect();
                    (found, used)
                }
                None => (HashSet::new(), HashSet::new()),
            };
            codes.insert(underlay.id.clone(), found);
            used_codes.insert(underlay.id.clone(), used);
        }
        UnderlayNorthLineSymbols { codes, used_codes }
    }
}

pub fn every_course_report(event: &Event, fonts: &FontLibrary) -> Value {
    every_course_report_with(event, fonts, &CheckUnderlays::default())
}

pub fn every_course_report_with(event: &Event, fonts: &FontLibrary, underlays: &CheckUnderlays) -> Value {
    let checks = CourseChecks::new(event, underlays.features(event));
    let north_lines = underlays.north_line_symbols(event);
    let context = SheetNoticeContext { library: fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
    let Ok(EveryCourseNotices { findings, mask_notices, sheet_notices, paper_notices }) = notices_of_every_course(&checks, event, Some(&north_lines), &context, &mut || false) else {
        unreachable!("止めない検査は止まらない")
    };
    let georeferenced = event_is_georeferenced(event);
    let stages: Vec<Value> = Stage::ALL
        .iter()
        .map(|stage| {
            let progress = progress_of(event, *stage, &findings, georeferenced);
            json!({ "number": stage_number(*stage), "warnings": progress.warnings, "complete": progress.is_complete })
        })
        .collect();
    let row = |warning: bool, text: String, destination: Value| json!({ "warning": warning, "text": text, "destination": destination });
    let rows: Vec<Value> = findings
        .iter()
        .map(|merged| row(merged.finding().severity == Severity::Warning, merged.finding().message.clone(), destination_json(&merged.destination(None))))
        .chain(mask_notices.iter().map(|notice| row(false, notice.message(), destination_json(&notice.destination()))))
        .chain(sheet_notices.iter().map(|notice| row(false, notice.message(), destination_json(&notice.destination()))))
        .chain(paper_notices.iter().map(|notice| row(false, notice.message(), destination_json(&notice.destination()))))
        .collect();
    let mut missing_description: Vec<String> = omstr_edit::document_state::DocumentState::new(event.clone(), crate::canvas::counting_ids())
        .controls_missing_description(&findings, &[])
        .into_iter()
        .map(|id| id.raw_value().to_owned())
        .collect();
    missing_description.sort();
    json!({
        "rows": rows,
        "missingDescription": missing_description,
        "findings": findings.len(),
        "warnings": stage_warnings(&findings).values().sum::<usize>(),
        "maskNotices": mask_notices.len(),
        "sheetNotices": sheet_notices.len(),
        "paperNotices": paper_notices.len(),
        "stages": stages,
    })
}

#[wasm_bindgen]
pub fn check_every_course(project_json: &[u8], regular: Option<Vec<u8>>, bold: Option<Vec<u8>>) -> Result<String, JsError> {
    CheckUnderlays::default().check(project_json, regular, bold)
}

pub fn characters_needing_japanese(event: &Event) -> usize {
    let Ok(encoded) = ProjectFormat::encode(event) else { return 0 };
    let Ok(value) = serde_json::from_slice::<Value>(&encoded) else { return 0 };
    let latin = FontLibrary::shared_latin();
    let mut count = 0;
    let mut pending = vec![&value];
    while let Some(next) = pending.pop() {
        match next {
            Value::String(text) => count += text.chars().filter(|character| !character.is_whitespace() && latin.glyph_for(*character, BundledFace::LatinRegular).is_none()).count(),
            Value::Array(items) => pending.extend(items),
            Value::Object(fields) => pending.extend(fields.values()),
            _ => {}
        }
    }
    count
}
