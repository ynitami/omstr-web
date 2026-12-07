use std::fmt;

use omstr_model::course_splits::SplitRangeReference;
use omstr_model::event::Event;
use omstr_model::sheet::{ManualWindowFrame, PaperPoint, PrintSheet, SheetPaper, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetSize, WindowSizing};
use serde::Deserialize;

use crate::sheet_editing::{
    add_sheet, add_window, free_position, move_map_center, move_title, move_window, rename_sheet, resize_window, rotate_window,
    set_draws_cut_lines, set_draws_title, set_paper, set_shape, set_sizing, NewWindow, SheetContext, SheetEditError,
};
use crate::swift_text::same;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetSpecificationError {
    pub sheet: usize,
    pub window: Option<usize>,
    pub message: String,
}

impl fmt::Display for SheetSpecificationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.window {
            Some(window) => write!(formatter, "sheet {} window {}: {}", self.sheet, window, self.message),
            None => write!(formatter, "sheet {}: {}", self.sheet, self.message),
        }
    }
}

impl std::error::Error for SheetSpecificationError {}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowSpecification {
    pub course: String,
    pub shape: Option<WindowShape>,
    pub at: Option<PaperPoint>,
    pub rotation: Option<f64>,
    pub manual: Option<ManualWindowFrame>,
    pub range: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSpecification {
    pub name: String,
    pub paper: Option<SheetPaper>,
    pub title: Option<bool>,
    pub cut_lines: Option<bool>,
    pub title_at: Option<PaperPoint>,
    pub windows: Vec<WindowSpecification>,
}

impl SheetSpecification {
    pub fn decode(data: &[u8]) -> Result<Vec<SheetSpecification>, serde_json::Error> {
        serde_json::from_slice(data)
    }

    pub fn apply(
        specifications: &[SheetSpecification],
        event: &mut Event,
        context: &SheetContext,
        random_bytes: &mut impl FnMut() -> [u8; 16],
    ) -> Result<(), SheetSpecificationError> {
        let mut result = event.clone();
        result.sheets.clear();
        for (index, specification) in specifications.iter().enumerate() {
            specification.add(&mut result, index + 1, context, random_bytes)?;
        }
        *event = result;
        Ok(())
    }

    fn add(
        &self,
        event: &mut Event,
        number: usize,
        context: &SheetContext,
        random_bytes: &mut impl FnMut() -> [u8; 16],
    ) -> Result<(), SheetSpecificationError> {
        let failure = |error: SheetEditError, window: Option<usize>| SheetSpecificationError { sheet: number, window, message: error.message() };
        let sheet = add_sheet(event, random_bytes);
        rename_sheet(event, &sheet, &self.name)
            .and_then(|_| set_paper(event, self.paper.unwrap_or(SheetPaper::A4_LANDSCAPE), &sheet))
            .and_then(|_| set_draws_title(event, self.title.unwrap_or(true), &sheet))
            .and_then(|_| set_draws_cut_lines(event, self.cut_lines.unwrap_or(false), &sheet))
            .and_then(|_| self.title_at.map_or(Ok(()), |position| move_title(event, &sheet, position)))
            .map_err(|error| failure(error, None))?;
        for (offset, window) in self.windows.iter().enumerate() {
            let place = Some(offset + 1);
            let Some(course) = event.courses.iter().find(|course| same(&course.name, &window.course)) else {
                return Err(SheetSpecificationError { sheet: number, window: place, message: format!("unknown course {}", window.course) });
            };
            let mut reference: Option<SplitRangeReference> = None;
            if let Some(range) = window.range {
                let Some(found) = course.split_ranges().into_iter().find(|found| found.number as i64 == range) else {
                    return Err(SheetSpecificationError {
                        sheet: number,
                        window: place,
                        message: format!("course {} has no split range {}", window.course, range),
                    });
                };
                reference = Some(found.reference);
            }
            let course = course.id.clone();
            let request = NewWindow { course: Some(&course), range: reference.as_ref(), at: window.at };
            let id = add_window(event, &sheet, request, context, random_bytes).map_err(|error| failure(error, place))?;
            Self::shape_window(event, window, &sheet, &id, context).map_err(|error| failure(error, place))?;
        }
        Ok(())
    }

    fn shape_window(
        event: &mut Event,
        window: &WindowSpecification,
        sheet: &omstr_model::sheet::SheetID,
        id: &SheetWindowID,
        context: &SheetContext,
    ) -> Result<(), SheetEditError> {
        if let Some(shape) = window.shape {
            set_shape(event, shape, id, sheet, context)?;
        }
        if let Some(rotation) = window.rotation {
            rotate_window(event, id, sheet, rotation)?;
        }
        if let Some(manual) = window.manual {
            set_sizing(event, WindowSizing::Manual, id, sheet, context)?;
            resize_window(event, id, sheet, SheetSize::new(manual.width, manual.height), context)?;
            move_map_center(event, id, sheet, manual.map_center, context)?;
        }
        if window.at.is_none() {
            if let Some(current) = event.sheet(sheet) {
                if let Some(placed) = current.window(id) {
                    let others = without_window(current, id);
                    let position = free_position(event, placed, &others, context);
                    move_window(event, id, sheet, position)?;
                }
            }
        }
        Ok(())
    }
}

fn without_window(sheet: &PrintSheet, id: &SheetWindowID) -> PrintSheet {
    let mut copy = sheet.clone();
    copy.windows.retain(|window| &window.id != id);
    copy
}
