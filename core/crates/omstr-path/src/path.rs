use crate::geometry::{AffineTransform, Point, Rect};
use std::f64::consts::{FRAC_PI_2, TAU};

pub const DEFAULT_TOLERANCE: f64 = 0.0002;

pub const QUARTER_ARC_HANDLE: f64 = 0.5522847498;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathElement {
    MoveTo(Point),
    LineTo(Point),
    QuadTo(Point, Point),
    CubicTo(Point, Point, Point),
    Close,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    elements: Vec<PathElement>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Polyline {
    pub points: Vec<Point>,
    pub closed: bool,
}

impl Path {
    pub fn new() -> Self {
        Path::default()
    }

    pub fn from_elements(elements: Vec<PathElement>) -> Self {
        Path { elements }
    }

    pub fn elements(&self) -> &[PathElement] {
        &self.elements
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    pub fn current_point(&self) -> Option<Point> {
        let mut start = None;
        let mut current = None;
        for e in &self.elements {
            match *e {
                PathElement::MoveTo(p) => {
                    start = Some(p);
                    current = Some(p);
                }
                PathElement::LineTo(p) | PathElement::QuadTo(_, p) | PathElement::CubicTo(_, _, p) => current = Some(p),
                PathElement::Close => current = start,
            }
        }
        current
    }

    pub fn move_to(&mut self, p: Point) -> &mut Self {
        self.elements.push(PathElement::MoveTo(p));
        self
    }

    pub fn line_to(&mut self, p: Point) -> &mut Self {
        self.elements.push(PathElement::LineTo(p));
        self
    }

    pub fn quad_to(&mut self, control: Point, to: Point) -> &mut Self {
        self.elements.push(PathElement::QuadTo(control, to));
        self
    }

    pub fn cubic_to(&mut self, control1: Point, control2: Point, to: Point) -> &mut Self {
        self.elements.push(PathElement::CubicTo(control1, control2, to));
        self
    }

    pub fn close(&mut self) -> &mut Self {
        self.elements.push(PathElement::Close);
        self
    }

    pub fn add_path(&mut self, other: &Path) -> &mut Self {
        self.elements.extend_from_slice(&other.elements);
        self
    }

    pub fn add_lines(&mut self, points: &[Point]) -> &mut Self {
        if let Some((first, rest)) = points.split_first() {
            self.move_to(*first);
            for p in rest {
                self.line_to(*p);
            }
        }
        self
    }

    pub fn add_rect(&mut self, rect: Rect) -> &mut Self {
        self.move_to(Point::new(rect.min_x(), rect.min_y()))
            .line_to(Point::new(rect.max_x(), rect.min_y()))
            .line_to(Point::new(rect.max_x(), rect.max_y()))
            .line_to(Point::new(rect.min_x(), rect.max_y()))
            .close()
    }

    pub fn add_ellipse(&mut self, rect: Rect) -> &mut Self {
        let (cx, cy) = (rect.mid_x(), rect.mid_y());
        let (rx, ry) = (rect.width / 2.0, rect.height / 2.0);
        let (kx, ky) = (rx * QUARTER_ARC_HANDLE, ry * QUARTER_ARC_HANDLE);
        self.move_to(Point::new(cx + rx, cy))
            .cubic_to(Point::new(cx + rx, cy + ky), Point::new(cx + kx, cy + ry), Point::new(cx, cy + ry))
            .cubic_to(Point::new(cx - kx, cy + ry), Point::new(cx - rx, cy + ky), Point::new(cx - rx, cy))
            .cubic_to(Point::new(cx - rx, cy - ky), Point::new(cx - kx, cy - ry), Point::new(cx, cy - ry))
            .cubic_to(Point::new(cx + kx, cy - ry), Point::new(cx + rx, cy - ky), Point::new(cx + rx, cy))
            .close()
    }

    pub fn add_arc(&mut self, center: Point, radius: f64, start_angle: f64, end_angle: f64, clockwise: bool) -> &mut Self {
        let sweep = arc_sweep(start_angle, end_angle, clockwise);
        let on_circle = |angle: f64| Point::new(center.x + radius * angle.cos(), center.y + radius * angle.sin());
        let start = on_circle(start_angle);
        if self.current_point().is_some() {
            self.line_to(start);
        } else {
            self.move_to(start);
        }
        let direction = if clockwise { -1.0 } else { 1.0 };
        let mut done = 0.0;
        let mut from = start_angle;
        while sweep - done > 1e-12 {
            let piece = (sweep - done).min(FRAC_PI_2);
            let to = from + direction * piece;
            let handle = if (piece - FRAC_PI_2).abs() < 1e-12 { QUARTER_ARC_HANDLE } else { 4.0 / 3.0 * (piece / 4.0).tan() } * radius * direction;
            let (p0, p3) = (on_circle(from), on_circle(to));
            let c1 = Point::new(p0.x - handle * from.sin(), p0.y + handle * from.cos());
            let c2 = Point::new(p3.x + handle * to.sin(), p3.y - handle * to.cos());
            self.cubic_to(c1, c2, p3);
            done += piece;
            from = to;
        }
        self
    }

    pub fn transformed(&self, t: &AffineTransform) -> Path {
        let map = |p: Point| t.apply(p);
        Path::from_elements(
            self.elements
                .iter()
                .map(|e| match *e {
                    PathElement::MoveTo(p) => PathElement::MoveTo(map(p)),
                    PathElement::LineTo(p) => PathElement::LineTo(map(p)),
                    PathElement::QuadTo(c, p) => PathElement::QuadTo(map(c), map(p)),
                    PathElement::CubicTo(c1, c2, p) => PathElement::CubicTo(map(c1), map(c2), map(p)),
                    PathElement::Close => PathElement::Close,
                })
                .collect(),
        )
    }

    pub fn bounding_box(&self) -> Option<Rect> {
        let mut bounds: Option<Rect> = None;
        let mut include = |p: Point| bounds = Some(bounds.map_or(Rect::at_point(p), |r| r.including(p)));
        self.walk(|segment| match segment {
            Segment::Start(p) => include(p),
            Segment::Line(p) => include(p),
            Segment::Quad(p0, p1, p2) => {
                include(p2);
                for t in quad_extrema(p0, p1, p2) {
                    include(quad_point(p0, p1, p2, t));
                }
            }
            Segment::Cubic(p0, p1, p2, p3) => {
                include(p3);
                for t in cubic_extrema(p0, p1, p2, p3) {
                    include(cubic_point(p0, p1, p2, p3, t));
                }
            }
            Segment::Close => {}
        });
        bounds
    }

    pub fn flatten(&self, tolerance: f64) -> Vec<Polyline> {
        let mut result = Vec::new();
        let mut current: Vec<Point> = Vec::new();
        let finish = |current: &mut Vec<Point>, result: &mut Vec<Polyline>, closed: bool| {
            if current.len() > 1 {
                result.push(Polyline { points: std::mem::take(current), closed });
            } else {
                current.clear();
            }
        };
        self.walk(|segment| match segment {
            Segment::Start(p) => {
                finish(&mut current, &mut result, false);
                current.push(p);
            }
            Segment::Line(p) => current.push(p),
            Segment::Quad(p0, p1, p2) => {
                let n = subdivisions((p0 - p1 * 2.0 + p2).length() / 4.0, tolerance);
                current.extend((1..=n).map(|s| quad_point(p0, p1, p2, s as f64 / n as f64)));
            }
            Segment::Cubic(p0, p1, p2, p3) => {
                let m = (p0 - p1 * 2.0 + p2).length().max((p1 - p2 * 2.0 + p3).length());
                let n = subdivisions(3.0 * m / 4.0, tolerance);
                current.extend((1..=n).map(|s| cubic_point(p0, p1, p2, p3, s as f64 / n as f64)));
            }
            Segment::Close => finish(&mut current, &mut result, true),
        });
        finish(&mut current, &mut result, false);
        result
    }

    pub(crate) fn walk(&self, mut visit: impl FnMut(Segment)) {
        let mut current = Point::ZERO;
        let mut start = Point::ZERO;
        let mut open = false;
        for e in &self.elements {
            match *e {
                PathElement::MoveTo(p) => {
                    visit(Segment::Start(p));
                    current = p;
                    start = p;
                    open = true;
                    continue;
                }
                PathElement::Close => {
                    if open {
                        visit(Segment::Close);
                    }
                    current = start;
                    open = false;
                    continue;
                }
                _ => {}
            }
            if !open {
                visit(Segment::Start(current));
                start = current;
                open = true;
            }
            match *e {
                PathElement::LineTo(p) => {
                    visit(Segment::Line(p));
                    current = p;
                }
                PathElement::QuadTo(c, p) => {
                    visit(Segment::Quad(current, c, p));
                    current = p;
                }
                PathElement::CubicTo(c1, c2, p) => {
                    visit(Segment::Cubic(current, c1, c2, p));
                    current = p;
                }
                PathElement::MoveTo(_) | PathElement::Close => {}
            }
        }
    }

    pub(crate) fn from_rings<'a>(rings: impl IntoIterator<Item = &'a Vec<Point>>) -> Path {
        let mut path = Path::new();
        for ring in rings {
            if ring.len() > 1 {
                path.add_lines(ring);
                path.close();
            }
        }
        path
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Segment {
    Start(Point),
    Line(Point),
    Quad(Point, Point, Point),
    Cubic(Point, Point, Point, Point),
    Close,
}

fn arc_sweep(start: f64, end: f64, clockwise: bool) -> f64 {
    let raw = if clockwise { start - end } else { end - start };
    if raw >= TAU {
        TAU
    } else {
        raw.rem_euclid(TAU)
    }
}

fn subdivisions(deviation: f64, tolerance: f64) -> usize {
    ((deviation / tolerance).sqrt().ceil() as usize).max(1)
}

pub(crate) fn quad_point(p0: Point, p1: Point, p2: Point, t: f64) -> Point {
    let u = 1.0 - t;
    Point::new(u * u * p0.x + 2.0 * u * t * p1.x + t * t * p2.x, u * u * p0.y + 2.0 * u * t * p1.y + t * t * p2.y)
}

pub(crate) fn cubic_point(p0: Point, p1: Point, p2: Point, p3: Point, t: f64) -> Point {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    Point::new(a * p0.x + b * p1.x + c * p2.x + d * p3.x, a * p0.y + b * p1.y + c * p2.y + d * p3.y)
}

fn quad_extrema(p0: Point, p1: Point, p2: Point) -> Vec<f64> {
    [(p0.x, p1.x, p2.x), (p0.y, p1.y, p2.y)]
        .into_iter()
        .filter_map(|(a, b, c)| {
            let denom = a - 2.0 * b + c;
            (denom != 0.0).then(|| (a - b) / denom).filter(|t| *t > 0.0 && *t < 1.0)
        })
        .collect()
}

fn cubic_extrema(p0: Point, p1: Point, p2: Point, p3: Point) -> Vec<f64> {
    let mut ts = Vec::new();
    for (a, b, c, d) in [(p0.x, p1.x, p2.x, p3.x), (p0.y, p1.y, p2.y, p3.y)] {
        let qa = -a + 3.0 * b - 3.0 * c + d;
        let qb = 2.0 * (a - 2.0 * b + c);
        let qc = b - a;
        if qa.abs() < 1e-12 {
            if qb.abs() > 1e-12 {
                ts.push(-qc / qb);
            }
        } else {
            let disc = qb * qb - 4.0 * qa * qc;
            if disc >= 0.0 {
                let root = disc.sqrt();
                ts.push((-qb + root) / (2.0 * qa));
                ts.push((-qb - root) / (2.0 * qa));
            }
        }
    }
    ts.retain(|t| *t > 0.0 && *t < 1.0);
    ts
}
