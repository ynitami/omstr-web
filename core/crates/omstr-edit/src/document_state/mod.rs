pub mod canvas_marks;
pub mod canvas_reading;
pub mod card;
pub mod card_keeps_visible;
pub mod card_stage;
mod code;
pub mod control_list;
pub mod custom;
pub mod descriptions;
pub mod escape;
pub mod classes;
pub mod finding_rows;
pub mod forks;
pub mod georeference;
pub mod map_scale;
pub mod map_windows;
pub mod mask_list;
pub mod pages;
pub mod paper_press;
pub mod sheet_rows;
pub mod print_frame;
pub mod sheet_texts;
pub mod sheets;
pub mod split_page;
pub mod splits;
pub mod symbol_hiding;
pub mod underlays;
pub mod rule_set;
pub mod settings;
mod gestures;
mod group;
mod menu;
mod press;
mod revision;
mod stage;
#[cfg(feature = "testing")]
mod testing;
pub mod trace;

use std::collections::HashMap;

use omstr_model::custom_objects::CustomObjectID;
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::paper_frame::{PaperFrame, PaperFrameSource};
use omstr_model::print_page::PrintPage;
use omstr_model::forking::ForkID;
use omstr_model::course_mask::{MaskEditID, MaskSectionID};
use omstr_model::sheet::{PrintSheet, SheetID, SheetWindowID};
use omstr_model::sheet_layout::SheetWindowLayout;
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::DescriptionColumn;
use omstr_model::variations::Variation;

use crate::event_editing::EditError;
use crate::insertion_anchor::InsertionAnchor;
use crate::later_stage::RegistrationSession;
use crate::leg_plus::LegPlus;
use crate::leg_trace::TraceTolerance;
use crate::trace_target::CourseLeg;
use trace::{TraceDraft, TracedLeg};
use crate::map_press::{Gesture, MapCard, PageMessage, PendingPress};
use crate::recent_description_symbols::RecentDescriptionSymbols;
use crate::course_layouts::CourseLayouts;
use crate::picking::{CourseDisplay, CourseView, Selection};
use crate::press_rules::Stage;
use crate::selection_group::SelectionGroup;
use crate::tool::Tool;
use crate::undo_history::UndoHistory;
use mask_list::{MaskEndClick, MaskNote, MaskRowSelection};
use pages::{PageRequest, SidebarPage};
use sheets::{CanvasMode, OutputPlace, ToolMemoryKey};

pub type RandomBytes = Box<dyn FnMut() -> [u8; 16]>;

pub struct DocumentState {
    event: Event,
    history: UndoHistory,
    random_bytes: RandomBytes,
    drag_origin: Option<Event>,
    first_frame_while_dragging: Option<PaperFrame>,
    course_id: Option<CourseID>,
    preferred_variation: Option<Variation>,
    insertion_target: Option<InsertionAnchor>,
    selection: Option<Selection>,
    group: SelectionGroup,
    card: Option<MapCard>,
    tracing: Option<TraceDraft>,
    kept_trace: Option<TraceDraft>,
    traced: Option<TracedLeg>,
    moved_gap_legs: Vec<CourseLeg>,
    trace_tolerance: TraceTolerance,
    just_inserted_bend: Option<Selection>,
    hover_plus: Option<LegPlus>,
    description_field: Option<DescriptionColumn>,
    recent_description_symbols: RecentDescriptionSymbols,
    selected_mask_section: Option<MaskSectionID>,
    selected_custom_object: Option<CustomObjectID>,
    custom_text_draft: String,
    press_note: Option<String>,
    message: Option<PageMessage>,
    tool: Tool,
    pinned_tool: Option<Tool>,
    tool_before_one_shot: Option<Tool>,
    stage: Stage,
    is_restoring_tool: bool,
    tool_memory: HashMap<ToolMemoryKey, Tool>,
    course_display: CourseDisplay,
    shows_pool_controls: bool,
    pending_points: Vec<MapPoint>,
    pending_georeference_point: Option<MapPoint>,
    registration: Option<RegistrationSession>,
    removed_references: Vec<underlays::RemovedReference>,
    focused_fork: Option<ForkID>,
    pending_press: Option<PendingPress>,
    gesture: Option<Gesture>,
    paper_pressing: Option<paper_press::PaperPressing>,
    open_sheet_id: Option<SheetID>,
    canvas_mode: CanvasMode,
    selected_window: Option<SheetWindowID>,
    selects_title: bool,
    last_opened_sheet_id: Option<SheetID>,
    output_place: Option<OutputPlace>,
    course_change_keeps_window: bool,
    mask_rows: Option<MaskRowSelection>,
    mask_note: Option<MaskNote>,
    mask_end_click: Option<MaskEndClick>,
    mask_return_row: Option<usize>,
    selected_mask_edit: Option<MaskEditID>,
    draws_hidden_symbols: bool,
    lightens_white: bool,
    revision: u64,
    layouts: CourseLayouts,
}

impl DocumentState {
    pub fn new(event: Event, random_bytes: RandomBytes) -> DocumentState {
        DocumentState::with_trace_tolerance(event, random_bytes, TraceTolerance::Normal)
    }

    pub fn with_trace_tolerance(event: Event, random_bytes: RandomBytes, trace_tolerance: TraceTolerance) -> DocumentState {
        let course_id = event.courses.first().map(|course| course.id.clone());
        let stage = DocumentState::initial_stage_of(&event);
        DocumentState {
            event,
            history: UndoHistory::new(),
            random_bytes,
            drag_origin: None,
            first_frame_while_dragging: None,
            course_id,
            preferred_variation: None,
            insertion_target: None,
            selection: None,
            group: SelectionGroup::default(),
            card: None,
            tracing: None,
            kept_trace: None,
            traced: None,
            moved_gap_legs: Vec::new(),
            trace_tolerance,
            just_inserted_bend: None,
            hover_plus: None,
            description_field: None,
            recent_description_symbols: RecentDescriptionSymbols::new(),
            selected_mask_section: None,
            selected_custom_object: None,
            custom_text_draft: String::new(),
            press_note: None,
            message: None,
            tool: Tool::Select,
            pinned_tool: None,
            tool_before_one_shot: None,
            stage,
            is_restoring_tool: false,
            tool_memory: HashMap::new(),
            course_display: CourseDisplay::Variation,
            shows_pool_controls: true,
            pending_points: Vec::new(),
            pending_georeference_point: None,
            registration: None,
            removed_references: Vec::new(),
            focused_fork: None,
            pending_press: None,
            gesture: None,
            paper_pressing: None,
            open_sheet_id: None,
            canvas_mode: CanvasMode::Map,
            selected_window: None,
            selects_title: false,
            last_opened_sheet_id: None,
            output_place: None,
            course_change_keeps_window: false,
            mask_rows: None,
            mask_note: None,
            mask_end_click: None,
            mask_return_row: None,
            selected_mask_edit: None,
            draws_hidden_symbols: false,
            lightens_white: false,
            revision: 0,
            layouts: CourseLayouts::default(),
        }
    }

    fn initial_stage_of(event: &Event) -> Stage {
        if event.underlays.is_empty() {
            Stage::Map
        } else {
            Stage::Course
        }
    }

    pub fn initial_stage(&self) -> Stage {
        DocumentState::initial_stage_of(&self.event)
    }

    pub fn event(&self) -> &Event {
        &self.event
    }

    pub fn view(&self) -> CourseView<'_> {
        self.layouts.view(&self.event, self.course_id.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls)
    }

    pub fn print_page(&self, course: &Course) -> Option<PrintPage> {
        self.layouts.print_page(&self.event, course)
    }

    pub fn window_layouts(&self, sheet: &PrintSheet) -> Vec<SheetWindowLayout<'static>> {
        self.layouts.window_layouts(&self.event, sheet)
    }

    pub fn replace_kept_layouts(&mut self, layouts: CourseLayouts) -> CourseLayouts {
        std::mem::replace(&mut self.layouts, layouts)
    }

    pub fn course(&self) -> Option<&Course> {
        self.course_id.as_ref().and_then(|id| self.event.course(id))
    }

    pub fn course_id(&self) -> Option<&CourseID> {
        self.course_id.as_ref()
    }

    pub fn set_course_id(&mut self, course_id: Option<CourseID>) {
        if self.course_id == course_id {
            return;
        }
        self.course_id = course_id;
        self.kept_trace = None;
        self.moved_gap_legs.clear();
        self.set_selection(None);
        self.group = SelectionGroup::default();
        self.set_card(None);
        self.selected_mask_section = None;
        self.clear_mask_list();
        self.focused_fork = None;
        self.preferred_variation = None;
        self.insertion_target = None;
        self.course_did_change_for_windows();
    }

    pub fn step_course(&mut self, offset: isize) {
        let ids: Vec<Option<CourseID>> = std::iter::once(None).chain(self.event.courses.iter().map(|course| Some(course.id.clone()))).collect();
        let Some(index) = ids.iter().position(|id| id == &self.course_id) else { return };
        let count = ids.len() as isize;
        let next = ((index as isize + offset) % count + count) % count;
        self.set_course_id(ids[next as usize].clone());
    }

    pub fn preferred_variation(&self) -> Option<&Variation> {
        self.preferred_variation.as_ref()
    }

    pub fn set_preferred_variation(&mut self, variation: Option<Variation>) {
        self.preferred_variation = variation;
    }

    pub fn insertion_target(&self) -> Option<&InsertionAnchor> {
        self.insertion_target.as_ref()
    }

    pub fn set_insertion_target(&mut self, anchor: Option<InsertionAnchor>) {
        self.insertion_target = anchor;
    }

    pub fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }

    pub fn set_selection(&mut self, selection: Option<Selection>) {
        let changed = self.selection != selection;
        self.selection = selection;
        if self.selection.is_some() {
            self.group = SelectionGroup::default();
        }
        if self.card == Some(MapCard::Trace) && changed {
            self.set_card(None);
        }
        if let (true, Some((from, to))) = (changed, self.selection.as_ref().and_then(Selection::leg)) {
            let leg = CourseLeg::new(from.clone(), to.clone());
            self.moved_gap_legs.retain(|moved| moved != &leg);
        }
    }

    pub fn group(&self) -> &SelectionGroup {
        &self.group
    }

    pub fn card(&self) -> Option<&MapCard> {
        self.card.as_ref()
    }

    fn set_card(&mut self, card: Option<MapCard>) {
        self.card = card;
        if self.card != Some(MapCard::Trace) {
            self.traced = None;
        }
    }

    pub fn tracing(&self) -> Option<&TraceDraft> {
        self.tracing.as_ref()
    }

    pub fn kept_trace(&self) -> Option<&TraceDraft> {
        self.kept_trace.as_ref()
    }

    pub fn traced(&self) -> Option<&TracedLeg> {
        self.traced.as_ref()
    }

    pub fn hover_plus(&self) -> Option<&LegPlus> {
        self.hover_plus.as_ref()
    }

    pub fn just_inserted_bend(&self) -> Option<&Selection> {
        self.just_inserted_bend.as_ref()
    }

    pub fn description_field(&self) -> Option<DescriptionColumn> {
        self.description_field
    }

    pub fn selected_mask_section(&self) -> Option<&MaskSectionID> {
        self.selected_mask_section.as_ref()
    }

    pub fn select_mask_section(&mut self, section: Option<MaskSectionID>) {
        if section.is_some() {
            self.mask_rows = None;
        }
        self.selected_mask_section = section;
    }

    pub fn selected_custom_object(&self) -> Option<&CustomObjectID> {
        self.selected_custom_object.as_ref()
    }

    pub fn press_note(&self) -> Option<&str> {
        self.press_note.as_deref()
    }

    pub fn clear_press_note(&mut self) {
        self.press_note = None;
    }

    pub fn message(&self) -> Option<&PageMessage> {
        self.message.as_ref()
    }

    pub fn clear_message(&mut self) {
        self.message = None;
    }

    pub fn show_message(&mut self, message: PageMessage) {
        self.message = Some(message);
    }

    pub fn course_display(&self) -> CourseDisplay {
        self.course_display
    }

    pub fn set_course_display(&mut self, display: CourseDisplay) {
        if self.course_display == display {
            return;
        }
        self.course_display = display;
        self.set_selection(None);
    }

    pub fn shows_pool_controls(&self) -> bool {
        self.shows_pool_controls
    }

    pub fn set_shows_pool_controls(&mut self, shows: bool) {
        if self.shows_pool_controls == shows {
            return;
        }
        self.shows_pool_controls = shows;
        if matches!(self.selection, Some(Selection::PoolControl(_))) {
            self.close_card();
        }
    }

    pub fn pending_points(&self) -> &[MapPoint] {
        &self.pending_points
    }

    pub fn pending_georeference_point(&self) -> Option<MapPoint> {
        self.pending_georeference_point
    }

    pub fn registration(&self) -> Option<&RegistrationSession> {
        self.registration.as_ref()
    }

    pub fn start_registration(&mut self, session: RegistrationSession) {
        self.registration = Some(session);
        self.set_tool(Tool::Register);
    }

    pub fn cancel_registration(&mut self) {
        self.registration = None;
        self.set_tool(Tool::Select);
    }

    pub fn focused_fork(&self) -> Option<&ForkID> {
        self.focused_fork.as_ref()
    }

    pub fn gesture(&self) -> Option<&Gesture> {
        self.gesture.as_ref()
    }

    pub fn pending_press(&self) -> Option<&PendingPress> {
        self.pending_press.as_ref()
    }

    pub fn perform(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Event, &mut RandomBytes) -> Result<(), EditError>,
    ) {
        self.perform_explaining(name, |_| None, change);
    }

    pub fn perform_explaining(
        &mut self,
        name: &str,
        explain: impl FnOnce(&EditError) -> Option<String>,
        change: impl FnOnce(&mut Event, &mut RandomBytes) -> Result<(), EditError>,
    ) {
        let Some(error) = self.attempt(name, change) else { return };
        let reason = explain(&error).unwrap_or_else(|| error.description());
        self.message = Some(PageMessage::Failure(format!("「{name}」はできませんでした: {reason}")));
    }

    pub fn attempt(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Event, &mut RandomBytes) -> Result<(), EditError>,
    ) -> Option<EditError> {
        self.attempt_any(name, change)
    }

    pub fn perform_any<E>(
        &mut self,
        name: &str,
        describe: impl FnOnce(&E) -> String,
        change: impl FnOnce(&mut Event, &mut RandomBytes) -> Result<(), E>,
    ) -> bool {
        let Some(error) = self.attempt_any(name, change) else { return true };
        self.message = Some(PageMessage::Failure(format!("「{name}」はできませんでした: {}", describe(&error))));
        false
    }

    pub fn attempt_any<E>(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Event, &mut RandomBytes) -> Result<(), E>,
    ) -> Option<E> {
        let mut edited = self.event.clone();
        if let Err(error) = change(&mut edited, &mut self.random_bytes) {
            return Some(error);
        }
        if edited == self.event {
            return None;
        }
        let previous = std::mem::replace(&mut self.event, edited);
        self.revision += 1;
        self.after_apply();
        self.history.record(previous, name);
        None
    }

    pub fn replace_without_undo(&mut self, edited: Event) {
        if edited == self.event {
            return;
        }
        self.event = edited;
        self.revision += 1;
        self.after_apply();
    }

    pub fn revert_to(&mut self, saved: Event) {
        self.set_card(None);
        self.set_selection(None);
        self.history = UndoHistory::new();
        if saved != self.event {
            self.event = saved;
            self.revision += 1;
        }
        self.after_apply();
    }

    pub fn begin_preview(&mut self) {
        self.first_frame_while_dragging = self.paper_frame().filter(|frame| frame.source == PaperFrameSource::First);
        self.drag_origin = Some(self.event.clone());
    }

    pub fn preview(&mut self, edited: Event) {
        if self.drag_origin.is_none() {
            return;
        }
        self.event = edited;
        self.after_apply();
    }

    pub fn commit_preview(&mut self, name: &str) {
        let Some(origin) = self.drag_origin.take() else { return };
        self.first_frame_while_dragging = None;
        if origin != self.event {
            self.revision += 1;
            self.history.record(origin, name);
        }
    }

    pub fn is_previewing(&self) -> bool {
        self.drag_origin.is_some()
    }

    fn after_apply(&mut self) {
        self.mask_event_did_change();
        if let Some(id) = &self.course_id {
            if self.event.course(id).is_none() {
                let first = self.event.courses.first().map(|course| course.id.clone());
                self.set_course_id(first);
            }
        }
        self.reconcile_sheet_state();
    }

    pub fn undo(&mut self) -> bool {
        self.revert(true, None).is_some()
    }

    pub fn redo(&mut self) -> bool {
        self.revert(false, None).is_some()
    }

    pub fn undo_on(&mut self, page: SidebarPage) -> Option<Option<PageRequest>> {
        self.revert(true, Some(page))
    }

    pub fn redo_on(&mut self, page: SidebarPage) -> Option<Option<PageRequest>> {
        self.revert(false, Some(page))
    }

    fn revert(&mut self, undoing: bool, page: Option<SidebarPage>) -> Option<Option<PageRequest>> {
        let current = self.event.clone();
        let step = if undoing { self.history.take_undo(current.clone()) } else { self.history.take_redo(current.clone()) }?;
        Some(self.restore_step(step.into_parts().0, &current, page))
    }

    fn restore_step(&mut self, event: Event, undone: &Event, page: Option<SidebarPage>) -> Option<PageRequest> {
        if self.card == Some(MapCard::Trace) {
            self.set_card(None);
        }
        self.kept_trace = None;
        self.event = event;
        self.revision += 1;
        self.after_apply();
        let request = self.sheets_did_revert(undone);
        self.mask_selection_after_revert(undone, page);
        request
    }

    pub fn undo_count(&self) -> usize {
        self.history.undo_count()
    }

    pub fn redo_count(&self) -> usize {
        self.history.redo_count()
    }

    pub fn undo_action_name(&self) -> Option<&str> {
        self.history.undo_action_name()
    }

    pub fn redo_action_name(&self) -> Option<&str> {
        self.history.redo_action_name()
    }

    pub fn in_one_operation<R>(&mut self, body: impl FnOnce(&mut DocumentState) -> R) -> R {
        self.history.begin_operation();
        let result = body(self);
        self.history.end_operation();
        result
    }

    pub fn add_course(&mut self) {
        self.in_one_operation(|state| {
            let mut created = None;
            state.perform("コースを足す", |event, random_bytes| {
                let name = format!("コース {}", event.courses.len() + 1);
                created = Some(crate::event_editing::add_course(event, &name, 10000, random_bytes));
                Ok(())
            });
            state.set_course_id(created);
        });
    }

    pub fn close_card(&mut self) {
        self.description_field = None;
        self.set_card(None);
        self.set_selection(None);
        self.group = SelectionGroup::default();
        self.selected_custom_object = None;
    }
}
