use omstr_model::control_description::DescriptionPlacement;
use omstr_model::event::Event;
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{SheetID, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetSize, SheetWindowLayout, WindowOutline};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{AffineTransform, Point, Rect};

use super::pages::{CanvasPick, PageRequest, SidebarPage};
use super::DocumentState;
use crate::description_editing::place_descriptions;
use crate::event_editing::set_print_area;
use crate::map_press::{Gesture, MapWindowHit, PageMessage, PrintAreaHit, PICK_TOLERANCE_POINTS};
use crate::press_rules::{PressTarget, Stage};
use crate::print_area_handles::moved;
use crate::sheet_editing::{layout_in, move_map_center_in, resize_window_in};
use crate::tool::Tool;

pub const MAP_WINDOW_HANDLE_POINTS: f64 = 14.0;
pub const PRINT_HANDLE_RADIUS_POINTS: f64 = 10.0;
pub const MINIMUM_PRINT_AREA_MILLIMETRES: f64 = 10.0;
pub const DESCRIPTION_MARGIN: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DescriptionCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Free,
}

impl DescriptionCorner {
    pub const CORNERS: [DescriptionCorner; 4] = [DescriptionCorner::TopLeft, DescriptionCorner::TopRight, DescriptionCorner::BottomLeft, DescriptionCorner::BottomRight];

    pub fn title(self) -> &'static str {
        match self {
            DescriptionCorner::TopLeft => "左上",
            DescriptionCorner::TopRight => "右上",
            DescriptionCorner::BottomLeft => "左下",
            DescriptionCorner::BottomRight => "右下",
            DescriptionCorner::Free => "自由",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DescriptionPage {
    pub paper_size: SheetSize,
    pub canonical_to_paper: AffineTransform,
    pub table_size: SheetSize,
}

fn catalog() -> &'static CourseSymbolCatalog {
    CourseSymbolCatalog::isom2017_2()
}

fn inverted(t: &AffineTransform) -> AffineTransform {
    let determinant = t.a * t.d - t.b * t.c;
    let a = t.d / determinant;
    let b = -t.b / determinant;
    let c = -t.c / determinant;
    let d = t.a / determinant;
    AffineTransform { a, b, c, d, tx: -(a * t.tx + c * t.ty), ty: -(b * t.tx + d * t.ty) }
}

pub fn paper_point(map: MapPoint, layout: &SheetWindowLayout) -> Point {
    let pdf = layout.paper_from_map.apply(Point::new(map.x, map.y));
    Point::new(pdf.x, layout.paper_size.height - pdf.y)
}

pub fn map_point(paper: Point, layout: &SheetWindowLayout) -> MapPoint {
    let flipped = Point::new(paper.x, layout.paper_size.height - paper.y);
    let map = inverted(&layout.paper_from_map).apply(flipped);
    MapPoint::new(map.x, map.y)
}

pub fn paper_per_map_of(layout: &SheetWindowLayout) -> f64 {
    layout.paper_from_map.a.hypot(layout.paper_from_map.b)
}

pub fn symbol_outline(layout: &SheetWindowLayout) -> Option<WindowOutline> {
    let fitted = layout.fitted_size?;
    let center = layout.paper_center();
    let x = center.x + layout.enclosure_offset.x;
    let y = center.y + layout.enclosure_offset.y;
    Some(WindowOutline::Rectangle(Rect::new(x - fitted.width / 2.0, y - fitted.height / 2.0, fitted.width, fitted.height)))
}

pub fn edge_handles(layout: &SheetWindowLayout) -> Vec<(Point, bool)> {
    let outline = layout.outline();
    let rect = outline.bounds();
    match outline {
        WindowOutline::Circle { .. } => vec![(Point::new(rect.max_x(), rect.mid_y()), true)],
        WindowOutline::Rectangle(_) => vec![
            (Point::new(rect.min_x(), rect.mid_y()), true),
            (Point::new(rect.max_x(), rect.mid_y()), true),
            (Point::new(rect.mid_x(), rect.min_y()), false),
            (Point::new(rect.mid_x(), rect.max_y()), false),
        ],
    }
}

pub fn edited_print_area(hit: PrintAreaHit, area: &MapRect, start: MapPoint, point: MapPoint) -> MapRect {
    match hit {
        PrintAreaHit::Inside => moved(area, point.x - start.x, point.y - start.y),
        PrintAreaHit::Handle(handle) => handle.resized(area, point, MINIMUM_PRINT_AREA_MILLIMETRES),
    }
}

pub(super) struct MapWindowMark {
    pub(super) sheet: SheetID,
    pub(super) layout: SheetWindowLayout<'static>,
    pub(super) selected: bool,
}

impl DocumentState {
    pub fn shows_map_windows(&self) -> bool {
        self.stage == Stage::Output && !self.is_paper() && self.course_id.is_some()
    }

    pub fn has_windows_of_course(&self) -> bool {
        let Some(course) = self.course_id.as_ref() else { return false };
        self.event.sheets.iter().any(|sheet| sheet.windows.iter().any(|window| &window.course == course))
    }

    pub(super) fn map_window_marks(&self) -> Vec<MapWindowMark> {
        let Some(course) = self.course_id.as_ref().filter(|_| self.shows_map_windows()) else { return Vec::new() };
        self.event
            .sheets
            .iter()
            .flat_map(|sheet| {
                self.event.window_layouts(sheet, catalog()).into_iter().filter(|layout| &layout.window.course == course).map(|layout| MapWindowMark {
                    sheet: sheet.id.clone(),
                    selected: Some(&sheet.id) == self.open_sheet_id.as_ref() && Some(&layout.window.id) == self.selected_window.as_ref(),
                    layout,
                })
            })
            .collect()
    }

    pub fn map_window_handle_hit(&self, point: MapPoint, tolerance: f64) -> Option<(MapWindowHit, PressTarget)> {
        if self.tool != Tool::Select {
            return None;
        }
        let mark = self.map_window_marks().into_iter().find(|mark| mark.selected)?;
        mark.layout.window.manual_frame?;
        let reach = tolerance * MAP_WINDOW_HANDLE_POINTS / PICK_TOLERANCE_POINTS;
        let hit = MapWindowHit::new(mark.sheet.clone(), mark.layout.window.id.clone());
        if point.distance(&mark.layout.map_center) <= reach {
            return Some((hit, PressTarget::WindowCenter));
        }
        for (handle, horizontal) in edge_handles(&mark.layout) {
            if point.distance(&map_point(handle, &mark.layout)) <= reach {
                return Some((MapWindowHit { horizontal_edge: Some(horizontal), ..hit }, PressTarget::WindowEdge));
            }
        }
        None
    }

    pub fn map_window_line_hit(&self, point: MapPoint, tolerance: f64) -> Option<MapWindowHit> {
        if self.tool != Tool::Select {
            return None;
        }
        let marks = self.map_window_marks();
        let (selected, others): (Vec<MapWindowMark>, Vec<MapWindowMark>) = marks.into_iter().partition(|mark| mark.selected);
        selected
            .into_iter()
            .chain(others)
            .find(|mark| mark.layout.outline().distance(paper_point(point, &mark.layout)) <= tolerance * paper_per_map_of(&mark.layout))
            .map(|mark| MapWindowHit::new(mark.sheet, mark.layout.window.id.clone()))
    }

    pub fn select_window_on_map(&mut self, hit: &MapWindowHit, page: Option<SidebarPage>) -> Option<PageRequest> {
        self.set_selection(None);
        self.set_card(None);
        self.selected_custom_object = None;
        let opened = self.show_canvas(CanvasPick::Window, page);
        let now = if opened.is_some() { Some(SidebarPage::Sheets) } else { page };
        let selected = self.select_window(Some(&hit.window), Some(&hit.sheet), now.unwrap_or(SidebarPage::Sheets));
        opened.or(selected)
    }

    pub fn start_map_window_drag(&mut self, hit: &MapWindowHit, target: PressTarget, point: MapPoint) -> Gesture {
        let Ok(layout) = layout_in(&self.event, &hit.window, &hit.sheet, catalog()) else { return Gesture::Pan };
        self.begin_preview();
        if target == PressTarget::WindowEdge {
            return Gesture::WindowEdge { sheet: hit.sheet.clone(), window: hit.window.clone(), horizontal: hit.horizontal_edge.unwrap_or(true) };
        }
        Gesture::WindowCenter { sheet: hit.sheet.clone(), window: hit.window.clone(), start: point, center: layout.map_center }
    }

    pub(super) fn dragged_map_window_center(&self, sheet: &SheetID, window: &SheetWindowID, start: MapPoint, center: MapPoint, point: MapPoint) -> Option<Event> {
        let mut edited = self.event.clone();
        let moved = MapPoint::new(center.x + point.x - start.x, center.y + point.y - start.y);
        move_map_center_in(&mut edited, window, sheet, moved, catalog()).ok()?;
        Some(edited)
    }

    pub(super) fn dragged_map_window_edge(&self, sheet: &SheetID, window: &SheetWindowID, horizontal: bool, point: MapPoint) -> Option<Event> {
        let found = self.event.sheet(sheet)?.window(window)?;
        let frame = found.manual_frame?;
        let layout = layout_in(&self.event, window, sheet, catalog()).ok()?;
        let paper = paper_point(point, &layout);
        let center = layout.paper_center();
        let size = match found.shape {
            WindowShape::Circle => {
                let diameter = (paper.x - center.x).hypot(paper.y - center.y) * 2.0;
                SheetSize::new(diameter, diameter)
            }
            WindowShape::Rectangle => {
                let width = if horizontal { (paper.x - center.x).abs() * 2.0 } else { frame.width };
                let height = if horizontal { frame.height } else { (paper.y - center.y).abs() * 2.0 };
                SheetSize::new(width, height)
            }
        };
        let mut edited = self.event.clone();
        let _ = resize_window_in(&mut edited, window, sheet, size, catalog());
        Some(edited)
    }

    pub fn editable_print_area(&self, printed_area: Option<MapRect>) -> Option<MapRect> {
        if self.stage != Stage::Output || self.course().is_none() {
            return None;
        }
        printed_area
    }

    pub fn print_area_hit(&self, point: MapPoint, tolerance: f64, printed_area: Option<MapRect>) -> Option<PrintAreaHit> {
        if self.tool != Tool::PrintArea || self.is_drawing() {
            return None;
        }
        let area = self.editable_print_area(printed_area)?;
        let handle_radius = tolerance * (PRINT_HANDLE_RADIUS_POINTS / PICK_TOLERANCE_POINTS);
        let hit = PrintAreaHit::hit(point, &area, handle_radius, tolerance)?;
        if hit == PrintAreaHit::Inside && self.course().is_some_and(|course| course.print_area.is_none()) {
            return None;
        }
        Some(hit)
    }

    pub fn hits_description_table(&self, point: MapPoint, table_area: Option<MapRect>) -> bool {
        if !(self.tool == Tool::Select || self.tool == Tool::DescriptionTable) || self.is_drawing() || self.stage != Stage::Output {
            return false;
        }
        let Some(area) = table_area else { return false };
        Rect::new(area.min_x, area.min_y, area.max_x - area.min_x, area.max_y - area.min_y).contains(Point::new(point.x, point.y))
    }

    pub fn start_print_area_edit(&mut self, hit: PrintAreaHit, point: MapPoint, area: Option<MapRect>) -> Gesture {
        let Some(area) = area else { return Gesture::Pan };
        self.set_card(None);
        self.begin_preview();
        Gesture::PrintAreaEdit { hit, area, start: point, base: self.event.clone() }
    }

    pub fn start_description_move(&mut self, point: MapPoint) -> Gesture {
        if self.course_id.is_none() || self.course().is_none_or(|course| course.description_placement.is_none()) {
            return Gesture::Pan;
        }
        self.set_card(None);
        self.begin_preview();
        Gesture::DescriptionMove { start: point, base: self.event.clone() }
    }

    pub(super) fn previewed_print_area(&self, area: MapRect, base: &Event) -> Option<Event> {
        let id = self.course_id.as_ref()?;
        let mut edited = base.clone();
        set_print_area(&mut edited, Some(area), id).ok()?;
        Some(edited)
    }

    pub(super) fn previewed_descriptions(&self, dx: f64, dy: f64, base: &Event) -> Option<Event> {
        let id = self.course_id.as_ref()?;
        let mut placement = base.course(id)?.description_placement?;
        placement.top_left = MapPoint::new(placement.top_left.x + dx, placement.top_left.y + dy);
        let mut edited = base.clone();
        place_descriptions(&mut edited, Some(placement), id).ok()?;
        Some(edited)
    }

    pub fn place_description_table(&mut self, corner: Option<DescriptionCorner>, cell: f64, page: Option<&DescriptionPage>) {
        let Some(course) = self.course_id.clone() else { return };
        let Some(corner) = corner else {
            self.perform("定義表を地図から外す", |event, _| place_descriptions(event, None, &course));
            return;
        };
        let Some(top_left) = self.description_top_left(corner, page) else {
            self.message = Some(PageMessage::Failure("印刷範囲が決まらないので、定義表を貼る場所を決められません".to_string()));
            return;
        };
        let placement = DescriptionPlacement { top_left, cell_size: cell };
        self.perform("定義表を地図に貼る", |event, _| place_descriptions(event, Some(placement), &course));
    }

    pub fn description_top_left(&self, corner: DescriptionCorner, page: Option<&DescriptionPage>) -> Option<MapPoint> {
        if corner == DescriptionCorner::Free {
            return self.course()?.description_placement.map(|placement| placement.top_left);
        }
        let page = page?;
        let left = matches!(corner, DescriptionCorner::TopLeft | DescriptionCorner::BottomLeft);
        let top = matches!(corner, DescriptionCorner::TopLeft | DescriptionCorner::TopRight);
        let x = if left { DESCRIPTION_MARGIN } else { page.paper_size.width - DESCRIPTION_MARGIN - page.table_size.width };
        let y = if top { page.paper_size.height - DESCRIPTION_MARGIN } else { DESCRIPTION_MARGIN + page.table_size.height };
        let canonical = inverted(&page.canonical_to_paper).apply(Point::new(x, y));
        Some(MapPoint::new(canonical.x, canonical.y))
    }

    pub fn placed_description_corner(&self, page_of_cell: impl Fn(f64) -> Option<DescriptionPage>) -> Option<DescriptionCorner> {
        let placement = self.course()?.description_placement?;
        let page = page_of_cell(placement.cell_size);
        let found = DescriptionCorner::CORNERS
            .into_iter()
            .find(|corner| self.description_top_left(*corner, page.as_ref()).is_some_and(|top_left| top_left.distance(&placement.top_left) < 0.01));
        Some(found.unwrap_or(DescriptionCorner::Free))
    }
}
