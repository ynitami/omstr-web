use std::collections::BTreeSet;
use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::leg_trace::LegTrace;
use crate::trace_curve_fit::split_candidates;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct TraceVector {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

impl TraceVector {
    pub(crate) const ZERO: TraceVector = TraceVector { x: 0.0, y: 0.0 };

    pub(crate) const fn new(x: f64, y: f64) -> TraceVector {
        TraceVector { x, y }
    }

    pub(crate) fn norm(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub(crate) fn unit(self) -> TraceVector {
        let n = self.norm();
        if n > 0.0 {
            self / n
        } else {
            TraceVector::ZERO
        }
    }

    pub(crate) fn dot(self, other: TraceVector) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub(crate) fn cross(self, other: TraceVector) -> f64 {
        self.x * other.y - self.y * other.x
    }

    pub(crate) fn normal(self) -> TraceVector {
        TraceVector::new(-self.y, self.x)
    }

    pub(crate) fn distance(self, other: TraceVector) -> f64 {
        (other - self).norm()
    }
}

impl Add for TraceVector {
    type Output = TraceVector;
    fn add(self, other: TraceVector) -> TraceVector {
        TraceVector::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for TraceVector {
    type Output = TraceVector;
    fn sub(self, other: TraceVector) -> TraceVector {
        TraceVector::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f64> for TraceVector {
    type Output = TraceVector;
    fn mul(self, scale: f64) -> TraceVector {
        TraceVector::new(self.x * scale, self.y * scale)
    }
}

impl Div<f64> for TraceVector {
    type Output = TraceVector;
    fn div(self, divisor: f64) -> TraceVector {
        TraceVector::new(self.x / divisor, self.y / divisor)
    }
}

impl Neg for TraceVector {
    type Output = TraceVector;
    fn neg(self) -> TraceVector {
        TraceVector::new(-self.x, -self.y)
    }
}

fn sum(points: &[TraceVector]) -> TraceVector {
    points.iter().fold(TraceVector::ZERO, |total, &point| total + point)
}

pub(crate) struct UsedTrace {
    pub(crate) start_center: TraceVector,
    pub(crate) end_center: TraceVector,
    pub(crate) points: Vec<TraceVector>,
    pub(crate) reaches_end: bool,
}

impl UsedTrace {
    pub(crate) fn length(&self) -> f64 {
        self.points.windows(2).map(|pair| pair[0].distance(pair[1])).fold(0.0, |total, step| total + step)
    }

    pub(crate) fn new(trace: &LegTrace, frame: &TraceFrame) -> Option<UsedTrace> {
        let raw: Vec<TraceVector> = trace.points.iter().map(|&point| frame.local(point)).collect();
        let start_center = frame.local(trace.start.center);
        let end_center = frame.local(trace.end.center);
        let start_radius = trace.start.radius / frame.map_per_point;
        let end_radius = trace.end.radius / frame.map_per_point;
        let inside_end = raw.iter().position(|point| point.distance(end_center) < end_radius);
        let window = &raw[0..=inside_end.unwrap_or(raw.len().wrapping_sub(1))];
        let last_inside_start = window.iter().rposition(|point| point.distance(start_center) < start_radius);
        let first_outside = last_inside_start.map_or(0, |inside| inside as isize + 1);
        let last_outside = if inside_end.is_none() { window.len() as isize - 1 } else { window.len() as isize - 2 };
        if first_outside > last_outside {
            return None;
        }
        let (first_outside, last_outside) = (first_outside as usize, last_outside as usize);
        let mut used = Vec::new();
        if let Some(inside) = last_inside_start {
            used.push(UsedTrace::crossing(window[inside], window[first_outside], start_center, start_radius));
        }
        used.extend_from_slice(&window[first_outside..=last_outside]);
        if inside_end.is_some() {
            if let Some(&last) = window.last() {
                used.push(UsedTrace::crossing(window[last_outside], last, end_center, end_radius));
            }
        }
        Some(UsedTrace { start_center, end_center, points: used, reaches_end: inside_end.is_some() })
    }

    pub(crate) fn crossing(a: TraceVector, b: TraceVector, center: TraceVector, radius: f64) -> TraceVector {
        let d = b - a;
        let f = a - center;
        let qa = d.dot(d);
        let qb = 2.0 * f.dot(d);
        let qc = f.dot(f) - radius * radius;
        if !(qa > 0.0) {
            return a;
        }
        let root = f64::max(0.0, qb * qb - 4.0 * qa * qc).sqrt();
        let candidates: Vec<f64> =
            [(-qb - root) / (2.0 * qa), (-qb + root) / (2.0 * qa)].into_iter().filter(|&t| (0.0..=1.0).contains(&t)).collect();
        let t = first_least(&candidates, |a, b| (a - 0.5).abs() < (b - 0.5).abs()).unwrap_or(0.5);
        a + d * t
    }
}

pub(crate) fn first_least<T: Copy>(items: &[T], less: impl Fn(T, T) -> bool) -> Option<T> {
    let mut iter = items.iter().copied();
    let mut best = iter.next()?;
    for item in iter {
        if less(item, best) {
            best = item;
        }
    }
    Some(best)
}

pub(crate) fn first_greatest<T: Copy>(items: &[T], less: impl Fn(T, T) -> bool) -> Option<T> {
    let mut iter = items.iter().copied();
    let mut best = iter.next()?;
    for item in iter {
        if less(best, item) {
            best = item;
        }
    }
    Some(best)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TraceCorner {
    pub(crate) index: usize,
    pub(crate) position: TraceVector,
    pub(crate) incoming: TraceVector,
    pub(crate) outgoing: TraceVector,
}

pub(crate) struct TracePiece {
    pub(crate) points: Vec<TraceVector>,
    pub(crate) start_tangent: TraceVector,
    pub(crate) end_tangent: TraceVector,
    pub(crate) candidates: Vec<usize>,
    pub(crate) inflections: BTreeSet<usize>,
}

impl TracePiece {
    pub(crate) fn measured_lower(&self) -> usize {
        1
    }

    pub(crate) fn measured_upper(&self) -> usize {
        usize::max(1, self.points.len().saturating_sub(1))
    }

    pub(crate) fn measured_points(&self) -> &[TraceVector] {
        &self.points[self.measured_lower()..self.measured_upper()]
    }

    pub(crate) fn tangent(&self, index: usize) -> TraceVector {
        let lo = usize::max(self.measured_lower(), index.saturating_sub(TraceRules::SPLIT_TANGENT_REACH));
        let hi = usize::min(self.measured_upper() - 1, index + TraceRules::SPLIT_TANGENT_REACH);
        let direction = (self.points[hi] - self.points[lo]).unit();
        if direction == TraceVector::ZERO {
            (self.points[self.points.len() - 1] - self.points[0]).unit()
        } else {
            direction
        }
    }
}

pub(crate) struct TraceRules;

impl TraceRules {
    pub(crate) const SPIKE_NEIGHBOUR_GAP: f64 = 3.0;
    pub(crate) const SMALL_MOVE: f64 = 2.0;
    pub(crate) const CORNER_ARM: usize = 8;
    pub(crate) const CORNER_CONFIRM_ARM: usize = 16;
    pub(crate) const CORNER_ANGLE: f64 = 40.0 * std::f64::consts::PI / 180.0;
    pub(crate) const CORNER_LINE_FAR: usize = 24;
    pub(crate) const CORNER_LINE_MINIMUM: usize = 4;
    pub(crate) const CORNER_END_MARGIN: usize = 24;
    pub(crate) const SMOOTHING_HALF_WINDOW: usize = 5;
    pub(crate) const CURVATURE_REACH: usize = 16;
    pub(crate) const STRAIGHT_RADIUS: f64 = 200.0;
    pub(crate) const PEAK_RATIO: f64 = 1.5;
    pub(crate) const PEAK_SUPPRESSION: usize = 8;
    pub(crate) const MAXIMUM_PEAKS: usize = 8;
    pub(crate) const MAXIMUM_CANDIDATES: usize = 12;
    pub(crate) const SPLIT_TANGENT_REACH: usize = 4;
    pub(crate) const MINIMUM_SPAN_POINTS: usize = 4;
    pub(crate) const MAXIMUM_SPLIT_DEPTH: usize = 14;
}

pub(crate) struct PreparedTrace {
    pub(crate) used: UsedTrace,
    pub(crate) corners: Vec<TraceCorner>,
    pub(crate) pieces: Vec<TracePiece>,
}

struct Line {
    centroid: TraceVector,
    direction: TraceVector,
}

impl PreparedTrace {
    pub(crate) fn new(used: UsedTrace) -> PreparedTrace {
        let thinned = PreparedTrace::dropping_small_moves(&PreparedTrace::despiked(&used.points));
        let path = PreparedTrace::resampled(&thinned);
        let corners = PreparedTrace::corners(&path);
        let pieces = PreparedTrace::pieces(&path, &corners, &used);
        PreparedTrace { used, corners, pieces }
    }

    pub(crate) fn straight_deviation(&self) -> f64 {
        let a = self.used.start_center;
        let b = self.used.end_center;
        let distances: Vec<f64> = self
            .pieces
            .iter()
            .flat_map(|piece| piece.measured_points().iter())
            .map(|&point| PreparedTrace::distance(point, a, b))
            .collect();
        first_greatest(&distances, |x, y| x < y).unwrap_or(0.0)
    }

    pub(crate) fn distance(p: TraceVector, a: TraceVector, b: TraceVector) -> f64 {
        let ab = b - a;
        let len2 = ab.dot(ab);
        #[expect(clippy::manual_clamp, reason = "clamp は NaN をそのまま返すが、ここでは max と min で NaN を範囲の端に寄せる")]
        let t = if len2 > 0.0 { f64::min(f64::max((p - a).dot(ab) / len2, 0.0), 1.0) } else { 0.0 };
        p.distance(a + ab * t)
    }

    pub(crate) fn despiked(points: &[TraceVector]) -> Vec<TraceVector> {
        if points.len() < 3 {
            return points.to_vec();
        }
        let mut result = points.to_vec();
        for i in 1..(points.len() - 1) {
            let before = points[i - 1];
            let here = points[i];
            let after = points[i + 1];
            if !(before.distance(after) <= TraceRules::SPIKE_NEIGHBOUR_GAP) {
                continue;
            }
            let across = (after - before).unit().normal();
            if across == TraceVector::ZERO {
                continue;
            }
            let mut offsets = [(before - here).dot(across), 0.0, (after - here).dot(across)];
            offsets.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            result[i] = here + across * offsets[1];
        }
        result
    }

    pub(crate) fn dropping_small_moves(points: &[TraceVector]) -> Vec<TraceVector> {
        let Some(&first) = points.first() else {
            return Vec::new();
        };
        let mut kept = vec![first];
        if points.len() > 2 {
            for &point in &points[1..points.len() - 1] {
                if point.distance(kept[kept.len() - 1]) >= TraceRules::SMALL_MOVE {
                    kept.push(point);
                }
            }
        }
        if points.len() > 1 {
            kept.push(points[points.len() - 1]);
        }
        kept
    }

    pub(crate) fn resampled(points: &[TraceVector]) -> Vec<TraceVector> {
        let Some(&first) = points.first() else {
            return Vec::new();
        };
        let mut previous = first;
        let mut result = vec![previous];
        let mut carried = 0.0;
        for &next in &points[1..] {
            let step = previous.distance(next);
            if !(step > 0.0) {
                continue;
            }
            let mut along = 1.0 - carried;
            while along <= step {
                result.push(previous + (next - previous) * (along / step));
                along += 1.0;
            }
            carried = step - (along - 1.0);
            previous = next;
        }
        if let (Some(&last), Some(&tail)) = (points.last(), result.last()) {
            if tail.distance(last) > 1e-9 {
                result.push(last);
            }
        }
        result
    }

    fn line_direction(points: &[TraceVector]) -> Line {
        let count = points.len() as f64;
        let centroid = sum(points) / count;
        let mut sxx = 0.0;
        let mut syy = 0.0;
        let mut sxy = 0.0;
        for &p in points {
            let d = p - centroid;
            sxx += d.x * d.x;
            syy += d.y * d.y;
            sxy += d.x * d.y;
        }
        let angle = 0.5 * f64::atan2(2.0 * sxy, sxx - syy);
        let mut direction = TraceVector::new(angle.cos(), angle.sin());
        if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
            if direction.dot(last - first) < 0.0 {
                direction = -direction;
            }
        }
        Line { centroid, direction }
    }

    #[expect(clippy::manual_clamp, reason = "clamp は NaN をそのまま返すが、ここでは max と min で NaN を範囲の端に寄せる")]
    fn turn(path: &[TraceVector], index: usize, arm: usize) -> f64 {
        let back = PreparedTrace::line_direction(&path[(index - arm)..=index]).direction;
        let forward = PreparedTrace::line_direction(&path[index..=(index + arm)]).direction;
        f64::min(f64::max(back.dot(forward), -1.0), 1.0).acos()
    }

    pub(crate) fn corners(path: &[TraceVector]) -> Vec<TraceCorner> {
        let margin = TraceRules::CORNER_END_MARGIN;
        if !(path.len() > 2 * margin + 1) {
            return Vec::new();
        }
        let mut runs: Vec<Vec<(usize, f64)>> = Vec::new();
        let mut previous: Option<usize> = None;
        for index in margin..=(path.len() - 1 - margin) {
            let turn = PreparedTrace::turn(path, index, TraceRules::CORNER_ARM);
            if !(turn >= TraceRules::CORNER_ANGLE
                && PreparedTrace::turn(path, index, TraceRules::CORNER_CONFIRM_ARM) >= TraceRules::CORNER_ANGLE)
            {
                continue;
            }
            match previous {
                Some(previous) if index - previous <= TraceRules::CORNER_ARM => runs.last_mut().unwrap().push((index, turn)),
                _ => runs.push(vec![(index, turn)]),
            }
            previous = Some(index);
        }
        let indices: Vec<usize> =
            runs.iter().filter_map(|run| first_greatest(run, |a, b| a.1 < b.1).map(|(index, _)| index)).collect();
        indices
            .iter()
            .enumerate()
            .map(|(order, &index)| {
                let previous_corner = if order > 0 { indices[order - 1] } else { 0 };
                let next_corner = if order + 1 < indices.len() { indices[order + 1] } else { path.len() - 1 };
                PreparedTrace::corner(path, index, previous_corner, next_corner)
            })
            .collect()
    }

    fn corner(path: &[TraceVector], index: usize, previous_corner: usize, next_corner: usize) -> TraceCorner {
        let near = TraceRules::CORNER_ARM;
        let far = TraceRules::CORNER_LINE_FAR;
        let back_low = usize::max(index.saturating_sub(far), previous_corner) as isize;
        let back_high = index as isize - near as isize;
        let back = if back_high - back_low >= TraceRules::CORNER_LINE_MINIMUM as isize {
            PreparedTrace::line_direction(&path[back_low as usize..=back_high as usize])
        } else {
            Line { centroid: path[index - near], direction: (path[index] - path[index - near]).unit() }
        };
        let forward_low = (index + near) as isize;
        let forward_high = usize::min(index + far, next_corner) as isize;
        let forward = if forward_high - forward_low >= TraceRules::CORNER_LINE_MINIMUM as isize {
            PreparedTrace::line_direction(&path[forward_low as usize..=forward_high as usize])
        } else {
            Line { centroid: path[index + near], direction: (path[index + near] - path[index]).unit() }
        };
        let mut position = path[index];
        let denominator = back.direction.cross(forward.direction);
        if denominator.abs() > (10.0 * std::f64::consts::PI / 180.0).sin() {
            let s = (forward.centroid - back.centroid).cross(forward.direction) / denominator;
            let meeting = back.centroid + back.direction * s;
            if meeting.distance(path[index]) <= far as f64 {
                position = meeting;
            }
        }
        TraceCorner { index, position, incoming: back.direction, outgoing: forward.direction }
    }

    fn smoothed(points: &[TraceVector]) -> Vec<TraceVector> {
        let hi = points.len() - 1;
        (0..points.len())
            .map(|i| {
                let a = i.saturating_sub(TraceRules::SMOOTHING_HALF_WINDOW);
                let b = usize::min(hi, i + TraceRules::SMOOTHING_HALF_WINDOW);
                sum(&points[a..=b]) / (b - a + 1) as f64
            })
            .collect()
    }

    fn pieces(path: &[TraceVector], corners: &[TraceCorner], used: &UsedTrace) -> Vec<TracePiece> {
        let mut bounds = vec![0];
        bounds.extend(corners.iter().map(|corner| corner.index));
        bounds.push(path.len() - 1);
        (0..(bounds.len() - 1))
            .map(|k| {
                let start_corner = if k > 0 { Some(corners[k - 1]) } else { None };
                let end_corner = corners.get(k).copied();
                let lo = bounds[k] + if start_corner.is_none() { 0 } else { TraceRules::CORNER_ARM };
                let hi = bounds[k + 1] as isize - if end_corner.is_none() { 0 } else { TraceRules::CORNER_ARM as isize };
                let interior =
                    if lo as isize <= hi { PreparedTrace::smoothed(&path[lo..=hi as usize]) } else { Vec::new() };
                let start_tangent = match start_corner {
                    Some(corner) => corner.outgoing,
                    None => (interior[usize::min(TraceRules::CORNER_ARM, interior.len() - 1)] - interior[0]).unit(),
                };
                let end_tangent = if let Some(corner) = end_corner {
                    corner.incoming
                } else if used.reaches_end {
                    (interior[interior.len() - 1] - interior[(interior.len() - 1).saturating_sub(TraceRules::CORNER_ARM)]).unit()
                } else {
                    (used.end_center - interior[interior.len() - 1]).unit()
                };
                let mut points = vec![start_corner.map_or(used.start_center, |corner| corner.position)];
                points.extend(interior);
                points.push(end_corner.map_or(used.end_center, |corner| corner.position));
                let mut piece =
                    TracePiece { points, start_tangent, end_tangent, candidates: Vec::new(), inflections: BTreeSet::new() };
                let (candidates, inflections) = split_candidates(&piece);
                piece.candidates = candidates;
                piece.inflections = inflections;
                piece
            })
            .collect()
    }
}

pub(crate) struct TraceFrame {
    pub(crate) origin: omstr_model::primitives::MapPoint,
    pub(crate) map_per_point: f64,
}

impl TraceFrame {
    pub(crate) fn local(&self, point: omstr_model::primitives::MapPoint) -> TraceVector {
        TraceVector::new((point.x - self.origin.x) / self.map_per_point, (point.y - self.origin.y) / self.map_per_point)
    }

    pub(crate) fn map(&self, vector: TraceVector) -> omstr_model::primitives::MapPoint {
        omstr_model::primitives::MapPoint::new(self.origin.x + vector.x * self.map_per_point, self.origin.y + vector.y * self.map_per_point)
    }
}
