use omstr_edit::document_state::DocumentState;
use omstr_edit::leg_editing::bends;
use omstr_edit::map_press::MapCard;
use omstr_edit::picking::{CourseView, Selection};
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_edit::document_state::canvas_marks::map_from_paper;
use omstr_edit::document_state::map_windows::{edge_handles, map_point, paper_per_map_of, symbol_outline};
use omstr_model::course_layout::LayoutShape;
use omstr_model::course_mask::MaskShape;
use omstr_model::custom_objects::CustomGeometry;
use omstr_model::georeferencing::GeoreferenceMode;
use omstr_model::primitives::MapPoint;
use omstr_model::sheet_layout::SheetMeasure;
use omstr_path::{Path, Point, Rect};
use omstr_text::{BundledFace, FontLibrary, LineLayout};

use omstr_edit::sheet_notices::SheetNotice;
use omstr_model::sheet_layout::SheetGeometry;
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;

use crate::canvas_hits::print_frame;
use crate::paper_notice_tags::{paper_notice_tags, tag_rect, PaperCanvas, SelectedWindowMarks};
use omstr_edit::document_state::paper_press::DIAL_RADIUS_POINTS;
use omstr_model::sheet::PrintSheet;
use omstr_model::sheet_layout::{SheetWindowLayout, WindowOutline};
use omstr_model::sheet_title::SheetTitle;
use crate::canvas_tags::{map_window_tags, split_tags, BundledTagFont, MissingGlyphs, SPLIT_TAG_DOT_POINTS, TAG_FONT_POINTS};
use crate::core_graphics_rect::intersects;
use crate::custom_painting::CustomObjectPainting;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}

impl Rgba {
    pub const fn new(red: f64, green: f64, blue: f64, alpha: f64) -> Rgba {
        Rgba { red, green, blue, alpha }
    }

    const fn bytes(red: u8, green: u8, blue: u8) -> Rgba {
        Rgba::new(red as f64 / 255.0, green as f64 / 255.0, blue as f64 / 255.0, 1.0)
    }

    pub const fn with_alpha(self, alpha: f64) -> Rgba {
        Rgba { alpha, ..self }
    }
}

pub const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
pub const BLACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
pub const DARK_GRAY: Rgba = Rgba::new(1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0, 1.0);
pub const SYSTEM_TEAL: Rgba = Rgba::bytes(89, 173, 196);
pub const SYSTEM_BLUE: Rgba = Rgba::bytes(0, 122, 255);
pub const SYSTEM_GREEN: Rgba = Rgba::bytes(40, 205, 65);
pub const SYSTEM_ORANGE: Rgba = Rgba::bytes(255, 149, 0);
pub const SYSTEM_PURPLE: Rgba = Rgba::bytes(175, 82, 222);
pub const SYSTEM_RED: Rgba = Rgba::bytes(255, 59, 48);
pub const SYSTEM_GRAY: Rgba = Rgba::bytes(142, 142, 147);

pub const HIGHLIGHT: Rgba = SYSTEM_TEAL;
pub const HOVER_HALO: Rgba = SYSTEM_TEAL.with_alpha(0.5);
pub const POOL: Rgba = SYSTEM_GRAY;
pub const POOL_DASH: [f64; 2] = [4.0, 3.0];
pub const OTHER_BRANCH_COLOUR: Rgba = Rgba::new(0.65, 0.16, 0.65, 0.45);
pub const OTHER_BRANCH_DASH: [f64; 2] = [5.0, 4.0];
pub const OTHER_BRANCH_LINE_WIDTH: f64 = 2.0;
pub const ADDS_WHITE: Rgba = SYSTEM_ORANGE;
pub const REMOVES_WHITE: Rgba = SYSTEM_GREEN;
pub const DISABLED_DASH: [f64; 2] = [3.0, 3.0];
pub const OUTSIDE_PRINT_AREA: Rgba = BLACK.with_alpha(0.25);
pub const PRINT_AREA_BORDER: Rgba = SYSTEM_BLUE;
pub const PRINT_AREA_DASH: [f64; 2] = [6.0, 4.0];
pub const ANCHOR_MARK: Rgba = SYSTEM_BLUE.with_alpha(0.45);
pub const MAP_WINDOW_COLOR: Rgba = Rgba::bytes(0x3A, 0x3A, 0x40);
pub const SELECTED_WINDOW_COLOR: Rgba = SYSTEM_BLUE;
pub const MANUAL_WINDOW_SYMBOLS: Rgba = Rgba::new(0.5, 0.5, 0.5, 1.0);
pub const SPLIT_RANGE_COLORS: [Rgba; 4] = [Rgba::bytes(0x0E, 0x74, 0x90), Rgba::bytes(0xBE, 0x18, 0x5D), Rgba::bytes(0x47, 0x55, 0x69), Rgba::bytes(0x43, 0x38, 0xCA)];
pub const MASK_SECTION_OUTLINE: Rgba = SYSTEM_BLUE;
pub const MASK_ROW_RING_DASH: [f64; 2] = [5.0, 3.0];
pub const MASK_ROW_RING_EXTRA: f64 = 7.0;
pub const TRACE_DOT: Rgba = Rgba::new(0.25, 0.25, 0.25, 1.0);
pub const TRACE_DOT_SPACING: f64 = 5.0;
pub const TRACE_DOT_RADIUS: f64 = 1.5;
pub const MOVED_GAP_MARK_HALF_LENGTH: f64 = 6.0;
pub const DESK_COLOR: Rgba = Rgba::new(0.78, 0.78, 0.78, 1.0);
pub const CLEARANCE_COLOR: Rgba = Rgba::new(0.62, 0.62, 0.62, 1.0);
pub const NOTICE_COLOR: Rgba = Rgba::bytes(0xB4, 0x53, 0x09);

const CORNER_HANDLE: f64 = 0.552_284_749_830_793_4;

#[derive(Clone, Debug, PartialEq)]
pub enum OverlayPart {
    Map(Path),
    Screen { anchor: MapPoint, path: Path },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRule {
    Winding,
    EvenOdd,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OverlayStroke {
    pub color: Rgba,
    pub width: f64,
    pub dash: Vec<f64>,
    pub round: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OverlayItem {
    pub kind: &'static str,
    pub parts: Vec<OverlayPart>,
    pub fill: Option<(Rgba, FillRule)>,
    pub stroke: Option<OverlayStroke>,
    pub clip_out: Vec<OverlayPart>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovedGapEnd {
    pub point: MapPoint,
    pub angle: f64,
}

pub struct OverlayInputs<'a> {
    pub points_per_mm: f64,
    pub viewport: Rect,
    pub hover: Option<&'a Selection>,
    pub finding_markers: &'a [MapPoint],
    pub moved_gap_ends: &'a [MovedGapEnd],
    pub custom: &'a CustomObjectPainting,
    pub fonts: &'a FontLibrary,
    pub sheet_notices: &'a [SheetNotice],
}

pub struct ScreenText {
    pub line: LineLayout,
    pub width: f64,
    pub height: f64,
    pub descent: f64,
}

pub fn screen_text(fonts: &FontLibrary, text: &str, face: BundledFace, size: f64) -> Result<ScreenText, MissingGlyphs> {
    let line = fonts.layout_line(text, face, size);
    if !line.missing.is_empty() {
        return Err(MissingGlyphs { text: text.to_string(), missing: line.missing });
    }
    let mut faces: Vec<BundledFace> = line.glyphs.iter().map(|glyph| glyph.face).collect();
    faces.sort();
    faces.dedup();
    if faces.is_empty() {
        faces.push(face);
    }
    let metrics: Vec<_> = faces.into_iter().filter_map(|face| fonts.metrics(face, size)).collect();
    let height = metrics.iter().map(|metrics| metrics.ascent + metrics.descent + metrics.leading).fold(0.0, f64::max);
    let descent = metrics.iter().map(|metrics| metrics.descent).fold(0.0, f64::max);
    Ok(ScreenText { width: line.width, height, descent, line })
}

pub fn rounded_rect(rect: Rect, corner: f64) -> Path {
    let r = corner.min(rect.width / 2.0).min(rect.height / 2.0);
    let k = r * CORNER_HANDLE;
    let (x0, y0, x1, y1) = (rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y());
    let mut path = Path::new();
    path.move_to(Point::new(x0 + r, y0))
        .line_to(Point::new(x1 - r, y0))
        .cubic_to(Point::new(x1 - r + k, y0), Point::new(x1, y0 + r - k), Point::new(x1, y0 + r))
        .line_to(Point::new(x1, y1 - r))
        .cubic_to(Point::new(x1, y1 - r + k), Point::new(x1 - r + k, y1), Point::new(x1 - r, y1))
        .line_to(Point::new(x0 + r, y1))
        .cubic_to(Point::new(x0 + r - k, y1), Point::new(x0, y1 - r + k), Point::new(x0, y1 - r))
        .line_to(Point::new(x0, y0 + r))
        .cubic_to(Point::new(x0, y0 + r - k), Point::new(x0 + r - k, y0), Point::new(x0 + r, y0))
        .close();
    path
}

fn circle(center: Point, radius: f64) -> Path {
    let mut path = Path::new();
    path.add_ellipse(Rect::new(center.x - radius, center.y - radius, radius * 2.0, radius * 2.0));
    path
}

fn rect_path(rect: Rect) -> Path {
    let mut path = Path::new();
    path.add_rect(rect);
    path
}

fn segments(points: &[Point]) -> Path {
    let mut path = Path::new();
    for pair in points.chunks(2) {
        if let [a, b] = pair {
            path.move_to(*a).line_to(*b);
        }
    }
    path
}

fn cross_path(half: f64) -> Path {
    segments(&[Point::new(-half, 0.0), Point::new(half, 0.0), Point::new(0.0, -half), Point::new(0.0, half)])
}

fn at(anchor: MapPoint, path: Path) -> OverlayPart {
    OverlayPart::Screen { anchor, path }
}

fn stroke(color: Rgba, width: f64) -> Option<OverlayStroke> {
    Some(OverlayStroke { color, width, dash: Vec::new(), round: false })
}

fn dashed(color: Rgba, width: f64, dash: &[f64]) -> Option<OverlayStroke> {
    Some(OverlayStroke { color, width, dash: dash.to_vec(), round: false })
}

fn rounded(color: Rgba, width: f64) -> Option<OverlayStroke> {
    Some(OverlayStroke { color, width, dash: Vec::new(), round: true })
}

fn filled(color: Rgba) -> Option<(Rgba, FillRule)> {
    Some((color, FillRule::Winding))
}

fn item(kind: &'static str, parts: Vec<OverlayPart>, fill: Option<(Rgba, FillRule)>, stroke: Option<OverlayStroke>) -> OverlayItem {
    OverlayItem { kind, parts, fill, stroke, clip_out: Vec::new() }
}

fn map_path_of(shape: &MaskShape) -> Path {
    let mut path = Path::new();
    match shape {
        MaskShape::Polygon(points) => {
            let points: Vec<Point> = points.iter().map(|point| Point::new(point.x, point.y)).collect();
            path.add_lines(&points);
            path.close();
        }
        MaskShape::Circle { center, radius } => {
            path = circle(Point::new(center.x, center.y), *radius);
        }
        MaskShape::Rectangle(rect) => {
            path.add_rect(Rect::new(rect.min_x, rect.min_y, rect.max_x - rect.min_x, rect.max_y - rect.min_y));
        }
    }
    path
}

pub fn print_area_title(state: &DocumentState) -> Option<String> {
    state.view().layout.as_ref()?;
    state.paper_frame().map(|frame| frame.paper.title())
}

struct Overlay<'a> {
    state: &'a DocumentState,
    view: CourseView<'a>,
    inputs: &'a OverlayInputs<'a>,
    items: Vec<OverlayItem>,
}

impl<'a> Overlay<'a> {
    fn scale(&self) -> f64 {
        self.inputs.points_per_mm
    }

    fn radius(&self) -> f64 {
        self.view.control_radius() * self.scale()
    }

    fn push(&mut self, item: OverlayItem) {
        self.items.push(item);
    }

    fn text(&mut self, kind: &'static str, anchor: MapPoint, origin: Point, text: &ScreenText, color: Rgba) {
        let outline = self.inputs.fonts.line_outline(&text.line, Point::new(origin.x, origin.y + text.descent));
        self.push(item(kind, vec![at(anchor, outline)], filled(color), None));
    }

    fn screen_text(&self, text: &str, face: BundledFace, size: f64) -> Result<ScreenText, MissingGlyphs> {
        screen_text(self.inputs.fonts, text, face, size)
    }

    fn circle_at(&mut self, kind: &'static str, center: MapPoint, radius: f64, line: Option<OverlayStroke>) {
        self.push(item(kind, vec![at(center, circle(Point::new(0.0, 0.0), radius))], None, line));
    }

    fn pool_controls(&mut self) -> Result<(), MissingGlyphs> {
        let radius = self.radius();
        for control in self.view.pool_controls() {
            self.circle_at("pool-control", control.position, radius, dashed(POOL, 1.5, &POOL_DASH));
            let label = self.screen_text(&control.code.to_string(), BundledFace::LatinRegular, 10.0)?;
            let origin = Point::new(radius + 1.0, radius * 0.3);
            let backing = Rect::new(origin.x - 1.0, origin.y, label.width + 2.0, label.height);
            self.push(item("pool-label", vec![at(control.position, rect_path(backing))], filled(WHITE.with_alpha(0.8)), None));
            self.text("pool-label-text", control.position, origin, &label, DARK_GRAY);
        }
        Ok(())
    }

    fn other_branches(&mut self) -> Result<(), MissingGlyphs> {
        if self.state.stage() != Stage::Course || self.view.other_branches().is_empty() {
            return Ok(());
        }
        let radius = self.radius();
        let event = self.state.event();
        let circles: Vec<MapPoint> =
            self.view.other_branches().iter().flat_map(|other| other.controls.iter()).filter_map(|id| event.control(id)).map(|control| control.position).collect();
        let shown: Vec<MapPoint> = self
            .view
            .shown_course
            .as_ref()
            .map(|course| course.course_controls().into_iter().filter_map(|placed| event.control(&placed.control_id)).map(|control| control.position).collect())
            .unwrap_or_default();
        let legs: Vec<OverlayPart> = self
            .view
            .other_branches()
            .iter()
            .flat_map(|other| other.legs.iter())
            .filter_map(|leg| self.view.leg_path(&leg.from, &leg.to))
            .map(|path| OverlayPart::Map(path.to_path()))
            .collect();
        let clip_out = circles.iter().chain(shown.iter()).map(|center| at(*center, circle(Point::new(0.0, 0.0), radius))).collect();
        self.push(OverlayItem {
            kind: "other-branch-legs",
            parts: legs,
            fill: None,
            stroke: dashed(OTHER_BRANCH_COLOUR, OTHER_BRANCH_LINE_WIDTH, &OTHER_BRANCH_DASH),
            clip_out,
        });
        for center in circles {
            self.circle_at("other-branch-circle", center, radius, dashed(OTHER_BRANCH_COLOUR, OTHER_BRANCH_LINE_WIDTH, &OTHER_BRANCH_DASH));
        }
        let titles: Vec<(MapPoint, String)> = self
            .view
            .other_branches()
            .iter()
            .filter_map(|other| self.view.other_branch_label_position(other).map(|position| (position, other.title())))
            .collect();
        for (position, title) in titles {
            let text = self.screen_text(&title, BundledFace::LatinRegular, 10.0)?;
            let other_branch_box = Rect::new(radius + 3.0, radius * 0.3, text.width + 6.0, text.height + 2.0);
            self.push(item("other-branch-title", vec![at(position, rounded_rect(other_branch_box, 3.0))], filled(BLACK.with_alpha(0.55)), None));
            self.text("other-branch-title-text", position, Point::new(other_branch_box.min_x() + 3.0, other_branch_box.min_y() + 1.0), &text, WHITE);
        }
        Ok(())
    }

    fn hover(&mut self) {
        let Some(hover) = self.inputs.hover else { return };
        let radius = self.radius();
        let scale = self.scale();
        let event = self.state.event();
        match hover {
            Selection::PoolControl(id) => {
                if let Some(control) = event.control(id) {
                    self.circle_at("hover", control.position, radius, stroke(HOVER_HALO, 4.0));
                }
            }
            Selection::Handle { from, to, segment, end } => {
                if let Some(handle) = self.view.handle(from, to, *segment, *end) {
                    self.circle_at("hover", handle.position, 7.0, stroke(HOVER_HALO, 3.0));
                }
            }
            Selection::Bend { from, to, index } => {
                let course = self.state.course_id().cloned();
                if let (Some((a, b)), Some(course)) = (self.view.leg_controls(from, to), course) {
                    if let Some(bend) = bends(event, &a, &b, &course).get(*index) {
                        self.circle_at("hover", *bend, 6.0, stroke(HOVER_HALO, 3.0));
                    }
                }
            }
            _ => {
                let shapes: Vec<OverlayItem> = self
                    .view
                    .items_of(hover)
                    .into_iter()
                    .map(|layout_item| match &layout_item.shape {
                        LayoutShape::Stroke(line) => {
                            item("hover", vec![OverlayPart::Map(line.path.clone())], None, rounded(HOVER_HALO, line.width * scale + 5.0))
                        }
                        LayoutShape::Fill(path) => item("hover", vec![OverlayPart::Map(path.clone())], filled(HOVER_HALO), rounded(HOVER_HALO, 4.0)),
                    })
                    .collect();
                self.items.extend(shapes);
            }
        }
    }

    fn drawn_bends(&mut self) {
        if self.view.shows_overview {
            return;
        }
        for bend in self.state.drawn_bends() {
            self.push(item("bend", vec![at(bend, rect_path(Rect::new(-3.0, -3.0, 6.0, 6.0)))], filled(WHITE), stroke(HIGHLIGHT, 1.0)));
        }
    }

    fn mask_edits(&mut self) {
        let Some(id) = self.state.mask_editable_course_id() else { return };
        let Some(edits) = self.state.event().course(&id).and_then(|course| course.mask.as_ref()).map(|mask| mask.edits.clone()) else { return };
        let selected = self.state.selected_mask_edit().cloned();
        for edit in edits {
            let color = if edit.operation.adds() { ADDS_WHITE } else { REMOVES_WHITE };
            let width = if selected.as_ref() == Some(&edit.id) { 3.0 } else { 1.5 };
            let dash: &[f64] = if edit.is_enabled { &[] } else { &DISABLED_DASH };
            self.push(item("mask-edit", vec![OverlayPart::Map(map_path_of(&edit.shape))], None, dashed(color, width, dash)));
        }
    }

    fn selected_custom_object(&mut self) {
        let Some(id) = self.state.selected_custom_object() else { return };
        let Some(object) = self.state.event().custom.objects.iter().find(|object| &object.id == id) else { return };
        let bounds = self.inputs.custom.pieces.iter().filter(|piece| &piece.object == id).filter_map(|piece| piece.bounds()).reduce(|a, b| a.union(&b));
        let scale = self.scale();
        if let Some(bounds) = bounds {
            let anchor = MapPoint::new(bounds.min_x(), bounds.min_y());
            let outline = Rect::new(-3.0, -3.0, bounds.width * scale + 6.0, bounds.height * scale + 6.0);
            self.push(item("custom-bounds", vec![at(anchor, rect_path(outline))], None, dashed(SYSTEM_BLUE, 1.0, &[4.0, 3.0])));
        }
        if let CustomGeometry::Path { points, .. } = &object.geometry {
            for point in points.clone() {
                self.push(item("custom-vertex", vec![at(point, rect_path(Rect::new(-3.5, -3.5, 7.0, 7.0)))], filled(WHITE), stroke(SYSTEM_BLUE, 1.0)));
            }
        }
    }

    fn print_preview(&mut self) -> Result<(), MissingGlyphs> {
        let Some(frame) = print_frame(self.state) else { return Ok(()) };
        let shade = vec![OverlayPart::Map(rect_path(self.inputs.viewport)), OverlayPart::Map(rect_path(frame))];
        self.push(item("print-shade", shade, Some((OUTSIDE_PRINT_AREA, FillRule::EvenOdd)), None));
        self.push(item("print-frame", vec![OverlayPart::Map(rect_path(frame))], None, dashed(PRINT_AREA_BORDER, 1.5, &PRINT_AREA_DASH)));
        let title = print_area_title(self.state).unwrap_or_default();
        let text = self.screen_text(&title, BundledFace::LatinRegular, 10.0)?;
        let scale = self.scale();
        let anchor = MapPoint::new(frame.min_x(), frame.max_y());
        let title_box = Rect::new(0.0, 0.0, text.width + 6.0, text.height + 2.0);
        let on_map = Rect::new(anchor.x, anchor.y, title_box.width / scale, title_box.height / scale);
        if !intersects(&self.inputs.viewport, &on_map) {
            return Ok(());
        }
        self.push(item("print-title", vec![at(anchor, rect_path(title_box))], filled(PRINT_AREA_BORDER), None));
        self.text("print-title-text", anchor, Point::new(3.0, 1.0), &text, WHITE);
        Ok(())
    }

    fn map_windows(&mut self) -> Result<(), MissingGlyphs> {
        let mut marks = self.state.shown_map_windows();
        if marks.is_empty() {
            return Ok(());
        }
        marks.sort_by_key(|mark| mark.selected);
        let scale = self.scale();
        for mark in &marks {
            let width = if mark.selected { 3.0 } else { 1.5 };
            let rim = OverlayStroke { color: WHITE.with_alpha(0.9), width: width + 2.0, dash: Vec::new(), round: true };
            let line = OverlayStroke { color: MAP_WINDOW_COLOR, width, dash: Vec::new(), round: true };
            self.push(item("window-outline-rim", vec![OverlayPart::Map(mark.path.clone())], None, Some(rim)));
            self.push(item("window-outline", vec![OverlayPart::Map(mark.path.clone())], None, Some(line)));
            let center = map_point(mark.layout.badge_center(false), &mark.layout);
            let radius = f64::max(7.0, SheetMeasure::BADGE_DIAMETER / 2.0 / paper_per_map_of(&mark.layout) * scale);
            self.push(item("window-badge", vec![at(center, circle(Point::new(0.0, 0.0), radius))], filled(WHITE), stroke(MAP_WINDOW_COLOR, 1.2)));
            let number = self.screen_text(&mark.number.to_string(), BundledFace::LatinBold, f64::max(9.0, radius))?;
            self.text("window-number", center, Point::new(-number.width / 2.0, -number.height / 2.0), &number, MAP_WINDOW_COLOR);
        }
        for tag in map_window_tags(self.state, &BundledTagFont(self.inputs.fonts), scale)? {
            let tint = if tag.selected { SELECTED_WINDOW_COLOR } else { MAP_WINDOW_COLOR };
            self.tag("window-tag", &tag.text, &tag.rect, tint, 4.0)?;
        }
        Ok(())
    }

    fn manual_window_handles(&mut self) {
        const EDGE_HANDLE_RADIUS: f64 = 5.0;
        const CROSS_ARM: f64 = 5.0;
        let Some(mark) = self.state.shown_map_windows().into_iter().find(|mark| mark.selected && mark.is_manual()) else { return };
        if let Some(symbols) = symbol_outline(&mark.layout) {
            let path = symbols.path().transformed(&map_from_paper(&mark.layout));
            self.push(item("window-symbol-outline-rim", vec![OverlayPart::Map(path.clone())], None, dashed(WHITE.with_alpha(0.9), 3.0, &[8.0, 5.0])));
            self.push(item("window-symbol-outline", vec![OverlayPart::Map(path)], None, dashed(MANUAL_WINDOW_SYMBOLS, 1.0, &[8.0, 5.0])));
        }
        let edges = edge_handles(&mark.layout).into_iter().map(|(handle, _)| at(map_point(handle, &mark.layout), circle(Point::new(0.0, 0.0), EDGE_HANDLE_RADIUS))).collect();
        self.push(item("window-edge-handle", edges, filled(WHITE), stroke(MAP_WINDOW_COLOR, 1.5)));
        let center = mark.layout.map_center;
        self.push(item("window-center-handle", vec![at(center, circle(Point::new(0.0, 0.0), DIAL_RADIUS_POINTS))], filled(WHITE), stroke(MAP_WINDOW_COLOR, 1.5)));
        let cross = segments(&[Point::new(-CROSS_ARM, 0.0), Point::new(CROSS_ARM, 0.0), Point::new(0.0, -CROSS_ARM), Point::new(0.0, CROSS_ARM)]);
        self.push(item("window-center-cross", vec![at(center, cross)], None, stroke(MAP_WINDOW_COLOR, 2.0)));
    }

    fn tag(&mut self, kind: &'static str, text: &str, rect: &Rect, color: Rgba, text_left: f64) -> Result<(), MissingGlyphs> {
        let scale = self.scale();
        let anchor = MapPoint::new(rect.min_x(), rect.min_y());
        let tag_box = Rect::new(0.0, 0.0, rect.width * scale, rect.height * scale);
        self.push(item(kind, vec![at(anchor, rounded_rect(tag_box, 3.0))], filled(WHITE), stroke(color, 1.0)));
        let label = self.screen_text(text, BundledFace::LatinBold, TAG_FONT_POINTS)?;
        self.text("tag-text", anchor, Point::new(text_left, 1.0), &label, color);
        Ok(())
    }

    fn split_tags(&mut self) -> Result<(), MissingGlyphs> {
        let scale = self.scale();
        for tag in split_tags(self.state, &BundledTagFont(self.inputs.fonts), scale)? {
            let color = SPLIT_RANGE_COLORS[(tag.number.max(1) - 1) % SPLIT_RANGE_COLORS.len()];
            self.tag("split-tag", &tag.text, &tag.rect, color, 4.0 + SPLIT_TAG_DOT_POINTS)?;
            let anchor = MapPoint::new(tag.rect.min_x(), tag.rect.min_y());
            let mid_y = tag.rect.height * scale / 2.0;
            self.push(item("split-tag-dot", vec![at(anchor, circle(Point::new(7.0, mid_y), 3.0))], filled(color), None));
        }
        Ok(())
    }

    fn mask_list(&mut self) {
        if let Some(outline) = self.state.selected_mask_outline() {
            self.push(item("mask-outline-rim", vec![OverlayPart::Map(outline.clone())], None, rounded(WHITE, 5.0)));
            self.push(item("mask-outline", vec![OverlayPart::Map(outline)], None, rounded(MASK_SECTION_OUTLINE, 3.0)));
        }
        let radius = self.radius() + MASK_ROW_RING_EXTRA;
        for point in self.state.mask_row_points() {
            self.circle_at("mask-row", point, radius, dashed(MASK_SECTION_OUTLINE, 2.0, &MASK_ROW_RING_DASH));
        }
    }

    fn selected(&mut self) {
        let radius = self.radius();
        let scale = self.scale();
        let event = self.state.event();
        for selected in self.state.highlighted() {
            match &selected {
                Selection::Control(id) => {
                    if let Some(control) = self.view.control_id_of(id).and_then(|id| event.control(&id)) {
                        self.circle_at("selected", control.position, radius + 3.0, stroke(HIGHLIGHT, 2.5));
                    }
                }
                Selection::PoolControl(id) => {
                    if let Some(control) = event.control(id) {
                        self.circle_at("selected", control.position, radius + 3.0, stroke(HIGHLIGHT, 2.5));
                    }
                }
                Selection::Number(id) => {
                    let label = self.view.layout.as_ref().and_then(|layout| layout.numbers.iter().find(|label| &label.course_control == id)).cloned();
                    if let Some(label) = label {
                        let h = label.digit_height * scale;
                        let count = label.text.chars().count() as f64;
                        let number_box = Rect::new(-h * 0.6 * count, -h * 0.65, h * 1.2 * count, h * 1.3);
                        self.push(item("selected", vec![at(label.center, rect_path(number_box))], None, stroke(HIGHLIGHT, 2.5)));
                    }
                }
                Selection::Leg { from, to } | Selection::Bend { from, to, .. } | Selection::Handle { from, to, .. } => {
                    if let Some(path) = self.view.leg_controls(from, to).and_then(|(a, b)| self.view.leg_path(&a, &b)) {
                        self.push(item("selected", vec![OverlayPart::Map(path.to_path())], None, stroke(HIGHLIGHT, 2.5)));
                    }
                    self.leg_handles(from, to);
                    if let (Some(Selection::Bend { from, to, index }), Some(course)) = (self.state.selection(), self.state.course_id()) {
                        if let Some(bend) = self.view.leg_controls(from, to).and_then(|(a, b)| bends(event, &a, &b, course).get(*index).copied()) {
                            self.circle_at("selected", bend, 6.0, stroke(HIGHLIGHT, 2.5));
                        }
                    }
                }
                Selection::Special(id) => {
                    if let Some(symbol) = event.special_symbols.iter().find(|symbol| &symbol.id == id) {
                        for point in symbol.points.clone() {
                            self.circle_at("selected", point, 5.0, stroke(HIGHLIGHT, 2.5));
                        }
                    }
                }
            }
        }
    }

    fn insertion_anchor(&mut self) {
        if let Some(anchor) = self.state.insertion_anchor_point() {
            let radius = self.radius() + 7.0;
            self.circle_at("insertion-anchor", anchor, radius, dashed(ANCHOR_MARK, 3.0, &[3.0, 3.0]));
        }
    }

    fn leg_handles(&mut self, from: &omstr_model::event::CourseControlID, to: &omstr_model::event::CourseControlID) {
        const HANDLE_RADIUS: f64 = 3.5;
        let (Some((a, b)), Some(course)) = (self.view.leg_controls(from, to), self.state.course_id()) else { return };
        let handles = omstr_edit::leg_handles::handles(self.state.event(), &a, &b, course);
        for handle in &handles {
            let line = segments(&[Point::new(handle.anchor.x, handle.anchor.y), Point::new(handle.position.x, handle.position.y)]);
            self.push(item("handle-line", vec![OverlayPart::Map(line)], None, stroke(HIGHLIGHT, 1.0)));
        }
        for handle in &handles {
            let chosen = matches!(self.state.selection(), Some(Selection::Handle { segment, end, .. }) if *segment == handle.segment && *end == handle.end);
            let fill = if chosen { HIGHLIGHT } else { WHITE };
            self.push(item("handle", vec![at(handle.position, circle(Point::new(0.0, 0.0), HANDLE_RADIUS))], filled(fill), stroke(HIGHLIGHT, 1.0)));
        }
    }

    fn leg_pluses(&mut self) {
        const SMALL_PLUS_ARM: f64 = 4.0;
        let reach = omstr_edit::leg_plus::LegPlus::REACH_POINTS;
        for plus in self.state.leg_pluses(1.0 / self.scale()) {
            if self.state.hover_plus() == Some(&plus) {
                self.push(item("plus-ring", vec![at(plus.position, circle(Point::new(0.0, 0.0), reach))], filled(WHITE), stroke(HIGHLIGHT, 2.0)));
                self.push(item("plus", vec![at(plus.position, cross_path(reach / 2.0))], None, rounded(HIGHLIGHT, 2.0)));
            } else {
                self.push(item("plus-underlay", vec![at(plus.position, cross_path(SMALL_PLUS_ARM))], None, rounded(WHITE, 4.0)));
                self.push(item("plus", vec![at(plus.position, cross_path(SMALL_PLUS_ARM))], None, rounded(HIGHLIGHT, 2.0)));
            }
        }
    }

    fn moved_gap_ends(&mut self) {
        let scale = self.scale();
        for end in self.inputs.moved_gap_ends {
            let along = (end.angle.sin() * scale).atan2(end.angle.cos() * scale) + std::f64::consts::FRAC_PI_2;
            let half = MOVED_GAP_MARK_HALF_LENGTH;
            let mark = segments(&[Point::new(-along.cos() * half, -along.sin() * half), Point::new(along.cos() * half, along.sin() * half)]);
            self.push(item("moved-gap", vec![at(end.point, mark)], None, rounded(HIGHLIGHT, 2.0)));
        }
    }

    fn trace(&mut self) -> Result<(), MissingGlyphs> {
        self.moved_gap_ends();
        let state = self.state;
        let points: Vec<MapPoint> = match (state.tracing(), state.kept_trace(), state.card(), state.traced()) {
            (Some(draft), _, _, _) => draft.points.clone(),
            (None, Some(kept), _, _) => kept.points.clone(),
            (None, None, Some(MapCard::Trace), Some(traced)) => traced.trace.points.clone(),
            _ => Vec::new(),
        };
        if let Some(draft) = state.tracing() {
            if let Some(leg) = target_leg(draft) {
                if let Some(target) = self.view.trace_circle(&leg.to) {
                    let r = target.radius * self.scale();
                    self.push(item("trace-target", vec![at(target.center, circle(Point::new(0.0, 0.0), r))], filled(HIGHLIGHT.with_alpha(0.3)), None));
                    if let Some(tag) = draft.target_tag.clone() {
                        self.beside_tag(&tag, target.center, Point::new(r, r))?;
                    }
                }
            }
        }
        let dots = dots_along(&points, self.scale());
        for (anchor, dot) in &dots {
            self.push(item("trace-dot-rim", vec![at(*anchor, circle(*dot, TRACE_DOT_RADIUS + 1.0))], filled(WHITE), None));
        }
        for (anchor, dot) in &dots {
            self.push(item("trace-dot", vec![at(*anchor, circle(*dot, TRACE_DOT_RADIUS))], filled(TRACE_DOT), None));
        }
        let (Some(draft), Some(last)) = (state.tracing(), points.last().copied()) else { return Ok(()) };
        match &draft.start {
            Err(refusal) if draft.left_circle() => self.beside_tag(refusal.reason(), last, Point::new(0.0, 0.0))?,
            Ok(_) if draft.left_circle() && target_leg(draft).is_none() => {
                self.beside_tag(omstr_edit::document_state::trace::TRACE_NEEDS_NEXT_CIRCLE, last, Point::new(0.0, 0.0))?
            }
            _ => {}
        }
        Ok(())
    }

    fn beside_tag(&mut self, text: &str, anchor: MapPoint, offset: Point) -> Result<(), MissingGlyphs> {
        let label = self.screen_text(text, BundledFace::LatinRegular, 11.0)?;
        let scale = self.scale();
        let (width, height) = (label.width + 10.0, label.height + 4.0);
        let mut x = offset.x + 10.0;
        let mut y = offset.y + 6.0;
        if anchor.x + (x + width) / scale > self.inputs.viewport.max_x() {
            x = offset.x - 10.0 - width;
        }
        if anchor.y + (y + height) / scale > self.inputs.viewport.max_y() {
            y = offset.y - 6.0 - height;
        }
        let tag_box = Rect::new(x, y, width, height);
        self.push(item("trace-tag", vec![at(anchor, rounded_rect(tag_box, 4.0))], filled(WHITE.with_alpha(0.92)), stroke(HIGHLIGHT, 1.0)));
        self.text("trace-tag-text", anchor, Point::new(x + 5.0, y + 2.0), &label, BLACK);
        Ok(())
    }

    fn findings(&mut self) {
        for marker in self.inputs.finding_markers {
            let mark = segments(&[Point::new(-6.0, -6.0), Point::new(6.0, 6.0), Point::new(-6.0, 6.0), Point::new(6.0, -6.0)]);
            self.push(item("finding", vec![at(*marker, mark)], None, stroke(SYSTEM_ORANGE, 2.0)));
        }
    }

    fn branch_markers(&mut self) -> Result<(), MissingGlyphs> {
        for marker in self.view.branch_markers() {
            let text = self.screen_text(&marker.letter, BundledFace::LatinBold, 11.0)?;
            let marker_box = Rect::new(9.0, -text.height - 9.0, text.width + 6.0, text.height + 2.0);
            self.push(item("branch-marker", vec![at(marker.position, rounded_rect(marker_box, 3.0))], filled(SYSTEM_BLUE.with_alpha(0.85)), None));
            self.text("branch-marker-text", marker.position, Point::new(marker_box.min_x() + 3.0, marker_box.min_y() + 1.0), &text, WHITE);
        }
        Ok(())
    }

    fn pending_points(&mut self) {
        let points = self.state.pending_points().to_vec();
        if points.is_empty() {
            return;
        }
        let mut line = Path::new();
        line.add_lines(&points.iter().map(|point| Point::new(point.x, point.y)).collect::<Vec<_>>());
        self.push(item("pending", vec![OverlayPart::Map(line)], None, stroke(SYSTEM_PURPLE, 1.5)));
        for point in points {
            self.circle_at("pending", point, 3.0, stroke(SYSTEM_PURPLE, 1.5));
        }
    }

    fn cross_and_circle(&mut self, kind: &'static str, point: MapPoint, color: Rgba, width: f64) {
        let mut mark = cross_path(7.0);
        mark.add_path(&circle(Point::new(0.0, 0.0), 6.0));
        self.push(item(kind, vec![at(point, mark)], None, stroke(color, width)));
    }

    fn georeferencing(&mut self) {
        let georeferencing = &self.state.event().georeferencing;
        if matches!(self.state.tool(), Tool::GeoreferencePoint) || georeferencing.mode == GeoreferenceMode::Manual {
            for point in georeferencing.manual_points.clone() {
                self.cross_and_circle("georeference", point.map, SYSTEM_TEAL, 1.5);
            }
        }
        if let Some(pending) = self.state.pending_georeference_point() {
            self.cross_and_circle("georeference-pending", pending, SYSTEM_RED, 2.0);
        }
    }

    fn registration(&mut self) {
        let Some(session) = self.state.registration() else { return };
        let Some(underlay) = self.state.event().underlay(&session.underlay) else { return };
        let to_reference = underlay.to_reference.affine_transform();
        let on_reference = |point: MapPoint| {
            let moved = Point::new(point.x, point.y).applying(&to_reference);
            MapPoint::new(moved.x, moved.y)
        };
        for pair in session.pairs.clone() {
            let source = on_reference(pair.underlay);
            self.push(item("registration-source", vec![at(source, cross_path(7.0))], None, stroke(SYSTEM_RED, 1.5)));
            let mut target = circle(Point::new(0.0, 0.0), 5.0);
            let scale = self.scale();
            target.move_to(Point::new(0.0, 0.0)).line_to(Point::new((source.x - pair.reference.x) * scale, (source.y - pair.reference.y) * scale));
            self.push(item("registration-target", vec![at(pair.reference, target)], None, stroke(SYSTEM_BLUE, 1.5)));
        }
        if let Some(pending) = session.pending_underlay_point {
            self.push(item("registration-source", vec![at(on_reference(pending), cross_path(7.0))], None, stroke(SYSTEM_RED, 1.5)));
        }
    }
}

fn target_leg(draft: &omstr_edit::document_state::trace::TraceDraft) -> Option<&omstr_edit::trace_target::CourseLeg> {
    match &draft.target {
        Some(omstr_edit::trace_target::TraceRelease::Leg(leg)) => Some(leg),
        _ => None,
    }
}

pub fn dots_along(points: &[MapPoint], points_per_mm: f64) -> Vec<(MapPoint, Point)> {
    let Some(first) = points.first() else { return Vec::new() };
    let local = |point: &MapPoint| Point::new((point.x - first.x) * points_per_mm, (point.y - first.y) * points_per_mm);
    let mut previous = local(first);
    let mut dots = vec![previous];
    let mut carried = 0.0;
    for point in points.iter().skip(1).map(local) {
        let step = (point.x - previous.x).hypot(point.y - previous.y);
        let mut position = TRACE_DOT_SPACING - carried;
        while position <= step {
            let t = position / step;
            dots.push(Point::new(previous.x + (point.x - previous.x) * t, previous.y + (point.y - previous.y) * t));
            position += TRACE_DOT_SPACING;
        }
        carried = step - (position - TRACE_DOT_SPACING);
        previous = point;
    }
    dots.into_iter().map(|dot| (*first, dot)).collect()
}

pub fn canvas_overlay(state: &DocumentState, inputs: &OverlayInputs) -> Result<Vec<OverlayItem>, MissingGlyphs> {
    if state.is_paper() {
        return paper_overlay(state, inputs);
    }
    let mut overlay = Overlay { state, view: state.view(), inputs, items: Vec::new() };
    overlay.pool_controls()?;
    overlay.other_branches()?;
    overlay.hover();
    overlay.drawn_bends();
    overlay.mask_edits();
    overlay.selected_custom_object();
    overlay.print_preview()?;
    overlay.map_windows()?;
    overlay.split_tags()?;
    overlay.mask_list();
    overlay.selected();
    overlay.insertion_anchor();
    overlay.leg_pluses();
    overlay.trace()?;
    overlay.findings();
    overlay.branch_markers()?;
    overlay.pending_points();
    overlay.georeferencing();
    overlay.registration();
    overlay.manual_window_handles();
    Ok(overlay.items)
}

pub fn paper_fit_rect(state: &DocumentState) -> Option<Rect> {
    let sheet = state.open_sheet()?;
    let geometry = SheetGeometry::new(sheet.paper);
    let pdf_from_paper = geometry.pdf_from_paper();
    let paper = Rect::new(0.0, 0.0, geometry.paper_size.width, geometry.paper_size.height);
    let outlines = state.event().window_layouts(sheet, CourseSymbolCatalog::isom2017_2()).into_iter().filter_map(|layout| layout.outer_outline(sheet.draws_cut_lines).path().transformed(&pdf_from_paper).bounding_box());
    Some(outlines.fold(paper, |rect, bounds| rect.union(&bounds)))
}

pub fn paper_overlay(state: &DocumentState, inputs: &OverlayInputs) -> Result<Vec<OverlayItem>, MissingGlyphs> {
    let Some(sheet) = state.open_sheet() else { return Ok(Vec::new()) };
    let geometry = SheetGeometry::new(sheet.paper);
    let pdf_from_paper = geometry.pdf_from_paper();
    let paper = Rect::new(0.0, 0.0, geometry.paper_size.width, geometry.paper_size.height);
    let mut items = vec![
        item("desk", vec![OverlayPart::Map(rect_path(inputs.viewport))], filled(DESK_COLOR), None),
        item("paper", vec![OverlayPart::Map(rect_path(paper))], filled(WHITE), None),
        item("clearance", vec![OverlayPart::Map(rect_path(geometry.clearance_rect()).transformed(&pdf_from_paper))], None, stroke(CLEARANCE_COLOR, 0.5)),
    ];
    let layouts = state.event().window_layouts(sheet, CourseSymbolCatalog::isom2017_2());
    for layout in &layouts {
        let outer = layout.outer_outline(sheet.draws_cut_lines).path().transformed(&pdf_from_paper);
        let Some(bounds) = outer.bounding_box() else { continue };
        if paper.contains_rect(&bounds) {
            continue;
        }
        items.push(item("paper-outer-outline", vec![OverlayPart::Map(outer)], None, stroke(DARK_GRAY, 1.5)));
    }
    let shown: Vec<&SheetNotice> = state.sheet_notices_of(&sheet.id, inputs.sheet_notices);
    let shown: Vec<SheetNotice> = shown.into_iter().cloned().collect();
    for layout in &layouts {
        let noticed = shown.iter().any(|notice| notice.window() == Some(&layout.window.id));
        let selected = state.selected_window() == Some(&layout.window.id);
        if !(selected || noticed) {
            continue;
        }
        let color = if selected { SELECTED_WINDOW_COLOR } else { NOTICE_COLOR };
        items.push(item("paper-window-outline", vec![OverlayPart::Map(layout.outline().path().transformed(&pdf_from_paper))], None, stroke(color, 2.0)));
    }
    let measure = BundledTagFont(inputs.fonts);
    let scale = inputs.points_per_mm;
    for tag in paper_notice_tags(state, &shown, inputs.fonts, &TitleMeasures::BUNDLED, &measure, scale)? {
        let anchor = MapPoint::new(tag.rect.min_x() / scale, tag.rect.min_y() / scale);
        let tag_box = Rect::new(0.0, 0.0, tag.rect.width, tag.rect.height);
        items.push(item("paper-notice-tag", vec![at(anchor, rounded_rect(tag_box, 3.0))], filled(WHITE), stroke(NOTICE_COLOR, 1.0)));
        let label = screen_text(inputs.fonts, &tag.text, BundledFace::LatinBold, TAG_FONT_POINTS)?;
        let outline = inputs.fonts.line_outline(&label.line, Point::new(4.0, 1.0 + label.descent));
        items.push(item("tag-text", vec![at(anchor, outline)], filled(NOTICE_COLOR), None));
    }
    if let Some(layout) = layouts.iter().find(|layout| state.selected_window() == Some(&layout.window.id)) {
        items.extend(selected_window_handles(layout, sheet, inputs)?);
    }
    if state.selects_title() && sheet.draws_title {
        let bounds = SheetTitle::layout(state.event(), sheet, inputs.fonts, &TitleMeasures::BUNDLED).bounds;
        let margin = 2.0 / scale;
        let pdf = Rect::new(bounds.min_x() - margin, geometry.paper_size.height - bounds.max_y() - margin, bounds.width + margin * 2.0, bounds.height + margin * 2.0);
        items.push(item("paper-title-frame", vec![OverlayPart::Map(rect_path(pdf))], None, stroke(SELECTED_WINDOW_COLOR, 2.0)));
    }
    Ok(items)
}

fn paper_tag(kind: &'static str, fonts: &FontLibrary, text: &str, rect: Rect, scale: f64, color: Rgba) -> Result<[OverlayItem; 2], MissingGlyphs> {
    let anchor = MapPoint::new(rect.min_x() / scale, rect.min_y() / scale);
    let label = screen_text(fonts, text, BundledFace::LatinBold, TAG_FONT_POINTS)?;
    let outline = fonts.line_outline(&label.line, Point::new(4.0, 1.0 + label.descent));
    Ok([
        item(kind, vec![at(anchor, rounded_rect(Rect::new(0.0, 0.0, rect.width, rect.height), 3.0))], filled(WHITE), stroke(color, 1.0)),
        item("tag-text", vec![at(anchor, outline)], filled(color), None),
    ])
}

fn selected_window_handles(layout: &SheetWindowLayout, sheet: &PrintSheet, inputs: &OverlayInputs) -> Result<Vec<OverlayItem>, MissingGlyphs> {
    let scale = inputs.points_per_mm;
    let canvas = PaperCanvas::new(sheet, scale);
    let marks = SelectedWindowMarks::of(layout, sheet, &canvas);
    let measure = BundledTagFont(inputs.fonts);
    let dial = MapPoint::new(marks.dial.x / scale, marks.dial.y / scale);
    let north = screen_text(inputs.fonts, "N", BundledFace::LatinBold, TAG_FONT_POINTS)?;
    let mut items = vec![
        item("paper-north-dial", vec![at(dial, circle(Point::new(0.0, 0.0), DIAL_RADIUS_POINTS))], filled(WHITE), stroke(SELECTED_WINDOW_COLOR, 1.5)),
        item("tag-text", vec![at(dial, inputs.fonts.line_outline(&north.line, Point::new(-north.width / 2.0, -north.height / 2.0 + north.descent)))], filled(SELECTED_WINDOW_COLOR), None),
    ];
    items.extend(paper_tag("paper-angle-tag", inputs.fonts, &marks.angle_text, tag_rect(&measure, &marks.angle_text, marks.angle_top_left)?, scale, SELECTED_WINDOW_COLOR)?);
    items.extend(paper_tag("paper-size-tag", inputs.fonts, &marks.size_text, tag_rect(&measure, &marks.size_text, marks.size_top_left)?, scale, SELECTED_WINDOW_COLOR)?);
    if layout.window.manual_frame.is_none() {
        return Ok(items);
    }
    let rect = layout.outline().bounds();
    let handles = match layout.outline() {
        WindowOutline::Circle { .. } => vec![Point::new(rect.max_x(), rect.mid_y())],
        WindowOutline::Rectangle(_) => vec![Point::new(rect.min_x(), rect.mid_y()), Point::new(rect.max_x(), rect.mid_y()), Point::new(rect.mid_x(), rect.min_y()), Point::new(rect.mid_x(), rect.max_y())],
    };
    let parts = handles.into_iter().map(|handle| at(MapPoint::new(handle.x, canvas.paper_height - handle.y), circle(Point::new(0.0, 0.0), 4.0))).collect();
    items.push(item("paper-size-handle", parts, filled(WHITE), stroke(SELECTED_WINDOW_COLOR, 1.5)));
    Ok(items)
}
