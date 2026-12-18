use omstr_edit::document_state::DocumentState;
use omstr_edit::map_press::reaches;
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{PressAction, PressGesture, PressModifiers, Stage};
use omstr_edit::tool::{SpecialSymbols, Tool};
use omstr_export::canvas_hits::{canvas_press_input, hover_target, CanvasHitSources};
use omstr_export::canvas_scene::custom_painting;
use omstr_export::canvas_tags::BundledTagFont;
use omstr_model::primitives::MapPoint;
use wasm_bindgen::prelude::*;

use super::CanvasSession;
use super::views::{CanvasCursor, CanvasStatusView};

#[derive(Clone, Debug, PartialEq)]
pub struct Hover {
    target: Selection,
    action: Option<PressAction>,
}

pub fn canvas_status(state: &DocumentState, hover: Option<&Hover>) -> Vec<String> {
    let mode = format!("モード: {}", state.tool().mode_title());
    if state.is_paper() {
        return vec![mode, paper_hint(state)];
    }
    let notes = [insertion_note(state), state.press_note().map(str::to_string), shown_course_note(state), hover.and_then(|hover| hover_note(state, hover))];
    [mode, mode_hint(state)].into_iter().chain(notes.into_iter().flatten()).collect()
}

pub fn canvas_cursor(state: &DocumentState, hover: Option<&Hover>) -> CanvasCursor {
    if hover.is_some() {
        CanvasCursor::Pointer
    } else if state.tool().places_on_click() {
        CanvasCursor::Crosshair
    } else {
        CanvasCursor::Default
    }
}

const PAN: (&str, &str) = ("空いた所からドラッグ・2 本指", "地図を動かす");

const SELECT_LEGEND: [(&str, &str); 3] = [PAN, ("⇧ ドラッグ", "囲んで選ぶ"), ("右クリック", "ほかの操作")];
const PAPER_SELECT_LEGEND: [(&str, &str); 4] = [("窓を引く", "動かす"), ("N の丸を回す", "向き（⇧ 15°）"), ("矢印", "1 mm 動かす（⇧ 10 mm）"), ("空いた所を引く", "紙を動かす")];
const PAPER_WINDOW_LEGEND: [(&str, &str); 2] = [("紙を押す", "窓を足す"), ("窓を押す", "選ぶ")];

pub fn canvas_legend(state: &DocumentState) -> Vec<(&'static str, &'static str)> {
    let without_windows = state.open_sheet().is_none_or(|sheet| sheet.windows.is_empty());
    match (state.is_paper(), state.stage(), state.tool()) {
        (true, _, Tool::Window) => PAPER_WINDOW_LEGEND.to_vec(),
        (true, _, Tool::Select) if without_windows => SELECT_LEGEND.to_vec(),
        (true, _, _) => PAPER_SELECT_LEGEND.to_vec(),
        (false, Stage::Output, Tool::Select) if state.has_windows_of_course() => SELECT_LEGEND.into_iter().chain([("窓の線か札を押す", "選ぶ")]).collect(),
        (false, Stage::Course, Tool::Curve) => vec![PAN, ("コントロールから引く", "レッグをなぞる"), ("レッグを引く", "曲げる"), ("＋ を押す・引く", "曲げ点を足す")],
        (false, Stage::WhiteAndSpecial, Tool::Select) => vec![PAN, ("⇧ ドラッグ", "囲んで選ぶ"), ("右クリック", "ほかの操作"), ("選んだレッグの曲げ点・＋ を引く", "曲げる")],
        _ => Vec::new(),
    }
}

fn insertion_note(state: &DocumentState) -> Option<String> {
    (state.stage() == Stage::Course && state.course().is_some()).then(|| format!("{}に足します", state.insertion_target_title()))
}

fn hover_note(state: &DocumentState, hover: &Hover) -> Option<String> {
    let action = hover.action.as_ref()?;
    Some(format!("{}: {}", describe(state, &hover.target), explain(state, action, &hover.target)))
}

fn explain(state: &DocumentState, action: &PressAction, target: &Selection) -> String {
    if *state.tool() == Tool::Curve {
        if let Some(note) = trace_hover_note(state, target) {
            return note;
        }
    }
    match (action, target) {
        (PressAction::AddToCourse, _) => "クリックでこのコースに入れます".to_string(),
        (PressAction::Select, Selection::Handle { .. }) => "ドラッグで曲がり方を変えます。⌥ を押しながらだと反対側の方向線と切り離します".to_string(),
        (PressAction::Select, _) => "ドラッグで動かし、ダブルクリックで角とスムーズを切り替えます".to_string(),
        (PressAction::EditLeg, _) => state.tool().hint().to_string(),
        (PressAction::OtherStageCard(owner), _) => format!("段階 {} で直す物です。クリックで移る案内を出します", owner.numbered_title()),
        (PressAction::SectionCard(_), _) => "クリックでマスク区間のカードを開きます".to_string(),
        (PressAction::SelectAndOpenCard, Selection::Leg { .. }) => "クリックでカードを開きます。選んだあと ＋ を押すか引くと曲げ点を足します".to_string(),
        _ => "クリックでカードを開き、ドラッグで動かします".to_string(),
    }
}

fn trace_hover_note(state: &DocumentState, target: &Selection) -> Option<String> {
    match target {
        Selection::Control(_) | Selection::Number(_) | Selection::PoolControl(_) => Some(match state.view().trace_start(target) {
            Err(refusal) => refusal.reason().to_string(),
            Ok(_) => "引くとこのコントロールから出るレッグをなぞります。クリックでカードを開きます".to_string(),
        }),
        Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } | Selection::Special(_) => None,
    }
}

fn describe(state: &DocumentState, selection: &Selection) -> String {
    let event = state.event();
    match selection {
        Selection::Control(id) => format!("コントロール {}", state.label_of(id)),
        Selection::Number(id) => format!("番号（コントロール {}）", state.label_of(id)),
        Selection::PoolControl(id) => format!("どのコースにも入っていないコントロール {}", event.control(id).map(|control| control.code.as_str()).unwrap_or("")),
        Selection::Leg { from, to } => format!("レッグ {}→{}", state.label_of(from), state.label_of(to)),
        Selection::Bend { from, to, .. } => format!("曲げ点（レッグ {}→{}）", state.label_of(from), state.label_of(to)),
        Selection::Handle { from, to, .. } => format!("方向線（レッグ {}→{}）", state.label_of(from), state.label_of(to)),
        Selection::Special(id) => event.special_symbols.iter().find(|symbol| &symbol.id == id).map_or_else(|| "記号".to_string(), |symbol| SpecialSymbols::label(symbol.symbol)),
    }
}

fn mode_hint(state: &DocumentState) -> String {
    let tool = state.tool();
    if state.stage() == Stage::Output && *tool == Tool::Select && has_windows_of_course(state) {
        let manual = state.selected_sheet_window().is_some_and(|window| window.manual_frame.is_some());
        return format!("窓は線か札を押して選びます{}", if manual { "。手で決めた窓は、中の丸で見せる所を動かし、縁の丸で広げます" } else { "" });
    }
    format!("{}{}", tool.hint(), if *tool == Tool::Select { "" } else { "。Esc で「選ぶ」に戻ります" })
}

fn has_windows_of_course(state: &DocumentState) -> bool {
    let Some(course) = state.course_id() else { return false };
    state.event().sheets.iter().any(|sheet| sheet.windows.iter().any(|window| &window.course == course))
}

fn paper_hint(state: &DocumentState) -> String {
    let tool = state.tool();
    if *tool == Tool::Window {
        return match state.course() {
            Some(course) => format!("「{}{}」の窓を足します", course.name, state.next_window_range_number().map_or(String::new(), |number| format!("・分割範囲 {number}"))),
            None => state.add_window_refusal().unwrap_or_else(|| tool.hint().to_string()),
        };
    }
    if *tool != Tool::Select {
        return tool.hint().to_string();
    }
    if state.open_sheet().is_none_or(|sheet| sheet.windows.is_empty()) {
        return "「＋ 窓」か窓の道具（O）で窓を足します".to_string();
    }
    "窓の中を引くと紙の上で動き、N の丸を回すと向きが変わります".to_string()
}

fn shown_course_note(state: &DocumentState) -> Option<String> {
    let course = state.course()?;
    if !course.has_forking_elements() {
        return None;
    }
    if state.view().shows_overview {
        return Some("画面は全体図で、PDF と同じです。枝の文字は青い札で示します。編集するときはバリエーションに戻します".to_string());
    }
    let name = state.shown_variation_name().unwrap_or_else(|| course.name.clone());
    let title = if state.preferred_variation().is_none() { format!("代表のバリエーション「{name}」") } else { format!("選んだバリエーション「{name}」") };
    Some(format!("画面は{title}です。PDF は全体図（番号なし）になります"))
}

impl CanvasSession {
    fn found_hover_with_action(&mut self, point: MapPoint, tolerance: f64) -> Result<Option<Hover>, JsError> {
        let glyphs = |missing| JsError::new(&format!("字形の無い字: {missing:?}"));
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table_area() };
        if self.state.press_note().is_some() {
            let target = hover_target(&mut self.state, &sources, point, tolerance).map_err(glyphs)?;
            return Ok(target.map(|target| Hover { target, action: None }));
        }
        let mut input = canvas_press_input(&self.state, &sources, point, tolerance).map_err(glyphs)?;
        input.modifiers = PressModifiers::SPACE;
        let mut pending = self.state.begin_press(&input);
        pending.modifiers = PressModifiers::NONE;
        let action = self.state.press(&pending, PressGesture::Click).action();
        Ok(if reaches(&action) { pending.picked.map(|target| Hover { target, action: Some(action) }) } else { None })
    }

    pub fn status_view(&self) -> CanvasStatusView {
        CanvasStatusView { lines: canvas_status(&self.state, self.hover.as_ref()), cursor: canvas_cursor(&self.state, self.hover.as_ref()) }
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn hover_moved(&mut self, x: f64, y: f64, tolerance: f64) -> Result<bool, JsError> {
        if self.state.is_paper() {
            return Ok(self.hover.take().is_some());
        }
        let found = self.found_hover_with_action(MapPoint::new(x, y), tolerance)?;
        let changed = found != self.hover;
        self.hover = found;
        Ok(changed)
    }

    pub fn hover_left(&mut self) -> bool {
        self.hover.take().is_some()
    }
}
