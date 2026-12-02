use omstr_ocad::OcadCoordinate;

pub type Point = [f32; 2];

pub const FLOATS_PER_VERTEX: usize = 4;

const CURVE_TOLERANCE_MM: f32 = 0.05;

pub fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn scale(a: Point, s: f32) -> Point {
    [a[0] * s, a[1] * s]
}

pub fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn rotate(p: Point, radians: f32) -> Point {
    let (s, c) = radians.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

fn point(c: OcadCoordinate, origin: Point) -> Point {
    [c.x_hundredths() as f32 / 100.0 - origin[0], c.y_hundredths() as f32 / 100.0 - origin[1]]
}

pub fn subpaths(coords: &[OcadCoordinate]) -> Vec<&[OcadCoordinate]> {
    let mut result = Vec::new();
    let mut start = 0;
    for (i, c) in coords.iter().enumerate() {
        if c.starts_hole() && i > start {
            result.push(&coords[start..i]);
            start = i;
        }
    }
    if start < coords.len() {
        result.push(&coords[start..]);
    }
    result
}

pub fn flatten(coords: &[OcadCoordinate], origin: Point) -> Vec<Point> {
    let mut out = Vec::new();
    let Some(first) = coords.iter().position(|c| !c.is_bezier_control()) else {
        return out;
    };
    let mut current = point(coords[first], origin);
    out.push(current);
    let mut i = first + 1;
    while i < coords.len() {
        let c = coords[i];
        if c.is_first_bezier_control()
            && i + 2 < coords.len()
            && coords[i + 1].is_second_bezier_control()
            && !coords[i + 2].is_bezier_control()
        {
            let c1 = point(c, origin);
            let c2 = point(coords[i + 1], origin);
            let to = point(coords[i + 2], origin);
            push_cubic(&mut out, current, c1, c2, to);
            current = to;
            i += 3;
        } else if c.is_bezier_control() {
            i += 1;
        } else {
            current = point(c, origin);
            out.push(current);
            i += 1;
        }
    }
    out
}

fn push_cubic(out: &mut Vec<Point>, p0: Point, c1: Point, c2: Point, to: Point) {
    let polygon = distance(p0, c1) + distance(c1, c2) + distance(c2, to);
    let steps = ((polygon / CURVE_TOLERANCE_MM).sqrt().ceil() as usize).clamp(2, 64);
    for s in 1..=steps {
        let t = s as f32 / steps as f32;
        let mt = 1.0 - t;
        let a = mt * mt * mt;
        let b = 3.0 * mt * mt * t;
        let c = 3.0 * mt * t * t;
        let d = t * t * t;
        out.push([
            a * p0[0] + b * c1[0] + c * c2[0] + d * to[0],
            a * p0[1] + b * c1[1] + c * c2[1] + d * to[1],
        ]);
    }
}

pub struct Polyline {
    pub points: Vec<Point>,
    pub cumulative: Vec<f32>,
}

impl Polyline {
    pub fn new(points: Vec<Point>) -> Polyline {
        let mut cumulative = Vec::with_capacity(points.len());
        let mut total = 0.0;
        for (i, p) in points.iter().enumerate() {
            if i > 0 {
                total += distance(points[i - 1], *p);
            }
            cumulative.push(total);
        }
        Polyline { points, cumulative }
    }

    pub fn length(&self) -> f32 {
        self.cumulative.last().copied().unwrap_or(0.0)
    }

    fn segment_at(&self, d: f32) -> usize {
        match self.cumulative.binary_search_by(|v| v.partial_cmp(&d).unwrap()) {
            Ok(i) => i.min(self.points.len() - 2),
            Err(i) => i.saturating_sub(1).min(self.points.len() - 2),
        }
    }

    pub fn location(&self, d: f32) -> Option<(Point, f32)> {
        if self.points.len() < 2 {
            return None;
        }
        let i = self.segment_at(d.clamp(0.0, self.length()));
        let a = self.points[i];
        let b = self.points[i + 1];
        let span = self.cumulative[i + 1] - self.cumulative[i];
        let t = if span > 0.0 { ((d - self.cumulative[i]) / span).clamp(0.0, 1.0) } else { 0.0 };
        let p = add(a, scale(sub(b, a), t));
        Some((p, (b[1] - a[1]).atan2(b[0] - a[0])))
    }

    pub fn slice(&self, start: f32, end: f32) -> Vec<Point> {
        let mut out = Vec::new();
        if self.points.len() < 2 || end <= start {
            return out;
        }
        if let Some((p, _)) = self.location(start) {
            out.push(p);
        }
        for (i, p) in self.points.iter().enumerate() {
            let d = self.cumulative[i];
            if d > start && d < end {
                out.push(*p);
            }
        }
        if let Some((p, _)) = self.location(end) {
            out.push(p);
        }
        out
    }

    pub fn offset(&self, by: f32) -> Vec<Point> {
        let n = self.points.len();
        (0..n)
            .map(|i| {
                let prev = if i > 0 { segment_normal(self.points[i - 1], self.points[i]) } else { None };
                let next = if i + 1 < n { segment_normal(self.points[i], self.points[i + 1]) } else { None };
                let normal = match (prev, next) {
                    (Some(a), Some(b)) => {
                        let m = add(a, b);
                        let len = m[0].hypot(m[1]);
                        if len > 1e-6 { scale(m, 1.0 / len) } else { a }
                    }
                    (Some(a), None) | (None, Some(a)) => a,
                    (None, None) => [0.0, 0.0],
                };
                add(self.points[i], scale(normal, by))
            })
            .collect()
    }
}

fn segment_normal(a: Point, b: Point) -> Option<Point> {
    let d = sub(b, a);
    let len = d[0].hypot(d[1]);
    if len < 1e-6 {
        None
    } else {
        Some([-d[1] / len, d[0] / len])
    }
}

pub fn push_vertex(out: &mut Vec<f32>, p: Point, extrude: Point) {
    out.extend_from_slice(&[p[0], p[1], extrude[0], extrude[1]]);
}

pub fn fill_rings(out: &mut Vec<f32>, rings: &[Vec<Point>]) -> bool {
    let mut flat: Vec<f64> = Vec::new();
    let mut holes: Vec<usize> = Vec::new();
    for (i, ring) in rings.iter().enumerate() {
        let mut ring: &[Point] = ring;
        if ring.len() > 1 && ring[0] == ring[ring.len() - 1] {
            ring = &ring[..ring.len() - 1];
        }
        if ring.len() < 3 {
            continue;
        }
        if i > 0 && !flat.is_empty() {
            holes.push(flat.len() / 2);
        }
        for p in ring {
            flat.push(p[0] as f64);
            flat.push(p[1] as f64);
        }
    }
    if flat.len() < 6 {
        return true;
    }
    match earcutr::earcut(&flat, &holes, 2) {
        Ok(indices) => {
            for idx in indices {
                push_vertex(out, [flat[idx * 2] as f32, flat[idx * 2 + 1] as f32], [0.0, 0.0]);
            }
            true
        }
        Err(_) => false,
    }
}

pub fn fill_circle(out: &mut Vec<f32>, center: Point, radius: f32) {
    const SEGMENTS: usize = 12;
    for i in 0..SEGMENTS {
        let a0 = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        push_vertex(out, center, [0.0, 0.0]);
        push_vertex(out, add(center, [a0.cos() * radius, a0.sin() * radius]), [0.0, 0.0]);
        push_vertex(out, add(center, [a1.cos() * radius, a1.sin() * radius]), [0.0, 0.0]);
    }
}

pub fn circle_outline(center: Point, radius: f32) -> Vec<Point> {
    const SEGMENTS: usize = 16;
    (0..=SEGMENTS)
        .map(|i| {
            let a = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            add(center, [a.cos() * radius, a.sin() * radius])
        })
        .collect()
}

pub fn stroke(out: &mut Vec<f32>, points: &[Point], width: f32, round_cap: bool) {
    if width <= 0.0 || points.len() < 2 {
        return;
    }
    let hw = width / 2.0;
    let mut normals: Vec<(Point, Point, Point)> = Vec::with_capacity(points.len());
    for w in points.windows(2) {
        if let Some(n) = segment_normal(w[0], w[1]) {
            normals.push((w[0], w[1], scale(n, hw)));
        }
    }
    for (i, &(a, b, n)) in normals.iter().enumerate() {
        let m = scale(n, -1.0);
        push_vertex(out, a, n);
        push_vertex(out, a, m);
        push_vertex(out, b, n);
        push_vertex(out, b, n);
        push_vertex(out, a, m);
        push_vertex(out, b, m);
        if let Some(&(_, _, next)) = normals.get(i + 1) {
            push_vertex(out, b, [0.0, 0.0]);
            push_vertex(out, b, n);
            push_vertex(out, b, next);
            push_vertex(out, b, [0.0, 0.0]);
            push_vertex(out, b, m);
            push_vertex(out, b, scale(next, -1.0));
        }
    }
    if round_cap {
        if let (Some(first), Some(last)) = (normals.first(), normals.last()) {
            cap(out, first.0, scale(first.2, -1.0));
            cap(out, last.1, last.2);
        }
    }
}

fn cap(out: &mut Vec<f32>, center: Point, from: Point) {
    const SEGMENTS: usize = 6;
    for i in 0..SEGMENTS {
        let a0 = std::f32::consts::PI * i as f32 / SEGMENTS as f32;
        let a1 = std::f32::consts::PI * (i + 1) as f32 / SEGMENTS as f32;
        push_vertex(out, center, [0.0, 0.0]);
        push_vertex(out, center, rotate(from, -a0));
        push_vertex(out, center, rotate(from, -a1));
    }
}

pub fn scanline_intervals(rings: &[Vec<Point>], y: f32) -> Vec<(f32, f32)> {
    let mut xs = Vec::new();
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let a = ring[i];
            let b = ring[(i + 1) % n];
            if (a[1] <= y) != (b[1] <= y) {
                let t = (y - a[1]) / (b[1] - a[1]);
                xs.push(a[0] + t * (b[0] - a[0]));
            }
        }
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    xs.chunks_exact(2).map(|c| (c[0], c[1])).collect()
}

pub fn bounds(rings: &[Vec<Point>]) -> Option<[f32; 4]> {
    let mut b: Option<[f32; 4]> = None;
    for p in rings.iter().flatten() {
        b = Some(match b {
            None => [p[0], p[1], p[0], p[1]],
            Some(r) => [r[0].min(p[0]), r[1].min(p[1]), r[2].max(p[0]), r[3].max(p[1])],
        });
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stroke_of_one_segment_is_two_triangles() {
        let mut out = Vec::new();
        stroke(&mut out, &[[0.0, 0.0], [10.0, 0.0]], 2.0, false);
        assert_eq!(out.len(), 6 * FLOATS_PER_VERTEX);
        assert_eq!(&out[0..4], &[0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn square_with_hole_fills_the_ring_only() {
        let outer = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let hole = vec![[4.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]];
        let mut out = Vec::new();
        assert!(fill_rings(&mut out, &[outer, hole]));
        let area: f32 = out
            .chunks_exact(3 * FLOATS_PER_VERTEX)
            .map(|t| {
                let (a, b, c) = ([t[0], t[1]], [t[4], t[5]], [t[8], t[9]]);
                ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() / 2.0
            })
            .sum();
        assert!((area - 96.0).abs() < 1e-3);
    }

    #[test]
    fn scanline_inside_a_square_spans_its_width() {
        let ring = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        assert_eq!(scanline_intervals(&[ring], 5.0), vec![(0.0, 10.0)]);
    }

    #[test]
    fn polyline_location_interpolates_along_length() {
        let line = Polyline::new(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
        assert_eq!(line.length(), 20.0);
        let (p, angle) = line.location(15.0).unwrap();
        assert_eq!(p, [10.0, 5.0]);
        assert!((angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }
}
