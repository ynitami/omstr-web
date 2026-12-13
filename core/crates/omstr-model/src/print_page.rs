use omstr_path::Rect;

use crate::course_layout::CourseLayout;
use crate::event::{Course, Event};
use crate::rects::{map_rect, rect_applying, rect_intersection, rect_is_finite};
use crate::sheet::{PaperOrientation, PaperSize, SheetPaper};

#[derive(Clone, Debug, PartialEq)]
pub struct PrintPage {
    pub paper: SheetPaper,
    pub fits: bool,
    pub is_automatic: bool,
    pub paper_per_canonical: f64,
    pub paper_area: Rect,
    pub printed_area: Option<Rect>,
    pub frame: Rect,
}

impl PrintPage {
    pub const PAPERS: [SheetPaper; 4] = [
        SheetPaper { size: PaperSize::A4, orientation: PaperOrientation::Portrait },
        SheetPaper { size: PaperSize::A4, orientation: PaperOrientation::Landscape },
        SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Portrait },
        SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Landscape },
    ];
    pub const FIT_TOLERANCE_MILLIMETRES: f64 = 0.01;
    pub const COURSE_MARGIN_MILLIMETRES: f64 = 5.0;

    pub fn new(content: Rect, paper_per_canonical: f64, is_automatic: bool) -> PrintPage {
        let content = Rect::new(content.x, content.y, content.width, content.height);
        let needed = (content.width * paper_per_canonical, content.height * paper_per_canonical);
        let chosen = PrintPage::PAPERS.into_iter().find(|paper| PrintPage::size_fits_on(needed, paper));
        let paper = chosen.unwrap_or(PrintPage::PAPERS[PrintPage::PAPERS.len() - 1]);
        let (width, height) = paper.millimetres();
        let on_map = (width / paper_per_canonical, height / paper_per_canonical);
        let paper_area = Rect::new(content.mid_x() - on_map.0 / 2.0, content.mid_y() - on_map.1 / 2.0, on_map.0, on_map.1);
        PrintPage {
            paper,
            fits: chosen.is_some(),
            is_automatic,
            paper_per_canonical,
            paper_area,
            printed_area: if is_automatic { Some(paper_area) } else { rect_intersection(&content, &paper_area) },
            frame: if is_automatic { paper_area } else { content },
        }
    }

    pub fn size_fits_on(size: (f64, f64), paper: &SheetPaper) -> bool {
        let (width, height) = paper.millimetres();
        size.0 <= width + PrintPage::FIT_TOLERANCE_MILLIMETRES && size.1 <= height + PrintPage::FIT_TOLERANCE_MILLIMETRES
    }

    pub fn paper_name(&self) -> String {
        if self.fits {
            self.paper.title()
        } else {
            format!("{}（入りません）", self.paper.title())
        }
    }
}

impl Event {
    pub fn reference_map_extent(&self) -> Option<Rect> {
        let underlay = self.reference_underlay()?;
        let extent = underlay.extent.as_ref()?;
        Some(rect_applying(&map_rect(extent), &underlay.to_reference.affine_transform()))
    }

    pub fn paper_per_canonical(&self, course: &Course) -> f64 {
        self.map_scale as f64 / course.print_scale as f64
    }

    pub fn print_page(&self, course: &Course) -> Option<PrintPage> {
        let automatic = if course.print_area.is_none() { self.automatic_print_content(course) } else { None };
        self.print_page_with(course, automatic)
    }

    pub fn print_page_with(&self, course: &Course, automatic_content: Option<Rect>) -> Option<PrintPage> {
        let scale = self.paper_per_canonical(course);
        if let Some(area) = &course.print_area {
            return Some(PrintPage::new(map_rect(area), scale, false));
        }
        automatic_content.map(|content| PrintPage::new(content, scale, true))
    }

    pub fn automatic_print_content(&self, course: &Course) -> Option<Rect> {
        let source = self.course(&course.id).unwrap_or(course);
        self.automatic_print_content_around(course, self.course_extent(source))
    }

    pub fn automatic_print_content_around(&self, course: &Course, course_extent: Option<Rect>) -> Option<Rect> {
        if let Some(extent) = course_extent {
            let margin = PrintPage::COURSE_MARGIN_MILLIMETRES / self.paper_per_canonical(course);
            return Some(extent.inset_by(-margin, -margin));
        }
        let map = self.reference_map_extent()?;
        Some(Rect::new(map.mid_x(), map.mid_y(), 0.0, 0.0))
    }

    pub fn course_extent(&self, course: &Course) -> Option<Rect> {
        let layout = if course.has_forking_elements() { self.overview_layout(course).ok() } else { self.layout(course).ok() };
        layout_extent(&layout?)
    }
}

pub fn layout_extent(layout: &CourseLayout) -> Option<Rect> {
    layout.items.iter().filter(|item| !item.is_special()).filter_map(|item| item.bounding_box()).filter(rect_is_finite).reduce(|united, next| united.union(&next))
}
