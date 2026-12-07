use std::collections::HashSet;

use omstr_model::event::{CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetSize, WindowSizing};
use omstr_path::Rect;

use super::pages::{PageRequest, SidebarPage};
use super::DocumentState;
use crate::map_press::PageMessage;
use crate::mask_notices::MaskNotice;
use crate::paper_notices::PaperNotice;
use crate::press_rules::Stage;
use crate::sheet_editing::{self, NewWindow, SheetContext, SheetEditError, WindowChange};
use crate::sheet_notices::{SheetNotice, SheetNoticeKind};
use crate::split_notices::SplitNotice;
use crate::split_windows::next_window_range;
use crate::tool::Tool;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CanvasMode {
    Map,
    Paper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ToolMemoryKey {
    pub stage: Stage,
    pub mode: CanvasMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputPlace {
    pub sheet: SheetID,
    pub mode: CanvasMode,
    pub window: Option<SheetWindowID>,
}

pub const PAPER_DOCK_TOOLS: [Tool; 2] = [Tool::Select, Tool::Window];

pub fn shown_sheet_notices(event: &Event, every_sheet: &[SheetNotice]) -> Vec<SheetNotice> {
    every_sheet
        .iter()
        .filter(|notice| {
            if notice.kind != SheetNoticeKind::NorthLines {
                return true;
            }
            let course = notice
                .window()
                .and_then(|window| event.sheet(&notice.sheet)?.window(window))
                .and_then(|window| event.course(&window.course));
            course.is_none_or(|course| !course.omits_north_lines)
        })
        .cloned()
        .collect()
}

fn describe_sheet_error(error: &SheetEditError) -> String {
    error.message()
}

impl DocumentState {
    pub fn open_sheet_id(&self) -> Option<&SheetID> {
        self.open_sheet_id.as_ref()
    }

    pub fn open_sheet(&self) -> Option<&PrintSheet> {
        self.open_sheet_id.as_ref().and_then(|id| self.event.sheet(id))
    }

    pub fn canvas_mode(&self) -> CanvasMode {
        self.canvas_mode
    }

    pub fn selected_window(&self) -> Option<&SheetWindowID> {
        self.selected_window.as_ref()
    }

    pub fn selects_title(&self) -> bool {
        self.selects_title
    }

    pub fn last_opened_sheet_id(&self) -> Option<&SheetID> {
        self.last_opened_sheet_id.as_ref()
    }

    pub fn output_place(&self) -> Option<&OutputPlace> {
        self.output_place.as_ref()
    }

    pub fn is_paper(&self) -> bool {
        self.stage == Stage::Output && self.canvas_mode == CanvasMode::Paper && self.open_sheet().is_some()
    }

    pub fn view_mode(&self) -> CanvasMode {
        if self.is_paper() {
            CanvasMode::Paper
        } else {
            CanvasMode::Map
        }
    }

    pub fn tool_memory_key(&self) -> ToolMemoryKey {
        ToolMemoryKey { stage: self.stage, mode: self.view_mode() }
    }

    pub fn can_show_paper(&self) -> bool {
        self.stage == Stage::Output && !self.event.sheets.is_empty()
    }

    pub fn selected_sheet_window(&self) -> Option<&SheetWindow> {
        let window = self.selected_window.as_ref()?;
        self.open_sheet()?.window(window)
    }

    pub fn sheet_notices_of<'n>(&self, sheet: &SheetID, shown: &'n [SheetNotice]) -> Vec<&'n SheetNotice> {
        shown.iter().filter(|notice| &notice.sheet == sheet).collect()
    }

    pub fn notice_count_of(&self, sheet: &SheetID, shown: &[SheetNotice]) -> usize {
        self.sheet_notices_of(sheet, shown).len()
    }

    pub fn windows_with_notices(&self, sheet: &SheetID, shown: &[SheetNotice]) -> HashSet<SheetWindowID> {
        self.sheet_notices_of(sheet, shown).into_iter().filter_map(|notice| notice.window().cloned()).collect()
    }

    pub fn total_notices(&self, mask_notices: &[MaskNotice], shown: &[SheetNotice], split_notices: &[SplitNotice], paper_notices: &[PaperNotice]) -> usize {
        mask_notices.len() + shown.len() + split_notices.len() + paper_notices.len()
    }

    pub fn open_sheet_page(&mut self, id: &SheetID, mode: CanvasMode) -> Option<PageRequest> {
        self.event.sheet(id)?;
        if self.open_sheet_id.as_ref() != Some(id) {
            self.selected_window = None;
        }
        let request = self.open_page(SidebarPage::Sheets, false);
        self.open_sheet_id = Some(id.clone());
        self.last_opened_sheet_id = Some(id.clone());
        self.selects_title = false;
        self.set_canvas_mode(mode);
        request
    }

    pub fn show_paper_view(&mut self) -> Option<PageRequest> {
        if !self.can_show_paper() {
            return None;
        }
        let id = self
            .open_sheet()
            .map(|sheet| sheet.id.clone())
            .or_else(|| self.last_opened_sheet_id.as_ref().and_then(|id| self.event.sheet(id)).map(|sheet| sheet.id.clone()))
            .unwrap_or_else(|| self.event.sheets[0].id.clone());
        self.open_sheet_page(&id, CanvasMode::Paper)
    }

    pub fn show_map_view(&mut self) {
        if self.stage != Stage::Output {
            return;
        }
        self.set_canvas_mode(CanvasMode::Map);
    }

    pub fn close_sheet_page(&mut self) {
        if self.open_sheet_id.is_none() {
            return;
        }
        self.sheet_page_did_close();
    }

    pub fn sheet_page_did_close(&mut self) {
        self.selected_window = None;
        self.selects_title = false;
        self.open_sheet_id = None;
        self.set_canvas_mode(CanvasMode::Map);
    }

    pub(super) fn set_canvas_mode(&mut self, mode: CanvasMode) {
        if self.canvas_mode == mode {
            return;
        }
        self.canvas_mode = mode;
        if self.canvas_mode == CanvasMode::Paper {
            self.selects_title = false;
        }
        self.restore_remembered_tool();
    }

    pub fn select_window(&mut self, window: Option<&SheetWindowID>, sheet: Option<&SheetID>, page: SidebarPage) -> Option<PageRequest> {
        let Some(window) = window else {
            self.selected_window = None;
            return None;
        };
        let sheet_id = sheet.or(self.open_sheet_id.as_ref())?.clone();
        let course = self.event.sheet(&sheet_id)?.window(window)?.course.clone();
        let mut request = None;
        if self.open_sheet_id.as_ref() != Some(&sheet_id) || page != SidebarPage::Sheets {
            if page != SidebarPage::Sheets {
                request = self.open_page(SidebarPage::Sheets, false);
            }
            self.open_sheet_id = Some(sheet_id.clone());
            self.last_opened_sheet_id = Some(sheet_id);
        }
        self.selects_title = false;
        self.selected_window = Some(window.clone());
        self.set_course_keeping_window(course);
        request
    }

    pub fn set_course_keeping_window(&mut self, course: CourseID) {
        if self.course_id.as_ref() == Some(&course) {
            return;
        }
        self.course_change_keeps_window = true;
        self.set_course_id(Some(course));
        self.course_change_keeps_window = false;
    }

    pub(super) fn course_did_change_for_windows(&mut self) {
        if !self.course_change_keeps_window {
            self.selected_window = None;
        }
    }

    pub fn show_paper(&mut self, sheet: &SheetID, window: Option<&SheetWindowID>) -> Option<PageRequest> {
        let request = self.open_sheet_page(sheet, CanvasMode::Paper);
        if let Some(window) = window {
            self.select_window(Some(window), Some(sheet), SidebarPage::Sheets);
        }
        request
    }

    pub fn paper_rect(&self, window: &SheetWindowID, sheet: &SheetID, context: &SheetContext) -> Option<Rect> {
        let layout = sheet_editing::layout_of(&self.event, window, sheet, context).ok()?;
        let draws_cut_lines = self.event.sheet(sheet).is_some_and(|found| found.draws_cut_lines);
        Some(layout.outer_outline(draws_cut_lines).bounds())
    }

    pub(super) fn remember_output_place(&mut self, leaving: Option<SidebarPage>) {
        let on_sheet_page = match leaving {
            Some(page) => self.is_on_sheet_page(page),
            None => self.open_sheet_id.is_some(),
        };
        let (true, Some(sheet)) = (on_sheet_page, self.open_sheet_id.clone()) else {
            self.output_place = None;
            return;
        };
        self.output_place = Some(OutputPlace { sheet, mode: self.canvas_mode, window: self.selected_window.clone() });
    }

    pub(super) fn restore_output_place(&mut self) {
        let Some(place) = self.output_place.clone() else { return };
        let Some(sheet) = self.event.sheet(&place.sheet) else { return };
        let keeps = place.window.as_ref().and_then(|window| sheet.window(window)).is_some_and(|found| Some(&found.course) == self.course_id.as_ref());
        self.open_sheet_id = Some(place.sheet.clone());
        self.last_opened_sheet_id = Some(place.sheet.clone());
        self.set_canvas_mode(place.mode);
        if keeps {
            self.selected_window = place.window;
        }
    }

    pub(super) fn reconcile_sheet_state(&mut self) {
        if self.last_opened_sheet_id.as_ref().is_some_and(|id| self.event.sheet(id).is_none()) {
            self.last_opened_sheet_id = None;
        }
        if self.output_place.as_ref().is_some_and(|place| self.event.sheet(&place.sheet).is_none()) {
            self.output_place = None;
        }
        let Some(id) = self.open_sheet_id.clone() else { return };
        let Some(sheet) = self.event.sheet(&id) else {
            self.sheet_page_did_close();
            return;
        };
        if self.selected_window.as_ref().is_some_and(|window| sheet.window(window).is_none()) {
            self.selected_window = None;
        }
    }

    pub(super) fn sheets_did_revert(&mut self, undone: &Event) -> Option<PageRequest> {
        let touched: Vec<SheetID> = self.event.sheets.iter().filter(|sheet| undone.sheet(&sheet.id) != Some(*sheet)).map(|sheet| sheet.id.clone()).collect();
        let target = touched.iter().find(|id| Some(*id) == self.open_sheet_id.as_ref()).or(touched.first()).cloned();
        let mut request = None;
        if let Some(target) = target {
            if Some(&target) != self.open_sheet_id.as_ref() {
                if self.stage == Stage::Output {
                    request = self.open_sheet_page(&target, CanvasMode::Paper);
                } else {
                    self.output_place = Some(OutputPlace { sheet: target, mode: CanvasMode::Paper, window: None });
                    request = Some(PageRequest::RememberLast(Stage::Output, SidebarPage::Sheets));
                }
            }
        }
        if let Some(course) = self.selected_sheet_window().map(|window| window.course.clone()) {
            if Some(&course) != self.course_id.as_ref() {
                self.set_course_keeping_window(course);
            }
        }
        request
    }

    pub fn add_sheet(&mut self) -> Option<PageRequest> {
        let mut added = None;
        self.perform_any("シートを足す", describe_sheet_error, |event, random_bytes| {
            added = Some(sheet_editing::add_sheet(event, random_bytes));
            Ok(())
        });
        let added = added?;
        self.open_sheet_page(&added, CanvasMode::Paper)
    }

    pub fn delete_sheet(&mut self, id: &SheetID) {
        self.perform_any("シートを消す", describe_sheet_error, |event, _| sheet_editing::delete_sheet(event, id));
    }

    pub fn rename_sheet(&mut self, id: &SheetID, name: &str) {
        self.perform_any("シートの名前を変える", describe_sheet_error, |event, _| sheet_editing::rename_sheet(event, id, name));
    }

    pub fn set_paper(&mut self, paper: SheetPaper, id: &SheetID) {
        self.perform_any("紙を変える", describe_sheet_error, |event, _| sheet_editing::set_paper(event, paper, id));
    }

    pub fn set_draws_title(&mut self, draws: bool, id: &SheetID) {
        self.perform_any("見出しを描く", describe_sheet_error, |event, _| sheet_editing::set_draws_title(event, draws, id));
    }

    pub fn set_draws_cut_lines(&mut self, draws: bool, id: &SheetID) {
        self.perform_any("切り取り線を描く", describe_sheet_error, |event, _| sheet_editing::set_draws_cut_lines(event, draws, id));
    }

    pub fn add_window_refusal(&self) -> Option<String> {
        let Some(course) = self.course() else { return Some(SheetEditError::NoCourseChosen.message()) };
        if course.has_forking_elements() {
            return Some(SheetEditError::ForkedCourse(course.name.clone()).message());
        }
        None
    }

    pub fn add_window(
        &mut self,
        sheet: &SheetID,
        at: Option<PaperPoint>,
        page: SidebarPage,
        context: &SheetContext,
    ) -> (Option<SheetWindowID>, Option<PageRequest>) {
        if let Some(refusal) = self.add_window_refusal() {
            self.message = Some(PageMessage::Failure(refusal));
            return (None, None);
        }
        let course = self.course_id.clone();
        let mut added = None;
        self.perform_any("窓を足す", describe_sheet_error, |event, random_bytes| {
            let range = next_window_range(event, course.as_ref());
            added = Some(sheet_editing::add_window(event, sheet, NewWindow { course: course.as_ref(), range: range.as_ref(), at }, context, random_bytes)?);
            Ok(())
        });
        let Some(added) = added else { return (None, None) };
        let request = self.select_window(Some(&added), Some(sheet), page);
        (Some(added), request)
    }

    pub fn delete_window(&mut self, window: &SheetWindowID, sheet: &SheetID) {
        self.perform_any("窓を消す", describe_sheet_error, |event, _| sheet_editing::delete_window(event, window, sheet));
    }

    pub fn move_window(&mut self, window: &SheetWindowID, sheet: &SheetID, position: PaperPoint) {
        self.perform_any("窓を動かす", describe_sheet_error, |event, _| sheet_editing::move_window(event, window, sheet, position));
    }

    pub fn rotate_window(&mut self, window: &SheetWindowID, sheet: &SheetID, degrees: f64) {
        self.perform_any("窓を回す", describe_sheet_error, |event, _| sheet_editing::rotate_window(event, window, sheet, degrees));
    }

    pub fn set_window_shape(&mut self, shape: WindowShape, window: &SheetWindowID, sheet: &SheetID, context: &SheetContext) {
        let mut change = None;
        self.perform_any("窓の形を変える", describe_sheet_error, |event, _| {
            change = Some(sheet_editing::set_shape(event, shape, window, sheet, context)?);
            Ok(())
        });
        self.report_window_change(change);
    }

    pub fn set_window_course(&mut self, course: &CourseID, window: &SheetWindowID, sheet: &SheetID, context: &SheetContext) {
        let mut change = None;
        self.perform_any("窓のコースを変える", describe_sheet_error, |event, _| {
            change = Some(sheet_editing::set_course(event, course, window, sheet, context)?);
            Ok(())
        });
        self.report_window_change(change);
        let still = self.event.sheet(sheet).and_then(|found| found.window(window)).is_some_and(|found| &found.course == course);
        if self.selected_window.as_ref() == Some(window) && still {
            self.set_course_keeping_window(course.clone());
        }
    }

    fn report_window_change(&mut self, change: Option<WindowChange>) {
        if change.is_some_and(|change| change.reverted_to_fitted) {
            self.message = Some(PageMessage::Info("窓を「記号に合わせる」に戻しました".to_string()));
        }
    }

    pub fn set_window_sizing(&mut self, sizing: WindowSizing, window: &SheetWindowID, sheet: &SheetID, context: &SheetContext) {
        self.perform_any("窓の大きさを変える", describe_sheet_error, |event, _| sheet_editing::set_sizing(event, sizing, window, sheet, context));
    }

    pub fn resize_window(&mut self, window: &SheetWindowID, sheet: &SheetID, size: SheetSize, context: &SheetContext) {
        self.perform_any("窓の大きさを変える", describe_sheet_error, |event, _| sheet_editing::resize_window(event, window, sheet, size, context));
    }

    pub fn move_map_center(&mut self, window: &SheetWindowID, sheet: &SheetID, center: MapPoint, context: &SheetContext) {
        self.perform_any("見せる所を動かす", describe_sheet_error, |event, _| sheet_editing::move_map_center(event, window, sheet, center, context));
    }

    pub fn move_window_order(&mut self, sheet: &SheetID, source: usize, destination: isize) {
        self.perform_any("窓の順を変える", describe_sheet_error, |event, _| sheet_editing::move_window_in_order(event, sheet, source, destination));
    }

    pub fn move_title(&mut self, sheet: &SheetID, position: PaperPoint) {
        self.perform_any("見出しを動かす", describe_sheet_error, |event, _| sheet_editing::move_title(event, sheet, position));
    }
}
