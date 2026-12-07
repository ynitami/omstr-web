use omstr_model::event::Event;
use omstr_model::sheet::{PaperPoint, SheetAngle, SheetID, SheetWindowID};
use omstr_model::sheet_layout::{SheetWindowLayout, WindowOutline};
use omstr_model::sheet_title::SheetTitle;
use omstr_path::Point;

use crate::sheet_editing::SheetContext;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaperPressTarget {
    NorthDial(SheetWindowID),
    Title,
    Window(SheetWindowID),
    Paper,
}

pub struct SheetDial;

impl SheetDial {
    pub const GAP: f64 = 1.5;

    fn direction(clockwise_degrees: f64) -> Point {
        let radians = clockwise_degrees * std::f64::consts::PI / 180.0;
        Point::new(radians.sin(), -radians.cos())
    }

    fn reach(outline: &WindowOutline, direction: Point) -> f64 {
        match *outline {
            WindowOutline::Circle { radius, .. } => radius,
            WindowOutline::Rectangle(rect) => {
                let x = if direction.x.abs() < 1e-12 { f64::INFINITY } else { rect.width / 2.0 / direction.x.abs() };
                let y = if direction.y.abs() < 1e-12 { f64::INFINITY } else { rect.height / 2.0 / direction.y.abs() };
                x.min(y)
            }
        }
    }

    pub fn center(layout: &SheetWindowLayout, draws_cut_lines: bool, radius: f64) -> Point {
        SheetDial::center_at(layout, draws_cut_lines, radius, layout.window.rotation_degrees)
    }

    pub fn center_at(layout: &SheetWindowLayout, draws_cut_lines: bool, radius: f64, degrees: f64) -> Point {
        let direction = SheetDial::direction(degrees);
        let distance = SheetDial::reach(&layout.outer_outline(draws_cut_lines), direction) + SheetDial::GAP + radius;
        let center = layout.paper_center();
        Point::new(center.x + direction.x * distance, center.y + direction.y * distance)
    }

    pub fn degrees(center: Point, point: Point, step: f64) -> f64 {
        let raw = (point.x - center.x).atan2(center.y - point.y) * 180.0 / std::f64::consts::PI;
        SheetAngle::normalized((raw / step).round() * step)
    }
}

pub struct DialSize {
    pub radius: f64,
    pub reach: f64,
}

pub fn paper_target(
    event: &Event,
    point: PaperPoint,
    sheet: &SheetID,
    selected_window: Option<&SheetWindowID>,
    dial: DialSize,
    context: &SheetContext,
) -> PaperPressTarget {
    let Some(sheet) = event.sheet(sheet) else {
        return PaperPressTarget::Paper;
    };
    let p = Point::new(point.x, point.y);
    let layouts = event.window_layouts(sheet, context.catalog);
    if let Some(selected) = selected_window {
        if let Some(layout) = layouts.iter().find(|layout| &layout.window.id == selected) {
            let center = SheetDial::center(layout, sheet.draws_cut_lines, dial.radius);
            if (p.x - center.x).hypot(p.y - center.y) <= dial.reach {
                return PaperPressTarget::NorthDial(selected.clone());
            }
        }
    }
    if sheet.draws_title && SheetTitle::layout(event, sheet, context.library, context.measures).bounds.contains(p) {
        return PaperPressTarget::Title;
    }
    for layout in layouts.iter().rev() {
        if layout.occupied_outlines(sheet.draws_title, false).iter().any(|outline| outline.contains(p)) {
            return PaperPressTarget::Window(layout.window.id.clone());
        }
    }
    PaperPressTarget::Paper
}
