use omstr_model::event::{Course, CourseID};
use omstr_model::sheet::{SheetID, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::SheetWindowLayout;
use omstr_model::sheet_title::SheetTitle;
use omstr_model::course_splits::{SplitNumbering, SplitRangeReference};

use super::sheet_rows::degrees_text;
use super::trace::end_label;
use super::DocumentState;
use crate::control_list::control_list;
use crate::sheet_notices::{SheetNotice, SheetNoticeKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowRangeChoice {
    pub reference: Option<SplitRangeReference>,
    pub title: String,
}

pub fn millimetres_text(value: f64) -> String {
    format!("{value:.0}")
}

pub fn size_text(layout: &SheetWindowLayout) -> String {
    match layout.window.shape {
        WindowShape::Circle => format!("直径 {} mm", millimetres_text(layout.size.width)),
        WindowShape::Rectangle => format!("{} × {} mm", millimetres_text(layout.size.width), millimetres_text(layout.size.height)),
    }
}

pub fn number_list(numbers: &[usize]) -> String {
    let (Some(first), Some(last)) = (numbers.first(), numbers.last()) else { return String::new() };
    if numbers.len() == 1 {
        return first.to_string();
    }
    if *last >= *first && numbers.iter().copied().eq(*first..=*last) {
        return format!("{first}〜{last}");
    }
    numbers.iter().map(usize::to_string).collect::<Vec<_>>().join("・")
}

impl DocumentState {
    fn range_ends(&self, start: usize, end: usize, course: &Course) -> String {
        let rows = control_list(&self.event, course);
        [start, end].iter().map(|index| rows.get(*index).map_or_else(|| "?".to_string(), end_label)).collect::<Vec<_>>().join("〜")
    }

    pub fn range_choices(&self, course: &CourseID) -> Vec<WindowRangeChoice> {
        let Some(course) = self.event.course(course) else { return Vec::new() };
        let whole = WindowRangeChoice { reference: None, title: format!("全体（{}）", self.range_ends(0, course.elements.len().saturating_sub(1), course)) };
        if course.has_forking_elements() {
            return vec![whole];
        }
        std::iter::once(whole)
            .chain(course.split_ranges().into_iter().map(|range| WindowRangeChoice {
                title: format!("{}（{}）", range.number, self.range_ends(*range.bounds.start(), *range.bounds.end(), course)),
                reference: Some(range.reference),
            }))
            .collect()
    }

    pub fn window_detail_line(&self, layout: &SheetWindowLayout) -> Option<String> {
        let range = layout.range.as_ref()?;
        let course = self.event.course(&layout.window.course)?;
        let mut parts = vec![self.range_ends(*range.bounds.start(), *range.bounds.end(), course)];
        let restarts = course.elements.get(*range.bounds.start()).and_then(|element| element.control()).and_then(|control| control.split.as_ref()).is_some_and(|split| split.numbering == SplitNumbering::Restarting);
        if restarts && range.number > 1 {
            parts.push("1 から振る".to_string());
        }
        parts.push(size_text(layout));
        parts.push(degrees_text(layout.window.rotation_degrees));
        Some(parts.join("・"))
    }

    pub fn add_window_help(&self) -> String {
        self.add_window_refusal().unwrap_or_else(|| format!("「{}」の窓を紙の空いている所に足します", self.course().map_or("", |course| course.name.as_str())))
    }

    pub fn north_line_notice<'n>(&self, window: &SheetWindowID, sheet: &SheetID, shown: &'n [SheetNotice]) -> Option<&'n SheetNotice> {
        shown.iter().find(|notice| notice.kind == SheetNoticeKind::NorthLines && &notice.sheet == sheet && notice.window() == Some(window))
    }

    pub fn changed_windows_text(&self, course: &CourseID, sheet: &SheetID) -> String {
        let Some(found) = self.event.sheet(sheet) else { return String::new() };
        let windows: Vec<(usize, f64)> = found.windows.iter().enumerate().filter(|(_, window)| &window.course == course).map(|(offset, window)| (offset + 1, window.rotation_degrees)).collect();
        let numbers: Vec<usize> = windows.iter().map(|(number, _)| *number).collect();
        let north_up: Vec<usize> = windows.iter().filter(|(_, degrees)| SheetTitle::is_north_up(*degrees)).map(|(number, _)| *number).collect();
        let mut text = format!("変わる窓: 窓 {}", number_list(&numbers));
        if !north_up.is_empty() && numbers.len() > 1 {
            text += &format!("（北が上の窓 {} も）", number_list(&north_up));
        }
        let others: Vec<&str> = self.event.sheets.iter().filter(|other| &other.id != sheet && other.windows.iter().any(|window| &window.course == course)).map(|other| other.name.as_str()).collect();
        if !others.is_empty() {
            text += &format!("\nほかのシート: {}", others.join("、"));
        }
        text
    }
}
