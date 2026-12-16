use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::document_state::sheet_rows::{degrees_text, SheetRowAction, SheetRowActionKind};
use omstr_edit::document_state::sheet_texts::{millimetres_text, size_text};
use omstr_edit::document_state::sheets::{shown_sheet_notices, CanvasMode};
use omstr_edit::mask_texts::swift_g;
use omstr_edit::north_line_texts::{NorthLineTexts, UnderlayNorthLineFacts};
use omstr_edit::sheet_editing::{layout_in, SheetEditError};
use omstr_edit::sheet_notices::{SheetNotice, SheetNoticeContext};
use omstr_model::course_splits::SplitRangeReference;
use omstr_model::event::CourseID;
use omstr_model::sheet::{PaperOrientation, PaperPoint, PaperSize, PrintSheet, SheetID, SheetPaper, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetMeasure, SheetSize, SheetWindowLayout, WindowSizing};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use wasm_bindgen::prelude::*;

use super::views::{
    ChoiceView, OpenSheetView, OptionChoiceView, RowActionView, SelectedWindowView, SheetNoticeRowView, SheetRowView, SheetSettingsView, SheetsPageView, WindowNorthLineView, WindowRowView,
    WindowSizeView,
};
use super::CanvasSession;

const RANGE_HELP: &str = "コントロールのカードの「ここでコースを分ける」で分けると選べます";

fn action_views(actions: &[SheetRowAction]) -> Vec<RowActionView> {
    actions.iter().map(|action| RowActionView { title: action.title, destructive: action.is_destructive, enabled: action.is_enabled }).collect()
}

fn size_name(size: PaperSize) -> &'static str {
    match size {
        PaperSize::A4 => "a4",
        PaperSize::A3 => "a3",
    }
}

fn orientation_name(orientation: PaperOrientation) -> &'static str {
    match orientation {
        PaperOrientation::Portrait => "portrait",
        PaperOrientation::Landscape => "landscape",
    }
}

fn shape_name(shape: WindowShape) -> &'static str {
    match shape {
        WindowShape::Circle => "circle",
        WindowShape::Rectangle => "rectangle",
    }
}

fn sizing_name(sizing: WindowSizing) -> &'static str {
    match sizing {
        WindowSizing::Fitted => "fitted",
        WindowSizing::Manual => "manual",
    }
}

fn range_value(reference: Option<&SplitRangeReference>) -> String {
    match reference {
        None => "whole".to_owned(),
        Some(SplitRangeReference { after: None }) => "first".to_owned(),
        Some(SplitRangeReference { after: Some(control) }) => control.raw_value().to_owned(),
    }
}

fn settings_view(sheet: &PrintSheet) -> SheetSettingsView {
    SheetSettingsView {
        size: size_name(sheet.paper.size),
        sizes: PaperSize::ALL.iter().map(|size| ChoiceView { value: size_name(*size).to_owned(), title: size.title().to_owned() }).collect(),
        orientation: orientation_name(sheet.paper.orientation),
        orientations: [PaperOrientation::Portrait, PaperOrientation::Landscape].iter().map(|orientation| ChoiceView { value: orientation_name(*orientation).to_owned(), title: orientation.title().to_owned() }).collect(),
        draws_title: sheet.draws_title,
        draws_cut_lines: sheet.draws_cut_lines,
    }
}

fn size_view(layout: &SheetWindowLayout) -> WindowSizeView {
    match (layout.sizing(), layout.window.shape) {
        (WindowSizing::Fitted, _) => WindowSizeView::Fitted { text: format!("{}（余白 {} mm）", size_text(layout), millimetres_text(SheetMeasure::MARGIN)) },
        (WindowSizing::Manual, WindowShape::Circle) => WindowSizeView::Diameter { value: swift_g(layout.size.width) },
        (WindowSizing::Manual, WindowShape::Rectangle) => WindowSizeView::WidthHeight { width: swift_g(layout.size.width), height: swift_g(layout.size.height) },
    }
}

fn parsed_positive(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| *value > 0.0)
}

impl CanvasSession {
    pub(crate) fn shown_sheet_notices(&self) -> Vec<SheetNotice> {
        shown_sheet_notices(self.state.event(), &self.sheet_notices())
    }

    fn omitting_window_text(&self) -> String {
        let loaded = self.north_line_facts();
        let facts: Vec<UnderlayNorthLineFacts> = loaded.iter().map(|each| UnderlayNorthLineFacts { underlay: &each.underlay, codes: each.codes.as_ref(), labels: &each.labels }).collect();
        NorthLineTexts { course: self.state.course(), drawn: &self.state.event().drawn_north_lines, underlays: &facts }.omitting_window_text()
    }

    fn selected_window_view(&self, sheet: &PrintSheet, layout: &SheetWindowLayout, index: usize, shown: &[SheetNotice]) -> SelectedWindowView {
        let state = &self.state;
        let window = &layout.window;
        let ranges = state.range_choices(&window.course);
        let north_line = if state.north_line_notice(&window.id, &sheet.id, shown).is_some() {
            Some(WindowNorthLineView::Notice { title: format!("注意　磁北線（{}）", layout.course.name), changed: state.changed_windows_text(&layout.course.id, &sheet.id) })
        } else if layout.course.omits_north_lines {
            Some(WindowNorthLineView::Omitting { text: self.omitting_window_text() })
        } else {
            None
        };
        SelectedWindowView {
            id: window.id.raw_value().to_owned(),
            number: layout.number,
            actions: action_views(&state.window_actions(index, sheet)),
            course: window.course.raw_value().to_owned(),
            courses: state
                .event()
                .courses
                .iter()
                .map(|course| OptionChoiceView {
                    value: course.id.raw_value().to_owned(),
                    title: if course.has_forking_elements() { format!("{}（分岐あり）", course.name) } else { course.name.clone() },
                    enabled: !course.has_forking_elements() || course.id == window.course,
                })
                .collect(),
            range: range_value(window.range.as_ref()),
            range_help: (ranges.len() < 2).then_some(RANGE_HELP),
            ranges: ranges.iter().map(|choice| ChoiceView { value: range_value(choice.reference.as_ref()), title: choice.title.clone() }).collect(),
            shape: shape_name(window.shape),
            shapes: [WindowShape::Circle, WindowShape::Rectangle].iter().map(|shape| ChoiceView { value: shape_name(*shape).to_owned(), title: shape.title().to_owned() }).collect(),
            sizing: sizing_name(layout.sizing()),
            sizings: vec![
                OptionChoiceView { value: "fitted".to_owned(), title: "記号に合わせる".to_owned(), enabled: layout.draws_course && layout.fitted_size.is_some() },
                OptionChoiceView { value: "manual".to_owned(), title: "手で決める".to_owned(), enabled: true },
            ],
            sizing_help: layout.fitted_size.is_none().then(|| SheetEditError::NoEnclosedSymbols.message()),
            size: size_view(layout),
            rotation: format!("{:.0}", window.rotation_degrees),
            north_up_enabled: window.rotation_degrees != 0.0,
            x: swift_g(window.paper_center.x),
            y: swift_g(window.paper_center.y),
            scale: format!("1:{}（コースと同じ）", layout.course.print_scale),
            north_line,
        }
    }

    fn open_sheet_view(&self, sheet: &PrintSheet, shown: &[SheetNotice]) -> OpenSheetView {
        let state = &self.state;
        let catalog = CourseSymbolCatalog::isom2017_2();
        let noticed = state.windows_with_notices(&sheet.id, shown);
        let layouts = state.event().window_layouts(sheet, catalog);
        let windows = sheet
            .windows
            .iter()
            .enumerate()
            .map(|(offset, window)| {
                let layout = layouts.iter().find(|layout| layout.window.id == window.id);
                let detail = layout.and_then(|layout| state.window_detail_line(layout));
                WindowRowView {
                    id: window.id.raw_value().to_owned(),
                    number: offset + 1,
                    name: state.window_name(window),
                    size: if detail.is_none() { layout.map(size_text) } else { None },
                    detail,
                    degrees: degrees_text(window.rotation_degrees),
                    noticed: noticed.contains(&window.id),
                    selected: state.selected_window() == Some(&window.id),
                    actions: action_views(&state.window_actions(offset, sheet)),
                }
            })
            .collect();
        let selected = state.selected_window().and_then(|id| {
            let index = sheet.windows.iter().position(|window| &window.id == id)?;
            let layout = layouts.iter().find(|layout| &layout.window.id == id)?;
            Some(self.selected_window_view(sheet, layout, index, shown))
        });
        OpenSheetView {
            id: sheet.id.raw_value().to_owned(),
            title: format!("{}の窓", sheet.name),
            add_title: state.add_window_title(),
            add_help: state.add_window_refusal().unwrap_or_else(|| format!("{}。{}", state.add_window_title(), state.add_window_help())),
            can_add: state.add_window_refusal().is_none(),
            windows,
            selected,
            notices: state
                .sheet_notices_of(&sheet.id, shown)
                .into_iter()
                .map(|notice| SheetNoticeRowView { tag: notice.kind.tag(), message: notice.message(), window: notice.window().map(|window| window.raw_value().to_owned()) })
                .collect(),
        }
    }

    pub(crate) fn sheets_view(&self) -> Option<SheetsPageView> {
        if self.pages.page != SidebarPage::Sheets {
            return None;
        }
        let state = &self.state;
        let shown = self.shown_sheet_notices();
        let open = state.open_sheet();
        Some(SheetsPageView {
            rows: state
                .event()
                .sheets
                .iter()
                .map(|sheet| SheetRowView {
                    id: sheet.id.raw_value().to_owned(),
                    name: sheet.name.clone(),
                    summary: state.sheet_row_summary(sheet),
                    notices: state.notice_count_of(&sheet.id, &shown),
                    actions: action_views(&state.sheet_actions(sheet)),
                    settings: (open.map(|found| &found.id) == Some(&sheet.id)).then(|| settings_view(sheet)),
                })
                .collect(),
            course_windows_line: state.course_windows_line(),
            open: open.map(|sheet| self.open_sheet_view(sheet, &shown)),
        })
    }

    fn open_sheet(&self) -> Result<PrintSheet, JsError> {
        self.state.open_sheet().cloned().ok_or_else(|| JsError::new("開いたシートが無い"))
    }

    fn sheet_of(&self, id: &str) -> Result<PrintSheet, JsError> {
        self.state.event().sheet(&SheetID::new(id)).cloned().ok_or_else(|| JsError::new(&format!("シート {id} は無い")))
    }

    fn selected_layout(&self) -> Option<(SheetID, SheetWindowLayout<'static>)> {
        let sheet = self.state.open_sheet_id()?.clone();
        let window = self.state.selected_window()?.clone();
        let layout = layout_in(self.state.event(), &window, &sheet, CourseSymbolCatalog::isom2017_2()).ok()?;
        Some((sheet, layout))
    }

    fn with_selected_window(&mut self, change: impl FnOnce(&mut CanvasSession, &SheetID, SheetWindowLayout<'static>)) {
        let Some((sheet, layout)) = self.selected_layout() else { return };
        change(self, &sheet, layout);
        self.after_change();
    }
}

macro_rules! sheet_context {
    ($session:expr) => {
        SheetNoticeContext { library: &$session.fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() }
    };
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn add_sheet(&mut self) {
        let request = self.state.add_sheet();
        self.follow_request(request);
        self.after_change();
    }

    pub fn open_sheet_row(&mut self, id: &str) {
        let request = self.state.open_sheet_page(&SheetID::new(id), CanvasMode::Paper);
        self.follow_request(request);
        self.after_change();
    }

    pub fn run_sheet_action(&mut self, id: &str, index: u32) -> Result<(), JsError> {
        let sheet = self.sheet_of(id)?;
        let action = self.state.sheet_actions(&sheet).get(index as usize).map(|action| action.kind).ok_or_else(|| JsError::new(&format!("シートの操作 {index} は無い")))?;
        self.state.run_sheet_row_action(action, &sheet, None);
        self.after_change();
        Ok(())
    }

    pub fn run_window_action(&mut self, window: &str, index: u32) -> Result<(), JsError> {
        let sheet = self.open_sheet()?;
        let position = sheet.windows.iter().position(|found| found.id.raw_value() == window).ok_or_else(|| JsError::new(&format!("窓 {window} は無い")))?;
        let kind: SheetRowActionKind = self.state.window_actions(position, &sheet).get(index as usize).map(|action| action.kind).ok_or_else(|| JsError::new(&format!("窓の操作 {index} は無い")))?;
        self.state.run_sheet_row_action(kind, &sheet, Some(position));
        self.after_change();
        Ok(())
    }

    pub fn rename_open_sheet(&mut self, name: &str) -> Result<(), JsError> {
        let sheet = self.open_sheet()?;
        self.state.rename_sheet(&sheet.id, name);
        self.after_change();
        Ok(())
    }

    pub fn set_sheet_paper(&mut self, size: &str, orientation: &str) -> Result<(), JsError> {
        let sheet = self.open_sheet()?;
        let size = PaperSize::ALL.into_iter().find(|candidate| size_name(*candidate) == size).ok_or_else(|| JsError::new(&format!("紙の大きさ {size} は無い")))?;
        let orientation = [PaperOrientation::Portrait, PaperOrientation::Landscape].into_iter().find(|candidate| orientation_name(*candidate) == orientation).ok_or_else(|| JsError::new(&format!("紙の向き {orientation} は無い")))?;
        self.state.set_paper(SheetPaper { size, orientation }, &sheet.id);
        self.after_change();
        Ok(())
    }

    pub fn set_sheet_draws_title(&mut self, draws: bool) -> Result<(), JsError> {
        let sheet = self.open_sheet()?;
        self.state.set_draws_title(draws, &sheet.id);
        self.after_change();
        Ok(())
    }

    pub fn set_sheet_draws_cut_lines(&mut self, draws: bool) -> Result<(), JsError> {
        let sheet = self.open_sheet()?;
        self.state.set_draws_cut_lines(draws, &sheet.id);
        self.after_change();
        Ok(())
    }

    pub fn add_window_to_open_sheet(&mut self) -> Result<(), JsError> {
        let sheet = self.open_sheet()?;
        let page = self.pages.page;
        let context = sheet_context!(self);
        let (_, request) = self.state.add_window(&sheet.id, None, page, &context);
        self.follow_request(request);
        self.after_change();
        Ok(())
    }

    pub fn select_window_row(&mut self, window: Option<String>) {
        let window = window.map(SheetWindowID::new);
        let page = self.pages.page;
        let request = self.state.select_window(window.as_ref(), None, page);
        self.follow_request(request);
        self.after_change();
    }

    pub fn set_window_course(&mut self, course: &str) {
        self.with_selected_window(|session, sheet, layout| {
            let context = sheet_context!(session);
            session.state.set_window_course(&CourseID::new(course), &layout.window.id, sheet, &context);
        });
    }

    pub fn set_window_range(&mut self, range: &str) {
        self.with_selected_window(|session, sheet, layout| {
            let reference = session.state.range_choices(&layout.window.course).into_iter().find(|choice| range_value(choice.reference.as_ref()) == range).map(|choice| choice.reference);
            let Some(reference) = reference else { return };
            let context = sheet_context!(session);
            session.state.set_window_range(reference.as_ref(), &layout.window.id, sheet, &context);
        });
    }

    pub fn set_window_shape(&mut self, shape: &str) {
        self.with_selected_window(|session, sheet, layout| {
            let Some(shape) = [WindowShape::Circle, WindowShape::Rectangle].into_iter().find(|candidate| shape_name(*candidate) == shape) else { return };
            let context = sheet_context!(session);
            session.state.set_window_shape(shape, &layout.window.id, sheet, &context);
        });
    }

    pub fn set_window_sizing(&mut self, sizing: &str) {
        self.with_selected_window(|session, sheet, layout| {
            let Some(sizing) = [WindowSizing::Fitted, WindowSizing::Manual].into_iter().find(|candidate| sizing_name(*candidate) == sizing) else { return };
            let context = sheet_context!(session);
            session.state.set_window_sizing(sizing, &layout.window.id, sheet, &context);
        });
    }

    pub fn resize_window_from_text(&mut self, which: &str, text: &str) {
        let Some(value) = parsed_positive(text) else { return };
        self.with_selected_window(|session, sheet, layout| {
            let size = match which {
                "diameter" => SheetSize::new(value, value),
                "width" => SheetSize::new(value, layout.size.height),
                "height" => SheetSize::new(layout.size.width, value),
                _ => return,
            };
            let context = sheet_context!(session);
            session.state.resize_window(&layout.window.id, sheet, size, &context);
        });
    }

    pub fn rotate_window_from_text(&mut self, text: &str) {
        let Ok(degrees) = text.parse::<f64>() else { return };
        if !degrees.is_finite() {
            return;
        }
        self.with_selected_window(|session, sheet, layout| session.state.rotate_window(&layout.window.id, sheet, degrees));
    }

    pub fn turn_window_north_up(&mut self) {
        self.with_selected_window(|session, sheet, layout| session.state.rotate_window(&layout.window.id, sheet, 0.0));
    }

    pub fn move_window_from_text(&mut self, axis: &str, text: &str) {
        let Some(value) = parsed_positive(text) else { return };
        self.with_selected_window(|session, sheet, layout| {
            let center = layout.window.paper_center;
            let position = match axis {
                "x" => PaperPoint::new(value, center.y),
                "y" => PaperPoint::new(center.x, value),
                _ => return,
            };
            session.state.move_window(&layout.window.id, sheet, position);
        });
    }

    pub fn set_window_course_omits_north_lines(&mut self, omits: bool) {
        self.with_selected_window(|session, _, layout| session.state.set_omits_north_lines(omits, &layout.course.id));
    }

    pub fn open_north_line_page_of_window(&mut self) {
        let Some((_, layout)) = self.selected_layout() else { return };
        self.open_page(SidebarPage::NorthLines);
        self.state.set_course_id(Some(layout.course.id.clone()));
        self.after_change();
    }
}
