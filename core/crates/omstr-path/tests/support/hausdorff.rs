use super::measure::distance_to_segment;
use omstr_path::{Point, Polyline};

pub const DENSIFY_STEP: f64 = 0.01;

pub fn hausdorff(a: &[Polyline], b: &[Polyline]) -> f64 {
    directed(a, b).max(directed(b, a))
}

pub fn directed(from: &[Polyline], to: &[Polyline]) -> f64 {
    let source = segments(from);
    let target = segments(to);
    if source.is_empty() && target.is_empty() {
        return 0.0;
    }
    if source.is_empty() || target.is_empty() {
        return f64::INFINITY;
    }
    let target = Target::new(target);
    let mut worst: f64 = 0.0;
    let mut hint = 0;
    for (p, q) in source {
        let n = (p.distance(q) / DENSIFY_STEP).ceil().max(1.0) as usize;
        for i in 0..=n {
            let (d, chunk) = target.nearest(p.lerp(q, i as f64 / n as f64), hint);
            worst = worst.max(d);
            hint = chunk;
        }
    }
    worst
}

pub fn segments(lines: &[Polyline]) -> Vec<(Point, Point)> {
    let mut result = Vec::new();
    for line in lines {
        match line.points.as_slice() {
            [] => {}
            [only] => result.push((*only, *only)),
            points => {
                result.extend(points.windows(2).map(|w| (w[0], w[1])));
                if line.closed {
                    result.push((points[points.len() - 1], points[0]));
                }
            }
        }
    }
    result
}

const CHUNK: usize = 32;

struct Chunk {
    min: Point,
    max: Point,
    range: std::ops::Range<usize>,
}

struct Target {
    segments: Vec<(Point, Point)>,
    chunks: Vec<Chunk>,
}

impl Target {
    fn new(segments: Vec<(Point, Point)>) -> Self {
        let chunks = (0..segments.len())
            .step_by(CHUNK)
            .map(|start| {
                let range = start..(start + CHUNK).min(segments.len());
                let ends = segments[range.clone()].iter().flat_map(|(a, b)| [*a, *b]);
                let min = ends.clone().fold(Point::new(f64::INFINITY, f64::INFINITY), |m, p| Point::new(m.x.min(p.x), m.y.min(p.y)));
                let max = ends.fold(Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| Point::new(m.x.max(p.x), m.y.max(p.y)));
                Chunk { min, max, range }
            })
            .collect();
        Target { segments, chunks }
    }

    fn nearest(&self, p: Point, hint: usize) -> (f64, usize) {
        let mut best = (f64::INFINITY, hint);
        self.scan(p, &self.chunks[hint], &mut best);
        for (index, chunk) in self.chunks.iter().enumerate() {
            if index != hint && box_distance(p, chunk) < best.0 {
                self.scan(p, chunk, &mut best);
            }
        }
        best
    }

    fn scan(&self, p: Point, chunk: &Chunk, best: &mut (f64, usize)) {
        for (a, b) in &self.segments[chunk.range.clone()] {
            let d = distance_to_segment(p, *a, *b);
            if d < best.0 {
                *best = (d, chunk.range.start / CHUNK);
            }
        }
    }
}

fn box_distance(p: Point, chunk: &Chunk) -> f64 {
    let dx = (chunk.min.x - p.x).max(0.0).max(p.x - chunk.max.x);
    let dy = (chunk.min.y - p.y).max(0.0).max(p.y - chunk.max.y);
    dx.hypot(dy)
}
