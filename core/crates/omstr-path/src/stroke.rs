use crate::engine::{self, Operation};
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

    fn effective_join(&self) -> LineJoin {
        if self.join == LineJoin::Miter && self.miter_limit <= 1.0 {
            LineJoin::Bevel
        } else {
            self.join
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StrokeError {
    InvalidWidth(f64),
    InvalidTolerance(f64),
    MiterLimitExceeded { corner: Point },
}

impl std::fmt::Display for StrokeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StrokeError::InvalidWidth(w) => write!(f, "stroke width must be finite and not negative: {w}"),
            StrokeError::InvalidTolerance(t) => write!(f, "flattening tolerance must be finite and positive: {t}"),
            StrokeError::MiterLimitExceeded { corner } => {
                write!(f, "a miter corner at ({}, {}) exceeds the miter limit; beveling it is not supported", corner.x, corner.y)
            }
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
        let style = StrokeStyle { join: style.effective_join(), ..*style };
        let mut rings = Vec::new();
        for line in self.flatten(style.tolerance) {
            let points = without_repeats(&line.points, line.closed);
            if style.join == LineJoin::Miter {
                check_miter_limit(&points, line.closed, style.miter_limit)?;
            }
            for shape in engine::stroke(&points, line.closed, &style)? {
                rings.extend(shape);
            }
        }
        Ok(Path::from_shapes(&engine::overlay(&rings, &[], Operation::Normalize, FillRule::Winding)))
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

fn check_miter_limit(points: &[Point], closed: bool, limit: f64) -> Result<(), StrokeError> {
    let n = points.len();
    if n < 3 {
        return Ok(());
    }
    let corners: Vec<usize> = if closed { (0..n).collect() } else { (1..n - 1).collect() };
    for i in corners {
        let prev = points[(i + n - 1) % n];
        let next = points[(i + 1) % n];
        let (a, b) = (prev - points[i], next - points[i]);
        let (la, lb) = (a.length(), b.length());
        if la == 0.0 || lb == 0.0 {
            continue;
        }
        let interior = (a.dot(b) / (la * lb)).clamp(-1.0, 1.0).acos();
        let miter_ratio = 1.0 / (interior / 2.0).sin().max(f64::MIN_POSITIVE);
        if miter_ratio > limit {
            return Err(StrokeError::MiterLimitExceeded { corner: points[i] });
        }
    }
    Ok(())
}
