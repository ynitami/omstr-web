use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::document_state::print_frame::DescriptionCell;
use omstr_edit::tool::Tool;
use omstr_model::paper_frame::{FramePaper, FramePaperSize, PaperFrameSource};
use omstr_model::sheet::PaperOrientation;
use wasm_bindgen::prelude::*;

use super::views::{ChoiceView, DescriptionTableView, PrintAreaPageView, PrintFrameView};
use super::CanvasSession;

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

    fn description_table_view(&self) -> DescriptionTableView {
        let placement = self.state.course().and_then(|course| course.description_placement);
        match placement {
            Some(placement) => DescriptionTableView {
                placed: true,
                summary: "地図に貼ってあります。欄の大きさを替えても左上の位置は動きません".to_string(),
                cell: Some(cell_text(placement.cell_size)),
                can_shrink: placement.cell_size > DescriptionCell::SMALLEST_MILLIMETRES,
                can_grow: placement.cell_size < DescriptionCell::LARGEST_MILLIMETRES,
            },
            None => DescriptionTableView { placed: false, summary: "地図に貼っていません".to_string(), cell: None, can_shrink: false, can_grow: false },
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

    pub fn remove_descriptions(&mut self) {
        self.state.place_description_table(None, DescriptionCell::DEFAULT_MILLIMETRES, None);
        self.after_change();
    }
}
