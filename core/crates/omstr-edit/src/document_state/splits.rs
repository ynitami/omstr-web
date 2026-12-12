use omstr_model::course_splits::{SplitNumbering, SplitRangeReference, SplitStartMark};
use omstr_model::event::{ControlKind, CourseControlID};
use omstr_model::sheet::{SheetID, SheetWindow, SheetWindowID};
use omstr_model::split_ranges::SplitRange;

use super::pages::{PageRequest, SidebarPage};
use super::DocumentState;
use crate::control_list::control_list;
use crate::sheet_editing::{SheetContext, SheetEditError, WindowChange};
use crate::split_editing::{
    fork_refusal_of_course, insert_split, move_split, remove_split, set_split_numbering, set_split_start_mark, split_toggle, SplitMoveDirection,
    SplitRefusal, SplitToggle,
};
use crate::split_notices::placed_split_ranges;
use crate::split_windows::{arrange_unplaced_split_ranges, next_window_range, set_range, split_arrange_refusal, unplaced_split_ranges, SplitArrangeError, SplitArrangeRefusal};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitPrintTarget {
    pub sheet: SheetID,
    pub window: SheetWindowID,
    pub title: String,
}

fn describe_sheet_error(error: &SheetEditError) -> String {
    error.message()
}

impl DocumentState {
    pub fn split_toggle_of(&self, course_control: &CourseControlID) -> SplitToggle {
        match self.course() {
            Some(course) => split_toggle(&self.event, course_control, course),
            None => SplitToggle::Hidden,
        }
    }

    pub fn toggle_split(&mut self, course_control: &CourseControlID) {
        let Some(course) = self.course() else { return };
        let id = course.id.clone();
        match split_toggle(&self.event, course_control, course) {
            SplitToggle::Off => self.perform("分け目を入れる", |event, _| insert_split(event, course_control, &id)),
            SplitToggle::On => self.perform("分け目をやめる", |event, _| remove_split(event, course_control, &id)),
            SplitToggle::Hidden | SplitToggle::Refused(_) => {}
        }
    }

    pub fn move_split_point(&mut self, course_control: &CourseControlID, direction: SplitMoveDirection) {
        let Some(id) = self.course().map(|course| course.id.clone()) else { return };
        self.perform("分け目を移す", |event, _| move_split(event, course_control, &id, direction).map(|_| ()));
    }

    pub fn set_split_start_mark_at(&mut self, mark: SplitStartMark, course_control: &CourseControlID) {
        let Some(id) = self.course().map(|course| course.id.clone()) else { return };
        self.perform("始まりの印を変える", |event, _| set_split_start_mark(event, mark, course_control, &id));
    }

    pub fn set_split_numbering_at(&mut self, numbering: SplitNumbering, course_control: &CourseControlID) {
        let Some(id) = self.course().map(|course| course.id.clone()) else { return };
        self.perform("番号の振り方を変える", |event, _| set_split_numbering(event, numbering, course_control, &id));
    }

    pub fn fork_refusal_of_current_course(&self) -> Option<SplitRefusal> {
        fork_refusal_of_course(&self.event, self.course_id.as_ref())
    }

    pub fn range_starting(&self, course_control: &CourseControlID) -> Option<usize> {
        let reference = SplitRangeReference { after: Some(course_control.clone()) };
        self.course()?.split_ranges().into_iter().find(|range| range.reference == reference).map(|range| range.number)
    }

    pub fn next_range_number(&self, course_control: &CourseControlID) -> usize {
        let Some(course) = self.course() else { return 2 };
        let Some(index) = course.top_level_index(course_control) else { return 2 };
        course.split_ranges().into_iter().find(|range| range.bounds.contains(&index) && *range.bounds.start() < index).map(|range| range.number + 1).unwrap_or(2)
    }

    pub fn split_card_note(&self, course_control: &CourseControlID) -> Option<String> {
        let course = self.course()?;
        let row = control_list(&self.event, course).into_iter().find(|row| &row.id == course_control)?;
        if row.kind != ControlKind::MapExchange {
            return None;
        }
        match split_toggle(&self.event, course_control, course) {
            SplitToggle::Off => Some("地図交換を置いても、ここで分けないと 1 枚で刷られます".to_string()),
            SplitToggle::Refused(refusal) => Some(refusal.reason().to_string()),
            SplitToggle::On | SplitToggle::Hidden => None,
        }
    }

    pub fn split_card_explanation(&self, range: usize) -> String {
        format!("このコースだけの設定です。この後は分割範囲 {range} で、印と番号は「分割範囲」で決めます")
    }

    pub fn print_targets(&self, range: &SplitRange) -> Vec<SplitPrintTarget> {
        let Some(course) = self.course_id.as_ref() else { return Vec::new() };
        self.event
            .sheets
            .iter()
            .flat_map(|sheet| {
                sheet
                    .windows
                    .iter()
                    .enumerate()
                    .filter(|(_, window)| &window.course == course && window.range.as_ref() == Some(&range.reference))
                    .map(|(index, window)| SplitPrintTarget { sheet: sheet.id.clone(), window: window.id.clone(), title: format!("{}・窓 {}", sheet.name, index + 1) })
            })
            .collect()
    }

    pub fn arrange_splits_title(&self) -> &'static str {
        let (Some(id), Some(course)) = (self.course_id.as_ref(), self.course()) else { return "新しいシートに並べる" };
        let unplaced = unplaced_split_ranges(&self.event, id).len();
        if unplaced < course.split_ranges().len() && unplaced > 0 {
            "残りを新しいシートに並べる"
        } else {
            "新しいシートに並べる"
        }
    }

    pub fn arrange_splits_refusal(&self) -> Option<SplitArrangeRefusal> {
        let Some(id) = self.course_id.as_ref() else { return Some(SplitArrangeRefusal::NoSplits) };
        split_arrange_refusal(&self.event, id)
    }

    pub fn no_split_range_is_on_a_sheet(&self) -> bool {
        let (Some(id), Some(course)) = (self.course_id.as_ref(), self.course()) else { return false };
        course.has_splits() && placed_split_ranges(&self.event, id).is_empty()
    }

    pub fn arrange_unplaced_split_ranges(&mut self, context: &SheetContext) -> Option<PageRequest> {
        let id = self.course_id.clone()?;
        let mut made = None;
        self.perform_any("新しいシートに並べる", SplitArrangeError::message, |event, random_bytes| {
            made = Some(arrange_unplaced_split_ranges(event, &id, context, random_bytes)?);
            Ok(())
        });
        let made = made?;
        self.show_paper(&made, None)
    }

    pub fn open_print_target(&mut self, target: &SplitPrintTarget) -> Option<PageRequest> {
        self.show_paper(&target.sheet, Some(&target.window))
    }

    pub fn show_sheets_of_stage_four(&mut self) -> Option<PageRequest> {
        self.open_page(SidebarPage::Sheets, false)
    }

    pub fn set_window_range(&mut self, range: Option<&SplitRangeReference>, window: &SheetWindowID, sheet: &SheetID, context: &SheetContext) {
        let mut change: Option<WindowChange> = None;
        self.perform_any("窓の分割範囲を変える", describe_sheet_error, |event, _| {
            change = Some(set_range(event, range, window, sheet, context)?);
            Ok(())
        });
        if change.is_some_and(|change| change.reverted_to_fitted) {
            self.message = Some(crate::map_press::PageMessage::Info("窓を「記号に合わせる」に戻しました".to_string()));
        }
    }

    pub fn is_range_window(&self, window: &SheetWindow) -> bool {
        let Some(course) = self.event.course(&window.course) else { return false };
        !course.has_forking_elements() && course.split_range(window.range.as_ref()).is_some()
    }

    pub fn window_name(&self, window: &SheetWindow) -> String {
        let Some(course) = self.event.course(&window.course) else { return "?".to_string() };
        if course.has_forking_elements() {
            return course.name.clone();
        }
        match course.split_range(window.range.as_ref()) {
            Some(range) => format!("{}・分割範囲 {}", course.name, range.number),
            None => course.name.clone(),
        }
    }

    pub fn next_window_range_number(&self) -> Option<usize> {
        let course = self.course()?;
        let reference = next_window_range(&self.event, Some(&course.id))?;
        course.split_range(Some(&reference)).map(|range| range.number)
    }
}
