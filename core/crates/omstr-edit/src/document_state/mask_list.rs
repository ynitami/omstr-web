use std::collections::{HashMap, HashSet};

use omstr_model::course_mask::{LengthUnit, MapLength, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use omstr_model::event::{ControlID, ControlKind, Course, CourseControlID, CourseElement, CourseID, Event, UnderlayID};
use omstr_model::mask_sections::MaskSectionProblem;
use omstr_model::north_lines::{DrawnNorthLines, NorthLineSymbols};
use omstr_model::symbology::CourseSymbolCatalog;

use super::pages::SidebarPage;
use super::DocumentState;
use crate::control_list::{control_list, list_name};
use crate::event_editing::new_id;
use crate::map_press::PageMessage;
use crate::mask_editing::{self, MaskEditError};
use crate::mask_problems::{mask_troubles, MaskTrouble};
use crate::mask_ranges::{
    end_to_move, mask_range_clash_between, mask_row_indices, mask_section_spans, moving_end, MaskRangeMove, MaskSectionEnd, MaskShiftClick,
    OrderedMaskSection,
};
use crate::press_rules::{SectionCardButton, SectionCardRefusal};

pub const MASK_CROSSING_HINT: &str = "越えて移すときは「区間」の一覧で選び、つなぐときは片方を消してから広げます";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskRowSelection {
    pub anchor: CourseControlID,
    pub first: CourseControlID,
    pub last: CourseControlID,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskNote {
    pub text: String,
    pub reselect: Option<MaskReselect>,
}

impl MaskNote {
    fn text(text: String) -> MaskNote {
        MaskNote { text, reselect: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskReselect {
    pub label: String,
    pub rows: MaskRowSelection,
    pub after: Event,
    pub moved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskEndClick {
    pub section: MaskSectionID,
    pub row: CourseControlID,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskRowHalf {
    Upper,
    Lower,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskListKey {
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaskListRowKind {
    Control(CourseControlID),
    Fork,
    Loop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskListRow {
    pub element: usize,
    pub kind: MaskListRowKind,
    pub order: String,
    pub code: String,
    pub visits_again: bool,
}

impl MaskListRow {
    pub fn control(&self) -> Option<&CourseControlID> {
        match &self.kind {
            MaskListRowKind::Control(id) => Some(id),
            MaskListRowKind::Fork | MaskListRowKind::Loop => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MaskRowActionKind {
    SelectSection(MaskSectionID),
    RemoveSection(MaskSectionID),
    ShowRows(MaskStyle),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskRowAction {
    pub title: String,
    pub is_destructive: bool,
    pub is_enabled: bool,
    pub kind: MaskRowActionKind,
}

fn describe_mask_error(error: &MaskEditError) -> String {
    error.error_description()
}

fn control_of(course: &Course, element: usize) -> Option<CourseControlID> {
    course.elements.get(element)?.control().map(|placed| placed.id.clone())
}

pub fn is_beyond(row: &CourseControlID, end: &CourseControlID, section: &MaskSection, course: &Course) -> bool {
    let (Some(target), Some(clicked), Some(first), Some(last)) =
        (course.top_level_index(row), course.top_level_index(end), course.top_level_index(&section.first), course.top_level_index(&section.last))
    else {
        return false;
    };
    (clicked == last && target > last) || (clicked == first && target < first)
}

pub fn carries(end: MaskSectionEnd, section: &MaskSection, row: &CourseControlID, course: &Course) -> bool {
    let (Some(target), Some(first), Some(last)) = (course.top_level_index(row), course.top_level_index(&section.first), course.top_level_index(&section.last)) else {
        return false;
    };
    match end {
        MaskSectionEnd::First => target > last,
        MaskSectionEnd::Last => target < first,
    }
}

pub fn row_range(anchor: &CourseControlID, row: &CourseControlID, course: &Course) -> MaskRowSelection {
    let (Some(a), Some(b)) = (course.top_level_index(anchor), course.top_level_index(row)) else {
        return MaskRowSelection { anchor: row.clone(), first: row.clone(), last: row.clone() };
    };
    if a <= b {
        MaskRowSelection { anchor: anchor.clone(), first: anchor.clone(), last: row.clone() }
    } else {
        MaskRowSelection { anchor: anchor.clone(), first: row.clone(), last: anchor.clone() }
    }
}

impl DocumentState {
    pub fn mask_rows(&self) -> Option<&MaskRowSelection> {
        self.mask_rows.as_ref()
    }

    pub fn mask_note(&self) -> Option<&MaskNote> {
        self.mask_note.as_ref()
    }

    pub fn mask_end_click(&self) -> Option<&MaskEndClick> {
        self.mask_end_click.as_ref()
    }

    pub fn mask_return_row(&self) -> Option<usize> {
        self.mask_return_row
    }

    pub fn selected_mask_edit(&self) -> Option<&MaskEditID> {
        self.selected_mask_edit.as_ref()
    }

    pub fn dismiss_mask_note(&mut self) {
        self.mask_note = None;
    }

    pub fn select_mask_edit(&mut self, edit: Option<MaskEditID>) {
        self.selected_mask_edit = edit;
    }

    fn set_mask_rows(&mut self, rows: Option<MaskRowSelection>) {
        if rows.is_some() {
            self.selected_mask_section = None;
        }
        self.mask_rows = rows;
    }

    pub fn mask_list_course(&self) -> Option<&Course> {
        self.mask_editable_course_id()?;
        self.course()
    }

    pub fn mask_list_sections(&self) -> Vec<OrderedMaskSection> {
        self.course().map(mask_section_spans).unwrap_or_default()
    }

    pub fn mask_sections_at(&self, element: usize) -> Vec<OrderedMaskSection> {
        self.mask_list_sections().into_iter().filter(|span| span.range.contains(&element)).collect()
    }

    pub fn selected_section(&self) -> Option<&MaskSection> {
        let id = self.selected_mask_section.as_ref()?;
        self.course()?.mask.as_ref()?.sections.iter().find(|section| &section.id == id)
    }

    pub fn selected_mask_section_row(&self) -> Option<usize> {
        let id = self.selected_mask_section.as_ref()?;
        self.mask_list_sections().into_iter().find(|span| &span.section.id == id).map(|span| *span.range.start())
    }

    pub fn clear_mask_list(&mut self) {
        self.mask_rows = None;
        self.mask_note = None;
        self.mask_end_click = None;
        self.mask_return_row = None;
    }

    pub(super) fn mask_event_did_change(&mut self) {
        self.mask_end_click = None;
        self.mask_return_row = None;
        let stale = self.mask_note.as_ref().and_then(|note| note.reselect.as_ref()).is_some_and(|reselect| reselect.after != self.event);
        if stale {
            if let Some(note) = &mut self.mask_note {
                note.reselect = None;
            }
        }
    }

    pub(super) fn mask_selection_after_revert(&mut self, undone: &Event, page: Option<SidebarPage>) {
        self.clear_mask_list();
        let Some(id) = self.course_id.clone() else { return };
        let before: Vec<MaskSection> = undone.course(&id).and_then(|course| course.mask.as_ref()).map(|mask| mask.sections.clone()).unwrap_or_default();
        let now: Vec<MaskSection> = self.event.course(&id).and_then(|course| course.mask.as_ref()).map(|mask| mask.sections.clone()).unwrap_or_default();
        let find = |list: &[MaskSection], section: &MaskSectionID| list.iter().find(|found| &found.id == section).cloned();
        let changed: HashSet<MaskSectionID> =
            before.iter().chain(now.iter()).map(|section| section.id.clone()).filter(|section| find(&before, section) != find(&now, section)).collect();
        if changed.is_empty() {
            return;
        }
        if page != Some(SidebarPage::White) || self.mask_list_course().is_none() {
            if self.selected_mask_section.as_ref().is_some_and(|selected| !now.iter().any(|section| &section.id == selected)) {
                self.selected_mask_section = None;
            }
            return;
        }
        let remaining: HashSet<MaskSectionID> = changed.into_iter().filter(|section| now.iter().any(|found| &found.id == section)).collect();
        if self.selected_mask_section.as_ref().is_some_and(|selected| remaining.contains(selected)) {
            return;
        }
        let spans = self.event.course(&id).map(mask_section_spans).unwrap_or_default();
        let order: Vec<MaskSectionID> = spans.into_iter().map(|span| span.section.id).chain(now.iter().map(|section| section.id.clone())).collect();
        let picked = order.into_iter().find(|section| remaining.contains(section));
        self.select_mask_section(picked);
    }

    pub fn click_mask_row(&mut self, element: usize, half: MaskRowHalf, shift: bool) {
        let end_click = self.mask_end_click.take();
        self.mask_return_row = None;
        let Some(course) = self.mask_list_course().cloned() else { return };
        if element >= course.elements.len() {
            return;
        }
        let Some(row) = control_of(&course, element) else {
            if shift {
                self.mask_note = Some(MaskNote::text("分岐と周回の行は区間の端にできません".to_string()));
            }
            return;
        };
        if shift {
            if let Some(rows) = self.mask_rows.clone() {
                self.mask_note = None;
                self.set_mask_rows(Some(row_range(&rows.anchor, &row, &course)));
                return;
            }
            if let Some(id) = self.selected_mask_section.clone() {
                self.shift_click(&row, &id, &course, end_click);
                return;
            }
        }
        self.mask_note = None;
        let covering = self.mask_sections_at(element);
        let picked = match half {
            MaskRowHalf::Lower => covering.last(),
            MaskRowHalf::Upper => covering.first(),
        };
        if let Some(picked) = picked.cloned() {
            self.select_mask_section(Some(picked.section.id.clone()));
            if picked.section.first == row || picked.section.last == row {
                self.mask_end_click = Some(MaskEndClick { section: picked.section.id, row });
            }
        } else {
            self.set_mask_rows(Some(MaskRowSelection { anchor: row.clone(), first: row.clone(), last: row }));
        }
    }

    fn shift_click(&mut self, row: &CourseControlID, id: &MaskSectionID, course: &Course, end_click: Option<MaskEndClick>) {
        let Some(section) = course.mask.as_ref().and_then(|mask| mask.sections.iter().find(|section| &section.id == id)).cloned() else { return };
        match end_to_move(course, id, row) {
            MaskShiftClick::NotARow => {}
            MaskShiftClick::Reversed => {
                self.mask_note = Some(MaskNote::text(format!("{} は始めと終わりが逆です。「区間」の一覧で直します", self.mask_section_name(&section))));
            }
            MaskShiftClick::EndRow => {
                self.mask_note = Some(MaskNote::text("端の行です。始めや終わりを外すときは「区間」の一覧で選びます".to_string()));
            }
            MaskShiftClick::Move(end) => {
                let before = self.event.clone();
                self.move_mask_section_end(end, id, row);
                let Some(end_click) = end_click else { return };
                if &end_click.section != id || self.mask_note.is_none() || !is_beyond(row, &end_click.row, &section, course) {
                    return;
                }
                let rows = row_range(&end_click.row, row, course);
                let label = format!("代わりに {} を選ぶ", self.mask_range_name(&rows.first, &rows.last));
                let reselect = MaskReselect { label, rows, after: self.event.clone(), moved: self.event != before };
                if let Some(note) = &mut self.mask_note {
                    note.reselect = Some(reselect);
                }
            }
        }
    }

    pub fn reselect_mask_rows(&mut self, reselect: &MaskReselect) {
        if reselect.moved && self.event == reselect.after {
            self.undo();
        }
        self.mask_note = None;
        self.set_mask_rows(Some(reselect.rows.clone()));
    }

    pub fn mask_rows_name(&self) -> Option<String> {
        self.mask_rows.as_ref().map(|rows| self.mask_range_name(&rows.first, &rows.last))
    }

    pub fn mask_rows_clash(&self) -> Option<MaskSectionID> {
        let rows = self.mask_rows.as_ref()?;
        mask_range_clash_between(self.mask_list_course()?, &rows.first, &rows.last, None)
    }

    pub fn mask_rows_clash_text(&self) -> Option<String> {
        self.mask_rows_clash()
            .map(|clash| format!("{} と重なるので見せられません。広げるときは、その区間の行を押してから ⇧ クリックします", self.mask_section_name_of(&clash)))
    }

    pub fn show_mask_rows(&mut self, style: MaskStyle) {
        let Some(rows) = self.mask_rows.clone() else { return };
        if self.mask_rows_clash().is_some() {
            return;
        }
        let id = new_id(&mut self.random_bytes);
        self.add_mask_section_noting(MaskSection::new(id, rows.first, rows.last, style));
    }

    pub fn add_mask_section_over_leg(&mut self, from: &CourseControlID, to: &CourseControlID) {
        let id = new_id(&mut self.random_bytes);
        self.add_mask_section_noting(MaskSection::new(id, from.clone(), to.clone(), MaskStyle::Window));
    }

    pub fn add_mask_section_noting(&mut self, section: MaskSection) {
        let (Some(course_id), Some(course)) = (self.mask_editable_course_id(), self.mask_list_course().cloned()) else { return };
        if let Some(clash) = mask_range_clash_between(&course, &section.first, &section.last, None) {
            self.mask_note = Some(MaskNote::text(format!("{} が {} と重なります", self.mask_section_name(&section), self.mask_section_name_of(&clash))));
            return;
        }
        let added = section.clone();
        if let Some(error) = self.attempt_any("マスク区間を足す", |event, _| mask_editing::add_mask_section(event, added, &course_id).map(|_| ())) {
            let text = self.mask_refusal(&error, Some(&section)).unwrap_or_else(|| error.error_description());
            self.mask_note = Some(MaskNote::text(text));
            return;
        }
        self.select_mask_section(Some(section.id.clone()));
        self.mask_note = Some(MaskNote::text(format!("{} をマスク区間にしました（⌘Z で戻ります）", self.mask_section_name(&section))));
    }

    pub fn remove_mask_section_noting(&mut self, id: &MaskSectionID) {
        let Some(course_id) = self.mask_editable_course_id() else { return };
        let name = self.mask_section_name_of(id);
        if let Some(error) = self.attempt_any("マスク区間を消す", |event, _| mask_editing::remove_mask_section(event, id, &course_id)) {
            let text = self.mask_refusal(&error, None).unwrap_or_else(|| error.error_description());
            self.mask_note = Some(MaskNote::text(text));
            return;
        }
        if self.selected_mask_section.as_ref() == Some(id) {
            self.selected_mask_section = None;
        }
        self.mask_note = Some(MaskNote::text(format!("{name} を消しました（⌘Z で戻ります）")));
    }

    pub fn move_mask_section_end(&mut self, end: MaskSectionEnd, id: &MaskSectionID, row: &CourseControlID) {
        let (Some(course_id), Some(course)) = (self.mask_editable_course_id(), self.mask_list_course().cloned()) else { return };
        let Some(section) = course.mask.as_ref().and_then(|mask| mask.sections.iter().find(|section| &section.id == id)).cloned() else { return };
        let old = self.mask_section_name(&section);
        match moving_end(&course, end, id, row) {
            MaskRangeMove::Unchanged => {}
            MaskRangeMove::Blocked { by } => {
                self.mask_note =
                    Some(MaskNote::text(format!("{} に当たるので、{old} はこれ以上広げられません。{MASK_CROSSING_HINT}", self.mask_section_name_of(&by))));
            }
            MaskRangeMove::Refused { by } => {
                let text = if carries(end, &section, row, &course) {
                    format!("{} と重なるので、{old} を移せません", self.mask_section_name_of(&by))
                } else {
                    format!("{old} が {} と重なります", self.mask_section_name_of(&by))
                };
                self.mask_note = Some(MaskNote::text(text));
            }
            MaskRangeMove::RefusedReversed => {
                self.mask_note = Some(MaskNote::text(format!("{old} の終わりが始めより前にあります")));
            }
            MaskRangeMove::Moved { first, last } => {
                if !self.write_mask_range(&first, &last, id, &course_id) {
                    return;
                }
                let sentence = self.change_sentence(&section, &first, &last, &course);
                self.mask_note = Some(MaskNote::text(format!("{sentence}（⌘Z で戻ります）")));
            }
            MaskRangeMove::Stopped { first, last, by } => {
                if !self.write_mask_range(&first, &last, id, &course_id) {
                    return;
                }
                let stop = self.mask_row_name(match end {
                    MaskSectionEnd::First => &first,
                    MaskSectionEnd::Last => &last,
                });
                let text = format!(
                    "{} に当たるので {stop} で止め、{old} を {} にしました。{MASK_CROSSING_HINT}",
                    self.mask_section_name_of(&by),
                    self.mask_range_name(&first, &last)
                );
                self.mask_note = Some(MaskNote::text(text));
            }
        }
    }

    fn write_mask_range(&mut self, first: &CourseControlID, last: &CourseControlID, id: &MaskSectionID, course: &CourseID) -> bool {
        let error = self.attempt_any("マスク区間の範囲を変える", |event, _| {
            mask_editing::update_mask_section(event, id, course, |section| {
                section.first = first.clone();
                section.last = last.clone();
            })
        });
        let Some(error) = error else { return true };
        let text = self.mask_refusal(&error, None).unwrap_or_else(|| error.error_description());
        self.mask_note = Some(MaskNote::text(text));
        false
    }

    pub fn change_sentence(&self, section: &MaskSection, first: &CourseControlID, last: &CourseControlID, course: &Course) -> String {
        let old = self.mask_section_name(section);
        let new = self.mask_range_name(first, last);
        let (Some(a), Some(b), Some(c), Some(d)) =
            (course.top_level_index(&section.first), course.top_level_index(&section.last), course.top_level_index(first), course.top_level_index(last))
        else {
            return format!("{old} を {new} に移しました");
        };
        let (low, high) = (a.min(b), a.max(b));
        if c <= low && d >= high {
            return format!("{old} を {new} に広げました");
        }
        if c >= low && d <= high {
            return format!("{old} を {new} に縮めました");
        }
        if first == last {
            return format!("{old} の始めと終わりを {new} に移しました");
        }
        format!("{old} を {new} に移しました")
    }

    pub fn mask_list_section_holding(&self, from: &CourseControlID, to: &CourseControlID) -> Option<OrderedMaskSection> {
        let course = self.mask_list_course()?;
        let (a, b) = (course.top_level_index(from)?, course.top_level_index(to)?);
        self.mask_list_sections().into_iter().find(|span| span.range.contains(&a) && span.range.contains(&b))
    }

    pub fn section_card_refusal(&self, from: &CourseControlID, to: &CourseControlID, button: SectionCardButton) -> Option<String> {
        match button.refusal()? {
            SectionCardRefusal::InsideSection => {
                self.mask_list_section_holding(from, to).map(|span| format!("{} の中にあります", self.mask_section_name(&span.section)))
            }
            SectionCardRefusal::OffMainLine => Some("分岐と周回の中のレッグは区間の端にできません".to_string()),
        }
    }

    pub fn mask_row_actions(&self, element: usize) -> Vec<MaskRowAction> {
        let Some(course) = self.mask_list_course() else { return Vec::new() };
        let Some(row) = control_of(course, element) else { return Vec::new() };
        let mut actions: Vec<MaskRowAction> = self
            .mask_sections_at(element)
            .into_iter()
            .flat_map(|span| {
                let name = self.mask_section_name(&span.section);
                let id = span.section.id;
                [
                    MaskRowAction { title: format!("{name} を選ぶ"), is_destructive: false, is_enabled: true, kind: MaskRowActionKind::SelectSection(id.clone()) },
                    MaskRowAction { title: format!("{name} を消す"), is_destructive: true, is_enabled: true, kind: MaskRowActionKind::RemoveSection(id) },
                ]
            })
            .collect();
        if let Some(rows) = &self.mask_rows {
            if let (Some(a), Some(b), Some(index)) = (course.top_level_index(&rows.first), course.top_level_index(&rows.last), course.top_level_index(&row)) {
                if (a..=b).contains(&index) {
                    let open = self.mask_rows_clash().is_none();
                    actions.push(MaskRowAction { title: "ウィンドウで見せる".to_string(), is_destructive: false, is_enabled: open, kind: MaskRowActionKind::ShowRows(MaskStyle::Window) });
                    actions.push(MaskRowAction { title: "コリドーで見せる".to_string(), is_destructive: false, is_enabled: open, kind: MaskRowActionKind::ShowRows(MaskStyle::Corridor) });
                }
            }
        }
        actions
    }

    pub fn run_mask_row_action(&mut self, kind: &MaskRowActionKind) {
        match kind {
            MaskRowActionKind::SelectSection(id) => {
                self.mask_note = None;
                self.select_mask_section(Some(id.clone()));
            }
            MaskRowActionKind::RemoveSection(id) => self.remove_mask_section_noting(id),
            MaskRowActionKind::ShowRows(style) => self.show_mask_rows(*style),
        }
    }

    pub fn mask_list_rows(&self) -> Vec<MaskListRow> {
        let Some(course) = self.course() else { return Vec::new() };
        let shown = self.view().shown_course.as_ref().map(|shown| control_list(&self.event, shown)).unwrap_or_default();
        let mut seen: HashSet<ControlID> = HashSet::new();
        let mut visits_again: HashMap<CourseControlID, bool> = HashMap::new();
        let mut named = HashMap::new();
        for row in shown {
            visits_again.insert(row.id.clone(), seen.contains(&row.control_id));
            seen.insert(row.control_id.clone());
            named.insert(row.id.clone(), row);
        }
        course
            .elements
            .iter()
            .enumerate()
            .map(|(index, element)| match element {
                CourseElement::Control(placed) => {
                    let row = named.get(&placed.id);
                    let control = self.event.control(&placed.control_id);
                    let order = row.map(|row| row.order.clone()).or_else(|| control.map(|control| list_name(control.kind).to_string())).unwrap_or_else(|| "?".to_string());
                    let code = row.map(|row| row.code.clone()).or_else(|| control.map(|control| control.code.clone())).unwrap_or_default();
                    MaskListRow { element: index, kind: MaskListRowKind::Control(placed.id.clone()), order, code, visits_again: visits_again.get(&placed.id).copied().unwrap_or(false) }
                }
                CourseElement::Fork(_) => MaskListRow { element: index, kind: MaskListRowKind::Fork, order: "分岐".to_string(), code: String::new(), visits_again: false },
                CourseElement::Loop(_) => MaskListRow { element: index, kind: MaskListRowKind::Loop, order: "周回".to_string(), code: String::new(), visits_again: false },
            })
            .collect()
    }

    pub fn mask_row_name(&self, id: &CourseControlID) -> String {
        self.mask_row_name_in(id, &self.mask_list_rows())
    }

    fn mask_row_name_in(&self, id: &CourseControlID, rows: &[MaskListRow]) -> String {
        let view = self.view();
        let kind = view.course_control(id).and_then(|placed| self.event.control(&placed.control_id)).map(|control| control.kind);
        let Some(row) = rows.iter().find(|row| row.control() == Some(id)) else {
            return view.course_control(id).and_then(|placed| self.event.control(&placed.control_id)).map(|control| control.code.clone()).unwrap_or_else(|| "?".to_string());
        };
        match kind {
            None => row.order.clone(),
            Some(ControlKind::MapIssue | ControlKind::MapExchange) => format!("{}（{}）", row.order, row.code),
            Some(ControlKind::Start | ControlKind::Finish | ControlKind::Control) => row.order.clone(),
        }
    }

    pub fn mask_row_label(&self, id: &CourseControlID) -> String {
        self.mask_row_label_in(id, &self.mask_list_rows())
    }

    pub fn mask_row_label_in(&self, id: &CourseControlID, rows: &[MaskListRow]) -> String {
        match rows.iter().find(|row| row.control() == Some(id)) {
            Some(row) => format!("{}（{}）", row.order, row.code),
            None => self.mask_row_name_in(id, rows),
        }
    }

    pub fn mask_range_name(&self, first: &CourseControlID, last: &CourseControlID) -> String {
        self.mask_range_name_in(first, last, &self.mask_list_rows())
    }

    pub fn mask_range_name_in(&self, first: &CourseControlID, last: &CourseControlID, rows: &[MaskListRow]) -> String {
        if first == last {
            self.mask_row_name_in(first, rows)
        } else {
            format!("{}→{}", self.mask_row_name_in(first, rows), self.mask_row_name_in(last, rows))
        }
    }

    pub fn mask_section_name(&self, section: &MaskSection) -> String {
        self.mask_section_name_in(section, &self.mask_list_rows())
    }

    pub fn mask_section_name_in(&self, section: &MaskSection, rows: &[MaskListRow]) -> String {
        self.mask_range_name_in(&section.first, &section.last, rows)
    }

    pub fn mask_section_name_of(&self, id: &MaskSectionID) -> String {
        match self.course().and_then(|course| course.mask.as_ref()).and_then(|mask| mask.sections.iter().find(|section| &section.id == id)) {
            Some(section) => self.mask_section_name(section),
            None => "?".to_string(),
        }
    }

    pub fn mask_section_position(&self, id: &MaskSectionID) -> usize {
        let sections = self.course().and_then(|course| course.mask.as_ref()).map(|mask| mask.sections.as_slice()).unwrap_or_default();
        sections.iter().position(|section| &section.id == id).unwrap_or(sections.len()) + 1
    }

    pub fn mask_refusal(&self, error: &MaskEditError, attempted: Option<&MaskSection>) -> Option<String> {
        let MaskEditError::InvalidSection(problem) = error else { return None };
        let exists = |id: &MaskSectionID| self.course().and_then(|course| course.mask.as_ref()).is_some_and(|mask| mask.sections.iter().any(|section| &section.id == id));
        let name = |id: &MaskSectionID| match attempted {
            Some(attempted) if &attempted.id == id && !exists(id) => self.mask_section_name(attempted),
            Some(_) | None => self.mask_section_name_of(id),
        };
        Some(match problem {
            MaskSectionProblem::Overlapping { first, second, .. } => format!("{} が {} と重なります", name(second), name(first)),
            MaskSectionProblem::Reversed { section, .. } => format!("{} の終わりが始めより前にあります", name(section)),
            MaskSectionProblem::BoundaryNotOnCourse { section, .. } => {
                format!("マスク区間 {} 番目の始めか終わりが、コースのコントロールではありません", self.mask_section_position(section))
            }
        })
    }

    pub fn mask_guide_text(&self) -> &'static str {
        if self.course().and_then(|course| course.mask.as_ref()).is_some_and(|mask| !mask.sections.is_empty()) {
            "区間の行を押すと、その区間の形と大きさがここに出ます"
        } else {
            "行をクリックして選び、⇧ を押して別の行をクリックすると、間も続けて選べます。選んだ範囲だけ地図を見せ、ほかを白にできます"
        }
    }

    pub fn mask_trouble_notices(&self) -> Vec<String> {
        let Some(course) = self.course() else { return Vec::new() };
        if self.view().shows_overview {
            return Vec::new();
        }
        mask_troubles(course)
            .into_iter()
            .map(|trouble| match trouble {
                MaskTrouble::SameRange(a, _) => format!("{} の区間が 2 つあるので、このコースは白を出せません。片方を消してください", self.mask_section_name_of(&a)),
                MaskTrouble::Overlapping(a, b) => format!(
                    "{} と {} が重なるので、このコースは白を出せません。片方を消すか、範囲を直します",
                    self.mask_section_name_of(&a),
                    self.mask_section_name_of(&b)
                ),
                MaskTrouble::Reversed(id) => format!("{} の終わりが始めより前にあるので、このコースは白を出せません。範囲を直します", self.mask_section_name_of(&id)),
                MaskTrouble::NotOnCourse { position } => format!("マスク区間 {position} 番目の始めか終わりがコースに無いので、このコースは白を出せません"),
            })
            .collect()
    }

    pub fn mask_delete_reaches_section(&self, page: SidebarPage) -> bool {
        page == SidebarPage::White
            && self.mask_list_course().is_some()
            && self.selected_mask_section.is_some()
            && self.selection.is_none()
            && self.selected_custom_object.is_none()
            && !self.group.is_group()
            && self.selected_description_field().is_none()
            && self.selected_mask_edit.is_none()
    }

    pub fn delete_selected_mask_section(&mut self) {
        if self.mask_list_course().is_none() {
            return;
        }
        let Some(id) = self.selected_mask_section.clone() else { return };
        self.remove_mask_section_noting(&id);
    }

    pub fn mask_row_elements(&self) -> Vec<usize> {
        self.mask_list_course().map(mask_row_indices).unwrap_or_default()
    }

    pub fn move_mask_rows(&mut self, key: MaskListKey, extending: bool) -> Option<usize> {
        let course = self.mask_list_course()?.clone();
        let rows = mask_row_indices(&course);
        if rows.is_empty() {
            return None;
        }
        self.mask_end_click = None;
        self.mask_return_row = None;
        self.mask_note = None;
        let step: isize = match key {
            MaskListKey::Up => -1,
            MaskListKey::Down => 1,
        };
        let neighbour = |element: usize| -> usize {
            match rows.iter().position(|row| *row == element) {
                Some(at) => rows[(at as isize + step).clamp(0, rows.len() as isize - 1) as usize],
                None => element,
            }
        };
        if let Some(current) = self.mask_rows.clone() {
            if let (Some(anchor), Some(first), Some(last)) =
                (course.top_level_index(&current.anchor), course.top_level_index(&current.first), course.top_level_index(&current.last))
            {
                if extending {
                    let moving = if first == anchor { last } else { first };
                    let next = neighbour(moving);
                    let target = control_of(&course, next)?;
                    self.set_mask_rows(Some(row_range(&current.anchor, &target, &course)));
                    return Some(next);
                }
                let next = neighbour(match key {
                    MaskListKey::Up => first,
                    MaskListKey::Down => last,
                });
                let target = control_of(&course, next)?;
                self.set_mask_rows(Some(MaskRowSelection { anchor: target.clone(), first: target.clone(), last: target }));
                return Some(next);
            }
        }
        let selected_span = self.selected_mask_section.as_ref().and_then(|id| self.mask_list_sections().into_iter().find(|span| &span.section.id == id));
        let start = match (selected_span, key) {
            (Some(span), MaskListKey::Up) => neighbour(*span.range.start()),
            (Some(span), MaskListKey::Down) => neighbour(*span.range.end()),
            (None, MaskListKey::Up) => rows[rows.len() - 1],
            (None, MaskListKey::Down) => rows[0],
        };
        let target = control_of(&course, start)?;
        self.set_mask_rows(Some(MaskRowSelection { anchor: target.clone(), first: target.clone(), last: target }));
        Some(start)
    }

    pub fn return_in_mask_list(&mut self) {
        let Some(course) = self.mask_list_course().cloned() else { return };
        if let Some(rows) = self.mask_rows.clone() {
            if let (Some(anchor), Some(first), Some(last)) = (course.top_level_index(&rows.anchor), course.top_level_index(&rows.first), course.top_level_index(&rows.last)) {
                let Some(picked) = self.mask_list_sections().into_iter().find(|span| span.range.contains(&first) && span.range.contains(&last)) else { return };
                self.mask_note = None;
                self.select_mask_section(Some(picked.section.id));
                self.mask_return_row = Some(anchor);
                return;
            }
        }
        let (Some(element), Some(id)) = (self.mask_return_row, self.selected_mask_section.clone()) else { return };
        let sharing = self.mask_sections_at(element);
        if sharing.len() <= 1 {
            return;
        }
        let Some(at) = sharing.iter().position(|span| span.section.id == id) else { return };
        self.mask_note = None;
        self.select_mask_section(Some(sharing[(at + 1) % sharing.len()].section.id.clone()));
        self.mask_return_row = Some(element);
    }

    pub fn add_mask_section(&mut self, section: MaskSection, course: &CourseID) -> Option<MaskSectionID> {
        let mut added = None;
        self.perform_any("マスク区間を足す", describe_mask_error, |event, _| {
            added = Some(mask_editing::add_mask_section(event, section, course)?);
            Ok(())
        });
        added
    }

    pub fn update_mask_section(&mut self, id: &MaskSectionID, course: &CourseID, body: impl FnOnce(&mut MaskSection)) {
        self.perform_any("マスク区間を変える", describe_mask_error, |event, _| mask_editing::update_mask_section(event, id, course, body));
    }

    pub fn remove_mask_section(&mut self, id: &MaskSectionID, course: &CourseID) {
        self.perform_any("マスク区間を消す", describe_mask_error, |event, _| mask_editing::remove_mask_section(event, id, course));
    }

    pub fn set_white_opacity(&mut self, percent: f64, course: &CourseID) {
        self.perform_any("白の不透明度を変える", describe_mask_error, |event, _| mask_editing::set_white_opacity(event, percent, course));
    }

    pub fn set_keep_clear(&mut self, length: MapLength, course: &CourseID) {
        self.perform_any("マスク区間の外のレッグを守る距離を変える", describe_mask_error, |event, _| mask_editing::set_keep_clear(event, length, course));
    }

    pub fn add_mask_edit(&mut self, edit: MaskEdit, course: &CourseID, index: Option<usize>) -> Option<MaskEditID> {
        let mut added = None;
        self.perform_any("手修正を足す", describe_mask_error, |event, _| {
            added = Some(mask_editing::add_mask_edit(event, edit, course, index)?);
            Ok(())
        });
        added
    }

    pub fn update_mask_edit(&mut self, id: &MaskEditID, course: &CourseID, body: impl FnOnce(&mut MaskEdit)) {
        self.perform_any("手修正を変える", describe_mask_error, |event, _| mask_editing::update_mask_edit(event, id, course, body));
    }

    pub fn remove_mask_edit(&mut self, id: &MaskEditID, course: &CourseID) {
        self.perform_any("手修正を消す", describe_mask_error, |event, _| mask_editing::remove_mask_edit(event, id, course));
    }

    pub fn move_mask_edit(&mut self, id: &MaskEditID, index: usize, course: &CourseID) {
        self.perform_any("手修正の順番を変える", describe_mask_error, |event, _| mask_editing::move_mask_edit(event, id, index, course));
    }

    pub fn set_mask_edit_enabled(&mut self, id: &MaskEditID, enabled: bool, course: &CourseID) {
        let name = if enabled { "手修正を有効にする" } else { "手修正を無効にする" };
        self.perform_any(name, describe_mask_error, |event, _| mask_editing::set_mask_edit_enabled(event, id, enabled, course));
    }

    pub fn add_drawn_mask_edit(&mut self, operation: MaskEditOperation, shape: MaskShape) {
        let Some(id) = self.mask_editable_course_id() else { return };
        if self.event.course(&id).and_then(|course| course.mask.as_ref()).is_none_or(|mask| mask.sections.is_empty()) {
            self.message = Some(PageMessage::Info("このコースにはマスク区間がありません。手修正は残りますが、マスク区間を足すまで白は出ません".to_string()));
        }
        let id_of_edit = new_id(&mut self.random_bytes);
        self.selected_mask_edit = self.add_mask_edit(MaskEdit { id: id_of_edit, operation, shape, is_enabled: true }, &id, None);
    }

    pub fn converted(&self, length: MapLength, unit: LengthUnit, catalog: &CourseSymbolCatalog) -> MapLength {
        let map_scale = self.event.map_scale;
        let print_scale = self.course().map(|course| course.print_scale).unwrap_or(map_scale);
        let percent = self.course().map(|course| course.symbol_size_percent).unwrap_or(Course::FULL_SYMBOL_SIZE_PERCENT);
        let millimetres = length.map_millimetres(map_scale, print_scale, percent, catalog);
        let unit_millimetres = MapLength::new(1.0, unit).map_millimetres(map_scale, print_scale, percent, catalog);
        MapLength::new((millimetres / unit_millimetres * 100.0).round() / 100.0, unit)
    }

    pub fn set_north_line_symbols(&mut self, choice: NorthLineSymbols, underlay: &UnderlayID) {
        self.perform("磁北線の記号を選ぶ", |event, _| {
            if let Some(found) = event.underlays.iter_mut().find(|found| &found.id == underlay) {
                found.north_line_symbols = choice;
            }
            Ok(())
        });
    }

    pub fn set_drawn_north_lines(&mut self, settings: DrawnNorthLines) {
        self.perform("引く磁北線を変える", |event, _| {
            event.drawn_north_lines = settings;
            Ok(())
        });
    }
}
