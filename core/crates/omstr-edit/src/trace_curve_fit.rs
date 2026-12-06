use std::collections::{BTreeSet, HashMap};

use crate::trace_preparation::{first_least, PreparedTrace, TracePiece, TraceRules, TraceVector};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TraceCubic {
    pub(crate) start: TraceVector,
    pub(crate) control1: TraceVector,
    pub(crate) control2: TraceVector,
    pub(crate) end: TraceVector,
}

impl TraceCubic {
    pub(crate) fn point(&self, t: f64) -> TraceVector {
        let u = 1.0 - t;
        self.start * (u * u * u) + self.control1 * (3.0 * u * u * t) + self.control2 * (3.0 * u * t * t) + self.end * (t * t * t)
    }

    pub(crate) fn derivative(&self, t: f64) -> TraceVector {
        let u = 1.0 - t;
        (self.control1 - self.start) * (3.0 * u * u) + (self.control2 - self.control1) * (6.0 * u * t) + (self.end - self.control2) * (3.0 * t * t)
    }

    pub(crate) fn second_derivative(&self, t: f64) -> TraceVector {
        (self.control2 - self.control1 * 2.0 + self.start) * (6.0 * (1.0 - t)) + (self.end - self.control2 * 2.0 + self.control1) * (6.0 * t)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CubicFit {
    pub(crate) curve: TraceCubic,
    pub(crate) max_deviation: f64,
    pub(crate) worst_index: usize,
}

impl TracePiece {
    pub(crate) fn fit(&self, lo: usize, hi: usize, leaving: TraceVector, arriving: TraceVector) -> CubicFit {
        let p0 = self.points[lo];
        let p3 = self.points[hi];
        let chord = p0.distance(p3);
        let mut parameters = self.chord_parameters(lo, hi);
        let mut curve = self.solve(lo, hi, &parameters, leaving, arriving, chord);
        for _ in 0..3 {
            parameters = self.reparameterised(lo, &parameters, &curve);
            curve = self.solve(lo, hi, &parameters, leaving, arriving, chord);
        }
        parameters = self.reparameterised(lo, &parameters, &curve);
        let (max_deviation, worst_index) = self.deviation(lo, hi, &curve, &parameters);
        CubicFit { curve, max_deviation, worst_index }
    }

    fn chord_parameters(&self, lo: usize, hi: usize) -> Vec<f64> {
        let mut cumulative = Vec::with_capacity(hi - lo + 1);
        cumulative.push(0.0);
        for i in lo..hi {
            let next = cumulative[cumulative.len() - 1] + self.points[i].distance(self.points[i + 1]);
            cumulative.push(next);
        }
        let total = cumulative[cumulative.len() - 1];
        if !(total > 0.0) {
            let last = usize::max(1, cumulative.len() - 1) as f64;
            return (0..cumulative.len()).map(|index| index as f64 / last).collect();
        }
        cumulative.iter().map(|length| length / total).collect()
    }

    fn solve(&self, lo: usize, hi: usize, parameters: &[f64], leaving: TraceVector, arriving: TraceVector, chord: f64) -> TraceCubic {
        let p0 = self.points[lo];
        let p3 = self.points[hi];
        let backward = -arriving;
        let mut c00 = 0.0;
        let mut c01 = 0.0;
        let mut c11 = 0.0;
        let mut x0 = 0.0;
        let mut x1 = 0.0;
        for (offset, &u) in parameters.iter().enumerate() {
            let v = 1.0 - u;
            let b0 = v * v * v;
            let b1 = 3.0 * u * v * v;
            let b2 = 3.0 * u * u * v;
            let b3 = u * u * u;
            let a1 = leaving * b1;
            let a2 = backward * b2;
            c00 += a1.dot(a1);
            c01 += a1.dot(a2);
            c11 += a2.dot(a2);
            let residual = self.points[lo + offset] - (p0 * (b0 + b1) + p3 * (b2 + b3));
            x0 += a1.dot(residual);
            x1 += a2.dot(residual);
        }
        let determinant = c00 * c11 - c01 * c01;
        let mut alpha1 = chord / 3.0;
        let mut alpha2 = chord / 3.0;
        if determinant.abs() > 1e-12 {
            let s1 = (x0 * c11 - x1 * c01) / determinant;
            let s2 = (c00 * x1 - c01 * x0) / determinant;
            if s1 > chord * 1e-3 && s2 > chord * 1e-3 {
                alpha1 = s1;
                alpha2 = s2;
            }
        }
        let limit = chord / 2.0;
        alpha1 = swift_min(alpha1, limit);
        alpha2 = swift_min(alpha2, limit);
        TraceCubic { start: p0, control1: p0 + leaving * alpha1, control2: p3 + backward * alpha2, end: p3 }
    }

    fn reparameterised(&self, lo: usize, parameters: &[f64], curve: &TraceCubic) -> Vec<f64> {
        parameters
            .iter()
            .enumerate()
            .map(|(offset, &u)| {
                let q = curve.point(u) - self.points[lo + offset];
                let d1 = curve.derivative(u);
                let d2 = curve.second_derivative(u);
                let denominator = d1.dot(d1) + q.dot(d2);
                if !(denominator.abs() > 1e-12) {
                    return u;
                }
                swift_min(swift_max(u - q.dot(d1) / denominator, 0.0), 1.0)
            })
            .collect()
    }

    fn deviation(&self, lo: usize, hi: usize, curve: &TraceCubic, parameters: &[f64]) -> (f64, usize) {
        let rough = curve.start.distance(curve.control1) + curve.control1.distance(curve.control2) + curve.control2.distance(curve.end);
        let count = i64::min(400, i64::max(8, (rough / 2.0) as i64));
        let polyline: Vec<TraceVector> = (0..=count).map(|k| curve.point(k as f64 / count as f64)).collect();
        let reach = i64::max(4, count / 8);
        let mut worst = 0.0;
        let mut worst_index = lo;
        let first = usize::max(lo, self.measured_lower());
        let last = usize::min(hi, self.measured_upper() - 1);
        for index in first..=last {
            let p = self.points[index];
            let guess = (parameters[index - lo] * count as f64).round() as i64;
            let mut nearest = f64::INFINITY;
            for k in i64::max(0, guess - reach)..i64::min(count, guess + reach) {
                let k = k as usize;
                nearest = swift_min(nearest, PreparedTrace::distance(p, polyline[k], polyline[k + 1]));
            }
            if nearest > worst {
                worst = nearest;
                worst_index = index;
            }
        }
        (worst, worst_index)
    }
}

fn swift_min(x: f64, y: f64) -> f64 {
    if y < x {
        y
    } else {
        x
    }
}

fn swift_max(x: f64, y: f64) -> f64 {
    if y >= x {
        y
    } else {
        x
    }
}

#[derive(Clone, Copy)]
struct Lobe {
    sign: f64,
    first: usize,
    last: usize,
    peak: f64,
}

#[derive(Clone, Copy)]
struct Candidate {
    index: usize,
    strength: f64,
}

fn strongest_first(candidates: &mut [Candidate]) {
    candidates.sort_by(|a, b| b.strength.partial_cmp(&a.strength).unwrap_or(std::cmp::Ordering::Equal));
}

pub(crate) fn split_candidates(piece: &TracePiece) -> (Vec<usize>, BTreeSet<usize>) {
    let reach = TraceRules::CURVATURE_REACH;
    let lo = (piece.measured_lower() + reach) as isize;
    let hi = piece.measured_upper() as isize - 1 - reach as isize;
    if lo > hi {
        return (Vec::new(), BTreeSet::new());
    }
    let (lo, hi) = (lo as usize, hi as usize);
    let curvature: HashMap<usize, f64> = (lo..=hi)
        .map(|index| (index, signed_curvature(piece.points[index - reach], piece.points[index], piece.points[index + reach])))
        .collect();
    let flat = 1.0 / TraceRules::STRAIGHT_RADIUS;
    let mut lobes: Vec<Lobe> = Vec::new();
    for index in lo..=hi {
        let k = curvature[&index];
        if !(k.abs() >= flat) {
            continue;
        }
        let sign = if k > 0.0 { 1.0 } else { -1.0 };
        match lobes.last_mut() {
            Some(last) if last.sign == sign => {
                last.last = index;
                last.peak = swift_max(last.peak, k.abs());
            }
            _ => lobes.push(Lobe { sign, first: index, last: index, peak: k.abs() }),
        }
    }
    let inflections: Vec<Candidate> = lobes
        .windows(2)
        .map(|pair| {
            let (before, after) = (pair[0], pair[1]);
            let index = if after.first == before.last + 1 {
                if curvature[&before.last].abs() <= curvature[&after.first].abs() {
                    before.last
                } else {
                    after.first
                }
            } else {
                (before.last + after.first) / 2
            };
            Candidate { index, strength: swift_min(before.peak, after.peak) }
        })
        .collect();
    let mut magnitudes: Vec<f64> = (lo..=hi).map(|index| curvature[&index].abs()).collect();
    magnitudes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = magnitudes[magnitudes.len() / 2];
    let mut peaks: Vec<Candidate> = (lo..=hi)
        .filter_map(|index| {
            let k = curvature[&index].abs();
            if !(k >= flat && k >= TraceRules::PEAK_RATIO * median) {
                return None;
            }
            let neighbourhood =
                usize::max(lo, index.saturating_sub(TraceRules::PEAK_SUPPRESSION))..=usize::min(hi, index + TraceRules::PEAK_SUPPRESSION);
            if !neighbourhood.clone().all(|other| curvature[&other].abs() <= k) {
                return None;
            }
            if neighbourhood.clone().any(|other| other < index && curvature[&other].abs() == k) {
                return None;
            }
            Some(Candidate { index, strength: k })
        })
        .collect();
    strongest_first(&mut peaks);
    peaks.truncate(TraceRules::MAXIMUM_PEAKS);
    let mut pooled: Vec<Candidate> = inflections.iter().copied().chain(peaks).collect();
    strongest_first(&mut pooled);
    pooled.truncate(TraceRules::MAXIMUM_CANDIDATES);
    let chosen: Vec<usize> = pooled.iter().map(|candidate| candidate.index).collect();
    let chosen_set: BTreeSet<usize> = chosen.iter().copied().collect();
    let inflection_set: BTreeSet<usize> = inflections.iter().map(|candidate| candidate.index).filter(|index| chosen_set.contains(index)).collect();
    let mut sorted = chosen;
    sorted.sort_unstable();
    (sorted, inflection_set)
}

fn signed_curvature(a: TraceVector, b: TraceVector, c: TraceVector) -> f64 {
    let denominator = a.distance(b) * b.distance(c) * a.distance(c);
    if !(denominator > 0.0) {
        return 0.0;
    }
    2.0 * (b - a).cross(c - b) / denominator
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TraceSpan {
    pub(crate) lo: usize,
    pub(crate) hi: usize,
    pub(crate) leaving: TraceVector,
    pub(crate) arriving: TraceVector,
    pub(crate) fit: CubicFit,
}

pub(crate) struct SplitTree {
    span: TraceSpan,
    children: Option<Box<(SplitTree, SplitTree)>>,
}

impl SplitTree {
    pub(crate) fn new(piece: &TracePiece, finest: f64) -> SplitTree {
        let last = piece.points.len() - 1;
        let fit = piece.fit(0, last, piece.start_tangent, piece.end_tangent);
        let span = TraceSpan { lo: 0, hi: last, leaving: piece.start_tangent, arriving: piece.end_tangent, fit };
        SplitTree::grown(piece, span, finest, 0)
    }

    fn grown(piece: &TracePiece, span: TraceSpan, finest: f64, depth: usize) -> SplitTree {
        if !(span.fit.max_deviation > finest) || depth >= TraceRules::MAXIMUM_SPLIT_DEPTH {
            return SplitTree { span, children: None };
        }
        let Some((left, right)) = SplitTree::best_split(&span, piece) else {
            return SplitTree { span, children: None };
        };
        let children = (SplitTree::grown(piece, left, finest, depth + 1), SplitTree::grown(piece, right, finest, depth + 1));
        SplitTree { span, children: Some(Box::new(children)) }
    }

    fn best_split(span: &TraceSpan, piece: &TracePiece) -> Option<(TraceSpan, TraceSpan)> {
        let margin = TraceRules::MINIMUM_SPAN_POINTS as isize;
        let lowest = isize::max(span.lo as isize + margin, piece.measured_lower() as isize);
        let highest = isize::min(span.hi as isize - margin, piece.measured_upper() as isize - 1);
        if lowest > highest {
            return None;
        }
        let mut choices: BTreeSet<usize> =
            piece.candidates.iter().copied().filter(|&index| (lowest..=highest).contains(&(index as isize))).collect();
        choices.insert(isize::min(isize::max(span.fit.worst_index as isize, lowest), highest) as usize);
        let mut best: Option<(f64, (TraceSpan, TraceSpan))> = None;
        for index in choices {
            let tangent = piece.tangent(index);
            let left = piece.fit(span.lo, index, span.leaving, tangent);
            let right = piece.fit(index, span.hi, tangent, span.arriving);
            let score = swift_max(left.max_deviation, right.max_deviation);
            if best.as_ref().is_none_or(|(best_score, _)| score < *best_score) {
                best = Some((
                    score,
                    (
                        TraceSpan { lo: span.lo, hi: index, leaving: span.leaving, arriving: tangent, fit: left },
                        TraceSpan { lo: index, hi: span.hi, leaving: tangent, arriving: span.arriving, fit: right },
                    ),
                ));
            }
        }
        best.map(|(_, pair)| pair)
    }

    fn leaves(&self, tolerance: f64) -> Vec<TraceSpan> {
        match &self.children {
            Some(children) if self.span.fit.max_deviation > tolerance => {
                let mut spans = children.0.leaves(tolerance);
                spans.extend(children.1.leaves(tolerance));
                spans
            }
            _ => vec![self.span],
        }
    }

    pub(crate) fn reduced(&self, tolerance: f64, piece: &TracePiece) -> Vec<TraceSpan> {
        let mut spans = self.leaves(tolerance);
        while spans.len() > 1 {
            let merges: Vec<(usize, TraceSpan)> = (0..(spans.len() - 1))
                .filter_map(|k| {
                    let a = spans[k];
                    let b = spans[k + 1];
                    if piece.inflections.contains(&a.hi) {
                        return None;
                    }
                    let fit = piece.fit(a.lo, b.hi, a.leaving, b.arriving);
                    if !(fit.max_deviation <= tolerance) {
                        return None;
                    }
                    Some((k, TraceSpan { lo: a.lo, hi: b.hi, leaving: a.leaving, arriving: b.arriving, fit }))
                })
                .collect();
            let Some((k, merged)) = first_least(&merges, |a, b| a.1.fit.max_deviation < b.1.fit.max_deviation) else {
                break;
            };
            spans.splice(k..=k + 1, [merged]);
        }
        spans
    }
}
