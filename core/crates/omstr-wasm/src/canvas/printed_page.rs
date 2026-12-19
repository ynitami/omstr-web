use std::sync::Arc;

use omstr_edit::document_state::map_windows::{DescriptionCorner, DescriptionPage};
use omstr_edit::tool::Tool;
use omstr_export::canvas_overlay::{FillRule as OverlayFillRule, OverlayItem, OverlayPart, OverlayStroke, Rgba, PRINT_AREA_BORDER};
use omstr_model::event::{Course, CourseID};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet_layout::SheetSize;
use omstr_path::{AffineTransform, LineCap, Path, Point, Rect};
use omstr_pdf::course_map::{draw_label, label_ink, HiddenSceneCache, PdfUnderlay, PrintedPage};
use omstr_pdf::description::{DescriptionRenderer, DescriptionSheet, PastedDescriptions};

use super::descriptions::{fill_view, stroke_view};
use super::views::{DescriptionMarkView, DescriptionTablePictureView};
use omstr_pdf::geometry::PageGeometry;
use omstr_pdf::sheets::course_sheet_with;
use omstr_pdf::surface::Surface;
use omstr_pdf::writer::{Blend, FillRule, GlyphRun, Rgb, RgbImage, Stroke};
use omstr_text::{glyph_outline, FontLibrary};

use super::CanvasSession;

pub(crate) const TABLE_OUTLINE_GROWTH_POINTS: f64 = 3.0;
const TABLE_OUTLINE_WIDTH_POINTS: f64 = 2.0;

pub(crate) struct ScreenPrintedPage {
    pub key: PrintedPageKey,
    pub page: PrintedPage,
    pub representative_label: Option<omstr_export::class_label::ClassLabel>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PrintedPageKey {
    revision: u64,
    course: CourseID,
    overview: bool,
    variation: Option<String>,
    underlays: Vec<u64>,
}

#[derive(Default)]
pub(crate) struct PrintedUnderlays {
    generations: Vec<u64>,
    underlays: Vec<PdfUnderlay>,
}

struct OverlayRecorder {
    kind: &'static str,
    points_per_mm: f64,
    current: AffineTransform,
    stack: Vec<AffineTransform>,
    fonts: FontLibrary,
    items: Vec<OverlayItem>,
}

fn rgba(color: Rgb) -> Rgba {
    Rgba::new(color.red, color.green, color.blue, 1.0)
}

impl OverlayRecorder {
    fn new(kind: &'static str, map_from_paper: AffineTransform, points_per_mm: f64, fonts: &FontLibrary) -> OverlayRecorder {
        OverlayRecorder { kind, points_per_mm, current: map_from_paper, stack: Vec::new(), fonts: fonts.clone(), items: Vec::new() }
    }

    fn push_fill(&mut self, path: &Path, color: Rgb, rule: FillRule) {
        let rule = if rule == FillRule::EvenOdd { OverlayFillRule::EvenOdd } else { OverlayFillRule::Winding };
        self.items.push(OverlayItem { kind: self.kind, parts: vec![OverlayPart::Map(path.transformed(&self.current))], fill: Some((rgba(color), rule)), stroke: None, clip_out: Vec::new() });
    }
}

impl Surface for OverlayRecorder {
    fn save(&mut self) {
        self.stack.push(self.current);
    }

    fn restore(&mut self) {
        if let Some(previous) = self.stack.pop() {
            self.current = previous;
        }
    }

    fn concat(&mut self, transform: &AffineTransform) {
        self.current = transform.concatenating(&self.current);
    }

    fn clip(&mut self, _path: &Path, _rule: FillRule) {}

    fn clip_rect(&mut self, _rect: Rect) {}

    fn set_state(&mut self, _blend: Blend, _alpha: f64) {}

    fn fill(&mut self, path: &Path, color: Rgb, rule: FillRule) {
        self.push_fill(path, color, rule);
    }

    fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        let mut path = Path::new();
        path.add_rect(rect);
        self.push_fill(&path, color, FillRule::Winding);
    }

    fn stroke(&mut self, path: &Path, color: Rgb, stroke: &Stroke) {
        let width = stroke.width * self.current.determinant().abs().sqrt() * self.points_per_mm;
        let line = OverlayStroke { color: rgba(color), width, dash: Vec::new(), round: stroke.cap == LineCap::Round };
        self.items.push(OverlayItem { kind: self.kind, parts: vec![OverlayPart::Map(path.transformed(&self.current))], fill: None, stroke: Some(line), clip_out: Vec::new() });
    }

    fn image(&mut self, _image: &Arc<RgbImage>, _bounds: Rect) {}

    fn group(&mut self, _bounds: Rect, _alpha: f64, body: &mut dyn FnMut(&mut dyn Surface)) {
        body(self);
    }

    fn text(&mut self, run: &GlyphRun, placement: &AffineTransform, color: Rgb) {
        let Some(font) = self.fonts.font(run.face) else { return };
        let mut outline = Path::new();
        for placed in &run.glyphs {
            outline.add_path(&glyph_outline(font, placed.glyph, run.size, Point::new(placed.x, 0.0)).transformed(placement));
        }
        self.push_fill(&outline, color, FillRule::Winding);
    }
}

fn map_rect_of(rect: Rect) -> MapRect {
    MapRect { min_x: rect.min_x(), min_y: rect.min_y(), max_x: rect.max_x(), max_y: rect.max_y() }
}

impl CanvasSession {
    fn printed_underlays(&mut self) -> &[PdfUnderlay] {
        let event = self.state.event();
        let wanted: Vec<_> = event.underlays.iter().filter(|underlay| self.files.contains_key(&underlay.id)).cloned().collect();
        let generations: Vec<u64> = wanted.iter().map(|underlay| self.generations.get(&underlay.id).copied().unwrap_or(0)).collect();
        let stale = self.printed_underlays.generations != generations || self.printed_underlays.underlays.len() != wanted.len();
        if stale {
            let underlays = wanted.iter().filter_map(|underlay| self.files.get(&underlay.id).map(|file| PdfUnderlay::ocad_file(underlay, file.clone()))).collect();
            self.printed_underlays = PrintedUnderlays { generations, underlays };
        }
        &self.printed_underlays.underlays
    }

    fn printed_page_key(&self) -> Option<PrintedPageKey> {
        let course = self.state.course()?;
        let view = self.state.view();
        let event = self.state.event();
        Some(PrintedPageKey {
            revision: self.state.revision(),
            course: course.id.clone(),
            overview: view.shows_overview,
            variation: self.state.representative_label_text(),
            underlays: event.underlays.iter().map(|underlay| self.generations.get(&underlay.id).copied().unwrap_or(0)).collect(),
        })
    }

    pub(crate) fn screen_printed_page(&mut self) -> Option<&ScreenPrintedPage> {
        let key = self.printed_page_key()?;
        if self.printed_page.as_ref().is_some_and(|page| page.key == key) {
            return self.printed_page.as_ref();
        }
        let made = self.make_printed_page(key);
        self.printed_page = made;
        self.printed_page.as_ref()
    }

    fn screen_page_geometry(&self) -> Option<PageGeometry> {
        let course = self.state.course()?;
        let frame = self.state.paper_frame()?;
        Some(PageGeometry { paper_size: frame.paper.millimetres(), print_area: frame.rect, paper_per_canonical: self.state.event().paper_per_canonical(course) })
    }

    fn make_printed_page(&mut self, key: PrintedPageKey) -> Option<ScreenPrintedPage> {
        self.printed_underlays();
        let geometry = self.screen_page_geometry()?;
        let state = &self.state;
        let event = state.event();
        let course: &Course = state.course()?;
        let view = state.view();
        let layout = view.layout.clone()?;
        let underlays = &self.printed_underlays.underlays;
        let hiding = HiddenSceneCache::new(underlays);
        if view.draws_printed_course() {
            let sheet = course_sheet_with(event, course, layout);
            let page = PrintedPage::make(&sheet, event, geometry, underlays, &hiding, &self.fonts);
            return Some(ScreenPrintedPage { key, page, representative_label: None });
        }
        let representative_label = state.representative_label_text().map(|text| {
            let reserved = PastedDescriptions::make(event, course, &geometry).and_then(|descriptions| descriptions.frame());
            let grid = label_ink(&geometry, &layout, underlays, &Default::default()).ink_grid();
            let ink = |rect: Rect| grid.ink(Some(rect));
            omstr_export::class_label::make(&text, &layout.items, &geometry.label_page(), Some(&ink), reserved, &self.fonts)
        });
        Some(ScreenPrintedPage { key, page: PrintedPage { geometry, label: None, descriptions: None }, representative_label })
    }

    pub(crate) fn description_table_area(&self) -> Option<MapRect> {
        let state = &self.state;
        if state.stage() != omstr_edit::press_rules::Stage::Output || !state.view().draws_printed_course() {
            return None;
        }
        let course = state.course()?;
        course.description_placement?;
        let geometry = self.screen_page_geometry()?;
        let frame = PastedDescriptions::make(state.event(), course, &geometry)?.frame()?;
        let map_from_paper = geometry.canonical_to_paper().inverted()?;
        let corners = [Point::new(frame.min_x(), frame.min_y()), Point::new(frame.max_x(), frame.max_y())].map(|corner| map_from_paper.apply(corner));
        Some(map_rect_of(Rect::from_corners(corners[0], corners[1])))
    }

    pub(crate) fn printed_page_items(&mut self, points_per_mm: f64) -> (Vec<OverlayItem>, Vec<OverlayItem>) {
        if self.state.stage() != omstr_edit::press_rules::Stage::Output {
            return (Vec::new(), Vec::new());
        }
        let fonts = self.fonts.clone();
        let tool_draws_outline = *self.state.tool() == Tool::DescriptionTable;
        let area = self.description_table_area();
        let Some(page) = self.screen_printed_page() else { return (Vec::new(), Vec::new()) };
        let Some(map_from_paper) = page.page.geometry.canonical_to_paper().inverted() else { return (Vec::new(), Vec::new()) };
        let mut over_map = Vec::new();
        if let Some(descriptions) = &page.page.descriptions {
            let mut recorder = OverlayRecorder::new("printed-descriptions", map_from_paper, points_per_mm, &fonts);
            descriptions.draw(&mut recorder, &fonts);
            over_map.extend(recorder.items);
        }
        let labels = [("printed-label", page.page.label.as_ref()), ("representative-label", page.representative_label.as_ref())];
        for (kind, label) in labels {
            let Some(label) = label else { continue };
            let mut recorder = OverlayRecorder::new(kind, map_from_paper, points_per_mm, &fonts);
            draw_label(&mut recorder, label, &fonts);
            over_map.extend(recorder.items);
        }
        let mut outline = Vec::new();
        if let (true, Some(area)) = (tool_draws_outline, area) {
            let growth = TABLE_OUTLINE_GROWTH_POINTS;
            let width = (area.max_x - area.min_x) * points_per_mm;
            let height = (area.max_y - area.min_y) * points_per_mm;
            let mut path = Path::new();
            path.add_rect(Rect::new(-growth, -growth, width + growth * 2.0, height + growth * 2.0));
            outline.push(OverlayItem {
                kind: "description-table-outline",
                parts: vec![OverlayPart::Screen { anchor: MapPoint::new(area.min_x, area.min_y), path }],
                fill: None,
                stroke: Some(OverlayStroke { color: PRINT_AREA_BORDER, width: TABLE_OUTLINE_WIDTH_POINTS, dash: Vec::new(), round: false }),
                clip_out: Vec::new(),
            });
        }
        (over_map, outline)
    }

    pub(crate) fn description_page(&self, cell: f64) -> Option<DescriptionPage> {
        let event = self.state.event();
        let course = self.state.course()?;
        let geometry = PageGeometry::of(event, course)?;
        let shown = self.state.view().shown_course.clone().unwrap_or_else(|| course.clone());
        let (width, height) = DescriptionSheet::make(event, &shown, None).size(cell);
        Some(DescriptionPage { paper_size: SheetSize::new(geometry.paper_size.0, geometry.paper_size.1), canonical_to_paper: geometry.canonical_to_paper(), table_size: SheetSize::new(width, height) })
    }

    pub(crate) fn placed_description_corner(&self) -> Option<DescriptionCorner> {
        self.state.placed_description_corner(|cell| self.description_page(cell))
    }
}

struct PictureRecorder {
    current: AffineTransform,
    stack: Vec<AffineTransform>,
    fonts: FontLibrary,
    marks: Vec<DescriptionMarkView>,
}

fn hex(color: Rgb) -> String {
    let byte = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(color.red), byte(color.green), byte(color.blue))
}

impl Surface for PictureRecorder {
    fn save(&mut self) {
        self.stack.push(self.current);
    }

    fn restore(&mut self) {
        if let Some(previous) = self.stack.pop() {
            self.current = previous;
        }
    }

    fn concat(&mut self, transform: &AffineTransform) {
        self.current = transform.concatenating(&self.current);
    }

    fn clip(&mut self, _path: &Path, _rule: FillRule) {}

    fn clip_rect(&mut self, _rect: Rect) {}

    fn set_state(&mut self, _blend: Blend, _alpha: f64) {}

    fn fill(&mut self, path: &Path, color: Rgb, _rule: FillRule) {
        self.marks.push(fill_view(&path.transformed(&self.current), hex(color)));
    }

    fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        let mut path = Path::new();
        path.add_rect(rect);
        self.fill(&path, color, FillRule::Winding);
    }

    fn stroke(&mut self, path: &Path, color: Rgb, stroke: &Stroke) {
        let width = stroke.width * self.current.determinant().abs().sqrt();
        self.marks.push(stroke_view(&path.transformed(&self.current), width, stroke.cap, stroke.join, stroke.miter_limit, hex(color)));
    }

    fn image(&mut self, _image: &Arc<RgbImage>, _bounds: Rect) {}

    fn group(&mut self, _bounds: Rect, _alpha: f64, body: &mut dyn FnMut(&mut dyn Surface)) {
        body(self);
    }

    fn text(&mut self, run: &GlyphRun, placement: &AffineTransform, color: Rgb) {
        let Some(font) = self.fonts.font(run.face) else { return };
        let mut outline = Path::new();
        for placed in &run.glyphs {
            outline.add_path(&glyph_outline(font, placed.glyph, run.size, Point::new(placed.x, 0.0)).transformed(placement));
        }
        self.fill(&outline, color, FillRule::Winding);
    }
}

pub(crate) const PICTURE_CELL: f64 = 1.0;

impl CanvasSession {
    pub(crate) fn description_table_picture(&self) -> Option<DescriptionTablePictureView> {
        let event = self.state.event();
        let shown = self.state.view().shown_course.clone().or_else(|| self.state.course().cloned())?;
        let sheet = DescriptionSheet::make(event, &shown, None);
        let (width, height) = sheet.size(PICTURE_CELL);
        let mut recorder = PictureRecorder { current: AffineTransform::IDENTITY, stack: Vec::new(), fonts: self.fonts.clone(), marks: Vec::new() };
        DescriptionRenderer::new(&self.fonts).draw(&mut recorder, &sheet, 0..sheet.rows.len(), Point::new(0.0, height), PICTURE_CELL);
        Some(DescriptionTablePictureView { columns: width, rows: height, marks: recorder.marks })
    }
}
