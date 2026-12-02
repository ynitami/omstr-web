use crate::geometry::Point;
use crate::path::{Path, PathElement};

#[derive(Clone, Debug, PartialEq)]
pub struct Loop {
    pub path: Path,
    pub closed: bool,
    pub area: f64,
}

impl Path {
    pub fn dropping_closed_loops(&self, minimum_area: f64) -> Path {
        let mut kept = Path::new();
        for found in self.loops() {
            if !(found.closed && found.area.abs() < minimum_area) {
                kept.add_path(&found.path);
            }
        }
        kept
    }

    pub fn loops(&self) -> Vec<Loop> {
        let mut builder = LoopBuilder::default();
        for element in self.elements() {
            builder.push(*element);
        }
        builder.finish();
        builder.found
    }
}

#[derive(Default)]
struct LoopBuilder {
    found: Vec<Loop>,
    path: Path,
    closed: bool,
    twice_area: f64,
    current: Point,
    start: Point,
}

impl LoopBuilder {
    fn push(&mut self, element: PathElement) {
        if self.path.is_empty() && !matches!(element, PathElement::MoveTo(_) | PathElement::Close) {
            self.start = self.current;
            self.path.move_to(self.current);
        }
        match element {
            PathElement::MoveTo(p) => {
                self.finish();
                self.current = p;
                self.start = p;
                self.path.move_to(p);
            }
            PathElement::LineTo(p) => {
                self.twice_area += self.current.cross(p);
                self.current = p;
                self.path.line_to(p);
            }
            PathElement::QuadTo(control, end) => {
                let from = self.current;
                self.add_cubic(from, from.lerp(control, 2.0 / 3.0), end.lerp(control, 2.0 / 3.0), end);
                self.current = end;
                self.path.quad_to(control, end);
            }
            PathElement::CubicTo(c1, c2, end) => {
                let from = self.current;
                self.add_cubic(from, c1, c2, end);
                self.current = end;
                self.path.cubic_to(c1, c2, end);
            }
            PathElement::Close => {
                self.path.close();
                self.closed = true;
                self.finish();
                self.current = self.start;
            }
        }
    }

    fn add_cubic(&mut self, p0: Point, p1: Point, p2: Point, p3: Point) {
        self.twice_area +=
            (6.0 * p0.cross(p1) + 3.0 * p0.cross(p2) + p0.cross(p3) + 3.0 * p1.cross(p2) + 3.0 * p1.cross(p3) + 6.0 * p2.cross(p3)) / 10.0;
    }

    fn finish(&mut self) {
        if !self.path.is_empty() {
            if self.current != self.start {
                self.twice_area += self.current.cross(self.start);
            }
            let path = std::mem::take(&mut self.path);
            self.found.push(Loop { path, closed: self.closed, area: self.twice_area / 2.0 });
        }
        self.path = Path::new();
        self.closed = false;
        self.twice_area = 0.0;
    }
}
