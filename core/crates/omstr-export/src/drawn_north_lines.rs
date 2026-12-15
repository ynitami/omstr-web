use std::f64::consts::PI;

use omstr_model::event::{Course, Event};
use omstr_model::geodesy::GeographicCoordinate;
use omstr_model::north_line_omission::DrawnNorthLineRules;
use omstr_model::north_lines::{DrawnNorthLineExtent, NorthAngleReference, PurpleSide};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{LineCap, LineJoin, Path, Point, Rect};

use crate::mark::{Blend, Mark, MarkShape, PaintColor, StrokeMark};
use crate::mask_painting::MaskPainting;

#[derive(Clone, Debug, PartialEq)]
pub struct DrawnNorthLinePainting {
    pub lines: Path,
    pub clip: Option<Path>,
    pub width: f64,
    pub color: PaintColor,
    pub purple_side: PurpleSide,
}

impl DrawnNorthLinePainting {
    pub fn make(event: &Event, course: &Course, frame: Rect, mask: Option<&MaskPainting>, underlays_have_north_lines: bool) -> Option<DrawnNorthLinePainting> {
        let settings = &event.drawn_north_lines;
        let whitens = mask.is_some_and(MaskPainting::hides);
        if !DrawnNorthLineRules::appear(event, course, whitens, underlays_have_north_lines) {
            return None;
        }
        let clip = if settings.extent == DrawnNorthLineExtent::WholeMap { None } else { mask.map(|mask| mask.white.clone()) };
        let catalog = CourseSymbolCatalog::isom2017_2();
        let spacing = settings.spacing.map_millimetres(event.map_scale, course.print_scale, course.symbol_size_percent, catalog);
        if !(spacing > 0.0) {
            return None;
        }
        let direction = north_direction(event, frame)?;
        let width = settings.line_width.map_millimetres(event.map_scale, course.print_scale, course.symbol_size_percent, catalog);
        Some(DrawnNorthLinePainting {
            lines: parallel_lines(direction, spacing, frame),
            clip,
            width,
            color: PaintColor::opaque(settings.color.red, settings.color.green, settings.color.blue),
            purple_side: settings.purple_side,
        })
    }

    pub fn unclipped(&self) -> DrawnNorthLinePainting {
        DrawnNorthLinePainting { clip: None, ..self.clone() }
    }

    pub fn mark(&self) -> Mark {
        Mark {
            shape: MarkShape::Stroke(StrokeMark {
                path: self.lines.clone(),
                width: self.width,
                dash: Vec::new(),
                cap: LineCap::Butt,
                join: LineJoin::Miter,
                miter_limit: StrokeMark::CORE_GRAPHICS_MITER_LIMIT,
                clip: self.clip.clone(),
            }),
            color: self.color,
            blend: Blend::Normal,
        }
    }
}

pub fn north_direction(event: &Event, frame: Rect) -> Option<f64> {
    let settings = &event.drawn_north_lines;
    let mut radians = -settings.angle_degrees * PI / 180.0;
    if settings.angle_reference == NorthAngleReference::TrueNorth {
        radians += map_up_azimuth(event, Point::new(frame.mid_x(), frame.mid_y()))?;
    }
    Some(PI / 2.0 + radians)
}

pub fn map_up_azimuth(event: &Event, point: Point) -> Option<f64> {
    let georeferencer = event.georeferencer().ok()?;
    Some(azimuth_between(georeferencer.geographic(point), georeferencer.geographic(Point::new(point.x, point.y + 10.0))))
}

pub fn azimuth_between(here: GeographicCoordinate, above: GeographicCoordinate) -> f64 {
    let north = (above.latitude - here.latitude) * PI / 180.0;
    let east = (above.longitude - here.longitude) * PI / 180.0 * (here.latitude * PI / 180.0).cos();
    east.atan2(north)
}

pub fn parallel_lines(direction: f64, spacing: f64, frame: Rect) -> Path {
    let along = Point::new(direction.cos(), direction.sin());
    let across = Point::new(along.y, -along.x);
    let corners = [
        Point::new(frame.min_x(), frame.min_y()),
        Point::new(frame.max_x(), frame.min_y()),
        Point::new(frame.min_x(), frame.max_y()),
        Point::new(frame.max_x(), frame.max_y()),
    ];
    let offsets = corners.map(|corner| corner.x * across.x + corner.y * across.y);
    let reach = corners.map(|corner| corner.x * along.x + corner.y * along.y);
    let (lowest_offset, highest_offset) = (minimum(&offsets), maximum(&offsets));
    let (nearest, farthest) = (minimum(&reach), maximum(&reach));
    let mut path = Path::new();
    let mut k = (lowest_offset / spacing).ceil();
    while k * spacing <= highest_offset {
        let base = Point::new(across.x * k * spacing, across.y * k * spacing);
        path.move_to(Point::new(base.x + along.x * nearest, base.y + along.y * nearest));
        path.line_to(Point::new(base.x + along.x * farthest, base.y + along.y * farthest));
        k += 1.0;
    }
    path
}

fn minimum(values: &[f64; 4]) -> f64 {
    values.iter().copied().fold(f64::INFINITY, f64::min)
}

fn maximum(values: &[f64; 4]) -> f64 {
    values.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}
