use omstr_model::sheet::PrintSheet;

use super::DocumentState;

pub fn degrees_text(degrees: f64) -> String {
    format!("{}°", degrees.round() as i64 % 360)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetRowActionKind {
    DeleteSheet,
    MoveWindowUp,
    MoveWindowDown,
    DeleteWindow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetRowAction {
    pub title: &'static str,
    pub is_destructive: bool,
    pub is_enabled: bool,
    pub kind: SheetRowActionKind,
}

impl SheetRowAction {
    fn new(title: &'static str, kind: SheetRowActionKind) -> SheetRowAction {
        SheetRowAction { title, is_destructive: false, is_enabled: true, kind }
    }

    fn destructive(self) -> SheetRowAction {
        SheetRowAction { is_destructive: true, ..self }
    }

    fn enabled(self, is_enabled: bool) -> SheetRowAction {
        SheetRowAction { is_enabled, ..self }
    }
}

impl DocumentState {
    pub fn sheet_actions(&self, _sheet: &PrintSheet) -> Vec<SheetRowAction> {
        vec![SheetRowAction::new("シートを消す", SheetRowActionKind::DeleteSheet).destructive()]
    }

    pub fn window_actions(&self, index: usize, sheet: &PrintSheet) -> Vec<SheetRowAction> {
        vec![
            SheetRowAction::new("上へ", SheetRowActionKind::MoveWindowUp).enabled(index > 0),
            SheetRowAction::new("下へ", SheetRowActionKind::MoveWindowDown).enabled(index + 1 < sheet.windows.len()),
            SheetRowAction::new("窓を消す", SheetRowActionKind::DeleteWindow).destructive(),
        ]
    }

    pub fn run_sheet_row_action(&mut self, kind: SheetRowActionKind, sheet: &PrintSheet, window: Option<usize>) {
        match (kind, window) {
            (SheetRowActionKind::DeleteSheet, _) => self.delete_sheet(&sheet.id),
            (SheetRowActionKind::MoveWindowUp, Some(index)) => self.move_window_order(&sheet.id, index, index as isize - 1),
            (SheetRowActionKind::MoveWindowDown, Some(index)) => self.move_window_order(&sheet.id, index, index as isize + 1),
            (SheetRowActionKind::DeleteWindow, Some(index)) => {
                if let Some(found) = sheet.windows.get(index) {
                    self.delete_window(&found.id, &sheet.id);
                }
            }
            (_, None) => {}
        }
    }

    pub fn sheet_row_summary(&self, sheet: &PrintSheet) -> String {
        let mut parts = vec![sheet.paper.title(), format!("窓 {}", sheet.windows.len())];
        if let Some(course) = &self.course_id {
            if sheet.windows.iter().any(|window| &window.course == course) {
                parts.push("このコース".to_string());
            }
        }
        parts.join("・")
    }

    pub fn course_windows_line(&self) -> Option<String> {
        let course_id = self.course_id.as_ref()?;
        let course = self.event.course(course_id);
        let parts: Vec<String> = self
            .event
            .sheets
            .iter()
            .filter_map(|sheet| {
                let list: Vec<String> = sheet
                    .windows
                    .iter()
                    .enumerate()
                    .filter(|(_, window)| &window.course == course_id)
                    .map(|(offset, window)| {
                        let range = course.filter(|found| !found.has_forking_elements()).and_then(|found| found.split_range(window.range.as_ref()));
                        let range_text = range.map(|range| format!("・分割範囲 {}", range.number)).unwrap_or_default();
                        format!("窓 {}（{}{}）", offset + 1, degrees_text(window.rotation_degrees), range_text)
                    })
                    .collect();
                (!list.is_empty()).then(|| format!("「{}」の{}", sheet.name, list.join("と")))
            })
            .collect();
        (!parts.is_empty()).then(|| format!("このコースの窓: {}", parts.join("、")))
    }

    pub fn add_window_title(&self) -> String {
        let Some(course) = self.course() else { return "＋ 窓".to_string() };
        let range = self.next_window_range_number().map(|number| format!("・分割範囲 {number}")).unwrap_or_default();
        format!("＋ 窓（{}{}）", course.name, range)
    }
}
