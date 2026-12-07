use omstr_model::course_splits::SplitRangeReference;
use omstr_model::event::{CourseID, Event};
use omstr_model::sheet::{PaperOrientation, PaperSize, PrintSheet, SheetID, SheetName, SheetPaper, SheetWindowID};
use omstr_model::split_ranges::SplitRange;

use crate::event_editing::new_id;
use crate::sheet_editing::{add_window, finish_window_change, sheet_index, update_window, window_index, NewWindow, SheetContext, SheetEditError, WindowChange};
use crate::split_notices::placed_split_ranges;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitArrangeRefusal {
    NoSplits,
    EveryRangeIsOnASheet,
}

impl SplitArrangeRefusal {
    pub const ALL: [SplitArrangeRefusal; 2] = [SplitArrangeRefusal::NoSplits, SplitArrangeRefusal::EveryRangeIsOnASheet];

    pub fn reason(self) -> &'static str {
        match self {
            SplitArrangeRefusal::NoSplits => "このコースには分割範囲がありません",
            SplitArrangeRefusal::EveryRangeIsOnASheet => "どの分割範囲ももうシートの窓にあります",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitArrangeError {
    Refused(SplitArrangeRefusal),
    Sheet(SheetEditError),
}

impl SplitArrangeError {
    pub fn message(&self) -> String {
        match self {
            SplitArrangeError::Refused(refusal) => refusal.reason().to_string(),
            SplitArrangeError::Sheet(error) => error.message(),
        }
    }
}

pub fn unplaced_split_ranges(event: &Event, course: &CourseID) -> Vec<SplitRange> {
    let Some(found) = event.course(course) else { return Vec::new() };
    let placed = placed_split_ranges(event, course);
    found.split_ranges().into_iter().filter(|range| !placed.contains(&range.reference)).collect()
}

pub fn next_window_range(event: &Event, course: Option<&CourseID>) -> Option<SplitRangeReference> {
    unplaced_split_ranges(event, course?).into_iter().next().map(|range| range.reference)
}

pub fn split_arrange_refusal(event: &Event, course: &CourseID) -> Option<SplitArrangeRefusal> {
    if !event.course(course).is_some_and(|found| found.has_splits()) {
        return Some(SplitArrangeRefusal::NoSplits);
    }
    unplaced_split_ranges(event, course).is_empty().then_some(SplitArrangeRefusal::EveryRangeIsOnASheet)
}

pub fn arrange_unplaced_split_ranges(
    event: &mut Event,
    course: &CourseID,
    context: &SheetContext,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<SheetID, SplitArrangeError> {
    let found = event.course(course).ok_or(SplitArrangeError::Sheet(SheetEditError::UnknownCourse))?;
    if let Some(refusal) = split_arrange_refusal(event, course) {
        return Err(SplitArrangeError::Refused(refusal));
    }
    let ranges = unplaced_split_ranges(event, course);
    let size = if ranges.len() >= 3 { PaperSize::A3 } else { PaperSize::A4 };
    let names: Vec<String> = event.sheets.iter().map(|sheet| sheet.name.clone()).collect();
    let name = SheetName::distinct(&format!("{} 分割範囲", found.name), &names);
    let mut sheet = PrintSheet::new(new_id(random_bytes), name);
    sheet.paper = SheetPaper { size, orientation: PaperOrientation::Landscape };
    let id = sheet.id.clone();
    event.sheets.push(sheet);
    for range in ranges {
        let request = NewWindow { course: Some(course), range: Some(&range.reference), at: None };
        add_window(event, &id, request, context, random_bytes).map_err(SplitArrangeError::Sheet)?;
    }
    Ok(id)
}

pub fn set_range(
    event: &mut Event,
    range: Option<&SplitRangeReference>,
    window: &SheetWindowID,
    sheet: &SheetID,
    context: &SheetContext,
) -> Result<WindowChange, SheetEditError> {
    let s = sheet_index(event, sheet)?;
    let w = window_index(event, window, s)?;
    let current = event.sheets[s].windows[w].clone();
    let accepted = range.filter(|reference| event.course(&current.course).is_some_and(|found| found.points_at_a_split_range(reference))).cloned();
    if accepted == current.range {
        return Ok(WindowChange { reverted_to_fitted: false });
    }
    let reverted = current.manual_frame.is_some();
    update_window(event, window, sheet, |found| {
        found.range = accepted;
        found.manual_frame = None;
    })?;
    finish_window_change(event, window, sheet, reverted, context)
}
