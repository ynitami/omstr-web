use omstr_edit::document_state::escape::EscapeStep;
use omstr_edit::document_state::paper_press::{PaperMenuCommand, PaperMove};
use omstr_edit::document_state::DocumentState;
use omstr_edit::later_stage::{LaterCall, LaterWork, Outcome};
use omstr_edit::leg_handles::HandleEnd;
use omstr_edit::map_menu::{MapMenuCommand, MapMenuEntry, MapMenuItem};
use omstr_edit::map_press::{CanvasHits, MapWindowHit, PageMessage, PressInput, PICK_TOLERANCE_POINTS};
use omstr_edit::sheet_notices::SheetNoticeContext;
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_edit::picking::{CourseDisplay, Selection};
use omstr_edit::press_rules::{PressModifiers, Stage};
use omstr_edit::selection_group::SelectionGroup;
use omstr_export::canvas_hits::{hover_target, later_stage_hits, CanvasHitSources};
use omstr_export::canvas_scene::custom_painting;
use omstr_export::canvas_overlay::paper_fit_rect;
use omstr_export::canvas_tags::BundledTagFont;
use omstr_model::event::{CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::paper_frame::PaperFrameSource;
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::ProjectFormat;
use wasm_bindgen::prelude::*;

use super::status::canvas_legend;
use super::{decoded, stage_of, CanvasSession};
use super::views::{
    CanvasHitsView, ClickView, CourseRowView, DockSlotView, EditorStateView, HandleEndView, HistoryStepView, HitKind, HitTestView, LaterWorkView, LegendItemView, LetterKeyView, MapMenuView,
    MenuEntryView, MenuItemView, OutcomeView, PageMessageView, SelectionView, StageRowView, ToolView, WindowHitView,
};
use crate::dock::{self, DockSlot};

pub enum OpenMenu {
    Map { picked: Selection, members: SelectionGroup, commands: Vec<MapMenuCommand> },
    Paper(Vec<PaperMenuCommand>),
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

pub fn selection_view(event: &Event, selection: &Selection) -> SelectionView {
    let code = |id: &CourseControlID| code_of(event, id);
    match selection {
        Selection::Control(id) => SelectionView::Control { id: id.raw_value().to_owned(), code: code(id) },
        Selection::Number(id) => SelectionView::Number { id: id.raw_value().to_owned(), code: code(id) },
        Selection::PoolControl(id) => SelectionView::PoolControl { id: id.raw_value().to_owned(), code: event.control(id).map(|control| control.code.clone()) },
        Selection::Leg { from, to } => SelectionView::Leg { from: from.raw_value().to_owned(), to: to.raw_value().to_owned(), from_code: code(from), to_code: code(to) },
        Selection::Bend { from, to, index } => SelectionView::Bend { from: from.raw_value().to_owned(), to: to.raw_value().to_owned(), from_code: code(from), to_code: code(to), index: *index },
        Selection::Handle { from, to, segment, end } => SelectionView::Handle {
            from: from.raw_value().to_owned(),
            to: to.raw_value().to_owned(),
            from_code: code(from),
            to_code: code(to),
            segment: *segment,
            end: match end {
                HandleEnd::Start => HandleEndView::Start,
                HandleEnd::End => HandleEndView::End,
            },
        },
        Selection::Special(id) => SelectionView::Special { id: id.raw_value().to_owned() },
    }
}

fn window_hit_view(hit: &MapWindowHit) -> WindowHitView {
    WindowHitView { sheet: hit.sheet.raw_value().to_owned(), window: hit.window.raw_value().to_owned() }
}

pub fn canvas_hits_view(hits: &CanvasHits) -> CanvasHitsView {
    CanvasHitsView {
        window_tag: hits.window_tag.as_ref().map(window_hit_view),
        window_line: hits.window_line.as_ref().map(window_hit_view),
        window_handle: hits.window_handle.as_ref().map(|(hit, _)| window_hit_view(hit)),
        split_tag: hits.split_tag.as_ref().map(|id| id.raw_value().to_owned()),
        print_area: hits.print_area.is_some(),
        description_table: hits.description_table,
        custom_object: hits.custom_object.as_ref().map(|id| id.raw_value().to_owned()),
    }
}

pub fn hit_kind(hits: &CanvasHits, picked: Option<&Selection>) -> HitKind {
    if hits.window_tag.is_some() {
        HitKind::WindowTag
    } else if hits.split_tag.is_some() {
        HitKind::SplitTag
    } else {
        match picked {
            Some(Selection::Control(_) | Selection::Number(_) | Selection::PoolControl(_)) => HitKind::Control,
            Some(_) => HitKind::Other,
            None => HitKind::Empty,
        }
    }
}

pub fn outcome_view(outcome: &Outcome) -> OutcomeView {
    match outcome {
        Outcome::Done => OutcomeView::Done,
        Outcome::Opened(_) => OutcomeView::Opened,
        Outcome::Later(call) => OutcomeView::Later {
            work: match call.work {
                LaterWork::RegistrationClick => LaterWorkView::RegistrationClick,
            },
        },
    }
}

pub(crate) fn to_json(view: &impl serde::Serialize) -> String {
    serde_json::to_string(view).expect("境目の型は JSON に書ける")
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

fn slot_view(slot: DockSlot) -> DockSlotView {
    DockSlotView { name: slot.name(), key: slot.key().to_string(), label: slot.label(), title: slot.title(), has_list: slot.has_list() }
}

pub fn dock_view(slots: &[DockSlot]) -> Vec<DockSlotView> {
    slots.iter().copied().map(slot_view).collect()
}

fn item_view(item: &MapMenuItem, commands: &mut Vec<MapMenuCommand>, question: &dyn Fn(&MapMenuCommand) -> Option<String>) -> MenuItemView {
    commands.push(item.command.clone());
    MenuItemView {
        index: commands.len() - 1,
        title: item.title.clone(),
        keys: item.keys.clone(),
        enabled: item.is_enabled,
        checked: item.is_checked,
        destructive: item.is_destructive,
        help: item.help.clone(),
        confirm: question(&item.command),
    }
}

fn menu_entry_views(entries: &[MapMenuEntry], commands: &mut Vec<MapMenuCommand>, question: &dyn Fn(&MapMenuCommand) -> Option<String>) -> Vec<MenuEntryView> {
    entries
        .iter()
        .map(|entry| match entry {
            MapMenuEntry::Item(item) => MenuEntryView::Item(item_view(item, commands, question)),
            MapMenuEntry::Submenu(title, items) => MenuEntryView::Submenu { title: title.clone(), items: items.iter().map(|item| item_view(item, commands, question)).collect() },
            MapMenuEntry::Separator => MenuEntryView::Separator,
        })
        .collect()
}

fn message_view(message: Option<&PageMessage>) -> Option<PageMessageView> {
    match message? {
        PageMessage::Info(text) => Some(PageMessageView::Info { text: text.clone() }),
        PageMessage::Failure(text) => Some(PageMessageView::Failure { text: text.clone() }),
    }
}

pub fn is_georeferenced(state: &DocumentState) -> bool {
    dock::is_georeferenced(state)
}

impl CanvasSession {
    fn open_the_custom_page_to_make_a_symbol(&mut self, slot: DockSlot, failure: Option<&str>) {
        if failure.is_some() && slot == DockSlot::Custom {
            self.show_entry(omstr_edit::document_state::pages::PageEntry::Outline(omstr_edit::document_state::pages::SidebarPage::Custom));
        }
    }

    fn sourced_hits(&self, point: MapPoint, tolerance: f64) -> Result<CanvasHits, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table_area() };
        later_stage_hits(&self.state, &sources, point, tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))
    }

    fn open_paper_menu(&mut self, point: MapPoint, points_per_mm: f64) -> String {
        let page = self.pages.page;
        let context = SheetNoticeContext { library: &self.fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
        let items = self.state.paper_point_of(point).and_then(|paper| self.state.paper_menu(paper, points_per_mm, page, &context));
        let Some(items) = items else { return to_json(&None::<MapMenuView>) };
        let entries = items
            .iter()
            .enumerate()
            .map(|(index, item)| MenuEntryView::Item(MenuItemView { index, title: item.title.clone(), keys: None, enabled: item.is_enabled, checked: false, destructive: matches!(item.command, PaperMenuCommand::DeleteWindow(_)), help: None, confirm: None }))
            .collect();
        self.menu = Some(OpenMenu::Paper(items.into_iter().map(|item| item.command).collect()));
        self.after_change();
        to_json(&MapMenuView { title: String::new(), entries })
    }

    pub(crate) fn after_change(&mut self) {
        self.follow_page();
        self.refresh_loaded_underlays();
        self.cache.refresh(&self.state);
    }

    pub fn editor_state_view(&self) -> EditorStateView {
        let state = &self.state;
        let event = state.event();
        let tool = state.tool();
        EditorStateView {
            stage: stage_number(state.stage()),
            stages: Stage::ALL.iter().map(|stage| StageRowView { number: stage_number(*stage), title: stage.title(), numbered_title: stage.numbered_title() }).collect(),
            tool: ToolView {
                label: tool.label(),
                mode_title: tool.mode_title(),
                slot: DockSlot::of_tool(tool).map(DockSlot::name),
                places_on_click: tool.places_on_click(),
                one_shot: tool.is_one_shot(),
            },
            pinned_slot: state.pinned_tool().and_then(DockSlot::of_tool).map(DockSlot::name),
            paper: state.is_paper(),
            can_show_paper: state.can_show_paper(),
            course: state.course_id().map(|id| id.raw_value().to_owned()),
            overview: state.course_display() == CourseDisplay::Overview,
            courses: event.courses.iter().map(|course| CourseRowView { id: course.id.raw_value().to_owned(), name: course.name.clone() }).collect(),
            undo: HistoryStepView { count: state.undo_count(), name: state.undo_action_name().map(str::to_string) },
            redo: HistoryStepView { count: state.redo_count(), name: state.redo_action_name().map(str::to_string) },
            selection: state.selection().map(|selection| selection_view(event, selection)),
            group: state.group().members().iter().map(|member| selection_view(event, member)).collect(),
            escape_step: escape_step_name(state.escape_step()),
            pending_points: state.pending_points().len(),
            lightens_white: state.lightens_white(),
            previewing: state.is_previewing(),
            revision: state.revision(),
            registering: state.registration().is_some(),
            press_note: state.press_note().map(str::to_string),
            message: message_view(state.message()),
            dock: dock_view(DockSlot::shown(state)),
            dock_white: self.dock_white_view(),
            hidden_symbols_badge: self.hidden_symbols_badge_view(),
            north_lines: self.north_lines_view(),
            sheets: self.sheets_view(),
            print_area: self.print_area_view(),
            splits: self.splits_view(),
            georeferenced: is_georeferenced(state),
            menu_open: self.menu.is_some(),
            status: self.status_view(),
            page: self.page_view(),
            underlays: self.underlay_rows(),
            map_scale: self.map_scale_view(),
            selected_window: state.selected_window().map(|id| id.raw_value().to_owned()),
            paper_fit: state.is_paper().then(|| state.open_sheet()).flatten().map(|sheet| {
                let (width, height) = sheet.paper.millimetres();
                format!("{}:{width}x{height}", sheet.id.raw_value())
            }),
            card: self.card_view(),
            controls: self.controls_page_view(),
            course_settings: self.course_settings_view(),
            georeference: self.georeference_page_view(),
            custom: self.custom_page_view(),
            legend: canvas_legend(state).into_iter().map(|(gesture, effect)| LegendItemView { gesture, effect }).collect(),
            tracing: state.tracing().is_some(),
            findings: self.findings_view(),
            forks: self.forks_page_view(),
            white: self.white_page_view(),
        }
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
        to_json(&self.editor_state_view())
    }

    pub fn dock_table(stage: u32, paper: bool) -> Result<String, JsError> {
        let slots = if paper { &dock::PAPER_DOCK_SLOTS[..] } else { DockSlot::of_stage(stage_of(stage)?) };
        Ok(to_json(&dock_view(slots)))
    }

    pub fn press_with(&mut self, x: f64, y: f64, tolerance: f64, click_count: u32, modifiers: u8) -> Result<(), JsError> {
        let point = MapPoint::new(x, y);
        self.menu = None;
        if self.state.is_paper() {
            let page = self.pages.page;
            let context = SheetNoticeContext { library: &self.fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
            self.state.paper_press_down(point, PICK_TOLERANCE_POINTS / tolerance, page, &context);
            return Ok(());
        }
        let hits = self.sourced_hits(point, tolerance)?;
        let modifiers = PressModifiers::from_raw_value(modifiers);
        let input = PressInput::new(point, tolerance).clicks(click_count.max(1)).modifiers(modifiers).breaking_smooth(modifiers.contains(PressModifiers::OPTION)).hits(hits);
        self.menu = None;
        self.state.press_down(&input);
        Ok(())
    }

    pub fn drag_to(&mut self, x: f64, y: f64) -> bool {
        self.drag_with(x, y, 0)
    }

    pub fn drag_with(&mut self, x: f64, y: f64, modifiers: u8) -> bool {
        if self.state.paper_pressing().is_some() {
            let constrained = PressModifiers::from_raw_value(modifiers).contains(PressModifiers::SHIFT);
            return self.state.paper_press_moved(MapPoint::new(x, y), constrained) == PaperMove::Pans;
        }
        self.state.press_moved(MapPoint::new(x, y));
        self.cache.update_canvas_mask(&self.state);
        matches!(self.state.gesture(), Some(omstr_edit::map_press::Gesture::Pan))
    }

    pub fn release(&mut self) -> String {
        if self.state.paper_pressing().is_some() {
            let page = self.pages.page;
            let context = SheetNoticeContext { library: &self.fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
            let request = self.state.paper_press_up(page, &context);
            self.follow_request(request);
            self.after_change();
            return to_json(&outcome_view(&Outcome::Done));
        }
        let pressed_at = self.state.pending_press().map(|press| press.point);
        let pressed_custom = self.state.pending_press().and_then(|press| press.custom_object.clone());
        let outcome = self.state.press_up();
        if let (Some(LaterCall { work: LaterWork::RegistrationClick, .. }), Some(point)) = (outcome.later(), pressed_at) {
            self.state.registration_click(point);
        }
        if let Outcome::Opened(request) = outcome {
            self.follow_request(Some(request));
        }
        if pressed_custom.is_some() && self.state.selected_custom_object() == pressed_custom.as_ref() {
            self.show_entry(omstr_edit::document_state::pages::PageEntry::Canvas(omstr_edit::document_state::pages::CanvasPick::CustomObject));
        }
        self.after_change();
        to_json(&outcome_view(&outcome))
    }

    pub fn is_pressing(&self) -> bool {
        self.state.pending_press().is_some() || self.state.gesture().is_some() || self.state.paper_pressing().is_some()
    }

    pub fn hit_test(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let point = MapPoint::new(x, y);
        let hits = self.sourced_hits(point, tolerance)?;
        let picked = self.state.pick(point, tolerance);
        Ok(to_json(&HitTestView {
            kind: hit_kind(&hits, picked.as_ref()),
            canvas: canvas_hits_view(&hits),
            picked: picked.as_ref().map(|selection| selection_view(self.state.event(), selection)),
        }))
    }

    pub fn click_at(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let point = MapPoint::new(x, y);
        let hits = self.sourced_hits(point, tolerance)?;
        let picked = self.state.pick(point, tolerance);
        let kind = hit_kind(&hits, picked.as_ref());
        self.state.press_down(&PressInput::new(point, tolerance).hits(hits.clone()));
        let outcome = self.state.press_up();
        self.after_change();
        Ok(to_json(&ClickView {
            kind,
            canvas: canvas_hits_view(&hits),
            outcome: outcome_view(&outcome),
            selection: self.state.selection().map(|selection| selection_view(self.state.event(), selection)),
        }))
    }

    pub fn hover_at(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table_area() };
        let found = hover_target(&mut self.state, &sources, MapPoint::new(x, y), tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))?;
        Ok(to_json(&found.map(|selection| selection_view(self.state.event(), &selection))))
    }

    pub fn choose_slot(&mut self, name: &str) -> Result<Option<String>, JsError> {
        let slot = DockSlot::named(name).ok_or_else(|| JsError::new(&format!("台の道具 {name} は無い")))?;
        let failure = self.choosing_tool(|session| dock::choose(slot, &mut session.state, &session.dock_choices));
        self.open_the_custom_page_to_make_a_symbol(slot, failure);
        self.after_change();
        Ok(failure.map(str::to_string))
    }

    pub fn pin_slot(&mut self, name: &str) -> Result<Option<String>, JsError> {
        let slot = DockSlot::named(name).ok_or_else(|| JsError::new(&format!("台の道具 {name} は無い")))?;
        let failure = self.choosing_tool(|session| dock::pin(slot, &mut session.state, &session.dock_choices));
        self.open_the_custom_page_to_make_a_symbol(slot, failure);
        self.after_change();
        Ok(failure.map(str::to_string))
    }

    pub fn letter_key(&mut self, key: &str) -> String {
        let mut characters = key.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else { return to_json(&LetterKeyView { taken: false, failure: None }) };
        let pressed = character.to_uppercase().next().and_then(|key| DockSlot::shown(&self.state).iter().copied().find(|slot| slot.key() == key));
        let result = self.choosing_tool(|session| dock::press_key(character, &mut session.state, &session.dock_choices));
        if let (Some(slot), Some(failure)) = (pressed, result) {
            self.open_the_custom_page_to_make_a_symbol(slot, failure);
        }
        self.after_change();
        to_json(&match result {
            Some(failure) => LetterKeyView { taken: true, failure: failure.map(str::to_owned) },
            None => LetterKeyView { taken: false, failure: None },
        })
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

    pub fn revert_to(&mut self, project: &[u8]) -> Result<(), JsError> {
        self.state.revert_to(decoded(project)?);
        self.after_change();
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        let undone = self.state.undo_on(self.pages.page).is_some();
        self.after_change();
        undone
    }

    pub fn redo(&mut self) -> bool {
        let redone = self.state.redo_on(self.pages.page).is_some();
        self.after_change();
        redone
    }

    pub fn return_key(&mut self) -> String {
        let outcome = self.state.return_key();
        self.after_change();
        to_json(&outcome_view(&outcome))
    }

    pub fn delete_key(&mut self) -> String {
        let outcome = if self.state.delete_selected_window() { Outcome::Done } else { self.state.delete_key_pressed_on(Some(self.pages.page)) };
        self.after_change();
        to_json(&outcome_view(&outcome))
    }

    pub fn arrow_key(&mut self, dx: f64, dy: f64) -> bool {
        let taken = self.state.nudge_selected_window(dx, dy) || (dx == 0.0 && dy != 0.0 && self.state.show_adjacent_control(if dy < 0.0 { -1 } else { 1 }));
        self.after_change();
        taken
    }

    pub fn open_menu(&mut self, x: f64, y: f64, tolerance: f64) -> String {
        self.menu = None;
        let point = MapPoint::new(x, y);
        if self.state.is_paper() {
            return self.open_paper_menu(point, PICK_TOLERANCE_POINTS / tolerance);
        }
        let Some(picked) = self.state.menu_target(point, tolerance) else { return to_json(&None::<MapMenuView>) };
        let members = self.state.prepare_menu(&picked);
        let entries = self.state.map_menu(&picked, &members, Some(point));
        let mut commands = Vec::new();
        let state = &self.state;
        let question = |command: &MapMenuCommand| match command {
            MapMenuCommand::DeleteControl(id) => Some(state.delete_control_question(id)),
            _ => None,
        };
        let entries = menu_entry_views(&entries, &mut commands, &question);
        let title = self.state.menu_title(&picked);
        self.menu = Some(OpenMenu::Map { picked, members, commands });
        self.after_change();
        to_json(&MapMenuView { title, entries })
    }

    pub fn choose_menu(&mut self, index: u32) -> Result<String, JsError> {
        let missing = || JsError::new(&format!("メニューの {index} 番は無い"));
        let outcome = match self.menu.take().ok_or_else(|| JsError::new("開いたメニューが無い"))? {
            OpenMenu::Map { picked, members, commands } => match commands.get(index as usize).cloned().ok_or_else(missing)? {
                command @ MapMenuCommand::DeleteControl(_) => self.state.run_menu(command, &picked),
                command => self.state.run_menu_with_members(command, &picked, &members),
            },
            OpenMenu::Paper(commands) => {
                let command = commands.get(index as usize).cloned().ok_or_else(missing)?;
                let context = SheetNoticeContext { library: &self.fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
                self.state.run_paper_menu(&command, &context);
                Outcome::Done
            }
        };
        self.after_change();
        Ok(to_json(&outcome_view(&outcome)))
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
        let request = self.state.show_paper_view();
        self.follow_request(request);
        self.after_change();
    }

    pub fn fit_rect(&self) -> Vec<f64> {
        if let Some(paper) = self.state.is_paper().then(|| paper_fit_rect(&self.state)).flatten() {
            return vec![paper.min_x(), paper.min_y(), paper.max_x(), paper.max_y()];
        }
        if let Some(frame) = self.state.course().and(self.state.paper_frame()).filter(|frame| frame.source != PaperFrameSource::First) {
            return vec![frame.rect.min_x(), frame.rect.min_y(), frame.rect.max_x(), frame.rect.max_y()];
        }
        let view = self.state.view();
        let layout = view.layout.iter().flat_map(|layout| layout.items.iter().filter_map(|item| item.bounding_box()));
        let extent = self.underlays.iter().map(|loaded| loaded.reference_bounds).chain(layout).reduce(|a, b| a.union(&b));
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
