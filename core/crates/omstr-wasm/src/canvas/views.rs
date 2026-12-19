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
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DockChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct DockChoiceView {
    pub value: String,
    pub title: &'static str,
    pub on: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DockWhiteJson"))]
#[serde(rename_all = "camelCase")]
pub struct DockWhiteView {
    pub adding: bool,
    pub title: &'static str,
    pub shapes: Vec<DockChoiceView>,
    pub targets: Vec<DockChoiceView>,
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
    pub dock_white: Option<DockWhiteView>,
    pub georeferenced: bool,
    pub menu_open: bool,
    pub status: CanvasStatusView,
    pub page: PageView,
    pub underlays: Vec<UnderlayRowView>,
    pub map_scale: MapScaleView,
    pub selected_window: Option<String>,
    pub paper_fit: Option<String>,
    pub card: Option<CardView>,
    pub controls: ControlsPageView,
    pub course_settings: Option<CourseSettingsView>,
    pub georeference: GeoreferencePageView,
    pub custom: Option<CustomPageView>,
    pub legend: Vec<LegendItemView>,
    pub tracing: bool,
    pub findings: FindingsView,
    pub forks: Option<ForksPageView>,
    pub white: Option<WhitePageView>,
    pub hidden_symbols_badge: Option<HiddenSymbolsBadgeView>,
    pub north_lines: Option<NorthLinesPageView>,
    pub sheets: Option<SheetsPageView>,
    pub print_area: Option<PrintAreaPageView>,
    pub splits: Option<SplitsPageView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct ChoiceView {
    pub value: String,
    pub title: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LengthJson"))]
#[serde(rename_all = "camelCase")]
pub struct LengthView {
    pub title: &'static str,
    pub value: f64,
    pub text: String,
    pub unit: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WhiteNoticeJson"))]
#[serde(rename_all = "camelCase")]
pub struct WhiteNoticeView {
    pub text: String,
    pub edit: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskRowSectionJson"))]
#[serde(rename_all = "camelCase")]
pub struct MaskRowSectionView {
    pub id: String,
    pub selected: bool,
    pub starts: bool,
    pub style: &'static str,
    pub help: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct MaskRowView {
    #[cfg_attr(test, ts(type = "number"))]
    pub element: usize,
    pub order: String,
    pub code: String,
    pub visits_again: bool,
    pub control: Option<String>,
    pub chosen: bool,
    pub sections: Vec<MaskRowSectionView>,
    pub value: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskSectionFormJson"))]
#[serde(rename_all = "camelCase")]
pub struct MaskSectionFormView {
    pub id: String,
    pub name: String,
    pub first: String,
    pub last: String,
    pub ends: Vec<ChoiceView>,
    pub style: &'static str,
    pub size: LengthView,
    pub size_info: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskPanelJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MaskPanelView {
    #[serde(rename_all = "camelCase")]
    Rows { name: String, clash: Option<String> },
    Section { form: MaskSectionFormView },
    Guide { text: String },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskNoteJson"))]
#[serde(rename_all = "camelCase")]
pub struct MaskNoteView {
    pub text: String,
    pub reselect: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskListJson"))]
#[serde(rename_all = "camelCase")]
pub struct MaskListView {
    pub troubles: Vec<String>,
    pub rows: Vec<MaskRowView>,
    pub panel: MaskPanelView,
    pub note: Option<MaskNoteView>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub reveal: Option<usize>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WhiteSettingsJson"))]
#[serde(rename_all = "camelCase")]
pub struct WhiteSettingsView {
    pub opacity: f64,
    pub opacity_info: &'static str,
    pub content: String,
    pub contents: Vec<ChoiceView>,
    pub list_empty_notice: Option<&'static str>,
    pub keep_clear: LengthView,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskEditRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct MaskEditRowView {
    pub id: String,
    pub operation: &'static str,
    pub shape: &'static str,
    pub enabled: bool,
    pub selected: bool,
    pub first: bool,
    pub last: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MaskEditToolJson"))]
#[serde(rename_all = "camelCase")]
pub struct MaskEditToolView {
    pub title: String,
    pub operation: String,
    pub shape: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "HidingCheckJson"))]
#[serde(rename_all = "camelCase")]
pub struct HidingCheckView {
    pub column: &'static str,
    pub look: &'static str,
    pub enabled: bool,
    pub faded: bool,
    pub label: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SymbolRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct SymbolRowView {
    pub code: String,
    pub name: String,
    pub safety: bool,
    pub muted: bool,
    pub shape: &'static str,
    pub color: Option<String>,
    pub checks: Vec<HidingCheckView>,
    pub omitted_north_line: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SymbolGroupJson"))]
#[serde(rename_all = "camelCase")]
pub struct SymbolGroupView {
    pub key: String,
    pub title: String,
    pub count: usize,
    pub open: bool,
    pub checks: Vec<HidingCheckView>,
    pub rows: Vec<SymbolRowView>,
    pub keeps_only: Vec<ChoiceView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SymbolTreeCursorJson"))]
#[serde(rename_all = "camelCase")]
pub struct SymbolTreeCursorView {
    pub item: Option<String>,
    pub column: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SymbolTreeOutcomeJson"))]
#[serde(rename_all = "camelCase")]
pub struct SymbolTreeOutcomeView {
    pub cursor: SymbolTreeCursorView,
    pub opened: Vec<String>,
    pub handled: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SymbolHidingTreeJson"))]
#[serde(rename_all = "camelCase")]
pub struct SymbolHidingTreeView {
    pub columns: Vec<ChoiceView>,
    pub white_has_effect: bool,
    pub white_column_note: bool,
    pub groups: Vec<SymbolGroupView>,
    pub copy_target: String,
    pub footer: String,
    pub menu: Vec<HidingActionView>,
    pub copy_explanation: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "HidingActionJson"))]
#[serde(rename_all = "camelCase")]
pub struct HidingActionView {
    pub action: &'static str,
    pub title: &'static str,
    pub destructive: bool,
    pub enabled: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PageNoticeJson"))]
#[serde(rename_all = "camelCase")]
pub struct PageNoticeView {
    pub text: String,
    pub warning: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CopyTargetJson"))]
#[serde(rename_all = "camelCase")]
pub struct CopyTargetView {
    pub id: String,
    pub name: String,
    pub now: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WholeMapCirclesJson"))]
#[serde(rename_all = "camelCase")]
pub struct WholeMapCirclesView {
    pub on: bool,
    pub explanation: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MapSymbolsPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct MapSymbolsPageView {
    pub drawing_hidden_notice: Option<&'static str>,
    pub notices: Vec<PageNoticeView>,
    pub not_in_ocad: bool,
    pub underlays: Vec<ChoiceView>,
    pub underlay: Option<String>,
    pub ocad_only: Option<&'static str>,
    pub white: Option<&'static str>,
    pub tree: Option<SymbolHidingTreeView>,
    pub circles: Option<WholeMapCirclesView>,
    pub underlay_missing: bool,
    pub copy_targets: Vec<CopyTargetView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CourseNorthLinesJson"))]
#[serde(rename_all = "camelCase")]
pub struct CourseNorthLinesView {
    pub omits: bool,
    pub omitted_rows: Vec<String>,
    pub hidden: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NorthLineOptionJson"))]
#[serde(rename_all = "camelCase")]
pub struct NorthLineOptionView {
    pub code: String,
    pub title: String,
    pub on: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NorthLineUnderlayJson"))]
#[serde(rename_all = "camelCase")]
pub struct NorthLineUnderlayView {
    pub id: String,
    pub name: String,
    pub mode: &'static str,
    pub modes: Vec<ChoiceView>,
    pub note: Option<String>,
    pub options: Vec<NorthLineOptionView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DrawnNorthLinesJson"))]
#[serde(rename_all = "camelCase")]
pub struct DrawnNorthLinesView {
    pub extent: String,
    pub extents: Vec<ChoiceView>,
    pub omitted: Option<String>,
    pub drawn: bool,
    pub spacing: LengthView,
    pub line_width: LengthView,
    pub units: Vec<ChoiceView>,
    pub angle: String,
    pub reference: String,
    pub references: Vec<ChoiceView>,
    pub purple_side: String,
    pub purple_sides: Vec<ChoiceView>,
    pub color: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MapScaleDisagreementJson"))]
#[serde(rename_all = "camelCase")]
pub struct MapScaleDisagreementView {
    pub text: String,
    pub adopt: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MapScaleJson"))]
#[serde(rename_all = "camelCase")]
pub struct MapScaleView {
    #[cfg_attr(test, ts(type = "number"))]
    pub scale: i64,
    pub disagreement: Option<MapScaleDisagreementView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PaperMapQuestionJson"))]
#[serde(rename_all = "camelCase")]
pub struct PaperMapQuestionView {
    pub title: String,
    pub explanation: &'static str,
    pub refusal: &'static str,
    pub scale: String,
    pub dots_per_inch: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PaperMapChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct PaperMapChoiceView {
    #[cfg_attr(test, ts(type = "number"))]
    pub map_scale: i64,
    pub pixels_per_millimetre: Option<f64>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NorthLinesPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct NorthLinesPageView {
    pub drawing_hidden_notice: Option<&'static str>,
    pub not_ocad: Option<String>,
    pub undetermined: Option<String>,
    pub course: Option<CourseNorthLinesView>,
    pub underlays: Vec<NorthLineUnderlayView>,
    pub drawn: DrawnNorthLinesView,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OptionChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct OptionChoiceView {
    pub value: String,
    pub title: String,
    pub enabled: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RowActionJson"))]
#[serde(rename_all = "camelCase")]
pub struct RowActionView {
    pub title: &'static str,
    pub destructive: bool,
    pub enabled: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SheetSettingsJson"))]
#[serde(rename_all = "camelCase")]
pub struct SheetSettingsView {
    pub size: &'static str,
    pub sizes: Vec<ChoiceView>,
    pub orientation: &'static str,
    pub orientations: Vec<ChoiceView>,
    pub draws_title: bool,
    pub draws_cut_lines: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SheetRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct SheetRowView {
    pub id: String,
    pub name: String,
    pub summary: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub notices: usize,
    pub actions: Vec<RowActionView>,
    pub settings: Option<SheetSettingsView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WindowRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct WindowRowView {
    pub id: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub number: usize,
    pub name: String,
    pub detail: Option<String>,
    pub size: Option<String>,
    pub degrees: String,
    pub noticed: bool,
    pub selected: bool,
    pub actions: Vec<RowActionView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WindowSizeJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WindowSizeView {
    Fitted { text: String },
    Diameter { value: String },
    WidthHeight { width: String, height: String },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WindowNorthLineJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WindowNorthLineView {
    Notice { title: String, changed: String },
    Omitting { text: String },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SelectedWindowJson"))]
#[serde(rename_all = "camelCase")]
pub struct SelectedWindowView {
    pub id: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub number: usize,
    pub actions: Vec<RowActionView>,
    pub course: String,
    pub courses: Vec<OptionChoiceView>,
    pub range: String,
    pub ranges: Vec<ChoiceView>,
    pub range_help: Option<&'static str>,
    pub shape: &'static str,
    pub shapes: Vec<ChoiceView>,
    pub sizing: &'static str,
    pub sizings: Vec<OptionChoiceView>,
    pub sizing_help: Option<String>,
    pub size: WindowSizeView,
    pub rotation: String,
    pub north_up_enabled: bool,
    pub x: String,
    pub y: String,
    pub scale: String,
    pub north_line: Option<WindowNorthLineView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SheetNoticeRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct SheetNoticeRowView {
    pub tag: &'static str,
    pub message: String,
    pub window: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OpenSheetJson"))]
#[serde(rename_all = "camelCase")]
pub struct OpenSheetView {
    pub id: String,
    pub title: String,
    pub add_title: String,
    pub add_help: String,
    pub can_add: bool,
    pub windows: Vec<WindowRowView>,
    pub selected: Option<SelectedWindowView>,
    pub notices: Vec<SheetNoticeRowView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SheetsPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct SheetsPageView {
    pub rows: Vec<SheetRowView>,
    pub course_windows_line: Option<String>,
    pub open: Option<OpenSheetView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PrintFrameJson"))]
#[serde(rename_all = "camelCase")]
pub struct PrintFrameView {
    pub size: String,
    pub sizes: Vec<ChoiceView>,
    pub orientation: String,
    pub orientations: Vec<ChoiceView>,
    pub title: String,
    pub note: Option<String>,
    pub warning: Option<String>,
    pub moving: bool,
    pub can_reset: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionTableJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionTableView {
    pub placed: bool,
    pub summary: String,
    pub cell: Option<String>,
    pub can_shrink: bool,
    pub can_grow: bool,
    pub note: Option<String>,
    pub corner: String,
    pub corners: Vec<ChoiceView>,
    pub place_title: String,
    pub free_note: Option<String>,
    pub picture: Option<DescriptionTablePictureView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionTablePictureJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionTablePictureView {
    pub columns: f64,
    pub rows: f64,
    pub marks: Vec<DescriptionMarkView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PrintAreaPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct PrintAreaPageView {
    pub frame: Option<PrintFrameView>,
    pub description: DescriptionTableView,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "HiddenSymbolsBadgeJson"))]
#[serde(rename_all = "camelCase")]
pub struct HiddenSymbolsBadgeView {
    pub text: String,
    pub help: String,
    pub redrawing: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WhitePageJson"))]
#[serde(rename_all = "camelCase")]
pub struct WhitePageView {
    pub drawing_hidden_notice: Option<&'static str>,
    pub overview_notice: Option<&'static str>,
    pub notices: Vec<WhiteNoticeView>,
    pub ocad_notice: Option<&'static str>,
    pub list: Option<MaskListView>,
    pub white: Option<WhiteSettingsView>,
    pub edits: Vec<MaskEditRowView>,
    pub no_edits: Option<&'static str>,
    pub edit_tools: Vec<MaskEditToolView>,
    pub units: Vec<ChoiceView>,
    pub styles: Vec<ChoiceView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LegendItemJson"))]
#[serde(rename_all = "camelCase")]
pub struct LegendItemView {
    pub gesture: &'static str,
    pub effect: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomPageView {
    pub tiers: Vec<CustomTierView>,
    pub colors: Vec<CustomColorRowView>,
    pub below_underlay_notice: Option<String>,
    pub shapes: Vec<CustomShapeView>,
    pub symbols: Vec<CustomSymbolRowView>,
    pub selected: Option<CustomObjectEditorView>,
    pub substituted_fonts: Vec<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomTierJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomTierView {
    pub name: &'static str,
    pub label: &'static str,
    pub short_label: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomColorRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomColorRowView {
    pub id: String,
    pub name: String,
    pub rgb: String,
    pub tier: &'static str,
    pub can_raise: bool,
    pub can_lower: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomShapeJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomShapeView {
    pub name: &'static str,
    pub label: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomColorChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomColorChoiceView {
    pub title: &'static str,
    pub part: &'static str,
    pub chosen: Option<String>,
    pub optional: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomNumberJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomNumberView {
    pub title: &'static str,
    pub part: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomToggleJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomToggleView {
    pub title: &'static str,
    pub part: &'static str,
    pub on: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomSymbolRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomSymbolRowView {
    pub id: String,
    pub name: String,
    pub shape: &'static str,
    pub shape_label: &'static str,
    pub placing: bool,
    pub colors: Vec<CustomColorChoiceView>,
    pub numbers: Vec<CustomNumberView>,
    pub toggles: Vec<CustomToggleView>,
    pub font_name: Option<String>,
    pub text_draft: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomObjectEditorJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomObjectEditorView {
    pub id: String,
    pub caption: String,
    pub text: Option<String>,
    pub alignment: Option<&'static str>,
    pub alignments: Vec<CustomShapeView>,
    pub rotation_degrees: f64,
    pub all_courses: bool,
    pub courses: Vec<CustomCourseChoiceView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CustomCourseChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct CustomCourseChoiceView {
    pub id: String,
    pub name: String,
    pub shown: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "GeoreferencePageJson"))]
#[serde(rename_all = "camelCase")]
pub struct GeoreferencePageView {
    pub manual: bool,
    pub status: String,
    pub rows: Vec<GeoreferenceRowView>,
    pub placing: bool,
    pub pending: Option<[f64; 2]>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "GeoreferenceRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct GeoreferenceRowView {
    pub id: String,
    pub map: [f64; 2],
    pub coordinate: String,
    pub residual: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionCellJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionCellView {
    pub column: &'static str,
    pub symbol: Option<String>,
    pub name: Option<String>,
    pub text: Option<String>,
    pub wide: bool,
    pub help: String,
    pub label: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ControlRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct ControlRowView {
    pub id: String,
    pub control: String,
    pub kind: &'static str,
    pub kind_title: &'static str,
    pub mark: String,
    pub code: String,
    pub leg_metres: Option<f64>,
    pub cells: Vec<DescriptionCellView>,
    pub instruction: Option<DescriptionCellView>,
    pub selected: bool,
    pub warns: bool,
    pub insertion_after: bool,
    pub split_after: Option<SplitRangeMarkView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ControlsPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct ControlsPageView {
    pub rows: Vec<ControlRowView>,
    pub summary: Option<String>,
    pub insertion_before_first: bool,
    pub insertion_title: String,
    pub shows_pool_controls: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CourseSettingsJson"))]
#[serde(rename_all = "camelCase")]
pub struct CourseSettingsView {
    pub name: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub print_scale: i64,
    #[cfg_attr(test, ts(type = "number[]"))]
    pub print_scales: Vec<i64>,
    pub climb: Option<f64>,
    pub length_metres: Option<f64>,
    pub finish_instruction: Option<DescriptionCellView>,
    pub finish_length: Option<f64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub symbol_size_percent: i64,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CardKindJson"))]
#[serde(rename_all = "camelCase")]
pub enum CardKindView {
    Selection,
    Group,
    OtherStage,
    Section,
    Trace,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CardJson"))]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub kind: CardKindView,
    pub title: String,
    pub subject: CardSubjectView,
    pub lines: Vec<String>,
    pub owner_stage: Option<u32>,
    pub finish_refusal: Option<String>,
    pub can_add_to_course: bool,
    pub delete_question: Option<String>,
    pub leg: Option<LegCardView>,
    pub only_current_course: Option<bool>,
    pub description: Option<CardDescriptionView>,
    pub trace: Option<TraceCardView>,
    pub section: Option<SectionCardView>,
    pub split: Option<SplitCardView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitRangeMarkJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitRangeMarkView {
    pub number: usize,
    pub color: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitCardJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitCardView {
    pub checked: bool,
    pub refusal: Option<&'static str>,
    pub note: Option<String>,
    pub explanation: Option<String>,
    pub range: Option<SplitRangeMarkView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitPrintTargetJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitPrintTargetView {
    pub index: usize,
    pub title: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitRangeRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitRangeRowView {
    pub mark: SplitRangeMarkView,
    pub ends: String,
    pub length: String,
    pub targets: Vec<SplitPrintTargetView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitChoiceView {
    pub title: String,
    pub selected: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitMoveJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitMoveView {
    pub direction: &'static str,
    pub title: String,
    pub enabled: bool,
    pub help: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitPointJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitPointView {
    pub range: usize,
    pub title: String,
    pub marks: Vec<SplitChoiceView>,
    pub end_note: String,
    pub numberings: Vec<SplitChoiceView>,
    pub numbering_note: String,
    pub moves: Vec<SplitMoveView>,
    pub menu: Vec<RowActionView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitsPageJson"))]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum SplitsPageView {
    Forked { reason: &'static str },
    Empty,
    Ranges(SplitRangesView),
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SplitRangesJson"))]
#[serde(rename_all = "camelCase")]
pub struct SplitRangesView {
    pub summary: String,
    pub ranges: Vec<SplitRangeRowView>,
    pub unplaced_color: &'static str,
    pub arrange_title: &'static str,
    pub arrange_enabled: bool,
    pub arrange_help: &'static str,
    pub to_stage_four: bool,
    pub points: Vec<SplitPointView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SectionCardJson"))]
#[serde(rename_all = "camelCase")]
pub struct SectionCardView {
    pub bend_note: &'static str,
    pub button: &'static str,
    pub enabled: bool,
    pub refusal: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TraceCardJson"))]
#[serde(rename_all = "camelCase")]
pub struct TraceCardView {
    pub tolerances: Vec<TraceToleranceView>,
    pub summary: String,
    pub notice: Option<String>,
    pub notice_detail: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TraceToleranceJson"))]
#[serde(rename_all = "camelCase")]
pub struct TraceToleranceView {
    pub name: &'static str,
    pub title: String,
    pub chosen: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CardDescriptionJson"))]
#[serde(rename_all = "camelCase")]
pub struct CardDescriptionView {
    pub code: String,
    pub code_sharing_note: Option<String>,
    pub warns: bool,
    pub cells: Vec<DescriptionCellView>,
    pub instruction: Option<InstructionFieldView>,
    pub selected_field: Option<&'static str>,
    pub dimensions: Option<String>,
    pub moves_between_controls: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "InstructionFieldJson"))]
#[serde(rename_all = "camelCase")]
pub struct InstructionFieldView {
    pub caption: String,
    pub cell: DescriptionCellView,
    pub length: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionGridJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionGridView {
    pub column: &'static str,
    pub title: String,
    pub current: Option<String>,
    pub wide: bool,
    pub grouped: bool,
    pub recent: Vec<DescriptionSymbolView>,
    pub groups: Vec<DescriptionGroupView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionGroupJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionGroupView {
    pub id: String,
    pub short_name: String,
    pub heading: String,
    pub symbols: Vec<DescriptionSymbolView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionSymbolJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionSymbolView {
    pub id: String,
    pub name: String,
    pub help: String,
    pub label: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionSymbolPictureJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionSymbolPictureView {
    pub id: String,
    pub wide: bool,
    pub marks: Vec<DescriptionMarkView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DescriptionMarkJson"))]
#[serde(rename_all = "camelCase")]
pub struct DescriptionMarkView {
    pub fill: bool,
    pub d: String,
    pub width: f64,
    pub cap: &'static str,
    pub join: &'static str,
    pub miter_limit: f64,
    pub color: String,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CardSubjectJson"))]
#[serde(rename_all = "camelCase")]
pub enum CardSubjectView {
    Control,
    PoolControl,
    Leg,
    Special,
    Group,
    Custom,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LegCardJson"))]
#[serde(rename_all = "camelCase")]
pub struct LegCardView {
    pub title: String,
    pub metres: Option<f64>,
    pub along_path: bool,
    pub marked: bool,
    pub has_gaps: bool,
    pub shows_shape: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CardPointsJson"))]
#[serde(rename_all = "camelCase")]
pub struct CardPointsView {
    pub anchor: Option<[f64; 2]>,
    pub keeps_visible: Vec<[f64; 2]>,
    pub keeps_visible_first: Vec<[f64; 2]>,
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

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OutlinePageJson"))]
#[serde(rename_all = "camelCase")]
pub struct OutlinePageView {
    pub name: &'static str,
    pub title: &'static str,
    pub changed: bool,
    pub all_courses: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OutlineStageJson"))]
pub struct OutlineStageView {
    pub stage: u32,
    pub pages: Vec<OutlinePageView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PageJson"))]
#[serde(rename_all = "camelCase")]
pub struct PageView {
    pub name: &'static str,
    pub title: &'static str,
    pub reach: Option<String>,
    pub info: Option<&'static str>,
    pub panels: Vec<&'static str>,
    pub empty_course: bool,
    pub has_courses: bool,
    pub outline: Vec<OutlineStageView>,
    pub open_info: Option<String>,
    pub info_text: Option<String>,
    pub actions: Vec<PageActionView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PageActionJson"))]
pub struct PageActionView {
    pub name: &'static str,
    pub title: &'static str,
    pub destructive: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PageMenuEntryJson"))]
pub struct PageMenuEntryView {
    pub name: &'static str,
    pub title: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PageMenuGroupJson"))]
pub struct PageMenuGroupView {
    pub title: Option<String>,
    pub pages: Vec<PageMenuEntryView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "FindingArrivalJson"))]
#[serde(rename_all = "camelCase")]
pub struct FindingArrivalView {
    pub focus: Option<[f64; 2]>,
    pub assignment_class: Option<String>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum UnderlayKindName {
    Ocad,
    Pdf,
    Image,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum PurpleBlendName {
    Multiply,
    Insert,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "UnderlayStatusJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum UnderlayStatusView {
    Loaded,
    Missing { text: String },
    Unreadable { text: String },
    ChangedExtent { text: String },
    Loading,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "UnderlayRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct UnderlayRowView {
    pub id: String,
    pub name: String,
    pub kind: UnderlayKindName,
    pub reference: bool,
    pub status: UnderlayStatusView,
    pub dim_percent: f64,
    pub grayscale: bool,
    pub purple_blend: PurpleBlendName,
    #[cfg_attr(test, ts(type = "number"))]
    pub lower_purple_position: i64,
    pub colors: Vec<String>,
    pub registering: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RegistrationPairJson"))]
pub struct RegistrationPairView {
    pub underlay: [f64; 2],
    pub reference: [f64; 2],
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RegistrationBandJson"))]
#[serde(rename_all = "camelCase")]
pub struct RegistrationBandView {
    pub text: String,
    pub can_apply: bool,
    pub pairs: Vec<RegistrationPairView>,
    pub pending: Option<[f64; 2]>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "UnderlayFactsJson"))]
#[serde(rename_all = "camelCase")]
pub struct UnderlayFactsView {
    pub native_bounds: [f64; 4],
    pub map_scale: Option<f64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub lower_purple_position: i64,
    pub grid_reference: Option<GridReferenceView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "GridReferenceJson"))]
#[serde(rename_all = "camelCase")]
pub struct GridReferenceView {
    pub origin_easting: f64,
    pub origin_northing: f64,
    pub rotation_degrees: f64,
    pub map_scale: f64,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub epsg: Option<i64>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub ocad_grid: Option<i64>,
    pub local_offset_easting: f64,
    pub local_offset_northing: f64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "FindingRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct FindingRowView {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: usize,
    pub warning: bool,
    pub notice: bool,
    pub heading: String,
    pub courses: String,
    pub message: String,
    pub label: String,
    pub target: &'static str,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RuleSetNoticeJson"))]
#[serde(rename_all = "camelCase")]
pub struct RuleSetNoticeView {
    pub kind: &'static str,
    pub text: String,
    pub dot_label: &'static str,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub newer_version: Option<i64>,
    pub can_be_dismissed: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "FindingsJson"))]
#[serde(rename_all = "camelCase")]
pub struct FindingsView {
    pub checking: bool,
    pub has_courses: bool,
    pub rows: Vec<FindingRowView>,
    pub button_title: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub notices: usize,
    #[cfg_attr(test, ts(type = "number"))]
    pub warnings: usize,
    #[cfg_attr(test, ts(type = "number"))]
    pub rule_set_version: i64,
    pub rule_set_notice: Option<RuleSetNoticeView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ForkTreeItemJson"))]
#[serde(rename_all = "camelCase")]
pub struct ForkTreeItemView {
    #[cfg_attr(test, ts(type = "number"))]
    pub index: usize,
    pub title: String,
    pub enabled: bool,
    pub destructive: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ForkTreeChipJson"))]
#[serde(rename_all = "camelCase")]
pub struct ForkTreeChipView {
    #[cfg_attr(test, ts(type = "number"))]
    pub index: usize,
    pub id: String,
    pub code: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ForkTreeBranchJson"))]
#[serde(rename_all = "camelCase")]
pub struct ForkTreeBranchView {
    pub id: String,
    pub letter: String,
    pub title: String,
    pub shown: bool,
    pub placement: bool,
    pub nodes: Vec<ForkTreeNodeView>,
    pub length: Option<String>,
    pub menu: Vec<ForkTreeItemView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ForkTreeNodeJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ForkTreeNodeView {
    Controls { chips: Vec<ForkTreeChipView> },
    #[serde(rename_all = "camelCase")]
    Box { title: String, repeated: bool, focused: bool, add_branch: Option<ForkTreeItemView>, menu: Vec<ForkTreeItemView>, branches: Vec<ForkTreeBranchView> },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ForkAddChoiceJson"))]
#[serde(rename_all = "camelCase")]
pub struct ForkAddChoiceView {
    pub id: Option<String>,
    pub title: String,
    pub enabled: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "VariationRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct VariationRowView {
    #[cfg_attr(test, ts(type = "number"))]
    pub index: usize,
    pub name: String,
    pub length: String,
    pub shown: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ForksPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct ForksPageView {
    pub tree: Vec<ForkTreeNodeView>,
    pub branch_length_notices: Vec<String>,
    pub insertion_title: String,
    pub inserting_at_end: bool,
    pub add_help: String,
    pub add_choices: Vec<ForkAddChoiceView>,
    pub other_forks: Vec<ForkAddChoiceView>,
    pub representative_title: String,
    pub overview: bool,
    pub variations: Vec<VariationRowView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MapMenuItemJson"))]
#[serde(rename_all = "camelCase")]
pub struct TreeControlMenuItemView {
    #[cfg_attr(test, ts(type = "number"))]
    pub index: usize,
    pub title: String,
    pub enabled: bool,
    pub destructive: bool,
    pub help: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CourseChoiceJson"))]
pub struct CourseChoiceView {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RelayLegJson"))]
#[serde(rename_all = "camelCase")]
pub struct RelayLegView {
    #[cfg_attr(test, ts(type = "number"))]
    pub leg: i64,
    pub course: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ClassRowJson"))]
#[serde(rename_all = "camelCase")]
pub struct ClassRowView {
    pub id: String,
    pub name: String,
    pub course: Option<String>,
    pub relay_title: Option<String>,
    pub relay_legs: Option<Vec<RelayLegView>>,
    pub open: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AssignmentChoiceJson"))]
pub struct AssignmentChoiceView {
    pub class: String,
    pub title: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AssignmentEntryJson"))]
#[serde(rename_all = "camelCase")]
pub struct AssignmentEntryView {
    pub entrant: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub number: i64,
    pub variations: String,
    pub moves: Vec<AssignmentChoiceView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AssignmentJson"))]
#[serde(rename_all = "camelCase")]
pub struct AssignmentView {
    pub class: String,
    pub count_label: &'static str,
    pub count_unit: &'static str,
    #[cfg_attr(test, ts(type = "number"))]
    pub entrants: usize,
    pub refusal: Option<String>,
    pub refusal_help: Option<String>,
    pub entries: Vec<AssignmentEntryView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ClassesPageJson"))]
#[serde(rename_all = "camelCase")]
pub struct ClassesPageView {
    pub courses: Vec<CourseChoiceView>,
    pub classes: Vec<ClassRowView>,
    pub add_help: &'static str,
    pub assignment: Option<AssignmentView>,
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
            DockChoiceView::decl(&config),
            DockWhiteView::decl(&config),
            StageRowView::decl(&config),
            PageMessageView::decl(&config),
            ToolView::decl(&config),
            CourseRowView::decl(&config),
            HistoryStepView::decl(&config),
            CanvasCursor::decl(&config),
            CanvasStatusView::decl(&config),
            OutlinePageView::decl(&config),
            OutlineStageView::decl(&config),
            PageActionView::decl(&config),
            PageView::decl(&config),
            UnderlayKindName::decl(&config),
            PurpleBlendName::decl(&config),
            UnderlayStatusView::decl(&config),
            UnderlayRowView::decl(&config),
            DescriptionCellView::decl(&config),
            CardDescriptionView::decl(&config),
            InstructionFieldView::decl(&config),
            DescriptionGridView::decl(&config),
            DescriptionGroupView::decl(&config),
            DescriptionSymbolView::decl(&config),
            DescriptionSymbolPictureView::decl(&config),
            DescriptionMarkView::decl(&config),
            ControlRowView::decl(&config),
            ControlsPageView::decl(&config),
            GeoreferencePageView::decl(&config),
            CustomPageView::decl(&config),
            CustomTierView::decl(&config),
            CustomColorRowView::decl(&config),
            CustomShapeView::decl(&config),
            CustomColorChoiceView::decl(&config),
            CustomNumberView::decl(&config),
            CustomToggleView::decl(&config),
            CustomSymbolRowView::decl(&config),
            CustomObjectEditorView::decl(&config),
            CustomCourseChoiceView::decl(&config),
            GeoreferenceRowView::decl(&config),
            CourseSettingsView::decl(&config),
            CardKindView::decl(&config),
            CardView::decl(&config),
            TraceCardView::decl(&config),
            SectionCardView::decl(&config),
            TraceToleranceView::decl(&config),
            LegendItemView::decl(&config),
            CardSubjectView::decl(&config),
            LegCardView::decl(&config),
            CardPointsView::decl(&config),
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
            PageMenuEntryView::decl(&config),
            PageMenuGroupView::decl(&config),
            FindingArrivalView::decl(&config),
            RegistrationPairView::decl(&config),
            RegistrationBandView::decl(&config),
            GridReferenceView::decl(&config),
            UnderlayFactsView::decl(&config),
            FindingRowView::decl(&config),
            RuleSetNoticeView::decl(&config),
            FindingsView::decl(&config),
            ForkTreeItemView::decl(&config),
            ForkTreeChipView::decl(&config),
            ForkTreeBranchView::decl(&config),
            ForkTreeNodeView::decl(&config),
            ForkAddChoiceView::decl(&config),
            VariationRowView::decl(&config),
            ForksPageView::decl(&config),
            TreeControlMenuItemView::decl(&config),
            CourseChoiceView::decl(&config),
            RelayLegView::decl(&config),
            ClassRowView::decl(&config),
            AssignmentChoiceView::decl(&config),
            AssignmentEntryView::decl(&config),
            AssignmentView::decl(&config),
            ClassesPageView::decl(&config),
            ChoiceView::decl(&config),
            LengthView::decl(&config),
            WhiteNoticeView::decl(&config),
            MaskRowSectionView::decl(&config),
            MaskRowView::decl(&config),
            MaskSectionFormView::decl(&config),
            MaskPanelView::decl(&config),
            MaskNoteView::decl(&config),
            MaskListView::decl(&config),
            WhiteSettingsView::decl(&config),
            MaskEditRowView::decl(&config),
            MaskEditToolView::decl(&config),
            WhitePageView::decl(&config),
            HidingCheckView::decl(&config),
            SymbolRowView::decl(&config),
            SymbolGroupView::decl(&config),
            SymbolTreeCursorView::decl(&config),
            SymbolTreeOutcomeView::decl(&config),
            SymbolHidingTreeView::decl(&config),
            HidingActionView::decl(&config),
            PageNoticeView::decl(&config),
            CopyTargetView::decl(&config),
            WholeMapCirclesView::decl(&config),
            MapSymbolsPageView::decl(&config),
            HiddenSymbolsBadgeView::decl(&config),
            CourseNorthLinesView::decl(&config),
            NorthLineOptionView::decl(&config),
            NorthLineUnderlayView::decl(&config),
            DrawnNorthLinesView::decl(&config),
            NorthLinesPageView::decl(&config),
            MapScaleDisagreementView::decl(&config),
            MapScaleView::decl(&config),
            PaperMapQuestionView::decl(&config),
            PaperMapChoiceView::decl(&config),
            OptionChoiceView::decl(&config),
            RowActionView::decl(&config),
            SheetSettingsView::decl(&config),
            SheetRowView::decl(&config),
            WindowRowView::decl(&config),
            WindowSizeView::decl(&config),
            WindowNorthLineView::decl(&config),
            SelectedWindowView::decl(&config),
            SheetNoticeRowView::decl(&config),
            OpenSheetView::decl(&config),
            SheetsPageView::decl(&config),
            PrintFrameView::decl(&config),
            DescriptionTableView::decl(&config),
            DescriptionTablePictureView::decl(&config),
            PrintAreaPageView::decl(&config),
            SplitRangeMarkView::decl(&config),
            SplitCardView::decl(&config),
            SplitPrintTargetView::decl(&config),
            SplitRangeRowView::decl(&config),
            SplitChoiceView::decl(&config),
            SplitMoveView::decl(&config),
            SplitPointView::decl(&config),
            SplitRangesView::decl(&config),
            SplitsPageView::decl(&config),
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
