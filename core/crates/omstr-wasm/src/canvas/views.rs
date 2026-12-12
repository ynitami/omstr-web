use serde::Serialize;

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SelectionJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SelectionView {
    Control {
        id: String,
        code: Option<String>,
    },
    Number {
        id: String,
        code: Option<String>,
    },
    PoolControl {
        id: String,
        code: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Leg {
        from: String,
        to: String,
        from_code: Option<String>,
        to_code: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Bend {
        from: String,
        to: String,
        from_code: Option<String>,
        to_code: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        index: usize,
    },
    #[serde(rename_all = "camelCase")]
    Handle {
        from: String,
        to: String,
        from_code: Option<String>,
        to_code: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        segment: usize,
        end: HandleEndView,
    },
    Special {
        id: String,
    },
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "HandleEndJson"))]
#[serde(rename_all = "camelCase")]
pub enum HandleEndView {
    Start,
    End,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DockSlotJson"))]
#[serde(rename_all = "camelCase")]
pub struct DockSlotView {
    pub name: &'static str,
    pub key: String,
    pub label: &'static str,
    pub title: String,
    pub has_list: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "StageRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct StageRowView {
    pub number: u32,
    pub title: &'static str,
    pub numbered_title: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PageMessageJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PageMessageView {
    Info { text: String },
    Failure { text: String },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ToolJson"))]
#[serde(rename_all = "camelCase")]
pub struct ToolView {
    pub label: String,
    pub mode_title: String,
    pub slot: Option<&'static str>,
    pub places_on_click: bool,
    pub one_shot: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CourseRowJson"))]
pub struct CourseRowView {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "HistoryStepJson"))]
pub struct HistoryStepView {
    #[cfg_attr(test, ts(type = "number"))]
    pub count: usize,
    pub name: Option<String>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum CanvasCursor {
    Pointer,
    Crosshair,
    Default,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CanvasStatusJson"))]
pub struct CanvasStatusView {
    pub lines: Vec<String>,
    pub cursor: CanvasCursor,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "EditorStateJson"))]
#[serde(rename_all = "camelCase")]
pub struct EditorStateView {
    pub stage: u32,
    pub stages: Vec<StageRowView>,
    pub tool: ToolView,
    pub pinned_slot: Option<&'static str>,
    pub paper: bool,
    pub can_show_paper: bool,
    pub course: Option<String>,
    pub overview: bool,
    pub courses: Vec<CourseRowView>,
    pub undo: HistoryStepView,
    pub redo: HistoryStepView,
    pub selection: Option<SelectionView>,
    pub group: Vec<SelectionView>,
    pub escape_step: &'static str,
    #[cfg_attr(test, ts(type = "number"))]
    pub pending_points: usize,
    pub lightens_white: bool,
    pub previewing: bool,
    #[cfg_attr(test, ts(type = "number"))]
    pub revision: u64,
    pub registering: bool,
    pub press_note: Option<String>,
    pub message: Option<PageMessageView>,
    pub dock: Vec<DockSlotView>,
    pub georeferenced: bool,
    pub menu_open: bool,
    pub status: CanvasStatusView,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum HitKind {
    WindowTag,
    SplitTag,
    Control,
    Other,
    Empty,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WindowHitJson"))]
pub struct WindowHitView {
    pub sheet: String,
    pub window: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CanvasHitsJson"))]
#[serde(rename_all = "camelCase")]
pub struct CanvasHitsView {
    pub window_tag: Option<WindowHitView>,
    pub window_line: Option<WindowHitView>,
    pub window_handle: Option<WindowHitView>,
    pub split_tag: Option<String>,
    pub print_area: bool,
    pub description_table: bool,
    pub custom_object: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "HitTestJson"))]
pub struct HitTestView {
    pub kind: HitKind,
    pub canvas: CanvasHitsView,
    pub picked: Option<SelectionView>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LaterWorkJson"))]
#[serde(rename_all = "camelCase")]
pub enum LaterWorkView {
    RegistrationClick,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OutcomeJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OutcomeView {
    Done,
    Opened,
    Later { work: LaterWorkView },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ClickJson"))]
pub struct ClickView {
    pub kind: HitKind,
    pub canvas: CanvasHitsView,
    pub outcome: OutcomeView,
    pub selection: Option<SelectionView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LetterKeyJson"))]
pub struct LetterKeyView {
    pub taken: bool,
    pub failure: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MenuItemJson"))]
pub struct MenuItemView {
    #[cfg_attr(test, ts(type = "number"))]
    pub index: usize,
    pub title: String,
    pub keys: Option<String>,
    pub enabled: bool,
    pub checked: bool,
    pub destructive: bool,
    pub help: Option<String>,
    pub confirm: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MenuEntryJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MenuEntryView {
    Item(MenuItemView),
    Submenu { title: String, items: Vec<MenuItemView> },
    Separator,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MapMenuJson"))]
pub struct MapMenuView {
    pub title: String,
    pub entries: Vec<MenuEntryView>,
}

#[cfg(test)]
mod generated_typescript {
    use super::*;
    use ts_rs::{Config, TS};

    const TYPESCRIPT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../web/src/editor/wasmTypes.ts");

    fn declarations() -> String {
        let config = Config::default();
        [
            SelectionView::decl(&config),
            HandleEndView::decl(&config),
            DockSlotView::decl(&config),
            StageRowView::decl(&config),
            PageMessageView::decl(&config),
            ToolView::decl(&config),
            CourseRowView::decl(&config),
            HistoryStepView::decl(&config),
            CanvasCursor::decl(&config),
            CanvasStatusView::decl(&config),
            EditorStateView::decl(&config),
            HitKind::decl(&config),
            WindowHitView::decl(&config),
            CanvasHitsView::decl(&config),
            HitTestView::decl(&config),
            LaterWorkView::decl(&config),
            OutcomeView::decl(&config),
            ClickView::decl(&config),
            LetterKeyView::decl(&config),
            MenuItemView::decl(&config),
            MenuEntryView::decl(&config),
            MapMenuView::decl(&config),
        ]
        .iter()
        .map(|declaration| format!("export {declaration}\n"))
        .collect::<Vec<_>>()
        .join("\n")
    }

    #[test]
    fn the_web_sees_the_same_types_as_rust_writes() {
        let expected = declarations();
        if std::env::var_os("OMSTR_WRITE_WASM_TYPES").is_some() {
            std::fs::write(TYPESCRIPT_PATH, &expected).expect("wasmTypes.ts を書く");
        }
        let actual = std::fs::read_to_string(TYPESCRIPT_PATH).expect("wasmTypes.ts を読む");
        assert!(actual == expected, "web/src/editor/wasmTypes.ts が Rust の型と違う。OMSTR_WRITE_WASM_TYPES=1 cargo test -p omstr-wasm --lib で作り直す");
    }
}
