use omstr_path::{Point, Rect};

use crate::event::{Course, Event};
use crate::primitives::MapRect;
use crate::print_page::PrintPage;
use crate::rects::map_rect;
use crate::sheet::PaperOrientation;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FramePaperSize {
    A5,
    A4,
    A3,
}

impl FramePaperSize {
    pub const ALL: [FramePaperSize; 3] = [FramePaperSize::A5, FramePaperSize::A4, FramePaperSize::A3];

    pub fn portrait_millimetres(&self) -> (f64, f64) {
        match self {
            FramePaperSize::A5 => (148.0, 210.0),
            FramePaperSize::A4 => (210.0, 297.0),
            FramePaperSize::A3 => (297.0, 420.0),
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            FramePaperSize::A5 => "A5",
            FramePaperSize::A4 => "A4",
            FramePaperSize::A3 => "A3",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            FramePaperSize::A5 => "a5",
            FramePaperSize::A4 => "a4",
            FramePaperSize::A3 => "a3",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FramePaper {
    pub size: FramePaperSize,
    pub orientation: PaperOrientation,
}

impl FramePaper {
    pub const ALL: [FramePaper; 6] = [
        FramePaper { size: FramePaperSize::A5, orientation: PaperOrientation::Portrait },
        FramePaper { size: FramePaperSize::A5, orientation: PaperOrientation::Landscape },
        FramePaper { size: FramePaperSize::A4, orientation: PaperOrientation::Portrait },
        FramePaper { size: FramePaperSize::A4, orientation: PaperOrientation::Landscape },
        FramePaper { size: FramePaperSize::A3, orientation: PaperOrientation::Portrait },
        FramePaper { size: FramePaperSize::A3, orientation: PaperOrientation::Landscape },
    ];

    pub fn millimetres(&self) -> (f64, f64) {
        let (short, long) = self.size.portrait_millimetres();
        match self.orientation {
            PaperOrientation::Portrait => (short, long),
            PaperOrientation::Landscape => (long, short),
        }
    }

    pub fn title(&self) -> String {
        format!("{} {}", self.size.title(), self.orientation.title())
    }

    fn holds(&self, size: (f64, f64)) -> bool {
        let (width, height) = self.millimetres();
        size.0 <= width + PrintPage::FIT_TOLERANCE_MILLIMETRES && size.1 <= height + PrintPage::FIT_TOLERANCE_MILLIMETRES
    }

    fn matches(&self, size: (f64, f64)) -> bool {
        let (width, height) = self.millimetres();
        (size.0 - width).abs() <= PaperFrame::MATCH_TOLERANCE_MILLIMETRES && (size.1 - height).abs() <= PaperFrame::MATCH_TOLERANCE_MILLIMETRES
    }

    fn along(size: FramePaperSize, extent: (f64, f64)) -> FramePaper {
        let orientation = if extent.0 > extent.1 { PaperOrientation::Landscape } else { PaperOrientation::Portrait };
        FramePaper { size, orientation }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaperFrameSource {
    Stored,
    First,
    Unmatched,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperFrame {
    pub paper: FramePaper,
    pub rect: Rect,
    pub source: PaperFrameSource,
    pub holds_course: bool,
}

impl PaperFrame {
    pub const MATCH_TOLERANCE_MILLIMETRES: f64 = 0.01;
    pub const FIRST_SIZE: FramePaperSize = FramePaperSize::A4;

    pub fn placed(paper: FramePaper, center: Point, paper_per_canonical: f64) -> Rect {
        let (width, height) = paper.millimetres();
        let on_map = (width / paper_per_canonical, height / paper_per_canonical);
        Rect::new(center.x - on_map.0 / 2.0, center.y - on_map.1 / 2.0, on_map.0, on_map.1)
    }

    pub fn stored_paper(area: &MapRect, paper_per_canonical: f64) -> Option<FramePaper> {
        let size = ((area.max_x - area.min_x) * paper_per_canonical, (area.max_y - area.min_y) * paper_per_canonical);
        FramePaper::ALL.into_iter().find(|paper| paper.matches(size))
    }

    pub fn paper_holding(size: (f64, f64)) -> FramePaper {
        FramePaper::ALL.into_iter().find(|paper| paper.holds(size)).unwrap_or_else(|| FramePaper::along(FramePaperSize::A3, size))
    }

    pub fn first_paper(content: Option<(f64, f64)>) -> FramePaper {
        let portrait = FramePaper { size: PaperFrame::FIRST_SIZE, orientation: PaperOrientation::Portrait };
        let landscape = FramePaper { size: PaperFrame::FIRST_SIZE, orientation: PaperOrientation::Landscape };
        match content {
            None => portrait,
            Some(size) if portrait.holds(size) => portrait,
            Some(size) if landscape.holds(size) => landscape,
            Some(size) => FramePaper::along(PaperFrame::FIRST_SIZE, size),
        }
    }

    pub fn rect_as_map_rect(&self) -> MapRect {
        MapRect::new(self.rect.min_x(), self.rect.min_y(), self.rect.max_x(), self.rect.max_y())
    }
}

impl Event {
    pub fn paper_frame(&self, course: &Course, course_extent: Option<Rect>) -> Option<PaperFrame> {
        let scale = self.paper_per_canonical(course);
        let (paper, center, source) = match &course.print_area {
            Some(area) => {
                let rect = map_rect(area);
                let center = Point::new(rect.mid_x(), rect.mid_y());
                match PaperFrame::stored_paper(area, scale) {
                    Some(paper) => (paper, center, PaperFrameSource::Stored),
                    None => (PaperFrame::paper_holding((rect.width * scale, rect.height * scale)), center, PaperFrameSource::Unmatched),
                }
            }
            None => {
                let content = self.automatic_print_content_around(course, course_extent)?;
                let size = (content.width > 0.0 || content.height > 0.0).then_some((content.width * scale, content.height * scale));
                (PaperFrame::first_paper(size), Point::new(content.mid_x(), content.mid_y()), PaperFrameSource::First)
            }
        };
        let rect = PaperFrame::placed(paper, center, scale);
        let holds_course = course_extent.is_none_or(|extent| rect.inset_by(-PrintPage::FIT_TOLERANCE_MILLIMETRES, -PrintPage::FIT_TOLERANCE_MILLIMETRES).contains_rect(&extent));
        Some(PaperFrame { paper, rect, source, holds_course })
    }

    pub fn course_paper_frame(&self, course: &Course) -> Option<PaperFrame> {
        let source = self.course(&course.id).unwrap_or(course);
        self.paper_frame(course, self.course_extent(source))
    }
}
