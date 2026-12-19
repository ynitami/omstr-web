use omstr_model::course_layout::CourseLayoutError;
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::sheet::PrintSheet;
use omstr_model::fork_overview::OverviewLayoutError;
use omstr_model::north_line_omission::NorthLineOmission;
use omstr_model::project_archive::ZipWriter;
use omstr_model::sheet::SheetName;
use omstr_text::FontLibrary;

use crate::course_map::{write_sheets, PdfUnderlay};
use crate::description::{DescriptionPdf, DescriptionTableMetrics};
use crate::sheet_pdf::SheetPdf;
use crate::sheets::{assignment_sheets, course_sheet, file_name, SheetError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    Sheet(SheetError),
    TooLarge,
    NothingToWrite(Vec<String>),
}

impl ExportError {
    pub fn message(&self) -> String {
        match self {
            ExportError::Sheet(SheetError::Layout(CourseLayoutError::UnsupportedPrintScale(scale)) | SheetError::Overview(OverviewLayoutError::Layout(CourseLayoutError::UnsupportedPrintScale(scale)))) => {
                format!("印刷縮尺 1:{scale} には記号の大きさがありません")
            }
            ExportError::Sheet(SheetError::Overview(OverviewLayoutError::Forking(error))) => error.message(),
            ExportError::TooLarge => "書き出す zip が大きすぎます（4 GiB まで）".to_string(),
            ExportError::NothingToWrite(reasons) if reasons.is_empty() => "書き出す地図がありません".to_string(),
            ExportError::NothingToWrite(reasons) => reasons.join("\n"),
        }
    }
}

impl From<SheetError> for ExportError {
    fn from(error: SheetError) -> ExportError {
        ExportError::Sheet(error)
    }
}

pub fn course_pdf(event: &Event, course: &Course, underlays: &[PdfUnderlay], fonts: &FontLibrary) -> Result<Vec<u8>, ExportError> {
    let sheet = course_sheet(event, course)?;
    Ok(write_sheets(&[sheet], event, underlays, &course.name, fonts))
}

pub fn course_pdf_name(course: &Course) -> String {
    format!("{}.pdf", file_name(&course.name))
}

pub fn every_course_pdf_names(event: &Event) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for course in &event.courses {
        let name = SheetName::distinct(&file_name(&course.name), &names);
        names.push(name);
    }
    names.into_iter().map(|name| format!("{name}.pdf")).collect()
}

pub fn every_course_zip(event: &Event, underlays: &[PdfUnderlay], fonts: &FontLibrary) -> Result<Vec<u8>, ExportError> {
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    for (course, name) in event.courses.iter().zip(every_course_pdf_names(event)) {
        entries.push((name, course_pdf(event, course, underlays, fonts)?));
    }
    let borrowed: Vec<(String, &[u8])> = entries.iter().map(|(name, bytes)| (name.clone(), bytes.as_slice())).collect();
    ZipWriter::write(&borrowed).ok_or(ExportError::TooLarge)
}

pub fn export_notice(courses: &[Course]) -> Option<String> {
    NorthLineOmission::export_notice(&NorthLineOmission::omitting_course_names(courses))
}

pub fn sheet_pdf_name(sheet: &PrintSheet) -> String {
    format!("{}.pdf", file_name(&sheet.name))
}

pub fn every_sheet_pdf_names(sheets: &[&PrintSheet]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for sheet in sheets {
        let name = SheetName::distinct(&file_name(&sheet.name), &names);
        names.push(name);
    }
    names.into_iter().map(|name| format!("{name}.pdf")).collect()
}

pub fn sheets_zip(event: &Event, sheets: &[&PrintSheet], underlays: &[PdfUnderlay], fonts: &FontLibrary) -> Result<Vec<u8>, ExportError> {
    let entries: Vec<(String, Vec<u8>)> =
        sheets.iter().zip(every_sheet_pdf_names(sheets)).map(|(sheet, name)| (name, SheetPdf::write(event, sheet, underlays, fonts))).collect();
    let borrowed: Vec<(String, &[u8])> = entries.iter().map(|(name, bytes)| (name.clone(), bytes.as_slice())).collect();
    ZipWriter::write(&borrowed).ok_or(ExportError::TooLarge)
}

pub const DESCRIPTIONS_PDF_NAME: &str = "descriptions.pdf";

pub fn descriptions_pdf(event: &Event, fonts: &FontLibrary) -> (Vec<u8>, Vec<String>) {
    let (bytes, notices) = DescriptionPdf::write(event, DescriptionTableMetrics::DEFAULT_CELL_MILLIMETRES, fonts);
    (bytes, notices.iter().map(|notice| notice.message()).collect())
}

pub struct WrittenAssignment {
    pub bytes: Vec<u8>,
    pub name: String,
    pub notices: Vec<String>,
    pub pages: usize,
    pub courses: Vec<Course>,
}

fn courses_of_class(event: &Event, class: &CompetitionClass) -> Vec<Course> {
    let ids: Vec<&CourseID> = match &class.relay_legs {
        Some(legs) => legs.iter().filter_map(|leg| leg.course_id.as_ref()).collect(),
        None => class.course_id.iter().collect(),
    };
    let mut seen: Vec<&CourseID> = Vec::new();
    ids.into_iter().filter(|id| if seen.contains(id) { false } else { seen.push(id); true }).filter_map(|id| event.course(id).cloned()).collect()
}

pub fn sheet_courses(event: &Event, sheets: &[&PrintSheet]) -> Vec<Course> {
    sheets.iter().flat_map(|sheet| sheet.windows.iter()).filter_map(|window| event.course(&window.course).cloned()).collect()
}

pub fn assignment_pdf(event: &Event, class_id: &CompetitionClassID, underlays: &[PdfUnderlay], fonts: &FontLibrary) -> Result<WrittenAssignment, ExportError> {
    let Some(class) = event.competition_class(class_id) else { return Err(ExportError::NothingToWrite(Vec::new())) };
    let result = assignment_sheets(event, class_id)?;
    if result.sheets.is_empty() {
        return Err(ExportError::NothingToWrite(result.notices));
    }
    let bytes = write_sheets(&result.sheets, event, underlays, &class.name, fonts);
    Ok(WrittenAssignment { bytes, name: format!("{}.pdf", class.name), notices: result.notices, pages: result.sheets.len(), courses: courses_of_class(event, class) })
}
