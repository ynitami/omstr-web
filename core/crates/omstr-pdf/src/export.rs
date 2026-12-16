use omstr_model::course_layout::CourseLayoutError;
use omstr_model::event::{Course, Event};
use omstr_model::fork_overview::OverviewLayoutError;
use omstr_model::north_line_omission::NorthLineOmission;
use omstr_model::project_archive::ZipWriter;
use omstr_model::sheet::SheetName;
use omstr_text::FontLibrary;

use crate::course_map::{write_sheets, PdfUnderlay};
use crate::sheets::{course_sheet, file_name, SheetError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    Sheet(SheetError),
    TooLarge,
}

impl ExportError {
    pub fn message(&self) -> String {
        match self {
            ExportError::Sheet(SheetError::Layout(CourseLayoutError::UnsupportedPrintScale(scale)) | SheetError::Overview(OverviewLayoutError::Layout(CourseLayoutError::UnsupportedPrintScale(scale)))) => {
                format!("印刷縮尺 1:{scale} には記号の大きさがありません")
            }
            ExportError::Sheet(SheetError::Overview(OverviewLayoutError::Forking(error))) => error.message(),
            ExportError::TooLarge => "書き出す zip が大きすぎます（4 GiB まで）".to_string(),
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
