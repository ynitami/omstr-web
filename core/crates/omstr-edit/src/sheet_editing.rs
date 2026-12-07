use omstr_model::course_splits::SplitRangeReference;
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::rects::rect_center;
use omstr_model::sheet::{ManualWindowFrame, PaperPoint, PrintSheet, SheetAngle, SheetID, SheetName, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetGeometry, SheetMeasure, SheetRotation, SheetSize, SheetWindowLayout, WindowSizing};
use omstr_model::sheet_title::SheetTitle;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_model::text::is_whitespace_or_newline;
use omstr_path::{AffineTransform, Point, Rect};

use crate::event_editing::new_id;
use crate::sheet_notices::SheetNoticeContext;

pub type SheetContext<'a> = SheetNoticeContext<'a>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SheetEditError {
    UnknownSheet,
    UnknownWindow,
    UnknownCourse,
    NoCourseChosen,
    ForkedCourse(String),
    EmptyName,
    DuplicateName(String),
    NoEnclosedSymbols,
}

impl SheetEditError {
    pub fn message(&self) -> String {
        match self {
            SheetEditError::UnknownSheet => "シートが見つかりません".to_string(),
            SheetEditError::UnknownWindow => "窓が見つかりません".to_string(),
            SheetEditError::UnknownCourse => "コースが見つかりません".to_string(),
            SheetEditError::NoCourseChosen => "画面の上のコースの欄でコースを選んでください".to_string(),
            SheetEditError::ForkedCourse(name) => format!("分岐のあるコース「{name}」は窓に入れられません"),
            SheetEditError::EmptyName => "シートの名前を入れてください".to_string(),
            SheetEditError::DuplicateName(name) => format!("「{name}」と同じ名前のファイルになるシートがあります"),
            SheetEditError::NoEnclosedSymbols => "コースの記号がありません".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowChange {
    pub reverted_to_fitted: bool,
}

pub(crate) fn sheet_index(event: &Event, id: &SheetID) -> Result<usize, SheetEditError> {
    event.sheets.iter().position(|sheet| &sheet.id == id).ok_or(SheetEditError::UnknownSheet)
}

pub(crate) fn window_index(event: &Event, window: &SheetWindowID, sheet: usize) -> Result<usize, SheetEditError> {
    event.sheets[sheet].windows.iter().position(|found| &found.id == window).ok_or(SheetEditError::UnknownWindow)
}

pub(crate) fn update_window(
    event: &mut Event,
    window: &SheetWindowID,
    sheet: &SheetID,
    change: impl FnOnce(&mut SheetWindow),
) -> Result<(), SheetEditError> {
    let s = sheet_index(event, sheet)?;
    let w = window_index(event, window, s)?;
    let mut updated = event.sheets[s].windows[w].clone();
    change(&mut updated);
    event.sheets[s].windows[w] = updated.normalized();
    Ok(())
}

pub fn layout_of<'a>(event: &Event, window: &SheetWindowID, sheet: &SheetID, context: &SheetContext<'a>) -> Result<SheetWindowLayout<'a>, SheetEditError> {
    layout_in(event, window, sheet, context.catalog)
}

pub fn layout_in<'a>(event: &Event, window: &SheetWindowID, sheet: &SheetID, catalog: &'a CourseSymbolCatalog) -> Result<SheetWindowLayout<'a>, SheetEditError> {
    let s = sheet_index(event, sheet)?;
    let w = window_index(event, window, s)?;
    event.window_layout(&event.sheets[s].windows[w], w + 1, event.sheets[s].paper, catalog).ok_or(SheetEditError::UnknownCourse)
}

fn window_course<'e>(event: &'e Event, id: Option<&CourseID>) -> Result<&'e Course, SheetEditError> {
    let id = id.ok_or(SheetEditError::NoCourseChosen)?;
    let course = event.course(id).ok_or(SheetEditError::UnknownCourse)?;
    if course.has_forking_elements() {
        return Err(SheetEditError::ForkedCourse(course.name.clone()));
    }
    Ok(course)
}

pub fn add_sheet(event: &mut Event, random_bytes: &mut impl FnMut() -> [u8; 16]) -> SheetID {
    let names: Vec<String> = event.sheets.iter().map(|sheet| sheet.name.clone()).collect();
    let sheet = PrintSheet::new(new_id(random_bytes), SheetName::first_free_default_name(&names));
    let id = sheet.id.clone();
    event.sheets.push(sheet);
    id
}

pub fn delete_sheet(event: &mut Event, id: &SheetID) -> Result<(), SheetEditError> {
    let index = sheet_index(event, id)?;
    event.sheets.remove(index);
    Ok(())
}

pub fn rename_sheet(event: &mut Event, id: &SheetID, name: &str) -> Result<(), SheetEditError> {
    let index = sheet_index(event, id)?;
    let trimmed = name.trim_matches(is_whitespace_or_newline);
    if trimmed.is_empty() {
        return Err(SheetEditError::EmptyName);
    }
    let key = SheetName::collision_key(trimmed);
    if let Some(other) = event.sheets.iter().find(|sheet| &sheet.id != id && SheetName::collision_key(&sheet.name) == key) {
        return Err(SheetEditError::DuplicateName(other.name.clone()));
    }
    event.sheets[index].name = trimmed.to_string();
    Ok(())
}

fn update_sheet(event: &mut Event, id: &SheetID, change: impl FnOnce(&mut PrintSheet)) -> Result<(), SheetEditError> {
    let index = sheet_index(event, id)?;
    change(&mut event.sheets[index]);
    Ok(())
}

pub fn set_paper(event: &mut Event, paper: SheetPaper, id: &SheetID) -> Result<(), SheetEditError> {
    update_sheet(event, id, |sheet| sheet.paper = paper)
}

pub fn set_draws_title(event: &mut Event, draws: bool, id: &SheetID) -> Result<(), SheetEditError> {
    update_sheet(event, id, |sheet| sheet.draws_title = draws)
}

pub fn set_draws_cut_lines(event: &mut Event, draws: bool, id: &SheetID) -> Result<(), SheetEditError> {
    update_sheet(event, id, |sheet| sheet.draws_cut_lines = draws)
}

pub fn move_title(event: &mut Event, id: &SheetID, position: PaperPoint) -> Result<(), SheetEditError> {
    update_sheet(event, id, |sheet| sheet.title_position = Some(position))
}

pub struct NewWindow<'r> {
    pub course: Option<&'r CourseID>,
    pub range: Option<&'r SplitRangeReference>,
    pub at: Option<PaperPoint>,
}

pub fn add_window(
    event: &mut Event,
    sheet: &SheetID,
    request: NewWindow,
    context: &SheetContext,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<SheetWindowID, SheetEditError> {
    let s = sheet_index(event, sheet)?;
    let course = window_course(event, request.course)?;
    let mut window = SheetWindow::new(new_id(random_bytes), course.id.clone(), WindowShape::Circle, PaperPoint { x: 0.0, y: 0.0 });
    window.range = request.range.filter(|reference| course.points_at_a_split_range(reference)).cloned();
    if course.course_controls().is_empty() || enclosure(event, &window, &event.sheets[s], context).is_none() {
        window.manual_frame = Some(empty_course_frame(empty_window_center(event, course)));
    }
    window.paper_center = request.at.unwrap_or_else(|| free_position(event, &window, &event.sheets[s], context));
    let id = window.id.clone();
    event.sheets[s].windows.push(window);
    Ok(id)
}

fn empty_course_frame(center: Point) -> ManualWindowFrame {
    ManualWindowFrame {
        map_center: center.into(),
        width: SheetMeasure::EMPTY_COURSE_DIAMETER,
        height: SheetMeasure::EMPTY_COURSE_DIAMETER,
    }
}

fn enclosure(event: &Event, window: &SheetWindow, sheet: &PrintSheet, context: &SheetContext) -> Option<SheetSize> {
    event.window_layout(window, sheet.windows.len() + 1, sheet.paper, context.catalog)?.fitted_size
}

pub fn empty_window_center(event: &Event, course: &Course) -> Point {
    event.print_page(course).and_then(|page| page.printed_area).map_or(Point::new(0.0, 0.0), |area| rect_center(&area))
}

fn paper_middle(paper: SheetPaper) -> PaperPoint {
    let (width, height) = paper.millimetres();
    PaperPoint { x: width / 2.0, y: height / 2.0 }
}

pub const FREE_POSITION_STEP: f64 = 2.0;

pub fn free_position(event: &Event, window: &SheetWindow, sheet: &PrintSheet, context: &SheetContext) -> PaperPoint {
    let mut candidate = sheet.clone();
    candidate.windows.push(window.clone());
    let Some(layout) = event.window_layout(window, candidate.windows.len(), sheet.paper, context.catalog) else {
        return paper_middle(sheet.paper);
    };
    let outlines = layout.occupied_outlines(sheet.draws_title, sheet.draws_cut_lines);
    let Some(bounding) = outlines.iter().map(|outline| outline.bounds()).fold(None, |found: Option<Rect>, next| {
        Some(found.map_or(next, |rect| rect.union(&next)))
    }) else {
        return paper_middle(sheet.paper);
    };
    let center = layout.paper_center();
    let from_box_to_center = Point::new(center.x - bounding.min_x(), center.y - bounding.min_y());
    let clearance = SheetGeometry::new(sheet.paper).clearance_rect();
    let others: Vec<_> = event
        .window_layouts(sheet, context.catalog)
        .iter()
        .flat_map(|other| other.occupied_outlines(sheet.draws_title, sheet.draws_cut_lines))
        .collect();
    let title = sheet.draws_title.then(|| SheetTitle::layout(event, &candidate, context.library, context.measures).bounds);
    let mut y = clearance.min_y();
    while y + bounding.height <= clearance.max_y() {
        let mut x = clearance.min_x();
        while x + bounding.width <= clearance.max_x() {
            let (dx, dy) = (x - bounding.min_x(), y - bounding.min_y());
            let clear = outlines.iter().map(|outline| outline.offset(dx, dy)).all(|placed| {
                !others.iter().any(|other| other.overlaps(&placed)) && !title.is_some_and(|rect| placed.overlaps_rect(rect))
            });
            if clear {
                return PaperPoint { x: x + from_box_to_center.x, y: y + from_box_to_center.y };
            }
            x += FREE_POSITION_STEP;
        }
        y += FREE_POSITION_STEP;
    }
    paper_middle(sheet.paper)
}

pub fn delete_window(event: &mut Event, window: &SheetWindowID, sheet: &SheetID) -> Result<(), SheetEditError> {
    let s = sheet_index(event, sheet)?;
    let w = window_index(event, window, s)?;
    event.sheets[s].windows.remove(w);
    Ok(())
}

pub fn move_window(event: &mut Event, window: &SheetWindowID, sheet: &SheetID, position: PaperPoint) -> Result<(), SheetEditError> {
    update_window(event, window, sheet, |found| found.paper_center = position)
}

pub fn rotate_window(event: &mut Event, window: &SheetWindowID, sheet: &SheetID, degrees: f64) -> Result<(), SheetEditError> {
    update_window(event, window, sheet, |found| found.rotation_degrees = SheetAngle::normalized(degrees))
}

pub fn set_shape(
    event: &mut Event,
    shape: WindowShape,
    window: &SheetWindowID,
    sheet: &SheetID,
    context: &SheetContext,
) -> Result<WindowChange, SheetEditError> {
    let mut reverted = false;
    update_window(event, window, sheet, |found| {
        if found.shape != shape {
            found.shape = shape;
            reverted = found.manual_frame.is_some();
            found.manual_frame = None;
        }
    })?;
    finish_window_change(event, window, sheet, reverted, context)
}

pub fn set_course(
    event: &mut Event,
    course: &CourseID,
    window: &SheetWindowID,
    sheet: &SheetID,
    context: &SheetContext,
) -> Result<WindowChange, SheetEditError> {
    let chosen = window_course(event, Some(course))?.id.clone();
    let mut reverted = false;
    update_window(event, window, sheet, |found| {
        if found.course != chosen {
            found.course = chosen;
            found.range = None;
            reverted = found.manual_frame.is_some();
            found.manual_frame = None;
        }
    })?;
    finish_window_change(event, window, sheet, reverted, context)
}

pub(crate) fn finish_window_change(
    event: &mut Event,
    window: &SheetWindowID,
    sheet: &SheetID,
    reverted: bool,
    context: &SheetContext,
) -> Result<WindowChange, SheetEditError> {
    keep_manual_without_symbols(event, window, sheet, context)?;
    let fitted = layout_of(event, window, sheet, context)?.sizing() == WindowSizing::Fitted;
    Ok(WindowChange { reverted_to_fitted: reverted && fitted })
}

fn keep_manual_without_symbols(event: &mut Event, window: &SheetWindowID, sheet: &SheetID, context: &SheetContext) -> Result<(), SheetEditError> {
    let current = layout_of(event, window, sheet, context)?;
    if current.sizing() != WindowSizing::Fitted || current.fitted_size.is_some() {
        return Ok(());
    }
    let center = empty_window_center(event, &current.course);
    update_window(event, window, sheet, |found| found.manual_frame = Some(empty_course_frame(center)))
}

pub fn set_sizing(
    event: &mut Event,
    sizing: WindowSizing,
    window: &SheetWindowID,
    sheet: &SheetID,
    context: &SheetContext,
) -> Result<(), SheetEditError> {
    let current = layout_of(event, window, sheet, context)?;
    match sizing {
        WindowSizing::Fitted => {
            if current.fitted_size.is_none() {
                return Err(SheetEditError::NoEnclosedSymbols);
            }
            update_window(event, window, sheet, |found| found.manual_frame = None)
        }
        WindowSizing::Manual => {
            if current.sizing() != WindowSizing::Fitted {
                return Ok(());
            }
            let frame = ManualWindowFrame { map_center: current.map_center, width: current.size.width, height: current.size.height };
            update_window(event, window, sheet, |found| found.manual_frame = Some(frame))
        }
    }
}

pub fn resize_window(
    event: &mut Event,
    window: &SheetWindowID,
    sheet: &SheetID,
    size: SheetSize,
    context: &SheetContext,
) -> Result<(), SheetEditError> {
    resize_window_in(event, window, sheet, size, context.catalog)
}

pub fn resize_window_in(event: &mut Event, window: &SheetWindowID, sheet: &SheetID, size: SheetSize, catalog: &CourseSymbolCatalog) -> Result<(), SheetEditError> {
    let current = layout_in(event, window, sheet, catalog)?;
    let Some(frame) = current.window.manual_frame else {
        return Ok(());
    };
    let minimum = minimum_manual_size(&current);
    let width = size.width.max(minimum.width);
    let height = if current.window.shape == WindowShape::Circle { width } else { size.height.max(minimum.height) };
    update_window(event, window, sheet, |found| found.manual_frame = Some(ManualWindowFrame { map_center: frame.map_center, width, height }))
}

pub fn move_map_center(
    event: &mut Event,
    window: &SheetWindowID,
    sheet: &SheetID,
    center: MapPoint,
    context: &SheetContext,
) -> Result<(), SheetEditError> {
    move_map_center_in(event, window, sheet, center, context.catalog)
}

pub fn move_map_center_in(event: &mut Event, window: &SheetWindowID, sheet: &SheetID, center: MapPoint, catalog: &CourseSymbolCatalog) -> Result<(), SheetEditError> {
    let current = layout_in(event, window, sheet, catalog)?;
    let Some(frame) = current.window.manual_frame else {
        return Ok(());
    };
    let clamped = clamped_map_center(&current, center);
    update_window(event, window, sheet, |found| found.manual_frame = Some(ManualWindowFrame { map_center: clamped, ..frame }))
}

pub fn move_window_in_order(event: &mut Event, sheet: &SheetID, source: usize, destination: isize) -> Result<(), SheetEditError> {
    let s = sheet_index(event, sheet)?;
    let windows = &mut event.sheets[s].windows;
    if source >= windows.len() {
        return Err(SheetEditError::UnknownWindow);
    }
    let last = windows.len() as isize - 1;
    let target = destination.clamp(0, last) as usize;
    let window = windows.remove(source);
    windows.insert(target, window);
    Ok(())
}

pub fn sheets_with_windows<'e>(event: &'e Event, course: &CourseID) -> Vec<&'e PrintSheet> {
    event.sheets.iter().filter(|sheet| sheet.windows.iter().any(|window| &window.course == course)).collect()
}

pub fn minimum_manual_size(layout: &SheetWindowLayout) -> SheetSize {
    let Some(fitted) = layout.fitted_size else {
        return SheetSize::new(1.0, 1.0);
    };
    let offset = layout.enclosure_offset;
    match layout.window.shape {
        WindowShape::Rectangle => SheetSize::new(fitted.width + 2.0 * offset.x.abs(), fitted.height + 2.0 * offset.y.abs()),
        WindowShape::Circle => {
            let diameter = fitted.width + 2.0 * offset.x.hypot(offset.y);
            SheetSize::new(diameter, diameter)
        }
    }
}

pub fn paper_per_map(layout: &SheetWindowLayout) -> f64 {
    layout.paper_from_rotated_map.a.hypot(layout.paper_from_rotated_map.b)
}

pub fn paper_offset(layout: &SheetWindowLayout, point: Point) -> Point {
    let p = layout.paper_from_map.apply(point);
    let c = layout.paper_from_map.apply(layout.map_center.point());
    Point::new(p.x - c.x, -(p.y - c.y))
}

pub fn clamped_map_center(layout: &SheetWindowLayout, proposed: MapPoint) -> MapPoint {
    let Some(fitted) = layout.fitted_size else {
        return proposed;
    };
    let k = paper_per_map(layout);
    let radians = SheetRotation::math_radians(layout.window.rotation_degrees);
    let unrotate = AffineTransform::rotation(-radians);
    let rotate = AffineTransform::rotation(radians);
    let local = unrotate.apply(Point::new(layout.enclosure_offset.x / k, -layout.enclosure_offset.y / k));
    let enclosure = Point::new(layout.map_center.x + local.x, layout.map_center.y + local.y);
    let toward = rotate.apply(Point::new(enclosure.x - proposed.x, enclosure.y - proposed.y));
    let (mut vx, mut vy) = (toward.x * k, toward.y * k);
    match layout.window.shape {
        WindowShape::Rectangle => {
            let rx = ((layout.size.width - fitted.width) / 2.0).max(0.0);
            let ry = ((layout.size.height - fitted.height) / 2.0).max(0.0);
            vx = vx.max(-rx).min(rx);
            vy = vy.max(-ry).min(ry);
        }
        WindowShape::Circle => {
            let reach = ((layout.size.width - fitted.width) / 2.0).max(0.0);
            let length = vx.hypot(vy);
            if length > reach {
                vx = vx * reach / length;
                vy = vy * reach / length;
            }
        }
    }
    let back = unrotate.apply(Point::new(vx / k, vy / k));
    MapPoint::new(enclosure.x - back.x, enclosure.y - back.y)
}
