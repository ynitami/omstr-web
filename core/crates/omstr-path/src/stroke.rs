use crate::engine::{self, Corner, Operation};
use crate::geometry::Point;
use crate::ops::FillRule;
use crate::path::{Path, DEFAULT_TOLERANCE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineCap {
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineJoin {
    Miter,
    Round,
    Bevel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeStyle {
    pub width: f64,
    pub cap: LineCap,
    pub join: LineJoin,
    pub miter_limit: f64,
    pub tolerance: f64,
}

impl StrokeStyle {
    pub fn new(width: f64) -> Self {
        StrokeStyle { width, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: 10.0, tolerance: DEFAULT_TOLERANCE }
    }

    pub fn cap(mut self, cap: LineCap) -> Self {
        self.cap = cap;
        self
    }

    pub fn join(mut self, join: LineJoin) -> Self {
        self.join = join;
        self
    }

    pub fn miter_limit(mut self, limit: f64) -> Self {
        self.miter_limit = limit;
        self
    }

    pub fn tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = tolerance;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StrokeError {
    InvalidWidth(f64),
    InvalidTolerance(f64),
}

impl std::fmt::Display for StrokeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StrokeError::InvalidWidth(w) => write!(f, "stroke width must be finite and not negative: {w}"),
            StrokeError::InvalidTolerance(t) => write!(f, "flattening tolerance must be finite and positive: {t}"),
        }
    }
}

impl std::error::Error for StrokeError {}

impl Path {
    pub fn stroked(&self, style: &StrokeStyle) -> Result<Path, StrokeError> {
        if !style.width.is_finite() || style.width < 0.0 {
            return Err(StrokeError::InvalidWidth(style.width));
        }
        if !style.tolerance.is_finite() || style.tolerance <= 0.0 {
            return Err(StrokeError::InvalidTolerance(style.tolerance));
        }
        let corner = if style.join == LineJoin::Round { Corner::Round } else { Corner::Bevel };
        let mut rings = Vec::new();
        let mut miters = Vec::new();
        for line in self.flatten(style.tolerance) {
            let points = without_repeats(&line.points, line.closed);
            if style.join == LineJoin::Miter && style.width > 0.0 {
                miters.extend(miter_wedges(&points, line.closed, style.width / 2.0, style.miter_limit));
            }
            rings.extend(engine::stroke(&points, line.closed, style, corner));
        }
        Ok(Path::from_shapes(&engine::overlay(&rings, &miters, Operation::Union, FillRule::Winding)))
    }
}

fn without_repeats(points: &[Point], closed: bool) -> Vec<Point> {
    let mut kept: Vec<Point> = Vec::with_capacity(points.len());
    for p in points {
        if kept.last() != Some(p) {
            kept.push(*p);
        }
    }
    if closed && kept.len() > 1 && kept.first() == kept.last() {
        kept.pop();
    }
    kept
}

fn miter_wedges(points: &[Point], closed: bool, half_width: f64, limit: f64) -> Vec<Vec<Point>> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let corners: Vec<usize> = if closed { (0..n).collect() } else { (1..n - 1).collect() };
    corners
        .into_iter()
        .filter_map(|i| miter_wedge(points[(i + n - 1) % n], points[i], points[(i + 1) % n], half_width, limit))
        .collect()
}

fn miter_wedge(prev: Point, corner: Point, next: Point, half_width: f64, limit: f64) -> Option<Vec<Point>> {
    let (incoming, outgoing) = (corner - prev, next - corner);
    let (li, lo) = (incoming.length(), outgoing.length());
    if li == 0.0 || lo == 0.0 {
        return None;
    }
    let (d1, d2) = (Point::new(incoming.x / li, incoming.y / li), Point::new(outgoing.x / lo, outgoing.y / lo));
    let turn = d1.cross(d2);
    let interior = (-d1.dot(d2)).clamp(-1.0, 1.0).acos();
    let miter_ratio = 1.0 / (interior / 2.0).sin();
    if turn.abs() < 1e-12 || !(miter_ratio <= limit) {
        return None;
    }
    let outer = |d: Point| if turn > 0.0 { Point::new(d.y, -d.x) } else { Point::new(-d.y, d.x) };
    let (n1, n2) = (outer(d1), outer(d2));
    let reach = half_width / (1.0 + n1.dot(n2));
    let at = |v: Point, k: f64| Point::new(corner.x + v.x * k, corner.y + v.y * k);
    let mut wedge = vec![corner, at(n1, half_width), at(n1 + n2, reach), at(n2, half_width)];
    if crate::ops::signed_area(&wedge) < 0.0 {
        wedge.reverse();
    }
    Some(wedge)
}
