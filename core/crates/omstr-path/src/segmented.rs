use crate::geometry::{bounds_of, Point, Rect};
use crate::path::{cubic_point, Path, PathElement};
use std::cell::RefCell;
use std::ops::RangeInclusive;
use std::rc::Rc;

pub const ARC_LENGTH_STEP: f64 = 0.05;
pub const NEAREST_STEP: f64 = 0.02;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathSegment {
    Line { to: Point },
    Cubic { control1: Point, control2: Point, to: Point },
}

impl PathSegment {
    pub fn end(&self) -> Point {
        match *self {
            PathSegment::Line { to } | PathSegment::Cubic { to, .. } => to,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
    pub start: Point,
    pub control1: Point,
    pub control2: Point,
    pub end: Point,
}

impl CubicBezier {
    pub fn new(start: Point, control1: Point, control2: Point, end: Point) -> Self {
        CubicBezier { start, control1, control2, end }
    }

    pub fn point(&self, t: f64) -> Point {
        cubic_point(self.start, self.control1, self.control2, self.end, t)
    }

    pub fn split(&self, t: f64) -> (CubicBezier, CubicBezier) {
        let p01 = self.start.lerp(self.control1, t);
        let p12 = self.control1.lerp(self.control2, t);
        let p23 = self.control2.lerp(self.end, t);
        let p012 = p01.lerp(p12, t);
        let p123 = p12.lerp(p23, t);
        let mid = p012.lerp(p123, t);
        (CubicBezier::new(self.start, p01, p012, mid), CubicBezier::new(mid, p123, p23, self.end))
    }

    pub fn portion(&self, t0: f64, t1: f64) -> CubicBezier {
        if t1 <= t0 {
            let p = self.point(t0);
            return CubicBezier::new(p, p, p, p);
        }
        let tail = self.split(t0).1;
        let local = if t0 >= 1.0 { 1.0 } else { (t1 - t0) / (1.0 - t0) };
        tail.split(local.clamp(0.0, 1.0)).0
    }

    fn control_net_length(&self) -> f64 {
        self.start.distance(self.control1) + self.control1.distance(self.control2) + self.control2.distance(self.end)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SegmentedPath {
    pub start: Point,
    pub segments: Vec<PathSegment>,
}

impl SegmentedPath {
    pub fn new(start: Point, segments: Vec<PathSegment>) -> Self {
        SegmentedPath { start, segments }
    }

    pub fn straight(a: Point, b: Point) -> Self {
        SegmentedPath::new(a, vec![PathSegment::Line { to: b }])
    }

    pub fn polyline(points: &[Point]) -> Self {
        let start = points.first().copied().unwrap_or(Point::ZERO);
        SegmentedPath::new(start, points.iter().skip(1).map(|p| PathSegment::Line { to: *p }).collect())
    }

    pub fn from_path(path: &Path) -> Option<SegmentedPath> {
        let mut start = None;
        let mut segments = Vec::new();
        for e in path.elements() {
            match *e {
                PathElement::MoveTo(p) => {
                    if start.is_some() {
                        return None;
                    }
                    start = Some(p);
                }
                PathElement::LineTo(to) => segments.push(PathSegment::Line { to }),
                PathElement::CubicTo(control1, control2, to) => segments.push(PathSegment::Cubic { control1, control2, to }),
                PathElement::QuadTo(..) | PathElement::Close => return None,
            }
        }
        start.map(|start| SegmentedPath::new(start, segments))
    }

    pub fn end(&self) -> Point {
        self.segments.last().map_or(self.start, |s| s.end())
    }

    pub fn to_path(&self) -> Path {
        let mut path = Path::new();
        path.move_to(self.start);
        for segment in &self.segments {
            match *segment {
                PathSegment::Line { to } => path.line_to(to),
                PathSegment::Cubic { control1, control2, to } => path.cubic_to(control1, control2, to),
            };
        }
        path
    }

    pub fn length(&self) -> f64 {
        ArcLengthTable::shared(self, ARC_LENGTH_STEP).total()
    }

    pub fn distance_to_bend(&self, index: usize) -> f64 {
        SegmentedPath::new(self.start, self.segments.iter().take(index + 1).copied().collect()).length()
    }

    pub fn bend_distances(&self) -> Vec<f64> {
        ArcLengthTable::shared(self, ARC_LENGTH_STEP).segment_ends()
    }

    pub fn points_at_distances(&self, distances: &[f64]) -> Vec<Point> {
        let table = ArcLengthTable::shared(self, ARC_LENGTH_STEP);
        distances
            .iter()
            .map(|s| {
                let (index, t) = table.locate(*s);
                self.point_on_segment(index, t)
            })
            .collect()
    }

    pub fn is_straight(&self) -> bool {
        matches!(self.segments.as_slice(), [PathSegment::Line { .. }])
    }

    pub fn point_at_distance(&self, s: f64) -> Point {
        let (index, t) = ArcLengthTable::shared(self, ARC_LENGTH_STEP).locate(s);
        self.point_on_segment(index, t)
    }

    pub fn flattened(&self, max_step: f64) -> Vec<Point> {
        ArcLengthTable::new(self, max_step).samples.iter().map(|s| s.point).collect()
    }

    pub fn trimmed(&self, a: f64, b: f64) -> Option<SegmentedPath> {
        let table = ArcLengthTable::shared(self, ARC_LENGTH_STEP);
        let lo = a.max(0.0);
        let hi = table.total().min(b);
        if hi - lo <= 1e-6 {
            return None;
        }
        let (i0, t0) = table.locate(lo);
        let (i1, t1) = table.locate(hi);
        let mut result = SegmentedPath::new(self.point_on_segment(i0, t0), Vec::new());
        for index in i0..=i1 {
            let from = if index == i0 { t0 } else { 0.0 };
            let to = if index == i1 { t1 } else { 1.0 };
            if to <= from {
                continue;
            }
            match self.segments[index] {
                PathSegment::Line { .. } => result.segments.push(PathSegment::Line { to: self.point_on_segment(index, to) }),
                PathSegment::Cubic { .. } => {
                    let piece = self.bezier(index).portion(from, to);
                    result.segments.push(PathSegment::Cubic { control1: piece.control1, control2: piece.control2, to: piece.end });
                }
            }
        }
        (!result.segments.is_empty()).then_some(result)
    }

    pub fn removing(&self, ranges: &[RangeInclusive<f64>]) -> Vec<SegmentedPath> {
        let total = self.length();
        let mut kept = Vec::new();
        let mut cursor = 0.0;
        for gap in merged(ranges) {
            if *gap.start() > cursor {
                kept.push(cursor..=gap.start().min(total));
            }
            cursor = f64::max(cursor, *gap.end());
        }
        if cursor < total {
            kept.push(cursor..=total);
        }
        kept.iter().filter_map(|r| self.trimmed(*r.start(), *r.end())).collect()
    }

    pub fn distance_leaving_circle(&self, center: Point, radius: f64) -> f64 {
        let table = ArcLengthTable::shared(self, ARC_LENGTH_STEP);
        let outside = |s: f64| {
            let (i, t) = table.locate(s);
            self.point_on_segment(i, t).distance(center) - radius
        };
        if outside(0.0) >= 0.0 {
            return 0.0;
        }
        let mut previous = table.samples[0];
        for sample in &table.samples[1..] {
            if sample.point.distance(center) >= radius {
                return refine(outside, previous.distance, sample.distance);
            }
            previous = *sample;
        }
        table.total()
    }

    pub fn distance_entering_circle(&self, center: Point, radius: f64) -> f64 {
        let table = ArcLengthTable::shared(self, ARC_LENGTH_STEP);
        let inside = |s: f64| {
            let (i, t) = table.locate(s);
            radius - self.point_on_segment(i, t).distance(center)
        };
        if inside(table.total()) <= 0.0 {
            return table.total();
        }
        let mut next = table.samples[table.samples.len() - 1];
        for sample in table.samples.iter().rev().skip(1) {
            if sample.point.distance(center) >= radius {
                return refine(inside, sample.distance, next.distance);
            }
            next = *sample;
        }
        0.0
    }

    pub fn inside_ranges_of_circle(&self, center: Point, radius: f64) -> Vec<RangeInclusive<f64>> {
        if self.control_bounds().is_some_and(|hull| distance_to_bounds(&hull, center) > radius + ROUNDING_SLACK) {
            return Vec::new();
        }
        let table = ArcLengthTable::shared(self, ARC_LENGTH_STEP);
        let f = |s: f64| {
            let (i, t) = table.locate(s);
            radius - self.point_on_segment(i, t).distance(center)
        };
        let mut ranges = Vec::new();
        let mut entered_at = (f(0.0) > 0.0).then_some(0.0);
        let mut previous = table.samples[0];
        for sample in &table.samples[1..] {
            let was_inside = previous.point.distance(center) < radius;
            let is_inside = sample.point.distance(center) < radius;
            if !was_inside && is_inside {
                entered_at = Some(refine(f, previous.distance, sample.distance));
            } else if was_inside && !is_inside {
                if let Some(start) = entered_at.take() {
                    ranges.push(start..=refine(|s| -f(s), previous.distance, sample.distance));
                }
            }
            previous = *sample;
        }
        if let Some(start) = entered_at {
            ranges.push(start..=table.total());
        }
        ranges
    }

    pub fn nearest(&self, point: Point) -> Nearest {
        self.nearest_finder().nearest(point)
    }

    pub fn nearest_finder(&self) -> NearestFinder {
        NearestFinder::new(ArcLengthTable::shared(self, NEAREST_STEP).samples.clone())
    }

    pub fn control_bounds(&self) -> Option<Rect> {
        let ends = self.segments.iter().flat_map(|segment| match *segment {
            PathSegment::Line { to } => [Some(to), None, None],
            PathSegment::Cubic { control1, control2, to } => [Some(control1), Some(control2), Some(to)],
        });
        bounds_of(std::iter::once(self.start).chain(ends.flatten()))
    }

    pub fn intersections(&self, other: &SegmentedPath) -> Vec<f64> {
        let mine = &ArcLengthTable::shared(self, ARC_LENGTH_STEP).samples;
        let theirs = &ArcLengthTable::shared(other, ARC_LENGTH_STEP).samples;
        let mut hits: Vec<f64> = Vec::new();
        for ab in mine.windows(2) {
            for cd in theirs.windows(2) {
                if let Some(u) = segment_intersection(ab[0].point, ab[1].point, cd[0].point, cd[1].point) {
                    let s = ab[0].distance + u * (ab[1].distance - ab[0].distance);
                    if !hits.iter().any(|h| (h - s).abs() < 0.01) {
                        hits.push(s);
                    }
                }
            }
        }
        hits.sort_by(f64::total_cmp);
        hits
    }

    pub fn tangent_angle_at_distance(&self, s: f64) -> f64 {
        let table = ArcLengthTable::shared(self, ARC_LENGTH_STEP);
        let at = |distance: f64| {
            let (index, t) = table.locate(distance);
            self.point_on_segment(index, t)
        };
        let a = at((s - 0.01).max(0.0));
        let b = at((s + 0.01).min(table.total()));
        (b.y - a.y).atan2(b.x - a.x)
    }

    fn segment_start(&self, index: usize) -> Point {
        if index == 0 {
            self.start
        } else {
            self.segments[index - 1].end()
        }
    }

    fn bezier(&self, index: usize) -> CubicBezier {
        let from = self.segment_start(index);
        match self.segments[index] {
            PathSegment::Cubic { control1, control2, to } => CubicBezier::new(from, control1, control2, to),
            PathSegment::Line { to } => CubicBezier::new(from, from.lerp(to, 1.0 / 3.0), from.lerp(to, 2.0 / 3.0), to),
        }
    }

    fn point_on_segment(&self, index: usize, t: f64) -> Point {
        if self.segments.is_empty() {
            return self.start;
        }
        match self.segments[index] {
            PathSegment::Line { to } => self.segment_start(index).lerp(to, t),
            PathSegment::Cubic { .. } => self.bezier(index).point(t),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    pub distance_along: f64,
    pub distance: f64,
}

pub(crate) fn merged(ranges: &[RangeInclusive<f64>]) -> Vec<RangeInclusive<f64>> {
    let mut sorted = ranges.to_vec();
    sorted.sort_by(|a, b| a.start().total_cmp(b.start()));
    let mut result: Vec<RangeInclusive<f64>> = Vec::new();
    for range in sorted {
        match result.last_mut() {
            Some(last) if range.start() <= last.end() => *last = *last.start()..=last.end().max(*range.end()),
            _ => result.push(range),
        }
    }
    result
}

fn refine(f: impl Fn(f64) -> f64, lo: f64, hi: f64) -> f64 {
    let (mut lo, mut hi) = (lo, hi);
    let rising = f(hi) > f(lo);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if (f(mid) > 0.0) == rising {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    (lo + hi) / 2.0
}

fn segment_intersection(p: Point, p2: Point, q: Point, q2: Point) -> Option<f64> {
    let (r, s) = (p2 - p, q2 - q);
    let denom = r.cross(s);
    if denom.abs() <= 1e-12 {
        return None;
    }
    let qp = q - p;
    let t = qp.cross(s) / denom;
    let u = qp.cross(r) / denom;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some(t)
}

#[derive(Clone, Copy, Debug)]
struct Sample {
    segment: usize,
    t: f64,
    distance: f64,
    point: Point,
}

const NEAREST_BLOCK_PAIRS: usize = 32;
const ROUNDING_SLACK: f64 = 1e-9;

pub struct NearestFinder {
    samples: Vec<Sample>,
    blocks: Vec<Rect>,
}

impl NearestFinder {
    fn new(samples: Vec<Sample>) -> Self {
        let pairs = samples.len().saturating_sub(1);
        let blocks = (0..pairs.div_ceil(NEAREST_BLOCK_PAIRS))
            .filter_map(|block| {
                let first = block * NEAREST_BLOCK_PAIRS;
                let last = (first + NEAREST_BLOCK_PAIRS).min(pairs);
                bounds_of(samples[first..=last].iter().map(|sample| sample.point))
            })
            .collect();
        NearestFinder { samples, blocks }
    }

    pub fn distance(&self, point: Point) -> f64 {
        let bounds: Vec<f64> = self.blocks.iter().map(|block| distance_to_bounds(block, point)).collect();
        let mut best = Nearest { distance_along: 0.0, distance: f64::INFINITY };
        let closest = bounds.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map(|(block, _)| block);
        if let Some(block) = closest {
            nearest_among(self.block_samples(block), point, &mut best);
        }
        for (block, bound) in bounds.iter().enumerate() {
            if Some(block) == closest || bound - ROUNDING_SLACK >= best.distance {
                continue;
            }
            nearest_among(self.block_samples(block), point, &mut best);
        }
        best.distance
    }

    fn block_samples(&self, block: usize) -> &[Sample] {
        let first = block * NEAREST_BLOCK_PAIRS;
        let last = (first + NEAREST_BLOCK_PAIRS).min(self.samples.len() - 1);
        &self.samples[first..=last]
    }

    pub fn nearest(&self, point: Point) -> Nearest {
        let mut best = Nearest { distance_along: 0.0, distance: f64::INFINITY };
        for (block, bounds) in self.blocks.iter().enumerate() {
            if distance_to_bounds(bounds, point) - ROUNDING_SLACK >= best.distance {
                continue;
            }
            nearest_among(self.block_samples(block), point, &mut best);
        }
        best
    }
}

fn nearest_among(samples: &[Sample], point: Point, best: &mut Nearest) {
    for pair in samples.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let ab = b.point - a.point;
        let len2 = ab.dot(ab);
        let u = if len2 > 0.0 { ((point - a.point).dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let d = a.point.lerp(b.point, u).distance(point);
        if d < best.distance {
            *best = Nearest { distance_along: a.distance + u * (b.distance - a.distance), distance: d };
        }
    }
}

fn distance_to_bounds(bounds: &Rect, point: Point) -> f64 {
    let dx = (bounds.min_x() - point.x).max(0.0).max(point.x - bounds.max_x());
    let dy = (bounds.min_y() - point.y).max(0.0).max(point.y - bounds.max_y());
    dx.hypot(dy)
}

struct ArcLengthTable {
    samples: Vec<Sample>,
}

const SHARED_TABLES: usize = 8;

struct SharedTable {
    start: Point,
    segments: Vec<PathSegment>,
    max_step: f64,
    table: Rc<ArcLengthTable>,
}

impl SharedTable {
    fn serves(&self, path: &SegmentedPath, max_step: f64) -> bool {
        self.max_step.to_bits() == max_step.to_bits()
            && same_point_bits(self.start, path.start)
            && self.segments.len() == path.segments.len()
            && self.segments.iter().zip(&path.segments).all(|(a, b)| same_segment_bits(a, b))
    }
}

fn same_point_bits(a: Point, b: Point) -> bool {
    a.x.to_bits() == b.x.to_bits() && a.y.to_bits() == b.y.to_bits()
}

fn same_segment_bits(a: &PathSegment, b: &PathSegment) -> bool {
    match (a, b) {
        (PathSegment::Line { to: a }, PathSegment::Line { to: b }) => same_point_bits(*a, *b),
        (PathSegment::Cubic { control1: a1, control2: a2, to: a3 }, PathSegment::Cubic { control1: b1, control2: b2, to: b3 }) => {
            same_point_bits(*a1, *b1) && same_point_bits(*a2, *b2) && same_point_bits(*a3, *b3)
        }
        _ => false,
    }
}

thread_local! {
    static SHARED: RefCell<Vec<SharedTable>> = const { RefCell::new(Vec::new()) };
}

impl ArcLengthTable {
    fn shared(path: &SegmentedPath, max_step: f64) -> Rc<ArcLengthTable> {
        SHARED.with_borrow_mut(|shared| {
            if let Some(index) = shared.iter().position(|kept| kept.serves(path, max_step)) {
                shared[..=index].rotate_right(1);
                return Rc::clone(&shared[0].table);
            }
            let table = Rc::new(ArcLengthTable::new(path, max_step));
            shared.insert(0, SharedTable { start: path.start, segments: path.segments.clone(), max_step, table: Rc::clone(&table) });
            shared.truncate(SHARED_TABLES);
            table
        })
    }

    fn new(path: &SegmentedPath, max_step: f64) -> Self {
        let mut samples = vec![Sample { segment: 0, t: 0.0, distance: 0.0, point: path.start }];
        let mut distance = 0.0;
        let mut previous = path.start;
        for (index, segment) in path.segments.iter().enumerate() {
            let steps = match segment {
                PathSegment::Line { to } => ((path.segment_start(index).distance(*to) / (max_step * 20.0)).ceil() as usize).clamp(1, 8192),
                PathSegment::Cubic { .. } => ((path.bezier(index).control_net_length() / max_step).ceil() as usize).clamp(16, 8192),
            };
            for step in 1..=steps {
                let t = step as f64 / steps as f64;
                let point = path.point_on_segment(index, t);
                distance += previous.distance(point);
                samples.push(Sample { segment: index, t, distance, point });
                previous = point;
            }
        }
        ArcLengthTable { samples }
    }

    fn total(&self) -> f64 {
        self.samples.last().map_or(0.0, |s| s.distance)
    }

    fn segment_ends(&self) -> Vec<f64> {
        let samples = &self.samples;
        (1..samples.len())
            .filter(|&index| samples.get(index + 1).is_none_or(|next| next.segment != samples[index].segment))
            .map(|index| samples[index].distance)
            .collect()
    }

    fn locate(&self, s: f64) -> (usize, f64) {
        if self.samples.len() <= 1 {
            return (0, 0.0);
        }
        if s <= 0.0 {
            return (self.samples[1].segment, 0.0);
        }
        if s >= self.total() {
            return (self.samples[self.samples.len() - 1].segment, 1.0);
        }
        let (mut lo, mut hi) = (0, self.samples.len() - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.samples[mid].distance < s {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let (a, b) = (self.samples[lo], self.samples[hi]);
        let from_t = if a.segment == b.segment { a.t } else { 0.0 };
        let span = b.distance - a.distance;
        let u = if span > 0.0 { (s - a.distance) / span } else { 0.0 };
        (b.segment, from_t + u * (b.t - from_t))
    }
}

pub mod circle_arcs {
    use super::merged;
    use crate::geometry::{Point, Rect};
    use crate::path::Path;
    use std::f64::consts::TAU;
    use std::ops::RangeInclusive;

    pub fn overlap_gap(center: Point, radius: f64, other_center: Point, other_radius: f64) -> Option<RangeInclusive<f64>> {
        let d = center.distance(other_center);
        if d <= 0.0 {
            return None;
        }
        let cosine = (radius * radius + d * d - other_radius * other_radius) / (2.0 * radius * d);
        if cosine.abs() >= 1.0 {
            return None;
        }
        let half = cosine.acos();
        let direction = (other_center.y - center.y).atan2(other_center.x - center.x);
        Some((direction - half)..=(direction + half))
    }

    pub fn visible_arcs(gaps: &[RangeInclusive<f64>]) -> Vec<RangeInclusive<f64>> {
        if gaps.is_empty() {
            return vec![0.0..=TAU];
        }
        let mut normalized = Vec::new();
        for gap in gaps {
            let mut lo = gap.start() % TAU;
            if lo < 0.0 {
                lo += TAU;
            }
            let hi = lo + (gap.end() - gap.start()).min(TAU);
            if hi > TAU {
                normalized.push(lo..=TAU);
                normalized.push(0.0..=(hi - TAU));
            } else {
                normalized.push(lo..=hi);
            }
        }
        let mut arcs = Vec::new();
        let mut cursor = 0.0;
        for gap in merged(&normalized) {
            if *gap.start() > cursor {
                arcs.push(cursor..=*gap.start());
            }
            cursor = f64::max(cursor, *gap.end());
        }
        if cursor < TAU {
            arcs.push(cursor..=TAU);
        }
        if arcs.len() > 1 && *arcs[0].start() == 0.0 && *arcs[arcs.len() - 1].end() == TAU {
            let last = arcs.pop().expect("more than one arc");
            arcs[0] = *last.start()..=(TAU + arcs[0].end());
        }
        arcs
    }

    pub fn path(center: Point, radius: f64, arcs: &[RangeInclusive<f64>]) -> Path {
        let mut path = Path::new();
        for arc in arcs {
            if arc.end() - arc.start() >= TAU - 1e-9 {
                path.add_ellipse(Rect::new(center.x - radius, center.y - radius, 2.0 * radius, 2.0 * radius));
            } else {
                path.move_to(Point::new(center.x + radius * arc.start().cos(), center.y + radius * arc.start().sin()));
                path.add_arc(center, radius, *arc.start(), *arc.end(), false);
            }
        }
        path
    }
}
