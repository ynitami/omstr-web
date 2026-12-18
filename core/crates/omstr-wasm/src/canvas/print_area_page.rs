use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::document_state::print_frame::DescriptionCell;
use omstr_edit::document_state::map_windows::DescriptionCorner;
use omstr_edit::tool::Tool;
use omstr_model::paper_frame::{FramePaper, FramePaperSize, PaperFrameSource};
use omstr_model::sheet::PaperOrientation;
use wasm_bindgen::prelude::*;

use super::views::{ChoiceView, DescriptionTableView, PrintAreaPageView, PrintFrameView};
use super::CanvasSession;

const CORNER_NAMES: [(DescriptionCorner, &str); 5] = [
    (DescriptionCorner::TopLeft, "topLeft"),
    (DescriptionCorner::TopRight, "topRight"),
    (DescriptionCorner::BottomLeft, "bottomLeft"),
    (DescriptionCorner::BottomRight, "bottomRight"),
    (DescriptionCorner::Free, "free"),
];

fn corner_name(corner: DescriptionCorner) -> &'static str {
    CORNER_NAMES.iter().find(|(each, _)| *each == corner).map_or("topLeft", |(_, name)| name)
}

const ORIENTATIONS: [(PaperOrientation, &str); 2] = [(PaperOrientation::Portrait, "portrait"), (PaperOrientation::Landscape, "landscape")];

fn orientation_name(orientation: PaperOrientation) -> &'static str {
    ORIENTATIONS.iter().find(|(each, _)| *each == orientation).map_or("portrait", |(_, name)| name)
}

fn cell_text(cell: f64) -> String {
    format!("{cell:.1} mm（{}〜{}）", DescriptionCell::SMALLEST_MILLIMETRES, DescriptionCell::LARGEST_MILLIMETRES)
}

impl CanvasSession {
    fn print_frame_view(&self) -> Option<PrintFrameView> {
        let state = &self.state;
        let frame = state.paper_frame()?;
        let texts = state.print_frame_texts()?;
        Some(PrintFrameView {
            size: frame.paper.size.name().to_owned(),
            sizes: FramePaperSize::ALL.iter().map(|size| ChoiceView { value: size.name().to_owned(), title: size.title().to_owned() }).collect(),
            orientation: orientation_name(frame.paper.orientation).to_owned(),
            orientations: ORIENTATIONS.iter().map(|(orientation, name)| ChoiceView { value: (*name).to_owned(), title: orientation.title().to_owned() }).collect(),
            title: texts.title,
            note: texts.note,
            warning: texts.warning,
            moving: *state.tool() == Tool::PrintArea,
            can_reset: frame.source != PaperFrameSource::First,
        })
    }

    fn description_table_note(&self) -> Option<String> {
        let course = self.state.course()?;
        if !course.has_forking_elements() {
            return None;
        }
        let name = self.state.shown_variation_name().unwrap_or_else(|| course.name.clone());
        let title = if self.state.preferred_variation().is_none() { format!("代表のバリエーション「{name}」") } else { format!("選んだバリエーション「{name}」") };
        Some(format!("{title}の定義表です。分岐のあるコースは、バリエーションとチーム×走順の PDF に、そのバリエーションの表を貼ります"))
    }

    fn description_table_view(&self) -> DescriptionTableView {
        let placement = self.state.course().and_then(|course| course.description_placement);
        let corner = self.placed_description_corner().unwrap_or(DescriptionCorner::TopLeft);
        let choices = DescriptionCorner::CORNERS.into_iter().chain((corner == DescriptionCorner::Free).then_some(DescriptionCorner::Free));
        let corners = choices.map(|each| ChoiceView { value: corner_name(each).to_owned(), title: each.title().to_owned() }).collect();
        let shared = |placed: bool, summary: &str, cell: Option<String>, can_shrink: bool, can_grow: bool| DescriptionTableView {
            placed,
            summary: summary.to_string(),
            cell,
            can_shrink,
            can_grow,
            note: self.description_table_note(),
            corner: corner_name(corner).to_owned(),
            corners,
            place_title: if placed { "貼り直す" } else { "貼る" }.to_string(),
            free_note: (corner == DescriptionCorner::Free).then(|| "地図で動かした位置です。「貼り直す」は位置を保ったまま欄の大きさを替えます".to_string()),
            picture: self.description_table_picture(),
        };
        match placement {
            Some(placement) => shared(
                true,
                "地図に貼ってあります。欄の大きさを替えても左上の位置は動きません",
                Some(cell_text(placement.cell_size)),
                placement.cell_size > DescriptionCell::SMALLEST_MILLIMETRES,
                placement.cell_size < DescriptionCell::LARGEST_MILLIMETRES,
            ),
            None => shared(false, "地図に貼っていません", None, false, false),
        }
    }

    pub(crate) fn print_area_view(&self) -> Option<PrintAreaPageView> {
        if self.pages.page != SidebarPage::PrintArea {
            return None;
        }
        Some(PrintAreaPageView { frame: self.print_frame_view(), description: self.description_table_view() })
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn choose_print_paper(&mut self, size: &str, orientation: &str) -> Result<(), JsError> {
        let size = FramePaperSize::ALL.into_iter().find(|each| each.name() == size).ok_or_else(|| JsError::new(&format!("用紙 {size} は無い")))?;
        let orientation = ORIENTATIONS.iter().find(|(_, name)| *name == orientation).map(|(each, _)| *each).ok_or_else(|| JsError::new(&format!("向き {orientation} は無い")))?;
        self.state.choose_print_paper(FramePaper { size, orientation });
        self.after_change();
        Ok(())
    }

    pub fn reset_print_area(&mut self) {
        self.state.clear_print_area();
        self.after_change();
    }

    pub fn step_description_cell(&mut self, larger: bool) {
        self.state.step_description_cell(larger);
        self.after_change();
    }

    pub fn place_descriptions(&mut self, corner: &str) -> Result<(), JsError> {
        let corner = CORNER_NAMES.iter().find(|(_, name)| *name == corner).map(|(each, _)| *each).ok_or_else(|| JsError::new(&format!("角 {corner} は無い")))?;
        let cell = self.state.course().and_then(|course| course.description_placement).map_or(DescriptionCell::DEFAULT_MILLIMETRES, |placement| placement.cell_size);
        let page = self.description_page(cell);
        self.state.place_description_table(Some(corner), cell, page.as_ref());
        self.after_change();
        Ok(())
    }

    pub fn remove_descriptions(&mut self) {
        self.state.place_description_table(None, DescriptionCell::DEFAULT_MILLIMETRES, None);
        self.after_change();
    }
}
