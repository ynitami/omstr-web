use std::collections::BTreeSet;

use omstr_edit::document_state::paper_press::DIAL_RADIUS_POINTS;
use omstr_edit::document_state::sheet_rows::degrees_text;
use omstr_edit::document_state::DocumentState;
use omstr_edit::sheet_notices::SheetNotice;
use omstr_edit::sheet_paper_press::SheetDial;
use omstr_model::sheet::{PrintSheet, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetGeometry, SheetWindowLayout};
use omstr_model::sheet_title::{SheetTitle, TitleMeasures};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{Point, Rect};
use omstr_text::FontLibrary;

use crate::canvas_tags::{tag_size, MissingGlyphs, TagTextMeasure, TextSize};
use crate::notice_tag_placement::NoticeTagPlacement;

#[derive(Clone, Debug, PartialEq)]
pub struct PaperNoticeTag {
    pub window: SheetWindowID,
    pub text: String,
    pub window_rect: Rect,
    pub placement: NoticeTagPlacement,
    pub rect: Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectedWindowMarks {
    pub dial: Point,
    pub angle_text: String,
    pub angle_top_left: Point,
    pub size_text: String,
    pub size_top_left: Point,
}

pub struct PaperCanvas {
    pub paper_height: f64,
    pub points_per_mm: f64,
}

impl PaperCanvas {
    pub fn new(sheet: &PrintSheet, points_per_mm: f64) -> PaperCanvas {
        PaperCanvas { paper_height: SheetGeometry::new(sheet.paper).paper_size.height, points_per_mm }
    }

    pub fn point(&self, paper: Point) -> Point {
        Point::new(paper.x * self.points_per_mm, (self.paper_height - paper.y) * self.points_per_mm)
    }

    pub fn rect(&self, paper: &Rect) -> Rect {
        let a = self.point(Point::new(paper.min_x(), paper.min_y()));
        let b = self.point(Point::new(paper.max_x(), paper.max_y()));
        Rect::new(a.x.min(b.x), a.y.min(b.y), (a.x - b.x).abs(), (a.y - b.y).abs())
    }
}

fn tag_box(measure: &dyn TagTextMeasure, text: &str) -> Result<TextSize, MissingGlyphs> {
    tag_size(measure, text, 1.0)
}

pub fn tag_rect(measure: &dyn TagTextMeasure, text: &str, top_left: Point) -> Result<Rect, MissingGlyphs> {
    let size = tag_box(measure, text)?;
    Ok(Rect::new(top_left.x, top_left.y - size.height, size.width, size.height))
}

pub fn millimetres_text(value: f64) -> String {
    format!("{value:.0}")
}

pub fn size_text(layout: &SheetWindowLayout) -> String {
    match layout.window.shape {
        WindowShape::Circle => format!("直径 {} mm", millimetres_text(layout.size.width)),
        WindowShape::Rectangle => format!("{} × {} mm", millimetres_text(layout.size.width), millimetres_text(layout.size.height)),
    }
}

impl SelectedWindowMarks {
    pub fn of(layout: &SheetWindowLayout, sheet: &PrintSheet, canvas: &PaperCanvas) -> SelectedWindowMarks {
        let radius = DIAL_RADIUS_POINTS;
        let dial = canvas.point(SheetDial::center(layout, sheet.draws_cut_lines, DIAL_RADIUS_POINTS / canvas.points_per_mm));
        let canvas_box = canvas.rect(&layout.outer_outline(sheet.draws_cut_lines).bounds());
        let sizing = if layout.window.manual_frame.is_none() { "記号に合わせる" } else { "手で決める" };
        let tag_top = if dial.y < canvas_box.mid_y() { canvas_box.max_y() + 22.0 } else { canvas_box.min_y() - 6.0 };
        SelectedWindowMarks {
            dial,
            angle_text: degrees_text(layout.window.rotation_degrees),
            angle_top_left: Point::new(dial.x + radius + 4.0, dial.y + 8.0),
            size_text: format!("{}・{sizing}", size_text(layout)),
            size_top_left: Point::new(canvas_box.min_x(), tag_top),
        }
    }

    pub fn rects(&self, measure: &dyn TagTextMeasure) -> Result<Vec<Rect>, MissingGlyphs> {
        let radius = DIAL_RADIUS_POINTS;
        Ok(vec![
            Rect::new(self.dial.x - radius, self.dial.y - radius, radius * 2.0, radius * 2.0),
            tag_rect(measure, &self.angle_text, self.angle_top_left)?,
            tag_rect(measure, &self.size_text, self.size_top_left)?,
        ])
    }
}

pub fn notice_tag_text<'n>(notices: impl IntoIterator<Item = &'n SheetNotice>) -> String {
    let tags: BTreeSet<&str> = notices.into_iter().map(|notice| notice.kind.tag()).collect();
    tags.into_iter().collect::<Vec<_>>().join("・")
}

pub fn paper_notice_tags(
    state: &DocumentState,
    notices: &[SheetNotice],
    title_fonts: &FontLibrary,
    title_measures: &TitleMeasures,
    measure: &dyn TagTextMeasure,
    points_per_mm: f64,
) -> Result<Vec<PaperNoticeTag>, MissingGlyphs> {
    let Some(sheet) = state.open_sheet() else { return Ok(Vec::new()) };
    let canvas = PaperCanvas::new(sheet, points_per_mm);
    let layouts = state.event().window_layouts(sheet, CourseSymbolCatalog::isom2017_2());
    let badges: Vec<Rect> = layouts.iter().map(|layout| canvas.rect(&layout.badge_outline(sheet.draws_cut_lines).bounds())).collect();
    let title: Vec<Rect> =
        if sheet.draws_title { vec![canvas.rect(&SheetTitle::layout(state.event(), sheet, title_fonts, title_measures).bounds)] } else { Vec::new() };
    let mut tags = Vec::new();
    for layout in &layouts {
        let own: Vec<&SheetNotice> = notices.iter().filter(|notice| notice.sheet == sheet.id && notice.window() == Some(&layout.window.id)).collect();
        if own.is_empty() {
            continue;
        }
        let text = notice_tag_text(own);
        let window = canvas.rect(&layout.outline().bounds());
        let size = tag_box(measure, &text)?;
        let marks = SelectedWindowMarks::of(layout, sheet, &canvas).rects(measure)?;
        let obstacles: Vec<Rect> = title.iter().chain(&badges).chain(&marks).copied().collect();
        let placement = NoticeTagPlacement::choose(&window, size.width, size.height, &obstacles);
        tags.push(PaperNoticeTag { window: layout.window.id.clone(), text, window_rect: window, placement, rect: placement.rect(&window, size.width, size.height) });
    }
    Ok(tags)
}
