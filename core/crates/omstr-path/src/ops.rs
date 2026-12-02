use crate::engine::{self, LineKeep, Operation, Ring, Shape};
use crate::geometry::Point;
use crate::path::{Path, Polyline, DEFAULT_TOLERANCE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRule {
    Winding,
    EvenOdd,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fill {
    pub rule: FillRule,
    pub tolerance: f64,
}

impl Fill {
    pub const WINDING: Fill = Fill { rule: FillRule::Winding, tolerance: DEFAULT_TOLERANCE };
    pub const EVEN_ODD: Fill = Fill { rule: FillRule::EvenOdd, tolerance: DEFAULT_TOLERANCE };

    pub fn tolerance(self, tolerance: f64) -> Fill {
        Fill { tolerance, ..self }
    }
}

impl From<FillRule> for Fill {
    fn from(rule: FillRule) -> Fill {
        Fill { rule, tolerance: DEFAULT_TOLERANCE }
    }
}

impl Path {
    pub(crate) fn fill_rings(&self, tolerance: f64) -> Vec<Ring> {
        self.flatten(tolerance).into_iter().map(|line| line.points).filter(|ring| ring.len() > 2).collect()
    }

    pub(crate) fn line_strings(&self, tolerance: f64) -> Vec<Vec<Point>> {
        self.flatten(tolerance)
            .into_iter()
            .map(|Polyline { mut points, closed }| {
                if closed && points.first() != points.last() {
                    points.push(points[0]);
                }
                points
            })
            .collect()
    }

    pub(crate) fn from_shapes(shapes: &[Shape]) -> Path {
        Path::from_rings(shapes.iter().flatten())
    }

    fn combine(&self, other: &Path, operation: Operation, fill: impl Into<Fill>) -> Path {
        let fill = fill.into();
        let shapes = engine::overlay(&self.fill_rings(fill.tolerance), &other.fill_rings(fill.tolerance), operation, fill.rule);
        Path::from_shapes(&shapes)
    }

    pub fn normalized(&self, fill: impl Into<Fill>) -> Path {
        self.combine(&Path::new(), Operation::Normalize, fill)
    }

    pub fn union(&self, other: &Path, fill: impl Into<Fill>) -> Path {
        self.combine(other, Operation::Union, fill)
    }

    pub fn intersection(&self, other: &Path, fill: impl Into<Fill>) -> Path {
        self.combine(other, Operation::Intersection, fill)
    }

    pub fn subtracting(&self, other: &Path, fill: impl Into<Fill>) -> Path {
        self.combine(other, Operation::Difference, fill)
    }

    pub fn symmetric_difference(&self, other: &Path, fill: impl Into<Fill>) -> Path {
        self.combine(other, Operation::SymmetricDifference, fill)
    }

    fn clip_lines(&self, area: &Path, keep: LineKeep, fill: impl Into<Fill>) -> Path {
        let fill = fill.into();
        let pieces = engine::clip_lines(&self.line_strings(fill.tolerance), &area.fill_rings(fill.tolerance), fill.rule, keep);
        let mut path = Path::new();
        for piece in &pieces {
            path.add_lines(piece);
        }
        path
    }

    pub fn line_subtracting(&self, area: &Path, fill: impl Into<Fill>) -> Path {
        self.clip_lines(area, LineKeep::Outside, fill)
    }

    pub fn line_intersection(&self, area: &Path, fill: impl Into<Fill>) -> Path {
        self.clip_lines(area, LineKeep::Inside, fill)
    }

    pub fn components_separated(&self, fill: impl Into<Fill>) -> Vec<Path> {
        let fill = fill.into();
        engine::overlay(&self.fill_rings(fill.tolerance), &[], Operation::Normalize, fill.rule)
            .iter()
            .map(|shape| Path::from_rings(shape.iter()))
            .collect()
    }

    pub fn contains(&self, point: Point, fill: impl Into<Fill>) -> bool {
        let fill = fill.into();
        let winding: i32 = self.fill_rings(fill.tolerance).iter().map(|ring| winding_number(ring, point)).sum();
        match fill.rule {
            FillRule::Winding => winding != 0,
            FillRule::EvenOdd => winding % 2 != 0,
        }
    }

    pub fn has_area(&self, fill: impl Into<Fill>) -> bool {
        let fill = fill.into();
        let shapes = engine::overlay(&self.fill_rings(fill.tolerance), &[], Operation::Normalize, fill.rule);
        shapes.iter().flatten().map(|ring| signed_area(ring)).sum::<f64>().abs() > 0.0
    }
}

pub(crate) fn signed_area(ring: &[Point]) -> f64 {
    let n = ring.len();
    (0..n).map(|i| ring[i].cross(ring[(i + 1) % n])).sum::<f64>() / 2.0
}

fn winding_number(ring: &[Point], p: Point) -> i32 {
    let n = ring.len();
    let mut winding = 0;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let side = (b - a).cross(p - a);
        if a.y <= p.y {
            if b.y > p.y && side > 0.0 {
                winding += 1;
            }
        } else if b.y <= p.y && side < 0.0 {
            winding -= 1;
        }
    }
    winding
}
