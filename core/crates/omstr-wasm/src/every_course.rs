use omstr_edit::course_checks::CourseChecks;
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

pub fn every_course_report(event: &Event, fonts: &FontLibrary) -> Value {
    let checks = CourseChecks::new(event, vec![]);
    let context = SheetNoticeContext { library: fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
    let Ok(EveryCourseNotices { findings, mask_notices, sheet_notices, paper_notices }) = notices_of_every_course(&checks, event, None, &context, &mut || false) else {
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
    json!({
        "rows": rows,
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
    let event = ProjectFormat::decode(project_json).map_err(|error| JsError::new(&format!("文書を読めない: {error:?}")))?;
    let fonts = match (regular, bold) {
        (Some(regular), Some(bold)) => FontLibrary::with_japanese(regular, bold).map_err(|error| JsError::new(&format!("{error:?}")))?,
        _ => FontLibrary::latin_only(),
    };
    Ok(every_course_report(&event, &fonts).to_string())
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
