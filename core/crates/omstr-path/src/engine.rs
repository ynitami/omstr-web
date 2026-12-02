use crate::geometry::Point;
use crate::ops::FillRule;
use crate::stroke::{LineCap, LineJoin, StrokeError, StrokeStyle};
use i_overlay::core::fill_rule::FillRule as EngineFill;
use i_overlay::core::overlay::ShapeType;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::clip::FloatClip;
use i_overlay::float::overlay::FloatOverlay;
use i_overlay::i_float::adapter::FloatPointAdapter;
use i_overlay::i_float::float::rect::FloatRect;
use i_overlay::mesh::float::stroke::offset::StrokeOffset;
use i_overlay::mesh::float::style::{LineCap as EngineCap, LineJoin as EngineJoin, StrokeStyle as EngineStroke};
use i_overlay::mesh::math::MathMode;
use i_overlay::string::clip::ClipRule;

pub(crate) type Ring = Vec<Point>;
pub(crate) type Shape = Vec<Ring>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    Normalize,
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineKeep {
    Inside,
    Outside,
}

type Contour = Vec<[f64; 2]>;

pub(crate) const FIXED_GRID_EXTENT: f64 = 4096.0;

fn grid(contours: &[&[Contour]]) -> FloatPointAdapter<[f64; 2], i32> {
    let points = || contours.iter().flat_map(|set| set.iter()).flatten();
    if points().all(|p| p[0].abs() <= FIXED_GRID_EXTENT && p[1].abs() <= FIXED_GRID_EXTENT) {
        let fixed = FloatRect::new(-FIXED_GRID_EXTENT, FIXED_GRID_EXTENT, -FIXED_GRID_EXTENT, FIXED_GRID_EXTENT)
            .expect("the fixed grid extent is a valid rectangle");
        FloatPointAdapter::new_conservative(fixed)
    } else {
        FloatPointAdapter::with_iter_conservative(points())
    }
}

fn contours(rings: &[Ring]) -> Vec<Contour> {
    rings.iter().filter(|r| r.len() > 2).map(|r| r.iter().map(|p| [p.x, p.y]).collect()).collect()
}

fn ring(contour: &[[f64; 2]]) -> Ring {
    contour.iter().map(|p| Point::new(p[0], p[1])).collect()
}

fn engine_fill(rule: FillRule) -> EngineFill {
    match rule {
        FillRule::Winding => EngineFill::NonZero,
        FillRule::EvenOdd => EngineFill::EvenOdd,
    }
}

pub(crate) fn overlay(subject: &[Ring], clip: &[Ring], operation: Operation, rule: FillRule) -> Vec<Shape> {
    let subject = contours(subject);
    let clip = contours(clip);
    if subject.is_empty() && clip.is_empty() {
        return Vec::new();
    }
    let overlay_rule = match operation {
        Operation::Normalize => OverlayRule::Subject,
        Operation::Union => OverlayRule::Union,
        Operation::Intersection => OverlayRule::Intersect,
        Operation::Difference => OverlayRule::Difference,
        Operation::SymmetricDifference => OverlayRule::Xor,
    };
    let capacity = subject.iter().chain(&clip).map(Vec::len).sum();
    let mut overlay = FloatOverlay::with_adapter(grid(&[&subject, &clip]), capacity);
    for contour in &subject {
        overlay = overlay.unsafe_add_contour(contour, ShapeType::Subject);
    }
    for contour in &clip {
        overlay = overlay.unsafe_add_contour(contour, ShapeType::Clip);
    }
    let shapes = overlay.overlay(overlay_rule, engine_fill(rule));
    shapes.iter().map(|shape| shape.iter().map(|c| ring(c)).collect()).collect()
}

pub(crate) fn clip_lines(lines: &[Vec<Point>], area: &[Ring], rule: FillRule, keep: LineKeep) -> Vec<Vec<Point>> {
    let lines: Vec<Contour> = lines.iter().filter(|l| l.len() > 1).map(|l| l.iter().map(|p| [p.x, p.y]).collect()).collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let area = contours(area);
    if area.is_empty() {
        return match keep {
            LineKeep::Inside => Vec::new(),
            LineKeep::Outside => lines.iter().map(|l| ring(l)).collect(),
        };
    }
    let clip_rule = ClipRule { invert: keep == LineKeep::Outside, boundary_included: false };
    lines.clip_by(&area, engine_fill(rule), clip_rule).iter().map(|l| ring(l)).collect()
}

pub(crate) fn round_step(radius: f64, tolerance: f64) -> f64 {
    if radius <= tolerance {
        std::f64::consts::FRAC_PI_4
    } else {
        2.0 * (1.0 - tolerance / radius).acos()
    }
}

pub(crate) fn stroke(line: &[Point], closed: bool, style: &StrokeStyle) -> Result<Vec<Shape>, StrokeError> {
    if line.len() < 2 || style.width <= 0.0 {
        return Ok(Vec::new());
    }
    let radius = style.width / 2.0;
    let step = round_step(radius, style.tolerance);
    let cap = match style.cap {
        LineCap::Butt => EngineCap::Butt,
        LineCap::Round => EngineCap::Round(step),
        LineCap::Square => EngineCap::Square,
    };
    let join = match style.join {
        LineJoin::Bevel => EngineJoin::Bevel,
        LineJoin::Round => EngineJoin::Round(step),
        LineJoin::Miter => EngineJoin::Miter(2.0 * (1.0 / style.miter_limit.max(1.0)).asin()),
    };
    let engine_style = EngineStroke::new(style.width).start_cap(cap.clone()).end_cap(cap).line_join(join).math(MathMode::Float);
    let path: Contour = line.iter().map(|p| [p.x, p.y]).collect();
    let shapes = path.stroke(engine_style, closed);
    Ok(shapes.iter().map(|shape| shape.iter().map(|c| ring(c)).collect()).collect())
}
