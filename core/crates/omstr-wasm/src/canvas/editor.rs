use omstr_edit::document_state::escape::EscapeStep;
use omstr_edit::document_state::DocumentState;
use omstr_edit::later_stage::{LaterCall, LaterWork, Outcome};
use omstr_edit::leg_handles::HandleEnd;
use omstr_edit::map_menu::{MapMenuCommand, MapMenuEntry, MapMenuItem};
use omstr_edit::map_press::{CanvasHits, MapWindowHit, PageMessage, PressInput};
use omstr_edit::picking::{CourseDisplay, Selection};
use omstr_edit::press_rules::{PressModifiers, Stage};
use omstr_edit::selection_group::SelectionGroup;
use omstr_export::canvas_hits::{hover_target, later_stage_hits, CanvasHitSources};
use omstr_export::canvas_scene::custom_painting;
use omstr_export::canvas_tags::BundledTagFont;
use omstr_model::event::{CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::ProjectFormat;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use super::{stage_of, CanvasSession};
use crate::dock::{self, DockSlot};

pub struct OpenMenu {
    picked: Selection,
    members: SelectionGroup,
    commands: Vec<MapMenuCommand>,
}

pub fn stage_number(stage: Stage) -> u32 {
    match stage {
        Stage::Map => 1,
        Stage::Course => 2,
        Stage::WhiteAndSpecial => 3,
        Stage::Output => 4,
    }
}

fn placed_in<'e>(elements: &'e [CourseElement], id: &CourseControlID) -> Option<&'e CourseControl> {
    elements.iter().find_map(|element| match element {
        CourseElement::Control(placed) => (&placed.id == id).then_some(placed),
        CourseElement::Fork(_) => None,
        CourseElement::Loop(round) => (&round.center.id == id).then_some(&round.center).or_else(|| round.branches.iter().find_map(|branch| placed_in(&branch.elements, id))),
    })
}

fn code_of(event: &Event, id: &CourseControlID) -> Option<String> {
    let in_courses = event.courses.iter().find_map(|course| placed_in(&course.elements, id));
    let in_forks = || event.forks().iter().flat_map(|fork| fork.branches.iter()).find_map(|branch| placed_in(&branch.elements, id));
    in_courses.or_else(in_forks).and_then(|placed| event.control(&placed.control_id)).map(|control| control.code.clone())
}

pub fn selection_json(event: &Event, selection: &Selection) -> Value {
    let course_control = |kind: &str, id: &CourseControlID| json!({ "kind": kind, "id": id.raw_value(), "code": code_of(event, id) });
    let leg = |kind: &str, from: &CourseControlID, to: &CourseControlID| {
        json!({ "kind": kind, "from": from.raw_value(), "to": to.raw_value(), "fromCode": code_of(event, from), "toCode": code_of(event, to) })
    };
    match selection {
        Selection::Control(id) => course_control("control", id),
        Selection::Number(id) => course_control("number", id),
        Selection::PoolControl(id) => json!({ "kind": "poolControl", "id": id.raw_value(), "code": event.control(id).map(|control| control.code.clone()) }),
        Selection::Leg { from, to } => leg("leg", from, to),
        Selection::Bend { from, to, index } => {
            let mut value = leg("bend", from, to);
            value["index"] = json!(index);
            value
        }
        Selection::Handle { from, to, segment, end } => {
            let mut value = leg("handle", from, to);
            value["segment"] = json!(segment);
            value["end"] = json!(match end {
                HandleEnd::Start => "start",
                HandleEnd::End => "end",
            });
            value
        }
        Selection::Special(id) => json!({ "kind": "special", "id": id.raw_value() }),
    }
}

fn window_hit_json(hit: &MapWindowHit) -> Value {
    json!({ "sheet": hit.sheet.raw_value(), "window": hit.window.raw_value() })
}

pub fn canvas_hits_json(hits: &CanvasHits) -> Value {
    json!({
        "windowTag": hits.window_tag.as_ref().map(window_hit_json),
        "windowLine": hits.window_line.as_ref().map(window_hit_json),
        "windowHandle": hits.window_handle.as_ref().map(|(hit, _)| window_hit_json(hit)),
        "splitTag": hits.split_tag.as_ref().map(|id| id.raw_value()),
        "printArea": hits.print_area.is_some(),
        "descriptionTable": hits.description_table,
        "customObject": hits.custom_object.as_ref().map(|id| id.raw_value()),
    })
}

pub fn hit_kind(hits: &CanvasHits, picked: Option<&Selection>) -> &'static str {
    if hits.window_tag.is_some() {
        "windowTag"
    } else if hits.split_tag.is_some() {
        "splitTag"
    } else {
        match picked {
            Some(Selection::Control(_) | Selection::Number(_) | Selection::PoolControl(_)) => "control",
            Some(_) => "other",
            None => "empty",
        }
    }
}

pub fn outcome_json(outcome: &Outcome) -> Value {
    match outcome {
        Outcome::Done => json!({ "kind": "done" }),
        Outcome::Opened(_) => json!({ "kind": "opened" }),
        Outcome::Later(call) => json!({ "kind": "later", "work": match call.work {
            LaterWork::RegistrationClick => "registrationClick",
        } }),
    }
}

fn escape_step_name(step: EscapeStep) -> &'static str {
    match step {
        EscapeStep::Tracing => "tracing",
        EscapeStep::KeptTrace => "keptTrace",
        EscapeStep::Registration => "registration",
        EscapeStep::PendingPoints => "pendingPoints",
        EscapeStep::DescriptionField => "descriptionField",
        EscapeStep::TraceCard => "traceCard",
        EscapeStep::CardOrSelection => "cardOrSelection",
        EscapeStep::MaskSection => "maskSection",
        EscapeStep::InsertionTarget => "insertionTarget",
        EscapeStep::Tool => "tool",
        EscapeStep::Nothing => "nothing",
    }
}

fn slot_json(slot: DockSlot) -> Value {
    json!({ "name": slot.name(), "key": slot.key().to_string(), "label": slot.label(), "title": slot.title(), "hasList": slot.has_list() })
}

pub fn dock_json(slots: &[DockSlot]) -> Value {
    Value::Array(slots.iter().copied().map(slot_json).collect())
}

fn item_json(item: &MapMenuItem, commands: &mut Vec<MapMenuCommand>, question: &dyn Fn(&MapMenuCommand) -> Option<String>) -> Value {
    commands.push(item.command.clone());
    json!({
        "kind": "item",
        "index": commands.len() - 1,
        "title": item.title,
        "keys": item.keys,
        "enabled": item.is_enabled,
        "checked": item.is_checked,
        "destructive": item.is_destructive,
        "help": item.help,
        "confirm": question(&item.command),
    })
}

fn menu_entries_json(entries: &[MapMenuEntry], commands: &mut Vec<MapMenuCommand>, question: &dyn Fn(&MapMenuCommand) -> Option<String>) -> Value {
    Value::Array(
        entries
            .iter()
            .map(|entry| match entry {
                MapMenuEntry::Item(item) => item_json(item, commands, question),
                MapMenuEntry::Submenu(title, items) => {
                    json!({ "kind": "submenu", "title": title, "items": items.iter().map(|item| item_json(item, commands, question)).collect::<Vec<_>>() })
                }
                MapMenuEntry::Separator => json!({ "kind": "separator" }),
            })
            .collect(),
    )
}

fn message_json(message: Option<&PageMessage>) -> Value {
    match message {
        Some(PageMessage::Info(text)) => json!({ "kind": "info", "text": text }),
        Some(PageMessage::Failure(text)) => json!({ "kind": "failure", "text": text }),
        None => Value::Null,
    }
}

pub fn is_georeferenced(state: &DocumentState) -> bool {
    dock::is_georeferenced(state)
}

impl CanvasSession {
    fn sourced_hits(&self, point: MapPoint, tolerance: f64) -> Result<CanvasHits, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: None };
        later_stage_hits(&self.state, &sources, point, tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))
    }

    pub(crate) fn after_change(&mut self) {
        self.follow_page();
        self.refresh_loaded_underlays();
        self.cache.refresh(&self.state);
    }

    pub fn editor_state_json(&self) -> Value {
        let state = &self.state;
        let event = state.event();
        let tool = state.tool();
        json!({
            "stage": stage_number(state.stage()),
            "stages": Stage::ALL.iter().map(|stage| json!({ "number": stage_number(*stage), "title": stage.title(), "numberedTitle": stage.numbered_title() })).collect::<Vec<_>>(),
            "tool": {
                "label": tool.label(),
                "modeTitle": tool.mode_title(),
                "slot": DockSlot::of_tool(tool).map(DockSlot::name),
                "placesOnClick": tool.places_on_click(),
                "oneShot": tool.is_one_shot(),
            },
            "pinnedSlot": state.pinned_tool().and_then(DockSlot::of_tool).map(DockSlot::name),
            "paper": state.is_paper(),
            "canShowPaper": state.can_show_paper(),
            "course": state.course_id().map(|id| id.raw_value()),
            "overview": state.course_display() == CourseDisplay::Overview,
            "courses": event.courses.iter().map(|course| json!({ "id": course.id.raw_value(), "name": course.name })).collect::<Vec<_>>(),
            "undo": { "count": state.undo_count(), "name": state.undo_action_name() },
            "redo": { "count": state.redo_count(), "name": state.redo_action_name() },
            "selection": state.selection().map(|selection| selection_json(event, selection)),
            "group": state.group().members().iter().map(|member| selection_json(event, member)).collect::<Vec<_>>(),
            "escapeStep": escape_step_name(state.escape_step()),
            "pendingPoints": state.pending_points().len(),
            "lightensWhite": state.lightens_white(),
            "previewing": state.is_previewing(),
            "revision": state.revision(),
            "registering": state.registration().is_some(),
            "pressNote": state.press_note(),
            "message": message_json(state.message()),
            "dock": dock_json(DockSlot::shown(state)),
            "georeferenced": is_georeferenced(state),
            "menuOpen": self.menu.is_some(),
            "status": self.status_json(),
            "page": self.page_json(),
            "underlays": self.underlay_rows_json(),
        })
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn revision(&self) -> f64 {
        self.state.revision() as f64
    }

    pub fn characters_needing_japanese(&self) -> u32 {
        crate::every_course::characters_needing_japanese(self.state.event()) as u32
    }

    pub fn committed_project(&self) -> Result<Vec<u8>, JsError> {
        ProjectFormat::encode(self.state.committed_event()).map_err(|error| JsError::new(&format!("文書を書けない: {error:?}")))
    }

    pub fn editor_state(&self) -> String {
        self.editor_state_json().to_string()
    }

    pub fn dock_table(stage: u32, paper: bool) -> Result<String, JsError> {
        let slots = if paper { &dock::PAPER_DOCK_SLOTS[..] } else { DockSlot::of_stage(stage_of(stage)?) };
        Ok(dock_json(slots).to_string())
    }

    pub fn press_with(&mut self, x: f64, y: f64, tolerance: f64, click_count: u32, modifiers: u8) -> Result<(), JsError> {
        let point = MapPoint::new(x, y);
        let hits = self.sourced_hits(point, tolerance)?;
        let modifiers = PressModifiers::from_raw_value(modifiers);
        let input = PressInput::new(point, tolerance).clicks(click_count.max(1)).modifiers(modifiers).breaking_smooth(modifiers.contains(PressModifiers::OPTION)).hits(hits);
        self.menu = None;
        self.state.press_down(&input);
        Ok(())
    }

    pub fn drag_to(&mut self, x: f64, y: f64) -> bool {
        self.state.press_moved(MapPoint::new(x, y));
        self.cache.update_canvas_mask(&self.state);
        matches!(self.state.gesture(), Some(omstr_edit::map_press::Gesture::Pan))
    }

    pub fn release(&mut self) -> String {
        let pressed_at = self.state.pending_press().map(|press| press.point);
        let outcome = self.state.press_up();
        if let (Some(LaterCall { work: LaterWork::RegistrationClick, .. }), Some(point)) = (outcome.later(), pressed_at) {
            self.state.registration_click(point);
        }
        self.after_change();
        outcome_json(&outcome).to_string()
    }

    pub fn is_pressing(&self) -> bool {
        self.state.pending_press().is_some() || self.state.gesture().is_some()
    }

    pub fn hit_test(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let point = MapPoint::new(x, y);
        let hits = self.sourced_hits(point, tolerance)?;
        let picked = self.state.pick(point, tolerance);
        Ok(json!({
            "kind": hit_kind(&hits, picked.as_ref()),
            "canvas": canvas_hits_json(&hits),
            "picked": picked.as_ref().map(|selection| selection_json(self.state.event(), selection)),
        })
        .to_string())
    }

    pub fn click_at(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let point = MapPoint::new(x, y);
        let hits = self.sourced_hits(point, tolerance)?;
        let picked = self.state.pick(point, tolerance);
        let kind = hit_kind(&hits, picked.as_ref());
        self.state.press_down(&PressInput::new(point, tolerance).hits(hits.clone()));
        let outcome = self.state.press_up();
        self.after_change();
        Ok(json!({
            "kind": kind,
            "canvas": canvas_hits_json(&hits),
            "outcome": outcome_json(&outcome),
            "selection": self.state.selection().map(|selection| selection_json(self.state.event(), selection)),
        })
        .to_string())
    }

    pub fn hover_at(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: None };
        let found = hover_target(&mut self.state, &sources, MapPoint::new(x, y), tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))?;
        Ok(found.map_or(Value::Null, |selection| selection_json(self.state.event(), &selection)).to_string())
    }

    pub fn choose_slot(&mut self, name: &str) -> Result<Option<String>, JsError> {
        let slot = DockSlot::named(name).ok_or_else(|| JsError::new(&format!("台の道具 {name} は無い")))?;
        let failure = self.choosing_tool(|session| dock::choose(slot, &mut session.state, &session.dock_choices));
        if failure.is_some() && slot == DockSlot::Custom {
            self.show_entry(omstr_edit::document_state::pages::PageEntry::Outline(omstr_edit::document_state::pages::SidebarPage::Custom));
        }
        self.after_change();
        Ok(failure.map(str::to_string))
    }

    pub fn pin_slot(&mut self, name: &str) -> Result<Option<String>, JsError> {
        let slot = DockSlot::named(name).ok_or_else(|| JsError::new(&format!("台の道具 {name} は無い")))?;
        let failure = self.choosing_tool(|session| dock::pin(slot, &mut session.state, &session.dock_choices));
        self.after_change();
        Ok(failure.map(str::to_string))
    }

    pub fn letter_key(&mut self, key: &str) -> String {
        let mut characters = key.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else { return json!({ "taken": false }).to_string() };
        let result = self.choosing_tool(|session| dock::press_key(character, &mut session.state, &session.dock_choices));
        self.after_change();
        match result {
            Some(failure) => json!({ "taken": true, "failure": failure }),
            None => json!({ "taken": false }),
        }
        .to_string()
    }

    pub fn enter_stage(&mut self, stage: u32) -> Result<(), JsError> {
        self.show_entry(omstr_edit::document_state::pages::PageEntry::Stage(stage_of(stage)?));
        self.after_change();
        Ok(())
    }

    pub fn restore_place(&mut self, stage: Option<u32>, remembered_course: bool, course: Option<String>) {
        if remembered_course {
            let course = course.map(CourseID::new);
            if course.as_ref().is_none_or(|id| self.state.event().course(id).is_some()) {
                self.state.set_course_id(course);
            }
        }
        let stage = stage.and_then(|number| stage_of(number).ok()).unwrap_or_else(|| self.state.initial_stage());
        self.state.enter(stage);
        self.reopen_page();
        self.after_change();
    }

    pub fn choose_course(&mut self, course: Option<String>) {
        self.state.set_course_id(course.map(CourseID::new));
        self.after_change();
    }

    pub fn step_course(&mut self, offset: i32) {
        self.state.step_course(offset as isize);
        self.after_change();
    }

    pub fn add_course(&mut self) {
        self.state.add_course();
        self.after_change();
    }

    pub fn undo(&mut self) -> bool {
        let undone = self.state.undo();
        self.after_change();
        undone
    }

    pub fn redo(&mut self) -> bool {
        let redone = self.state.redo();
        self.after_change();
        redone
    }

    pub fn escape(&mut self) {
        self.state.cancel_on_escape();
        self.after_change();
    }

    pub fn return_key(&mut self) -> String {
        let outcome = self.state.return_key();
        self.after_change();
        outcome_json(&outcome).to_string()
    }

    pub fn delete_key(&mut self) -> String {
        let outcome = if self.state.delete_selected_window() { Outcome::Done } else { self.state.delete_key_pressed() };
        self.after_change();
        outcome_json(&outcome).to_string()
    }

    pub fn arrow_key(&mut self, dx: f64, dy: f64) -> bool {
        let taken = self.state.nudge_selected_window(dx, dy) || (dx == 0.0 && dy != 0.0 && self.state.show_adjacent_control(if dy < 0.0 { -1 } else { 1 }));
        self.after_change();
        taken
    }

    pub fn open_menu(&mut self, x: f64, y: f64, tolerance: f64) -> String {
        self.menu = None;
        let point = MapPoint::new(x, y);
        let Some(picked) = self.state.menu_target(point, tolerance) else { return Value::Null.to_string() };
        let members = self.state.prepare_menu(&picked);
        let entries = self.state.map_menu(&picked, &members, Some(point));
        let mut commands = Vec::new();
        let state = &self.state;
        let question = |command: &MapMenuCommand| match command {
            MapMenuCommand::DeleteControl(id) => Some(state.delete_control_question(id)),
            _ => None,
        };
        let entries = menu_entries_json(&entries, &mut commands, &question);
        let title = self.state.menu_title(&picked);
        self.menu = Some(OpenMenu { picked, members, commands });
        self.after_change();
        json!({ "title": title, "entries": entries }).to_string()
    }

    pub fn choose_menu(&mut self, index: u32) -> Result<String, JsError> {
        let menu = self.menu.take().ok_or_else(|| JsError::new("開いたメニューが無い"))?;
        let command = menu.commands.get(index as usize).cloned().ok_or_else(|| JsError::new(&format!("メニューの {index} 番は無い")))?;
        let outcome = match command {
            MapMenuCommand::DeleteControl(_) => self.state.run_menu(command, &menu.picked),
            _ => self.state.run_menu_with_members(command, &menu.picked, &menu.members),
        };
        self.after_change();
        Ok(outcome_json(&outcome).to_string())
    }

    pub fn clear_message(&mut self) {
        self.state.clear_message();
    }

    pub fn show_failure(&mut self, text: &str) {
        self.state.show_message(omstr_edit::map_press::PageMessage::Failure(text.to_string()));
    }

    pub fn show_info(&mut self, text: &str) {
        self.state.show_message(omstr_edit::map_press::PageMessage::Info(text.to_string()));
    }

    pub fn close_menu(&mut self) {
        self.menu = None;
    }

    pub fn show_paper_view(&mut self) {
        self.state.show_paper_view();
        self.after_change();
    }

    pub fn fit_rect(&self) -> Vec<f64> {
        if let Some(area) = self.state.course().and_then(|course| course.print_area) {
            return vec![area.min_x, area.min_y, area.max_x, area.max_y];
        }
        let view = self.state.view();
        let layout = view.layout.iter().flat_map(|layout| layout.items.iter().filter_map(|item| item.bounding_box()));
        let extent = self.bounds.values().copied().chain(layout).reduce(|a, b| a.union(&b));
        match extent {
            Some(rect) => vec![rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()],
            None => vec![-150.0, -150.0, 150.0, 150.0],
        }
    }

    pub fn show_map(&mut self) {
        self.state.show_map_view();
        self.after_change();
    }
}
