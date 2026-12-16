use omstr_export::class_label::{LabelPage, LabelSize};
use omstr_model::event::{Course, Event};
use omstr_model::paper_frame::PaperFrame;
use omstr_path::{AffineTransform, Point, Rect};

use crate::writer::POINTS_PER_MILLIMETRE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageGeometry {
    pub paper_size: (f64, f64),
    pub print_area: Rect,
    pub paper_per_canonical: f64,
}

impl PageGeometry {
    pub fn of(event: &Event, course: &Course) -> Option<PageGeometry> {
        let frame: PaperFrame = event.course_paper_frame(course)?;
        Some(PageGeometry { paper_size: frame.paper.millimetres(), print_area: frame.rect, paper_per_canonical: event.paper_per_canonical(course) })
    }

    pub fn media_box_points(&self) -> (f64, f64) {
        (self.paper_size.0 * POINTS_PER_MILLIMETRE, self.paper_size.1 * POINTS_PER_MILLIMETRE)
    }

    pub fn canonical_to_paper(&self) -> AffineTransform {
        let s = self.paper_per_canonical;
        let middle = Point::new(self.print_area.mid_x(), self.print_area.mid_y());
        AffineTransform::new(s, 0.0, 0.0, s, self.paper_size.0 / 2.0 - s * middle.x, self.paper_size.1 / 2.0 - s * middle.y)
    }

    pub fn paper_point(&self, canonical: Point) -> Point {
        self.canonical_to_paper().apply(canonical)
    }

    pub fn label_page(&self) -> LabelPage {
        LabelPage { paper_size: LabelSize { width: self.paper_size.0, height: self.paper_size.1 }, print_area: self.print_area, canonical_to_paper: self.canonical_to_paper() }
    }
}
