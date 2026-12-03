use omstr_path::{Path, PathElement, Point};

use crate::line_layout::Interval;

pub const PATH_METRICS_FLATNESS: f64 = 0.02;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Location {
    pub point: Point,
    pub angle: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathMetrics {
    points: Vec<Point>,
    cumulative: Vec<f64>,
}

impl PathMetrics {
    pub fn new(path: &Path) -> Self {
        Self::with_flatness(path, PATH_METRICS_FLATNESS)
    }

    pub fn with_flatness(path: &Path, flatness: f64) -> Self {
        let mut current = Point::ZERO;
        let mut start = Point::ZERO;
        let mut started = false;
        let mut collected = Vec::new();
        for element in path.elements() {
            match *element {
                PathElement::MoveTo(p) => {
                    if started {
                        continue;
                    }
                    started = true;
                    current = p;
                    start = p;
                    collected.push(p);
                }
                PathElement::LineTo(p) => {
                    current = p;
                    collected.push(p);
                }
                PathElement::QuadTo(c, to) => {
                    let steps = Self::steps(&[current, c, to], flatness);
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let mt = 1.0 - t;
                        collected.push(Point::new(
                            mt * mt * current.x + 2.0 * mt * t * c.x + t * t * to.x,
                            mt * mt * current.y + 2.0 * mt * t * c.y + t * t * to.y,
                        ));
                    }
                    current = to;
                }
                PathElement::CubicTo(c1, c2, to) => {
                    let steps = Self::steps(&[current, c1, c2, to], flatness);
                    let p0 = current;
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let mt = 1.0 - t;
                        let (a, b, c, d) = (mt * mt * mt, 3.0 * mt * mt * t, 3.0 * mt * t * t, t * t * t);
                        collected.push(Point::new(
                            a * p0.x + b * c1.x + c * c2.x + d * to.x,
                            a * p0.y + b * c1.y + c * c2.y + d * to.y,
                        ));
                    }
                    current = to;
                }
                PathElement::Close => {
                    current = start;
                    collected.push(start);
                }
            }
        }
        let mut metrics = PathMetrics::default();
        for p in collected {
            metrics.append(p);
        }
        metrics
    }

    fn steps(control: &[Point], flatness: f64) -> usize {
        let polygon: f64 = control.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        let halves = (polygon / flatness.max(0.001)).sqrt().ceil();
        let halves = if halves.is_finite() { halves.clamp(0.0, 100.0) as usize } else { 100 };
        (halves * 2).clamp(2, 200)
    }

    fn append(&mut self, p: Point) {
        if let Some(&last) = self.points.last() {
            let d = p.distance(last);
            if !(d > 0.0) {
                return;
            }
            let total = self.cumulative[self.cumulative.len() - 1] + d;
            self.cumulative.push(total);
        } else {
            self.cumulative.push(0.0);
        }
        self.points.push(p);
    }

    pub fn points(&self) -> &[Point] {
        &self.points
    }

    pub fn cumulative(&self) -> &[f64] {
        &self.cumulative
    }

    pub fn length(&self) -> f64 {
        self.cumulative.last().copied().unwrap_or(0.0)
    }

    pub fn location(&self, distance: f64) -> Option<Location> {
        if self.points.len() < 2 {
            return None;
        }
        let d = distance.max(0.0).min(self.length());
        let (mut lo, mut hi) = (0usize, self.cumulative.len() - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.cumulative[mid] <= d {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let (a, b) = (self.points[lo], self.points[hi]);
        let segment = self.cumulative[hi] - self.cumulative[lo];
        let t = if segment > 0.0 { (d - self.cumulative[lo]) / segment } else { 0.0 };
        Some(Location {
            point: Point::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t),
            angle: (b.y - a.y).atan2(b.x - a.x),
        })
    }

    pub fn slice(&self, interval: Interval) -> Vec<Point> {
        let from = interval.start.max(0.0);
        let to = interval.end.min(self.length());
        if !(to > from) {
            return Vec::new();
        }
        let (Some(start), Some(end)) = (self.location(from), self.location(to)) else {
            return Vec::new();
        };
        let mut result = vec![start.point];
        for (i, &d) in self.cumulative.iter().enumerate() {
            if d > from && d < to {
                result.push(self.points[i]);
            }
        }
        result.push(end.point);
        result
    }

    pub fn offset(polyline: &[Point], distance: f64) -> Vec<Point> {
        if polyline.len() < 2 {
            return polyline.to_vec();
        }
        let normal = |a: Point, b: Point| {
            let length = a.distance(b);
            if length > 0.0 {
                Point::new(-(b.y - a.y) / length, (b.x - a.x) / length)
            } else {
                Point::ZERO
            }
        };
        let last = polyline.len() - 1;
        let mut result = Vec::with_capacity(polyline.len());
        for i in 0..polyline.len() {
            let before = (i > 0).then(|| normal(polyline[i - 1], polyline[i]));
            let after = (i < last).then(|| normal(polyline[i], polyline[i + 1]));
            let sum = Point::new(
                before.map_or(0.0, |n| n.x) + after.map_or(0.0, |n| n.x),
                before.map_or(0.0, |n| n.y) + after.map_or(0.0, |n| n.y),
            );
            let length = sum.length();
            if !(length > 0.0) {
                result.push(polyline[i]);
                continue;
            }
            let n = Point::new(sum.x / length, sum.y / length);
            let reference = before.or(after).unwrap_or(Point::ZERO);
            let cosine = (n.x * reference.x + n.y * reference.y).max(0.25);
            let miter = distance / cosine;
            result.push(Point::new(polyline[i].x + n.x * miter, polyline[i].y + n.y * miter));
        }
        result
    }

    pub fn path(polyline: &[Point]) -> Path {
        let mut path = Path::new();
        if polyline.len() >= 2 {
            path.add_lines(polyline);
        }
        path
    }
}
