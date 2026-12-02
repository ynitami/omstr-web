use crate::geometry::Point;
use crate::ops::FillRule;
use crate::stroke::{LineCap, StrokeStyle};
use clipper2_rust as clipper;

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

pub(crate) const GRID_DECIMAL_PLACES: i32 = 6;
pub(crate) const GRID_STEP: f64 = 1.0 / (1u32 << 20) as f64;

fn paths(lines: &[Vec<Point>], min_points: usize) -> clipper::PathsD {
    lines
        .iter()
        .filter(|line| line.len() >= min_points)
        .map(|line| line.iter().map(|p| clipper::PointD::new(p.x, p.y)).collect())
        .collect()
}

fn points(path: &clipper::PathD) -> Vec<Point> {
    path.iter().map(|p| Point::new(p.x, p.y)).collect()
}

fn engine_fill(rule: FillRule) -> clipper::FillRule {
    match rule {
        FillRule::Winding => clipper::FillRule::NonZero,
        FillRule::EvenOdd => clipper::FillRule::EvenOdd,
    }
}

fn collect_shapes(tree: &clipper::PolyTreeD, outer: usize, shapes: &mut Vec<Shape>) {
    let node = &tree.nodes[outer];
    let mut shape = vec![points(node.polygon())];
    for &hole in node.children() {
        shape.push(points(tree.nodes[hole].polygon()));
        for &island in tree.nodes[hole].children() {
            collect_shapes(tree, island, shapes);
        }
    }
    shapes.push(shape);
}

pub(crate) fn overlay(subject: &[Ring], clip: &[Ring], operation: Operation, rule: FillRule) -> Vec<Shape> {
    let subject = paths(subject, 3);
    let clip = paths(clip, 3);
    if subject.is_empty() && clip.is_empty() {
        return Vec::new();
    }
    let (clip_type, clip) = match operation {
        Operation::Normalize => (clipper::ClipType::Union, clipper::PathsD::new()),
        Operation::Union => (clipper::ClipType::Union, clip),
        Operation::Intersection => (clipper::ClipType::Intersection, clip),
        Operation::Difference => (clipper::ClipType::Difference, clip),
        Operation::SymmetricDifference => (clipper::ClipType::Xor, clip),
    };
    let mut tree = clipper::PolyTreeD::new();
    clipper::boolean_op_tree_d(clip_type, engine_fill(rule), &subject, &clip, &mut tree, GRID_DECIMAL_PLACES);
    let mut shapes = Vec::new();
    for &outer in tree.nodes[0].children() {
        collect_shapes(&tree, outer, &mut shapes);
    }
    shapes
}

pub(crate) fn clip_lines(lines: &[Vec<Point>], area: &[Ring], rule: FillRule, keep: LineKeep) -> Vec<Vec<Point>> {
    let lines = paths(lines, 2);
    if lines.is_empty() {
        return Vec::new();
    }
    let area = paths(area, 3);
    if area.is_empty() {
        return match keep {
            LineKeep::Inside => Vec::new(),
            LineKeep::Outside => lines.iter().map(points).collect(),
        };
    }
    let mut engine = clipper::ClipperD::new(GRID_DECIMAL_PLACES);
    engine.add_open_subject(&lines);
    engine.add_clip(&area);
    let clip_type = match keep {
        LineKeep::Inside => clipper::ClipType::Intersection,
        LineKeep::Outside => clipper::ClipType::Difference,
    };
    let mut closed = clipper::PathsD::new();
    let mut open = clipper::PathsD::new();
    engine.execute(clip_type, engine_fill(rule), &mut closed, Some(&mut open));
    open.iter().map(points).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Corner {
    Bevel,
    Round,
}

pub(crate) fn stroke(line: &[Point], closed: bool, style: &StrokeStyle, corner: Corner) -> Vec<Ring> {
    if line.len() < 2 || style.width <= 0.0 {
        return Vec::new();
    }
    let join = match corner {
        Corner::Bevel => clipper::JoinType::Bevel,
        Corner::Round => clipper::JoinType::Round,
    };
    let end = match (closed, style.cap) {
        (true, _) => clipper::EndType::Joined,
        (false, LineCap::Butt) => clipper::EndType::Butt,
        (false, LineCap::Round) => clipper::EndType::Round,
        (false, LineCap::Square) => clipper::EndType::Square,
    };
    let outline = clipper::inflate_paths_d(&paths(&[line.to_vec()], 2), style.width / 2.0, join, end, 1.0, GRID_DECIMAL_PLACES, style.tolerance);
    outline.iter().map(points).collect()
}
