pub mod card;
mod code;
pub mod control_list;
pub mod custom;
pub mod descriptions;
pub mod escape;
pub mod classes;
pub mod finding_rows;
pub mod forks;
pub mod rule_set;
pub mod settings;
mod gestures;
mod group;
mod menu;
mod press;
mod stage;
#[cfg(feature = "testing")]
mod testing;
pub mod trace;

use std::collections::HashMap;

use omstr_model::custom_objects::CustomObjectID;
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::forking::ForkID;
use omstr_model::course_mask::MaskSectionID;
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::DescriptionColumn;
use omstr_model::variations::Variation;

use crate::event_editing::EditError;
use crate::insertion_anchor::InsertionAnchor;
use crate::later_stage::RegistrationSession;
use crate::leg_trace::TraceTolerance;
use crate::trace_target::CourseLeg;
use trace::{TraceDraft, TracedLeg};
use crate::map_press::{Gesture, MapCard, PageMessage, PendingPress};
use crate::recent_description_symbols::RecentDescriptionSymbols;
use crate::picking::{CourseDisplay, CourseView, Selection};
use crate::press_rules::Stage;
use crate::selection_group::SelectionGroup;
use crate::tool::Tool;
use crate::undo_history::UndoHistory;

pub type RandomBytes = Box<dyn FnMut() -> [u8; 16]>;

pub struct DocumentState {
    event: Event,
    history: UndoHistory,
    random_bytes: RandomBytes,
    drag_origin: Option<Event>,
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
    tool_memory: HashMap<Stage, Tool>,
    course_display: CourseDisplay,
    shows_pool_controls: bool,
    pending_points: Vec<MapPoint>,
    pending_georeference_point: Option<MapPoint>,
    registration: Option<RegistrationSession>,
    focused_fork: Option<ForkID>,
    pending_press: Option<PendingPress>,
    gesture: Option<Gesture>,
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
            focused_fork: None,
            pending_press: None,
            gesture: None,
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
        CourseView::with(&self.event, self.course_id.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls)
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
        self.focused_fork = None;
        self.preferred_variation = None;
        self.insertion_target = None;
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
        let mut edited = self.event.clone();
        if let Err(error) = change(&mut edited, &mut self.random_bytes) {
            return Some(error);
        }
        if edited == self.event {
            return None;
        }
        let previous = std::mem::replace(&mut self.event, edited);
        self.after_apply();
        self.history.record(previous, name);
        None
    }

    pub fn replace_without_undo(&mut self, edited: Event) {
        if edited == self.event {
            return;
        }
        self.event = edited;
        self.after_apply();
    }

    pub fn begin_preview(&mut self) {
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
        if origin != self.event {
            self.history.record(origin, name);
        }
    }

    pub fn is_previewing(&self) -> bool {
        self.drag_origin.is_some()
    }

    fn after_apply(&mut self) {
        if let Some(id) = &self.course_id {
            if self.event.course(id).is_none() {
                let first = self.event.courses.first().map(|course| course.id.clone());
                self.set_course_id(first);
            }
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(step) = self.history.take_undo(self.event.clone()) else { return false };
        self.restore_step(step.into_parts().0);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(step) = self.history.take_redo(self.event.clone()) else { return false };
        self.restore_step(step.into_parts().0);
        true
    }

    fn restore_step(&mut self, event: Event) {
        if self.card == Some(MapCard::Trace) {
            self.set_card(None);
        }
        self.kept_trace = None;
        self.event = event;
        self.after_apply();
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
                created = Some(crate::event_editing::add_course(event, &name, 15000, random_bytes));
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
