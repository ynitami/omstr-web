use omstr_model::control_description::DescriptionPlacement;
use omstr_model::paper_frame::{FramePaper, PaperFrame, PaperFrameSource};
use omstr_model::primitives::MapRect;
use omstr_path::Point;

use super::DocumentState;
use crate::description_editing::place_descriptions;
use crate::event_editing::set_print_area;

pub struct DescriptionCell;

impl DescriptionCell {
    pub const SMALLEST_MILLIMETRES: f64 = 5.0;
    pub const LARGEST_MILLIMETRES: f64 = 7.0;
    pub const STEP_MILLIMETRES: f64 = 0.5;
    pub const DEFAULT_MILLIMETRES: f64 = 6.0;

    pub fn stepped(cell: f64, larger: bool) -> f64 {
        let step = if larger { Self::STEP_MILLIMETRES } else { -Self::STEP_MILLIMETRES };
        (cell + step).clamp(Self::SMALLEST_MILLIMETRES, Self::LARGEST_MILLIMETRES)
    }
}

pub struct PrintFrameTexts {
    pub title: String,
    pub note: Option<String>,
    pub warning: Option<String>,
}

impl DocumentState {
    pub fn paper_frame(&self) -> Option<PaperFrame> {
        let course = self.course()?;
        match &self.first_frame_while_dragging {
            Some(kept) if course.print_area.is_none() => Some(*kept),
            _ => self.layouts.paper_frame(&self.event, course),
        }
    }

    pub fn choose_print_paper(&mut self, paper: FramePaper) {
        let (Some(course), Some(frame)) = (self.course().cloned(), self.paper_frame()) else { return };
        let center = Point::new(frame.rect.mid_x(), frame.rect.mid_y());
        let rect = PaperFrame::placed(paper, center, self.event.paper_per_canonical(&course));
        let area = MapRect::new(rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y());
        if course.print_area == Some(area) {
            return;
        }
        self.perform("印刷範囲の用紙を変える", |event, _| set_print_area(event, Some(area), &course.id));
    }

    pub fn print_frame_texts(&self) -> Option<PrintFrameTexts> {
        let course = self.course()?;
        let frame = self.paper_frame()?;
        let note = match frame.source {
            PaperFrameSource::Stored => None,
            PaperFrameSource::First => Some("まだ決めていない最初の枠です。枠を動かすか用紙を選ぶと決まります".to_string()),
            PaperFrameSource::Unmatched => Some("ファイルの印刷範囲は用紙の大きさに合わないので、入る用紙の枠で見せています。枠を動かすか用紙を選ぶと書き直します".to_string()),
        };
        let warning = (!frame.holds_course).then(|| format!("コースが印刷範囲（{}）に入りません。入らない所は印刷しません", frame.paper.title()));
        Some(PrintFrameTexts { title: format!("{}・1:{}", frame.paper.title(), course.print_scale), note, warning })
    }

    pub fn step_description_cell(&mut self, larger: bool) {
        let Some(course) = self.course().cloned() else { return };
        let Some(placement) = course.description_placement else { return };
        let cell = DescriptionCell::stepped(placement.cell_size, larger);
        if cell == placement.cell_size {
            return;
        }
        let changed = DescriptionPlacement { top_left: placement.top_left, cell_size: cell };
        self.perform("定義表の欄の大きさを変える", |event, _| place_descriptions(event, Some(changed), &course.id));
    }
}
