use omstr_path::{Path, PathElement, Point};

pub const ROWS_PER_UNIT: f64 = 40.0;
pub const SCANLINE_TOLERANCE: f64 = 1e-5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub area: f64,
    pub components: usize,
    pub holes: usize,
    pub scanline_area: f64,
}

impl Measure {
    pub fn of(path: &Path) -> Measure {
        let finely: Vec<Vec<Point>> = path.flatten(SCANLINE_TOLERANCE).into_iter().map(|line| line.points).collect();
        Measure::of_contours_and_scanline(&contours(path), &finely)
    }

    pub fn of_contours(contours: &[Vec<Point>]) -> Measure {
        Measure::of_contours_and_scanline(contours, contours)
    }

    fn of_contours_and_scanline(contours: &[Vec<Point>], scanned: &[Vec<Point>]) -> Measure {
        let kept: Vec<&Vec<Point>> = contours.iter().filter(|c| c.len() > 2 && signed_area(c).abs() > 1e-9).collect();
        let depths: Vec<usize> = (0..kept.len())
            .map(|i| (0..kept.len()).filter(|&j| j != i && contains(sample_point(kept[i], kept[j]), kept[j])).count())
            .collect();
        let area = kept.iter().zip(&depths).map(|(c, d)| if d % 2 == 0 { 1.0 } else { -1.0 } * signed_area(c).abs()).sum();
        Measure {
            area,
            components: depths.iter().filter(|d| *d % 2 == 0).count(),
            holes: depths.iter().filter(|d| *d % 2 == 1).count(),
            scanline_area: scanline_area(scanned, ROWS_PER_UNIT),
        }
    }
}

pub fn contours(path: &Path) -> Vec<Vec<Point>> {
    let mut result = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    let mut last = Point::ZERO;
    let mut finish = |current: &mut Vec<Point>| {
        if current.len() > 2 {
            result.push(std::mem::take(current));
        }
        current.clear();
    };
    for element in path.elements() {
        match *element {
            PathElement::MoveTo(p) => {
                finish(&mut current);
                current.push(p);
                last = p;
            }
            PathElement::LineTo(p) => {
                current.push(p);
                last = p;
            }
            PathElement::QuadTo(c, to) => {
                let from = last;
                current.extend((1..=64).map(|s| {
                    let t = s as f64 / 64.0;
                    let mt = 1.0 - t;
                    Point::new(mt * mt * from.x + 2.0 * mt * t * c.x + t * t * to.x, mt * mt * from.y + 2.0 * mt * t * c.y + t * t * to.y)
                }));
                last = to;
            }
            PathElement::CubicTo(c1, c2, to) => {
                let from = last;
                current.extend((1..=64).map(|s| {
                    let t = s as f64 / 64.0;
                    let mt = 1.0 - t;
                    let (a, b, c, d) = (mt * mt * mt, 3.0 * mt * mt * t, 3.0 * mt * t * t, t * t * t);
                    Point::new(a * from.x + b * c1.x + c * c2.x + d * to.x, a * from.y + b * c1.y + c * c2.y + d * to.y)
                }));
                last = to;
            }
            PathElement::Close => finish(&mut current),
        }
    }
    finish(&mut current);
    result
}

pub fn signed_area(polygon: &[Point]) -> f64 {
    let n = polygon.len();
    (0..n).map(|i| polygon[i].x * polygon[(i + 1) % n].y - polygon[(i + 1) % n].x * polygon[i].y).sum::<f64>() / 2.0
}

pub fn contains(p: Point, polygon: &[Point]) -> bool {
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn sample_point(contour: &[Point], other: &[Point]) -> Point {
    let stride = (contour.len() / 16).max(1);
    (0..contour.len())
        .step_by(stride)
        .map(|i| {
            let (a, b) = (contour[i], contour[(i + 1) % contour.len()]);
            Point::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
        })
        .fold(None, |best: Option<(Point, f64)>, candidate| {
            let d = distance_to_polygon(candidate, other);
            match best {
                Some((_, bd)) if bd >= d => best,
                _ => Some((candidate, d)),
            }
        })
        .map_or(contour[0], |(p, _)| p)
}

pub fn distance_to_polygon(p: Point, polygon: &[Point]) -> f64 {
    let n = polygon.len();
    (0..n).map(|i| distance_to_segment(p, polygon[i], polygon[(i + 1) % n])).fold(f64::INFINITY, f64::min)
}

pub fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
    (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy))
}

pub fn scanline_area(contours: &[Vec<Point>], rows_per_unit: f64) -> f64 {
    let points = contours.iter().flatten();
    let min_y = points.clone().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let max_y = points.map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
    if !min_y.is_finite() || max_y <= min_y {
        return 0.0;
    }
    let rows = ((max_y - min_y) * rows_per_unit).ceil() as usize;
    let row_y = |k: usize| min_y + (k as f64 + 0.5) / rows_per_unit;
    let mut crossings: Vec<Vec<f64>> = vec![Vec::new(); rows];
    for contour in contours.iter().filter(|c| c.len() > 2) {
        let n = contour.len();
        for i in 0..n {
            let (a, b) = (contour[i], contour[(i + 1) % n]);
            let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
            let first = (((lo - min_y) * rows_per_unit - 0.5).ceil().max(0.0)) as usize;
            for (k, row) in crossings.iter_mut().enumerate().skip(first) {
                let y = row_y(k);
                if y >= hi {
                    break;
                }
                if (a.y > y) != (b.y > y) {
                    row.push(a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y));
                }
            }
        }
    }
    crossings
        .iter_mut()
        .map(|xs| {
            xs.sort_by(f64::total_cmp);
            xs.as_chunks::<2>().0.iter().map(|pair| pair[1] - pair[0]).sum::<f64>()
        })
        .sum::<f64>()
        / rows_per_unit
}
