use std::ops::Range;

use omstr_export::class_label::class_names;
use omstr_model::control_description::{ControlDescription, DescriptionDimensions};
use omstr_model::event::{ControlKind, Course, Event};
use omstr_model::forking::ForkingLimits;
use omstr_model::symbology::{
    DescriptionColumn, DescriptionLineCorner, DescriptionLineEnd, DescriptionShape, DescriptionShapeKind, DescriptionSymbol, DescriptionSymbolCatalog,
};
use omstr_path::{AffineTransform, LineCap, LineJoin, Path, Point, Rect};
use omstr_text::{BundledFace, FontLibrary};

use crate::course_map::{runs, CORE_GRAPHICS_MITER_LIMIT};
use crate::geometry::PageGeometry;
use crate::sheets::MapSheetNotice;
use crate::surface::Surface;
use crate::writer::{FillRule, PdfDocument, Rgb, Stroke};

#[derive(Clone, Debug, PartialEq)]
pub enum DescriptionRow {
    Title(String),
    Header { course: String, length: String, climb: String },
    Classes(String),
    Start { code: String, description: ControlDescription },
    Control { number: String, code: String, description: ControlDescription },
    Instruction { symbol: String, length: Option<f64> },
    Finish { symbol: String, length: Option<f64> },
}

impl DescriptionRow {
    fn is_numbered_control(&self) -> bool {
        matches!(self, DescriptionRow::Control { .. })
    }

    pub fn summary(&self) -> String {
        fn cells(description: &ControlDescription) -> String {
            let dimensions = description.dimensions.as_ref().map(|dimensions| match dimensions {
                DescriptionDimensions::Symbol(id) | DescriptionDimensions::Text(id) => id.clone(),
            });
            [&description.similar, &description.feature, &description.appearance, &dimensions, &description.location, &description.other]
                .iter()
                .map(|cell| cell.as_deref().unwrap_or("-"))
                .collect::<Vec<_>>()
                .join(" ")
        }
        let metres = |length: &Option<f64>| length.map(|length| format!("{length:.0} m")).unwrap_or_default();
        match self {
            DescriptionRow::Title(text) => format!("title\t{text}"),
            DescriptionRow::Classes(text) => format!("classes\t{text}"),
            DescriptionRow::Header { course, length, climb } => format!("header\t{course}\t{length}\t{climb}"),
            DescriptionRow::Start { code, description } => format!("start\t{code}\t{}", cells(description)),
            DescriptionRow::Control { number, code, description } => format!("{number}\t{code}\t{}", cells(description)),
            DescriptionRow::Instruction { symbol, length } => format!("instruction\t{symbol}\t{}", metres(length)),
            DescriptionRow::Finish { symbol, length } => format!("finish\t{symbol}\t{}", metres(length)),
        }
    }
}

pub struct DescriptionTableMetrics;

impl DescriptionTableMetrics {
    pub const COLUMNS: usize = 8;
    pub const DEFAULT_CELL_MILLIMETRES: f64 = 6.0;
    pub const CELL_RANGE_MILLIMETRES: Range<f64> = 5.0..7.0;
    pub const THIN_LINE_PER_CELL: f64 = 0.02;
    pub const THICK_LINE_PER_CELL: f64 = 0.05;
    pub const THICK_VERTICAL_COLUMNS: [usize; 2] = [3, 6];
    pub const SYMBOL_UNITS_PER_CELL: f64 = 200.0;

    pub fn cell_is_in_range(cell: f64) -> bool {
        (Self::CELL_RANGE_MILLIMETRES.start..=Self::CELL_RANGE_MILLIMETRES.end).contains(&cell)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionSheet {
    pub rows: Vec<DescriptionRow>,
}

impl DescriptionSheet {
    pub fn make(event: &Event, course: &Course, title: Option<&str>) -> DescriptionSheet {
        let mut rows = vec![DescriptionRow::Title(event.name.clone())];
        let names = class_names(event, &course.id);
        if !names.is_empty() {
            rows.push(DescriptionRow::Classes(names.join(" ")));
        }
        let length = event.length(course).metres;
        rows.push(DescriptionRow::Header {
            course: title.unwrap_or(&course.name).to_owned(),
            length: format!("{:.1} km", length / 1000.0),
            climb: course.climb.map(|climb| format!("{:.0} m", (climb / 5.0).round() * 5.0)).unwrap_or_default(),
        });
        let catalog = DescriptionSymbolCatalog::control_descriptions_2024();
        let controls = course.course_controls();
        let leg_lengths = event.leg_lengths(course);
        let mut ordinal = 0;
        let mut last_leg_to_finish: Option<f64> = None;
        let mut last_leg_is_taped = false;
        for (index, course_control) in controls.iter().enumerate() {
            let Some(control) = event.control(&course_control.control_id) else { continue };
            let ends_the_course = index > 0 && index == controls.len() - 1;
            let distance_to_start = course_control
                .instruction_after
                .as_ref()
                .filter(|instruction| catalog.symbol(&instruction.symbol).is_some_and(|symbol| symbol.column == DescriptionColumn::StartDistance));
            match control.kind {
                ControlKind::Start if !ends_the_course => {
                    if let Some(distance) = distance_to_start {
                        rows.push(DescriptionRow::Instruction { symbol: distance.symbol.clone(), length: distance.length });
                    }
                    rows.push(DescriptionRow::Start { code: control.code.clone(), description: control.description.clone() });
                }
                ControlKind::Control => {
                    ordinal += 1;
                    rows.push(DescriptionRow::Control { number: ordinal.to_string(), code: control.code.clone(), description: control.description.clone() });
                }
                ControlKind::Finish | ControlKind::Start => {
                    if index > 0 && index - 1 < leg_lengths.len() {
                        let taped = event.marked_route_length(&controls[index - 1].control_id, &control.id, &course.id);
                        last_leg_to_finish = Some(taped.unwrap_or(leg_lengths[index - 1]).metres);
                        last_leg_is_taped = taped.is_some();
                    }
                }
                ControlKind::MapIssue | ControlKind::MapExchange => {}
            }
            if let Some(instruction) = course_control.instruction_after.as_ref().filter(|_| distance_to_start.is_none()) {
                rows.push(DescriptionRow::Instruction { symbol: instruction.symbol.clone(), length: instruction.length });
            }
        }
        if let Some(finish) = &course.finish_instruction {
            rows.push(DescriptionRow::Finish { symbol: finish.symbol.clone(), length: finish.length });
        } else if let Some(length) = last_leg_to_finish {
            let symbol = if last_leg_is_taped { "16.1" } else { "16.3" };
            rows.push(DescriptionRow::Finish { symbol: symbol.to_owned(), length: Some((length / 10.0).round() * 10.0) });
        }
        DescriptionSheet { rows }
    }

    pub fn thick_boundaries(&self) -> Vec<bool> {
        let mut result = vec![true];
        let mut run = 0;
        for (index, row) in self.rows.iter().enumerate() {
            run = if row.is_numbered_control() { run + 1 } else { 0 };
            let next = self.rows.get(index + 1);
            let thick = next.is_none_or(|next| !row.is_numbered_control() || !next.is_numbered_control() || run % 3 == 0);
            result.push(thick);
        }
        result
    }

    pub fn columns(&self, max_rows: usize) -> Vec<Range<usize>> {
        let per_column = max_rows.max(1);
        (0..self.rows.len()).step_by(per_column).map(|start| start..(start + per_column).min(self.rows.len())).collect()
    }

    pub fn size(&self, cell: f64) -> (f64, f64) {
        (DescriptionTableMetrics::COLUMNS as f64 * cell, self.rows.len() as f64 * cell)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionPiece {
    pub rows: Range<usize>,
    pub top_left: Point,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PastedDescriptions {
    pub sheet: DescriptionSheet,
    pub top_left: Point,
    pub cell: f64,
    pub pieces: Vec<DescriptionPiece>,
}

impl PastedDescriptions {
    pub const MARGIN: f64 = 5.0;

    pub fn make(event: &Event, course: &Course, page: &PageGeometry) -> Option<PastedDescriptions> {
        if course.has_forking_elements() {
            return None;
        }
        let placement = course.description_placement?;
        let top_left = page.paper_point(Point::new(placement.top_left.x, placement.top_left.y));
        let sheet = DescriptionSheet::make(event, course, None);
        let cell = placement.cell_size;
        let width = cell * DescriptionTableMetrics::COLUMNS as f64;
        let max_rows = ((top_left.y - Self::MARGIN) / cell).floor().max(0.0) as usize;
        let ranges = sheet.columns(max_rows);
        let rightward = top_left.x + width * ranges.len() as f64 <= page.paper_size.0 - Self::MARGIN;
        let step = if rightward { width } else { -width };
        let pieces = ranges
            .into_iter()
            .enumerate()
            .map(|(index, rows)| DescriptionPiece { rows, top_left: Point::new(top_left.x + step * index as f64, top_left.y) })
            .collect();
        Some(PastedDescriptions { sheet, top_left, cell, pieces })
    }

    pub fn frame(&self) -> Option<Rect> {
        let width = self.cell * DescriptionTableMetrics::COLUMNS as f64;
        self.pieces
            .iter()
            .map(|piece| {
                let height = self.cell * piece.rows.len() as f64;
                Rect::new(piece.top_left.x, piece.top_left.y - height, width, height)
            })
            .reduce(|a, b| a.union(&b))
    }

    pub fn draw(&self, surface: &mut dyn Surface, fonts: &FontLibrary) {
        let renderer = DescriptionRenderer::new(fonts);
        for piece in &self.pieces {
            renderer.draw(surface, &self.sheet, piece.rows.clone(), piece.top_left, self.cell);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionTable {
    pub title: String,
    pub sheet: DescriptionSheet,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedDescriptionTable {
    pub table: usize,
    pub rows: Range<usize>,
    pub top_left: Point,
}

pub struct DescriptionTables {
    pub tables: Vec<DescriptionTable>,
    pub notices: Vec<MapSheetNotice>,
}

pub struct DescriptionPdf;

impl DescriptionPdf {
    pub const A4_PORTRAIT: (f64, f64) = (210.0, 297.0);
    pub const MARGIN: f64 = 10.0;
    pub const GAP: f64 = 8.0;

    pub fn tables(event: &Event) -> DescriptionTables {
        let mut tables = Vec::new();
        let mut notices = Vec::new();
        for course in &event.courses {
            if !course.has_forking_elements() {
                tables.push(DescriptionTable { title: course.name.clone(), sheet: DescriptionSheet::make(event, course, None) });
                continue;
            }
            let output = if event.forking_problems().is_empty() { event.output_variations(course).ok() } else { None };
            let Some(output) = output else {
                notices.push(MapSheetNotice::InvalidForks { course: course.name.clone() });
                continue;
            };
            if output.enumeration_was_truncated {
                let limit = ForkingLimits::VARIATIONS_PER_COURSE;
                notices.push(if output.variations.is_empty() {
                    MapSheetNotice::NoAssignedVariations { course: course.name.clone(), limit }
                } else {
                    MapSheetNotice::OnlyAssignedVariations { course: course.name.clone(), written: output.variations.len(), limit }
                });
            }
            for variation in &output.variations {
                let Some(flat) = event.flattened(course, variation) else { continue };
                tables.push(DescriptionTable { title: flat.name.clone(), sheet: DescriptionSheet::make(event, &flat, None) });
            }
        }
        DescriptionTables { tables, notices }
    }

    pub fn pages(tables: &[DescriptionTable], cell: f64, paper: (f64, f64)) -> Vec<Vec<PlacedDescriptionTable>> {
        let width = cell * DescriptionTableMetrics::COLUMNS as f64;
        let max_rows = ((paper.1 - 2.0 * Self::MARGIN) / cell).floor().max(0.0) as usize;
        let mut pages: Vec<Vec<PlacedDescriptionTable>> = vec![Vec::new()];
        let mut x = Self::MARGIN;
        let mut top = paper.1 - Self::MARGIN;
        let mut row_bottom = paper.1 - Self::MARGIN;
        for (index, table) in tables.iter().enumerate() {
            for rows in table.sheet.columns(max_rows) {
                let height = cell * rows.len() as f64;
                if x + width > paper.0 - Self::MARGIN {
                    x = Self::MARGIN;
                    top = row_bottom - Self::GAP;
                }
                if top - height < Self::MARGIN && pages.last().is_some_and(|page| !page.is_empty()) {
                    pages.push(Vec::new());
                    x = Self::MARGIN;
                    top = paper.1 - Self::MARGIN;
                    row_bottom = top;
                }
                let ends_the_table = rows.end == table.sheet.rows.len();
                if let Some(page) = pages.last_mut() {
                    page.push(PlacedDescriptionTable { table: index, rows, top_left: Point::new(x, top) });
                }
                row_bottom = if x == Self::MARGIN { top - height } else { row_bottom.min(top - height) };
                x += width + if ends_the_table { Self::GAP } else { 0.0 };
            }
        }
        pages.retain(|page| !page.is_empty());
        pages
    }

    pub fn write(event: &Event, cell: f64, fonts: &FontLibrary) -> (Vec<u8>, Vec<MapSheetNotice>) {
        let DescriptionTables { tables, notices } = Self::tables(event);
        let mut document = PdfDocument::new(&format!("{} control descriptions", event.name), fonts);
        let renderer = DescriptionRenderer::new(fonts);
        for page in Self::pages(&tables, cell, Self::A4_PORTRAIT) {
            document.page(Self::A4_PORTRAIT, |canvas| {
                for placed in &page {
                    renderer.draw(canvas, &tables[placed.table].sheet, placed.rows.clone(), placed.top_left, cell);
                }
            });
        }
        (document.finish(), notices)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DescriptionMark {
    Fill(Path),
    Stroke { path: Path, width: f64, cap: LineCap, join: LineJoin },
}

pub fn description_symbol_marks(symbol: &DescriptionSymbol, centre: Point, cell: f64) -> Vec<DescriptionMark> {
    let scale = cell / DescriptionTableMetrics::SYMBOL_UNITS_PER_CELL;
    let placement = AffineTransform::new(scale, 0.0, 0.0, scale, centre.x, centre.y);
    symbol
        .shapes
        .iter()
        .filter_map(|shape| {
            let path = symbol_shape_path(shape)?.transformed(&placement);
            Some(match shape.kind {
                DescriptionShapeKind::FilledPolygon | DescriptionShapeKind::FilledCircle | DescriptionShapeKind::FilledBeziers => DescriptionMark::Fill(path),
                DescriptionShapeKind::Lines | DescriptionShapeKind::Polygon | DescriptionShapeKind::Circle | DescriptionShapeKind::Beziers => DescriptionMark::Stroke {
                    path,
                    width: shape.thickness.unwrap_or(0.0) * scale,
                    cap: if shape.ends == Some(DescriptionLineEnd::Flat) { LineCap::Butt } else { LineCap::Round },
                    join: if shape.corners == Some(DescriptionLineCorner::Sharp) { LineJoin::Miter } else { LineJoin::Round },
                },
            })
        })
        .collect()
}

fn symbol_shape_path(shape: &DescriptionShape) -> Option<Path> {
    let points: Vec<Point> = shape.coordinates().into_iter().map(|(x, y)| Point::new(x, y)).collect();
    let first = *points.first()?;
    let mut path = Path::new();
    match shape.kind {
        DescriptionShapeKind::Lines | DescriptionShapeKind::Polygon | DescriptionShapeKind::FilledPolygon => {
            path.add_lines(&points);
            if shape.kind != DescriptionShapeKind::Lines {
                path.close();
            }
        }
        DescriptionShapeKind::Circle | DescriptionShapeKind::FilledCircle => {
            let radius = shape.radius.unwrap_or(0.0);
            path.add_ellipse(Rect::new(first.x - radius, first.y - radius, radius * 2.0, radius * 2.0));
        }
        DescriptionShapeKind::Beziers | DescriptionShapeKind::FilledBeziers => {
            path.move_to(first);
            let mut index = 1;
            while index + 2 < points.len() {
                path.cubic_to(points[index], points[index + 1], points[index + 2]);
                index += 3;
            }
            if shape.kind == DescriptionShapeKind::FilledBeziers {
                path.close();
            }
        }
    }
    Some(path)
}

pub const DESCRIPTION_INK: Rgb = Rgb { red: 0.0, green: 0.0, blue: 0.0 };
pub const DESCRIPTION_GROUND: Rgb = Rgb::WHITE;

pub fn draw_description_marks(surface: &mut dyn Surface, marks: &[DescriptionMark], ink: Rgb) {
    for mark in marks {
        match mark {
            DescriptionMark::Fill(path) => surface.fill(path, ink, FillRule::Winding),
            DescriptionMark::Stroke { path, width, cap, join } => {
                surface.stroke(path, ink, &Stroke { width: *width, cap: *cap, join: *join, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: Vec::new() });
            }
        }
    }
}

pub fn description_face(bold: bool) -> BundledFace {
    if bold { BundledFace::LatinBold } else { BundledFace::LatinRegular }
}

pub struct DescriptionRenderer<'f> {
    pub catalog: &'static DescriptionSymbolCatalog,
    pub fonts: &'f FontLibrary,
}

impl<'f> DescriptionRenderer<'f> {
    pub fn new(fonts: &'f FontLibrary) -> DescriptionRenderer<'f> {
        DescriptionRenderer { catalog: DescriptionSymbolCatalog::control_descriptions_2024(), fonts }
    }

    pub fn draw(&self, surface: &mut dyn Surface, sheet: &DescriptionSheet, rows: Range<usize>, top_left: Point, cell: f64) {
        let columns = DescriptionTableMetrics::COLUMNS as f64;
        let width = cell * columns;
        let thin = cell * DescriptionTableMetrics::THIN_LINE_PER_CELL;
        let thick = cell * DescriptionTableMetrics::THICK_LINE_PER_CELL;
        let height = cell * rows.len() as f64;
        surface.fill_rect(Rect::new(top_left.x, top_left.y - height, width, height), DESCRIPTION_GROUND);
        for (offset, index) in rows.clone().enumerate() {
            let top = top_left.y - cell * offset as f64;
            let row_rect = Rect::new(top_left.x, top - cell, width, cell);
            self.draw_content(surface, &sheet.rows[index], row_rect, cell);
            draw_dividers(surface, &sheet.rows[index], row_rect, cell, thin, thick);
        }
        let boundaries = sheet.thick_boundaries();
        for (offset, index) in (rows.start..=rows.end).enumerate() {
            let y = top_left.y - cell * offset as f64;
            let is_thick = offset == 0 || index == rows.end || boundaries[index];
            line(surface, Point::new(top_left.x, y), Point::new(top_left.x + width, y), if is_thick { thick } else { thin }, LineCap::Square);
        }
        let bottom = top_left.y - height;
        line(surface, top_left, Point::new(top_left.x, bottom), thick, LineCap::Square);
        line(surface, Point::new(top_left.x + width, top_left.y), Point::new(top_left.x + width, bottom), thick, LineCap::Square);
    }

    fn draw_content(&self, surface: &mut dyn Surface, row: &DescriptionRow, rect: Rect, cell: f64) {
        let cell_rect = |column: usize, span: usize| Rect::new(rect.x + cell * column as f64, rect.y, cell * span as f64, cell);
        let inset = |rect: Rect, dx: f64| Rect::new(rect.x + dx, rect.y, rect.width - 2.0 * dx, rect.height);
        match row {
            DescriptionRow::Title(text) | DescriptionRow::Classes(text) => {
                self.text(surface, text, inset(rect, cell * 0.15), cell * 0.45, true, false);
            }
            DescriptionRow::Header { course, length, climb } => {
                self.text(surface, course, cell_rect(0, 3), cell * 0.5, true, false);
                self.text(surface, length, cell_rect(3, 3), cell * 0.5, true, false);
                self.text(surface, climb, cell_rect(6, 2), cell * 0.5, true, false);
            }
            DescriptionRow::Start { code, description } => {
                self.symbol(surface, "start", cell_rect(0, 1), cell);
                self.text(surface, code, cell_rect(1, 1), cell * 0.5, true, false);
                self.columns(surface, description, &cell_rect, cell);
            }
            DescriptionRow::Control { number, code, description } => {
                self.text(surface, number, cell_rect(0, 1), cell * 0.58, true, false);
                self.text(surface, code, cell_rect(1, 1), cell * 0.5, true, false);
                self.columns(surface, description, &cell_rect, cell);
            }
            DescriptionRow::Instruction { symbol, length } | DescriptionRow::Finish { symbol, length } => {
                self.symbol(surface, symbol, rect, cell);
                if let Some(length) = length {
                    self.text(surface, &format!("{length:.0} m"), rect, cell * 0.5, true, true);
                }
            }
        }
    }

    fn columns(&self, surface: &mut dyn Surface, description: &ControlDescription, cell_rect: &dyn Fn(usize, usize) -> Rect, cell: f64) {
        let symbols = [(2, &description.similar), (3, &description.feature), (4, &description.appearance), (6, &description.location), (7, &description.other)];
        for (column, id) in symbols {
            if let Some(id) = id {
                self.symbol(surface, id, cell_rect(column, 1), cell);
            }
        }
        match &description.dimensions {
            Some(DescriptionDimensions::Symbol(id)) => self.symbol(surface, id, cell_rect(5, 1), cell),
            Some(DescriptionDimensions::Text(text)) => self.dimensions(surface, text, cell_rect(5, 1), cell),
            None => {}
        }
    }

    fn symbol(&self, surface: &mut dyn Surface, id: &str, rect: Rect, cell: f64) {
        let Some(symbol) = self.catalog.symbol(id) else {
            self.text(surface, id, rect, cell * 0.3, false, false);
            return;
        };
        draw_description_marks(surface, &description_symbol_marks(symbol, Point::new(rect.mid_x(), rect.mid_y()), cell), DESCRIPTION_INK);
    }

    fn dimensions(&self, surface: &mut dyn Surface, text: &str, rect: Rect, cell: f64) {
        let stacked: Vec<&str> = text.split('|').map(str::trim).collect();
        let half_height = rect.height / 2.0;
        if stacked.len() == 2 {
            self.text(surface, stacked[0], Rect::new(rect.x, rect.mid_y(), rect.width, half_height), cell * 0.36, false, false);
            self.text(surface, stacked[1], Rect::new(rect.x, rect.y, rect.width, half_height), cell * 0.36, false, false);
            return;
        }
        let parts: Vec<&str> = text.split('/').map(str::trim).collect();
        if parts.len() != 2 {
            self.text(surface, text, rect, cell * 0.45, false, false);
            return;
        }
        let half = rect.width / 2.0;
        self.text(surface, parts[0], Rect::new(rect.x, rect.mid_y(), half, half_height), cell * 0.36, false, false);
        self.text(surface, parts[1], Rect::new(rect.mid_x(), rect.y, half, half_height), cell * 0.36, false, false);
        let from = Point::new(rect.x + rect.width * 0.2, rect.y + rect.height * 0.2);
        let to = Point::new(rect.max_x() - rect.width * 0.2, rect.max_y() - rect.height * 0.2);
        line(surface, from, to, cell * DescriptionTableMetrics::THIN_LINE_PER_CELL, LineCap::Butt);
    }

    pub fn text(&self, surface: &mut dyn Surface, text: &str, rect: Rect, size: f64, bold: bool, background: bool) {
        let Some(placed) = place_description_text(self.fonts, text, rect, size, bold) else { return };
        if background {
            let box_rect = Rect::new(placed.origin.x - placed.size * 0.3, rect.y + rect.height * 0.2, placed.width + placed.size * 0.6, rect.height * 0.6);
            surface.fill_rect(box_rect, DESCRIPTION_GROUND);
        }
        let line = self.fonts.layout_line(text, description_face(bold), placed.size);
        let placement = AffineTransform::translation(placed.origin.x, placed.origin.y);
        for run in runs(&line.glyphs, line.size) {
            surface.text(&run, &placement, DESCRIPTION_INK);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedDescriptionText {
    pub origin: Point,
    pub size: f64,
    pub width: f64,
}

pub fn place_description_text(fonts: &FontLibrary, text: &str, rect: Rect, size: f64, bold: bool) -> Option<PlacedDescriptionText> {
    if text.is_empty() {
        return None;
    }
    let face = description_face(bold);
    let mut fitted = size;
    let ink = ink_width(fonts, text, face, fitted);
    let available = rect.width * 0.92;
    if ink > available && ink > 0.0 {
        fitted *= available / ink;
    }
    let width = fonts.layout_line(text, face, fitted).width;
    let cap_height = fonts.metrics(face, fitted).map_or(0.0, |metrics| metrics.cap_height);
    Some(PlacedDescriptionText { origin: Point::new(rect.mid_x() - width / 2.0, rect.mid_y() - cap_height / 2.0), size: fitted, width })
}

fn ink_width(fonts: &FontLibrary, text: &str, face: BundledFace, size: f64) -> f64 {
    let line = fonts.layout_line(text, face, size);
    let mut bounds: Option<(f64, f64)> = None;
    for placed in &line.glyphs {
        let Some(font) = fonts.font(placed.face) else { continue };
        let Some(glyph_box) = font.face().glyph_bounding_box(ttf_parser::GlyphId(placed.glyph)) else { continue };
        let scale = size / font.units_per_em();
        let left = placed.x + f64::from(glyph_box.x_min) * scale;
        let right = placed.x + f64::from(glyph_box.x_max) * scale;
        bounds = Some(bounds.map_or((left, right), |(low, high)| (low.min(left), high.max(right))));
    }
    bounds.map_or(0.0, |(low, high)| high - low)
}

fn draw_dividers(surface: &mut dyn Surface, row: &DescriptionRow, rect: Rect, cell: f64, thin: f64, thick: f64) {
    let boundaries: Vec<usize> = match row {
        DescriptionRow::Start { .. } | DescriptionRow::Control { .. } => (1..DescriptionTableMetrics::COLUMNS).collect(),
        DescriptionRow::Header { .. } => vec![3, 6],
        DescriptionRow::Title(_) | DescriptionRow::Classes(_) | DescriptionRow::Instruction { .. } | DescriptionRow::Finish { .. } => Vec::new(),
    };
    let is_header = matches!(row, DescriptionRow::Header { .. });
    for column in boundaries {
        let x = rect.x + cell * column as f64;
        let is_thick = DescriptionTableMetrics::THICK_VERTICAL_COLUMNS.contains(&column) || is_header;
        line(surface, Point::new(x, rect.max_y()), Point::new(x, rect.y), if is_thick { thick } else { thin }, LineCap::Butt);
    }
}

fn line(surface: &mut dyn Surface, from: Point, to: Point, width: f64, cap: LineCap) {
    let mut path = Path::new();
    path.move_to(from).line_to(to);
    surface.stroke(&path, DESCRIPTION_INK, &Stroke { width, cap, join: LineJoin::Miter, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: Vec::new() });
}

pub struct DescriptionSymbolSheet;

impl DescriptionSymbolSheet {
    pub const CELL: f64 = 12.0;
    pub const PAPER: (f64, f64) = (210.0, 297.0);
    pub const MARGIN: f64 = 10.0;
    pub const SLOTS_PER_ROW: f64 = 7.0;

    pub fn slots(catalog: &DescriptionSymbolCatalog, cell: f64) -> Vec<DescriptionSymbolSlot> {
        let slot_width = (Self::PAPER.0 - Self::MARGIN * 2.0) / Self::SLOTS_PER_ROW;
        let slot_height = cell + 9.0;
        let mut x = Self::MARGIN;
        let mut top = Self::PAPER.1 - Self::MARGIN;
        let mut page = 0;
        let mut slots = Vec::new();
        for (index, symbol) in catalog.symbols.iter().enumerate() {
            let width = if symbol.is_instruction_wide() { slot_width * Self::SLOTS_PER_ROW } else { slot_width };
            if x + width > Self::PAPER.0 - Self::MARGIN + 0.01 {
                x = Self::MARGIN;
                top -= slot_height;
            }
            if top - slot_height < Self::MARGIN {
                page += 1;
                x = Self::MARGIN;
                top = Self::PAPER.1 - Self::MARGIN;
            }
            let box_width = if symbol.is_instruction_wide() { cell * 8.0 } else { cell };
            let frame = Rect::new(x + (width - box_width) / 2.0, top - cell, box_width, cell);
            slots.push(DescriptionSymbolSlot { symbol: index, page, frame, label_origin: Point::new(x + 1.0, top - cell - 3.5), name_origin: Point::new(x + 1.0, top - cell - 7.0) });
            x += width;
        }
        slots
    }

    pub fn write(catalog: &DescriptionSymbolCatalog, cell: f64, fonts: &FontLibrary) -> Vec<u8> {
        let slots = Self::slots(catalog, cell);
        let pages = slots.last().map_or(1, |slot| slot.page + 1);
        let mut document = PdfDocument::new("control description symbols", fonts);
        for page in 0..pages {
            document.page(Self::PAPER, |canvas| {
                for slot in slots.iter().filter(|slot| slot.page == page) {
                    let symbol = &catalog.symbols[slot.symbol];
                    let mut frame = Path::new();
                    frame.add_rect(slot.frame);
                    let grey = Rgb::new(0.6, 0.6, 0.6);
                    canvas.stroke(&frame, grey, &Stroke { width: 0.1, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: Vec::new() });
                    let marks = description_symbol_marks(symbol, Point::new(slot.frame.mid_x(), slot.frame.mid_y()), cell);
                    draw_description_marks(canvas, &marks, DESCRIPTION_INK);
                    let mark = if symbol.drawing == omstr_model::symbology::DescriptionDrawingSource::Omstr { " *" } else { "" };
                    draw_left(canvas, fonts, &format!("{}{mark}", symbol.id), slot.label_origin, 2.6);
                    let name = symbol.names.get("ja").cloned().unwrap_or_else(|| format!("({})", symbol.english_name()));
                    draw_left(canvas, fonts, &name, slot.name_origin, 2.2);
                }
            });
        }
        document.finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DescriptionSymbolSlot {
    pub symbol: usize,
    pub page: usize,
    pub frame: Rect,
    pub label_origin: Point,
    pub name_origin: Point,
}

fn draw_left(surface: &mut dyn Surface, fonts: &FontLibrary, text: &str, origin: Point, size: f64) {
    let line = fonts.layout_line(text, description_face(false), size);
    let placement = AffineTransform::translation(origin.x, origin.y);
    for run in runs(&line.glyphs, line.size) {
        surface.text(&run, &placement, DESCRIPTION_INK);
    }
}
