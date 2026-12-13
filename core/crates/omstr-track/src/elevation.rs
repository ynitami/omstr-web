use std::collections::{BTreeMap, BinaryHeap, HashMap};

use crate::geo::Xy;
use crate::map::Relief;

const SAMPLE_M: f64 = 5.0;
const REACH_M: f64 = 200.0;
const BUCKET_M: f64 = 50.0;
const CELL_M: f64 = 5.0;
const MAX_CELLS: f64 = 4_000_000.0;
const POINT_RAYS: usize = 16;
const REPRESENTATIVES: usize = 16;
const TICK_TOUCH_M: f64 = 3.0;
const ON_LINE_M: f64 = 2.0;
const TRACE_WINDOW_M: f64 = 15.0;
const TRACE_MIN_RISE_M: f64 = 1.0;

const PRIOR_WEIGHT: i64 = 1;
const RULE_WEIGHT: i64 = 10;
const SLOPE_TICK_WEIGHT: i64 = 20;
const RELIEF_CONTOUR_WEIGHT: i64 = 50;
const RELIEF_POINT_WEIGHT: i64 = 30;
const WATER_WEIGHT: i64 = 3;
const TRACE_WEIGHT: i64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Contour,
    Index,
    Form,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeightLine {
    pub points: Vec<Xy>,
    pub kind: LineKind,
    pub encloses: Option<Relief>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeightClues {
    pub lines: Vec<HeightLine>,
    pub slope_ticks: Vec<Vec<Xy>>,
    pub knolls: Vec<Xy>,
    pub hollows: Vec<Xy>,
    pub water: Vec<Vec<Vec<Xy>>>,
    pub spot_heights: Vec<(Xy, f64)>,
    pub traces: Vec<Vec<(Xy, f64)>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineHeight {
    pub height_m: f64,
    pub uphill_on_left: bool,
    pub direction_known: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Climb {
    pub up_m: f64,
    pub down_m: f64,
    pub unsure_m: f64,
}

impl Climb {
    pub fn expected_up_m(&self) -> f64 {
        self.up_m + self.unsure_m / 2.0
    }

    pub fn expected_down_m(&self) -> f64 {
        self.down_m + self.unsure_m / 2.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Heights {
    pub interval_m: f64,
    pub lines: Vec<LineHeight>,
    origin: Xy,
    cell_m: f64,
    width: usize,
    height: usize,
    values: Vec<f32>,
    known: Vec<f32>,
}

fn cross(p: Xy, q: Xy) -> f64 {
    p.x * q.y - p.y * q.x
}

fn left_normal(direction: Xy) -> Xy {
    Xy::new(-direction.y, direction.x)
}

fn signed_area(ring: &[Xy]) -> f64 {
    (0..ring.len()).map(|i| cross(ring[i], ring[(i + 1) % ring.len()])).sum::<f64>() / 2.0
}

fn inside(ring: &[Xy], p: Xy) -> bool {
    let mut result = false;
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            result = !result;
        }
    }
    result
}

fn is_closed(line: &[Xy]) -> bool {
    line.len() >= 4 && line[0].distance(line[line.len() - 1]) <= 1.0
}

fn up(uphill_on_left: bool, left: bool) -> bool {
    uphill_on_left == left
}

fn uphill_on_left_for(left: bool, side_is_up: bool) -> bool {
    left == side_is_up
}

struct Sample {
    at: Xy,
    direction: Xy,
}

fn samples(line: &[Xy], step_m: f64) -> Vec<Sample> {
    let total: f64 = line.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let count = (total / step_m).ceil().max(1.0) as usize;
    let spacing = total / count as f64;
    let mut result = Vec::new();
    let mut next = spacing / 2.0;
    let mut walked = 0.0;
    for pair in line.windows(2) {
        let length = pair[0].distance(pair[1]);
        let Some(direction) = (pair[1] - pair[0]).normalized() else { continue };
        while next <= walked + length && result.len() < count {
            result.push(Sample { at: pair[0] + direction.scale(next - walked), direction });
            next += spacing;
        }
        walked += length;
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    line: usize,
    left: bool,
    distance: f64,
}

struct LineIndex<'a> {
    lines: &'a [HeightLine],
    segments: Vec<(usize, Xy, Xy)>,
    buckets: HashMap<(i64, i64), Vec<usize>>,
}

impl<'a> LineIndex<'a> {
    fn key(p: Xy) -> (i64, i64) {
        ((p.x / BUCKET_M).floor() as i64, (p.y / BUCKET_M).floor() as i64)
    }

    fn keys(a: Xy, b: Xy) -> impl Iterator<Item = (i64, i64)> {
        let (low, high) = (Self::key(Xy::new(a.x.min(b.x), a.y.min(b.y))), Self::key(Xy::new(a.x.max(b.x), a.y.max(b.y))));
        (low.0..=high.0).flat_map(move |x| (low.1..=high.1).map(move |y| (x, y)))
    }

    fn new(lines: &'a [HeightLine]) -> LineIndex<'a> {
        let segments: Vec<(usize, Xy, Xy)> =
            lines.iter().enumerate().flat_map(|(index, line)| line.points.windows(2).map(move |pair| (index, pair[0], pair[1]))).collect();
        let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (index, &(_, a, b)) in segments.iter().enumerate() {
            for key in Self::keys(a, b) {
                buckets.entry(key).or_default().push(index);
            }
        }
        LineIndex { lines, segments, buckets }
    }

    fn near(&self, a: Xy, b: Xy) -> Vec<usize> {
        let mut found: Vec<usize> = Self::keys(a, b).filter_map(|key| self.buckets.get(&key)).flatten().copied().collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    fn cast(&self, from: Xy, direction: Xy, reach: f64, own: Option<usize>) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        let chunks = (reach / BUCKET_M).ceil() as usize;
        for chunk in 0..chunks {
            let end = (chunk as f64 + 1.0) * BUCKET_M;
            let near = self.near(from + direction.scale(chunk as f64 * BUCKET_M), from + direction.scale(end.min(reach)));
            for index in near {
                let (line, a, b) = self.segments[index];
                let edge = b - a;
                let denominator = cross(direction, edge);
                if denominator.abs() < 1e-12 {
                    continue;
                }
                let t = cross(a - from, edge) / denominator;
                let u = cross(a - from, direction) / denominator;
                let least = if Some(line) == own { 0.05 } else { 1e-9 };
                if !(t > least && t <= reach && (0.0..=1.0).contains(&u)) {
                    continue;
                }
                if best.is_none_or(|hit| t < hit.distance) {
                    best = Some(Hit { line, left: cross(edge, from - a) > 0.0, distance: t });
                }
            }
            if best.is_some_and(|hit| hit.distance <= end) {
                break;
            }
        }
        best
    }

    fn nearest(&self, p: Xy, within: f64) -> Option<(usize, Xy, Xy, f64)> {
        let margin = Xy::new(within, within);
        self.near(p - margin, p + margin)
            .into_iter()
            .map(|index| {
                let (line, a, b) = self.segments[index];
                (line, a, b, crate::geo::distance_to_segment(p, a, b))
            })
            .filter(|found| found.3 <= within)
            .min_by(|x, y| x.3.total_cmp(&y.3))
    }

    fn crossings(&self, p: Xy, q: Xy) -> Vec<(usize, bool)> {
        self.near(p, q)
            .into_iter()
            .filter_map(|index| {
                let (line, a, b) = self.segments[index];
                crate::terrain::segments_cross(p, q, a, b).then(|| (line, cross(b - a, q - a) > 0.0))
            })
            .collect()
    }

    fn surrounding(&self, p: Xy) -> Vec<Hit> {
        (0..POINT_RAYS)
            .filter_map(|ray| {
                let angle = std::f64::consts::TAU * ray as f64 / POINT_RAYS as f64;
                self.cast(p, Xy::new(angle.cos(), angle.sin()), REACH_M, None)
            })
            .collect()
    }

    fn is_form(&self, line: usize) -> bool {
        self.lines[line].kind == LineKind::Form
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vote {
    from: usize,
    from_left: bool,
    to: usize,
    to_left: bool,
}

#[derive(Default)]
struct Constraints {
    pairs: BTreeMap<(usize, usize), [i64; 2]>,
}

impl Constraints {
    fn want(&mut self, a: usize, b: usize, differ_parity: bool, weight: i64) {
        let key = (a.min(b), a.max(b));
        self.pairs.entry(key).or_insert([0, 0])[usize::from(differ_parity)] += weight;
    }

    fn net(&self, nodes: usize) -> Vec<Vec<(usize, bool, i64)>> {
        let mut adjacent = vec![Vec::new(); nodes];
        for (&(a, b), weights) in &self.pairs {
            let weight = (weights[1] - weights[0]).abs();
            if weight > 0 && a != b {
                let parity = weights[1] > weights[0];
                adjacent[a].push((b, parity, weight));
                adjacent[b].push((a, parity, weight));
            }
        }
        adjacent
    }
}

fn vote_rule(index: &LineIndex, vote: &Vote) -> (bool, i64) {
    let kinds = (index.lines[vote.from].kind, index.lines[vote.to].kind);
    let form = (kinds.0 == LineKind::Form, kinds.1 == LineKind::Form);
    let rank = (kinds.0 == LineKind::Index, kinds.1 == LineKind::Index);
    match (form, rank) {
        ((true, true), _) => (false, RULE_WEIGHT),
        ((true, false) | (false, true), _) => (true, RULE_WEIGHT),
        (_, (true, true)) => (false, RULE_WEIGHT),
        (_, (true, false) | (false, true)) => (true, RULE_WEIGHT),
        _ => (true, PRIOR_WEIGHT),
    }
}

fn orient(nodes: usize, constraints: &Constraints, ground: usize) -> (Vec<bool>, Vec<bool>) {
    let adjacent = constraints.net(nodes);
    let mut value: Vec<Option<bool>> = vec![None; nodes];
    let mut known = vec![false; nodes];
    let grow = |start: usize, start_value: bool, value: &mut Vec<Option<bool>>| -> Vec<usize> {
        let mut reached = vec![start];
        value[start] = Some(start_value);
        let mut heap: BinaryHeap<(i64, usize, usize, bool)> = adjacent[start].iter().map(|&(to, parity, weight)| (weight, start, to, parity)).collect();
        while let Some((_, from, to, parity)) = heap.pop() {
            if value[to].is_some() {
                continue;
            }
            let next = value[from].unwrap_or(false) ^ parity;
            value[to] = Some(next);
            reached.push(to);
            heap.extend(adjacent[to].iter().map(|&(onward, parity, weight)| (weight, to, onward, parity)));
        }
        reached
    };
    for node in grow(ground, false, &mut value) {
        known[node] = true;
    }
    let mut order: Vec<usize> = (0..nodes).collect();
    order.sort_by_key(|&node| std::cmp::Reverse(adjacent[node].iter().map(|edge| edge.2).sum::<i64>()));
    for node in order {
        if value[node].is_none() {
            grow(node, true, &mut value);
        }
    }
    let mut value: Vec<bool> = value.into_iter().map(|v| v.unwrap_or(true)).collect();
    for _ in 0..20 {
        let mut changed = false;
        for node in (0..nodes).filter(|&node| node != ground) {
            let violated = |own: bool| -> i64 {
                adjacent[node].iter().filter(|&&(other, parity, _)| (own ^ value[other]) != parity).map(|edge| edge.2).sum()
            };
            if violated(!value[node]) < violated(value[node]) {
                value[node] = !value[node];
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (value, known)
}

fn level_step(index: &LineIndex, vote: &Vote, uphill_on_left: &[bool]) -> i64 {
    let a = up(uphill_on_left[vote.from], vote.from_left);
    let b = up(uphill_on_left[vote.to], vote.to_left);
    let same_kind = index.is_form(vote.from) == index.is_form(vote.to);
    let step = if same_kind { 2 } else { 1 };
    match (a, b) {
        (true, false) => step,
        (false, true) => -step,
        _ if same_kind => 0,
        (true, true) => 1,
        (false, false) => -1,
    }
}

fn levels(index: &LineIndex, votes: &[Vote], uphill_on_left: &[bool]) -> (Vec<i64>, Vec<usize>) {
    let count = index.lines.len();
    let mut steps: BTreeMap<(usize, usize), BTreeMap<i64, i64>> = BTreeMap::new();
    for vote in votes {
        let step = level_step(index, vote, uphill_on_left);
        let (key, step) = if vote.from < vote.to { ((vote.from, vote.to), step) } else { ((vote.to, vote.from), -step) };
        *steps.entry(key).or_default().entry(step).or_insert(0) += 1;
    }
    let mut adjacent: Vec<Vec<(usize, i64, i64)>> = vec![Vec::new(); count];
    for (&(a, b), choices) in &steps {
        if let Some((&step, &weight)) = choices.iter().max_by_key(|(step, weight)| (**weight, std::cmp::Reverse(step.abs()))) {
            adjacent[a].push((b, step, weight));
            adjacent[b].push((a, -step, weight));
        }
    }
    let mut level: Vec<Option<i64>> = vec![None; count];
    let mut component = vec![usize::MAX; count];
    let mut components = 0;
    for start in 0..count {
        if level[start].is_some() {
            continue;
        }
        level[start] = Some(if index.is_form(start) { 1 } else { 0 });
        component[start] = components;
        let mut heap: BinaryHeap<(i64, usize, usize, i64)> = adjacent[start].iter().map(|&(to, step, weight)| (weight, start, to, step)).collect();
        while let Some((_, from, to, step)) = heap.pop() {
            if level[to].is_some() {
                continue;
            }
            level[to] = Some(level[from].unwrap_or(0) + step);
            component[to] = components;
            heap.extend(adjacent[to].iter().map(|&(onward, step, weight)| (weight, to, onward, step)));
        }
        components += 1;
    }
    (level.into_iter().map(|l| l.unwrap_or(0)).collect(), component)
}

impl Heights {
    pub fn flat(interval_m: f64) -> Heights {
        Heights { interval_m, lines: Vec::new(), origin: Xy::new(0.0, 0.0), cell_m: CELL_M, width: 0, height: 0, values: Vec::new(), known: Vec::new() }
    }

    pub fn build(clues: &HeightClues, interval_m: f64) -> Heights {
        let lines = &clues.lines;
        if lines.iter().all(|line| line.points.len() < 2) {
            return Heights::flat(interval_m);
        }
        let index = LineIndex::new(lines);
        let count = lines.len();
        let ground = count;
        let mut votes = Vec::new();
        for (from, line) in lines.iter().enumerate() {
            for sample in samples(&line.points, SAMPLE_M) {
                for from_left in [true, false] {
                    let normal = if from_left { left_normal(sample.direction) } else { left_normal(sample.direction).scale(-1.0) };
                    if let Some(hit) = index.cast(sample.at, normal, REACH_M, Some(from)) {
                        if hit.line != from {
                            votes.push(Vote { from, from_left, to: hit.line, to_left: hit.left });
                        }
                    }
                }
            }
        }
        let mut constraints = Constraints::default();
        for vote in &votes {
            let (differ, weight) = vote_rule(&index, vote);
            let parity = differ ^ !vote.from_left ^ !vote.to_left;
            constraints.want(vote.from, vote.to, parity, weight);
        }
        let mut clue = |line: usize, left: bool, side_is_up: bool, weight: i64| {
            constraints.want(line, ground, uphill_on_left_for(left, side_is_up), weight);
        };
        for tick in &clues.slope_ticks {
            let (Some(&first), Some(&last)) = (tick.first(), tick.last()) else { continue };
            let touch = |end: Xy| index.nearest(end, TICK_TOUCH_M).filter(|found| !index.is_form(found.0));
            let attached = match (touch(first), touch(last)) {
                (Some(a), Some(b)) if a.3 <= b.3 => Some((a, last)),
                (Some(_), Some(b)) => Some((b, first)),
                (Some(a), None) => Some((a, last)),
                (None, Some(b)) => Some((b, first)),
                (None, None) => None,
            };
            if let Some(((line, a, b, _), free)) = attached {
                clue(line, cross(b - a, free - a) > 0.0, false, SLOPE_TICK_WEIGHT);
            }
        }
        for (line, height_line) in lines.iter().enumerate() {
            if let (Some(relief), true) = (height_line.encloses, is_closed(&height_line.points)) {
                clue(line, signed_area(&height_line.points) > 0.0, relief == Relief::Knoll, RELIEF_CONTOUR_WEIGHT);
            }
        }
        for (points, side_is_up) in [(&clues.knolls, true), (&clues.hollows, false)] {
            for &p in points {
                let hits = index.surrounding(p);
                let Some(first) = hits.first() else { continue };
                if hits.len() * 4 >= POINT_RAYS * 3 && hits.iter().all(|hit| hit.line == first.line && hit.left == first.left) {
                    clue(first.line, first.left, side_is_up, RELIEF_POINT_WEIGHT);
                }
            }
        }
        for rings in &clues.water {
            for ring in rings.iter().filter(|ring| ring.len() >= 3) {
                let interior_left = signed_area(ring) > 0.0;
                let closed: Vec<Xy> = ring.iter().chain(ring.first()).copied().collect();
                for sample in samples(&closed, SAMPLE_M) {
                    let outward = if interior_left { left_normal(sample.direction).scale(-1.0) } else { left_normal(sample.direction) };
                    if let Some(hit) = index.cast(sample.at, outward, REACH_M, None) {
                        clue(hit.line, hit.left, false, WATER_WEIGHT);
                    }
                }
            }
        }
        for trace in &clues.traces {
            let along: Vec<f64> = std::iter::once(0.0)
                .chain(trace.windows(2).scan(0.0, |total, pair| {
                    *total += pair[0].0.distance(pair[1].0);
                    Some(*total)
                }))
                .collect();
            for k in 0..trace.len().saturating_sub(1) {
                let crossings = index.crossings(trace[k].0, trace[k + 1].0);
                if crossings.is_empty() {
                    continue;
                }
                let before = (0..=k).rev().find(|&i| along[i] <= along[k] - TRACE_WINDOW_M).unwrap_or(0);
                let after = (k + 1..trace.len()).find(|&i| along[i] >= along[k + 1] + TRACE_WINDOW_M).unwrap_or(trace.len() - 1);
                let rise = trace[after].1 - trace[before].1;
                if !(rise.abs() >= TRACE_MIN_RISE_M) {
                    continue;
                }
                for (line, entering_left) in crossings {
                    clue(line, entering_left, rise > 0.0, TRACE_WEIGHT);
                }
            }
        }
        let (mut uphill_on_left, known) = orient(count + 1, &constraints, ground);
        uphill_on_left.truncate(count);
        let (mut level, component) = levels(&index, &votes, &uphill_on_left);
        let components = component.iter().copied().max().map_or(0, |last| last + 1);
        let mut has_index = vec![false; components];
        for (c, has) in has_index.iter_mut().enumerate() {
            let members: Vec<usize> = (0..count).filter(|&line| component[line] == c).collect();
            let score = |shift: i64| -> usize {
                members
                    .iter()
                    .filter(|&&line| match lines[line].kind {
                        LineKind::Index => (level[line] + shift).rem_euclid(10) == 0,
                        LineKind::Contour => (level[line] + shift).rem_euclid(10) != 0,
                        LineKind::Form => false,
                    })
                    .count()
            };
            let shift = (0..5).map(|k| k * 2).max_by_key(|&shift| (score(shift), std::cmp::Reverse(shift))).unwrap_or(0);
            for &line in &members {
                level[line] += shift;
            }
            *has = members.iter().any(|&line| lines[line].kind == LineKind::Index);
        }
        let relative = |line: usize| level[line] as f64 * interval_m / 2.0;
        let mut offsets: Vec<Vec<f64>> = vec![Vec::new(); components];
        for &(p, height_m) in &clues.spot_heights {
            let on_line = index.nearest(p, ON_LINE_M).map(|(line, ..)| (line, 0.0));
            let beside = || {
                let hit = index.surrounding(p).into_iter().min_by(|a, b| a.distance.total_cmp(&b.distance))?;
                let band = if up(uphill_on_left[hit.line], hit.left) { interval_m / 4.0 } else { -interval_m / 4.0 };
                Some((hit.line, band))
            };
            let Some((line, band)) = on_line.or_else(beside) else { continue };
            offsets[component[line]].push(height_m - relative(line) - band);
        }
        let unit = |c: usize| if has_index[c] { 5.0 * interval_m } else { interval_m };
        let mut offset: Vec<Option<f64>> = offsets
            .iter_mut()
            .enumerate()
            .map(|(c, found)| {
                found.sort_by(f64::total_cmp);
                found.get(found.len() / 2).map(|middle| (middle / unit(c)).round() * unit(c))
            })
            .collect();
        let mut representatives: Vec<Vec<(Xy, usize)>> = vec![Vec::new(); components];
        for (line, height_line) in lines.iter().enumerate() {
            representatives[component[line]].extend(samples(&height_line.points, SAMPLE_M).into_iter().map(|sample| (sample.at, line)));
        }
        for found in &mut representatives {
            let stride = found.len().div_ceil(REPRESENTATIVES).max(1);
            *found = found.iter().step_by(stride).copied().collect();
        }
        if offset.iter().all(Option::is_none) {
            if let Some(largest) = (0..components).max_by_key(|&c| (representatives[c].len(), std::cmp::Reverse(c))) {
                offset[largest] = Some(0.0);
            }
        }
        let nearest = |from: usize, to: usize| -> Option<(f64, usize, usize)> {
            representatives[from]
                .iter()
                .flat_map(|&(p, own)| representatives[to].iter().map(move |&(q, other)| (p.distance(q), own, other)))
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        let mut closest: Vec<Option<(f64, usize, usize)>> = vec![None; components];
        let mut newly: Vec<usize> = (0..components).filter(|&c| offset[c].is_some()).collect();
        while !newly.is_empty() {
            for c in (0..components).filter(|&c| offset[c].is_none()) {
                for &placed in &newly {
                    if let Some(found) = nearest(c, placed) {
                        if closest[c].is_none_or(|best| found.0 < best.0) {
                            closest[c] = Some(found);
                        }
                    }
                }
            }
            let next = (0..components)
                .filter(|&c| offset[c].is_none())
                .filter_map(|c| closest[c].map(|found| (found, c)))
                .min_by(|a, b| a.0 .0.total_cmp(&b.0 .0));
            newly = match next {
                Some(((_, own, other), c)) => {
                    let placed = offset[component[other]].unwrap_or(0.0) + relative(other);
                    offset[c] = Some(((placed - relative(own)) / unit(c)).round() * unit(c));
                    vec![c]
                }
                None => Vec::new(),
            };
        }
        let offset: Vec<f64> = offset.into_iter().map(|o| o.unwrap_or(0.0)).collect();
        let line_heights: Vec<LineHeight> = (0..count)
            .map(|line| LineHeight {
                height_m: offset[component[line]] + relative(line),
                uphill_on_left: uphill_on_left[line],
                direction_known: known[line],
            })
            .collect();
        Heights::surface(lines, line_heights, interval_m)
    }

    fn surface(lines: &[HeightLine], line_heights: Vec<LineHeight>, interval_m: f64) -> Heights {
        let points = || lines.iter().flat_map(|line| line.points.iter());
        let min = points().fold(Xy::new(f64::INFINITY, f64::INFINITY), |m, p| Xy::new(m.x.min(p.x), m.y.min(p.y)));
        let max = points().fold(Xy::new(f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| Xy::new(m.x.max(p.x), m.y.max(p.y)));
        let area = (max.x - min.x + 2.0 * CELL_M) * (max.y - min.y + 2.0 * CELL_M);
        let cell_m = CELL_M.max((area / MAX_CELLS).sqrt());
        let origin = min - Xy::new(cell_m, cell_m);
        let width = ((max.x - origin.x) / cell_m).ceil() as usize + 2;
        let height = ((max.y - origin.y) / cell_m).ceil() as usize + 2;
        let mut heights =
            Heights { interval_m, lines: line_heights, origin, cell_m, width, height, values: vec![0.0; width * height], known: vec![0.0; width * height] };
        let mut sum = vec![(0.0f64, 0.0f64, 0u32); width * height];
        for (line, height_line) in lines.iter().enumerate() {
            let found = heights.lines[line];
            let mut last = usize::MAX;
            for pair in height_line.points.windows(2) {
                let steps = (pair[0].distance(pair[1]) / (cell_m * 0.25)).ceil().max(1.0) as usize;
                for step in 0..=steps {
                    let cell = heights.cell_index(pair[0] + (pair[1] - pair[0]).scale(step as f64 / steps as f64));
                    if cell != last {
                        sum[cell].0 += found.height_m;
                        sum[cell].1 += if found.direction_known { 1.0 } else { 0.0 };
                        sum[cell].2 += 1;
                        last = cell;
                    }
                }
            }
        }
        let mut fixed: Vec<Option<(f32, f32)>> = sum.iter().map(|&(h, k, n)| (n > 0).then(|| ((h / n as f64) as f32, (k / n as f64) as f32))).collect();
        heights.raise_tops(lines, &mut fixed);
        let values = solve(&fixed.iter().map(|f| f.map(|v| v.0)).collect::<Vec<_>>(), width, height);
        let known = solve(&fixed.iter().map(|f| f.map(|v| v.1)).collect::<Vec<_>>(), width, height);
        heights.values = values;
        heights.known = known;
        heights
    }

    fn raise_tops(&self, lines: &[HeightLine], fixed: &mut [Option<(f32, f32)>]) {
        let extent = |points: &[Xy]| {
            points.iter().fold((Xy::new(f64::INFINITY, f64::INFINITY), Xy::new(f64::NEG_INFINITY, f64::NEG_INFINITY)), |(l, h), p| {
                (Xy::new(l.x.min(p.x), l.y.min(p.y)), Xy::new(h.x.max(p.x), h.y.max(p.y)))
            })
        };
        let others: Vec<(Vec<Xy>, (Xy, Xy))> = lines
            .iter()
            .map(|line| (samples(&line.points, SAMPLE_M).into_iter().map(|s| s.at).collect(), extent(&line.points)))
            .collect();
        for (line, height_line) in lines.iter().enumerate() {
            let ring = &height_line.points;
            if !is_closed(ring) {
                continue;
            }
            let (low, high) = extent(ring);
            let within = |p: &Xy| p.x >= low.x && p.x <= high.x && p.y >= low.y && p.y <= high.y && inside(ring, *p);
            let overlaps = |(l, h): &(Xy, Xy)| l.x <= high.x && h.x >= low.x && l.y <= high.y && h.y >= low.y;
            if others.iter().enumerate().any(|(other, (points, bounds))| other != line && overlaps(bounds) && points.iter().any(within)) {
                continue;
            }
            let found = self.lines[line];
            let interior_up = up(found.uphill_on_left, signed_area(ring) > 0.0);
            let sign = if interior_up { 1.0 } else { -1.0 };
            let (c0, r0) = self.cell_of(low);
            let (c1, r1) = self.cell_of(high);
            let interior: Vec<(usize, f64)> = (r0..=r1)
                .flat_map(|r| (c0..=c1).map(move |c| (c, r)))
                .filter(|&(c, r)| fixed[r * self.width + c].is_none() && within(&self.center(c, r)))
                .map(|(c, r)| {
                    let p = self.center(c, r);
                    (r * self.width + c, ring.windows(2).map(|pair| crate::geo::distance_to_segment(p, pair[0], pair[1])).fold(f64::INFINITY, f64::min))
                })
                .collect();
            let deepest = interior.iter().map(|cell| cell.1).fold(0.0, f64::max);
            if !(deepest > 0.0) {
                continue;
            }
            let known = if found.direction_known { 1.0 } else { 0.0 };
            for (cell, distance) in interior {
                let share = 1.0 - (1.0 - distance / deepest).powi(2);
                fixed[cell] = Some(((found.height_m + sign * self.interval_m / 2.0 * share) as f32, known));
            }
        }
    }

    fn cell_of(&self, p: Xy) -> (usize, usize) {
        let column = ((p.x - self.origin.x) / self.cell_m).floor().clamp(0.0, (self.width - 1) as f64) as usize;
        let row = ((p.y - self.origin.y) / self.cell_m).floor().clamp(0.0, (self.height - 1) as f64) as usize;
        (column, row)
    }

    fn cell_index(&self, p: Xy) -> usize {
        let (column, row) = self.cell_of(p);
        row * self.width + column
    }

    fn center(&self, column: usize, row: usize) -> Xy {
        Xy::new(self.origin.x + (column as f64 + 0.5) * self.cell_m, self.origin.y + (row as f64 + 0.5) * self.cell_m)
    }

    fn sample(&self, field: &[f32], p: Xy) -> Option<f64> {
        if self.width == 0 {
            return None;
        }
        let x = ((p.x - self.origin.x) / self.cell_m - 0.5).clamp(0.0, (self.width - 1) as f64);
        let y = ((p.y - self.origin.y) / self.cell_m - 0.5).clamp(0.0, (self.height - 1) as f64);
        let (c0, r0) = (x.floor() as usize, y.floor() as usize);
        let (c1, r1) = ((c0 + 1).min(self.width - 1), (r0 + 1).min(self.height - 1));
        let (fx, fy) = (x - c0 as f64, y - r0 as f64);
        let at = |c: usize, r: usize| field[r * self.width + c] as f64;
        let top = at(c0, r0) * (1.0 - fx) + at(c1, r0) * fx;
        let bottom = at(c0, r1) * (1.0 - fx) + at(c1, r1) * fx;
        Some(top * (1.0 - fy) + bottom * fy)
    }

    pub fn height_at(&self, p: Xy) -> f64 {
        self.sample(&self.values, p).unwrap_or(0.0)
    }

    pub fn direction_known_at(&self, p: Xy) -> bool {
        self.sample(&self.known, p).is_some_and(|known| known >= 0.5)
    }

    pub fn gradient_at(&self, p: Xy) -> Xy {
        let d = self.cell_m;
        Xy::new(
            (self.height_at(p + Xy::new(d, 0.0)) - self.height_at(p - Xy::new(d, 0.0))) / (2.0 * d),
            (self.height_at(p + Xy::new(0.0, d)) - self.height_at(p - Xy::new(0.0, d))) / (2.0 * d),
        )
    }

    pub fn climb_between(&self, a: Xy, b: Xy) -> Climb {
        self.climb_along(&[a, b])
    }

    pub fn climb_along(&self, line: &[Xy]) -> Climb {
        let mut climb = Climb::default();
        for pair in line.windows(2) {
            let steps = (pair[0].distance(pair[1]) / (CELL_M / 2.0)).ceil().max(1.0) as usize;
            let mut previous = (self.height_at(pair[0]), self.direction_known_at(pair[0]));
            for step in 1..=steps {
                let p = pair[0] + (pair[1] - pair[0]).scale(step as f64 / steps as f64);
                let next = (self.height_at(p), self.direction_known_at(p));
                let rise = next.0 - previous.0;
                if previous.1 && next.1 {
                    if rise > 0.0 {
                        climb.up_m += rise;
                    } else {
                        climb.down_m -= rise;
                    }
                } else {
                    climb.unsure_m += rise.abs();
                }
                previous = next;
            }
        }
        climb
    }
}

const DIRECT_SOLVE_SIDE: usize = 16;

fn solve(fixed: &[Option<f32>], width: usize, height: usize) -> Vec<f32> {
    let direct = width <= DIRECT_SOLVE_SIDE && height <= DIRECT_SOLVE_SIDE;
    let mut values: Vec<f32> = if direct {
        let known: Vec<f32> = fixed.iter().flatten().copied().collect();
        let mean = if known.is_empty() { 0.0 } else { known.iter().sum::<f32>() / known.len() as f32 };
        vec![mean; width * height]
    } else {
        let across = if width > DIRECT_SOLVE_SIDE { 2 } else { 1 };
        let down = if height > DIRECT_SOLVE_SIDE { 2 } else { 1 };
        let (coarse_width, coarse_height) = (width.div_ceil(across), height.div_ceil(down));
        let coarse_cell = |cell: usize| ((cell / width) / down) * coarse_width + (cell % width) / across;
        let mut coarse_sum = vec![(0.0f32, 0u32); coarse_width * coarse_height];
        for (cell, value) in fixed.iter().enumerate() {
            if let Some(value) = value {
                let sum = &mut coarse_sum[coarse_cell(cell)];
                sum.0 += value;
                sum.1 += 1;
            }
        }
        let coarse_fixed: Vec<Option<f32>> = coarse_sum.iter().map(|&(sum, count)| (count > 0).then(|| sum / count as f32)).collect();
        let coarse = solve(&coarse_fixed, coarse_width, coarse_height);
        (0..width * height).map(|cell| coarse[coarse_cell(cell)]).collect()
    };
    for (value, fixed) in values.iter_mut().zip(fixed) {
        if let Some(fixed) = fixed {
            *value = *fixed;
        }
    }
    let iterations = if direct { 400 } else { 60 };
    let relaxation = 1.8f32;
    for _ in 0..iterations {
        for row in 0..height {
            for column in 0..width {
                let cell = row * width + column;
                if fixed[cell].is_some() {
                    continue;
                }
                let mut sum = 0.0;
                let mut count = 0.0;
                if column > 0 {
                    sum += values[cell - 1];
                    count += 1.0;
                }
                if column + 1 < width {
                    sum += values[cell + 1];
                    count += 1.0;
                }
                if row > 0 {
                    sum += values[cell - width];
                    count += 1.0;
                }
                if row + 1 < height {
                    sum += values[cell + width];
                    count += 1.0;
                }
                if count > 0.0 {
                    values[cell] += relaxation * (sum / count - values[cell]);
                }
            }
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(center: Xy, radius: f64) -> Vec<Xy> {
        (0..=48).map(|i| std::f64::consts::TAU * (i % 48) as f64 / 48.0).map(|a| center + Xy::new(a.cos(), a.sin()).scale(radius)).collect()
    }

    fn rings(kinds: [LineKind; 3]) -> HeightClues {
        let lines = [60.0, 40.0, 20.0]
            .into_iter()
            .zip(kinds)
            .map(|(radius, kind)| HeightLine { points: ring(Xy::new(0.0, 0.0), radius), kind, encloses: None })
            .collect();
        HeightClues { lines, ..HeightClues::default() }
    }

    fn plain_rings() -> HeightClues {
        rings([LineKind::Contour; 3])
    }

    fn rise_to_centre(clues: &HeightClues) -> (f64, bool) {
        let heights = Heights::build(clues, 5.0);
        (heights.height_at(Xy::new(0.0, 0.0)) - heights.height_at(Xy::new(70.0, 0.0)), heights.direction_known_at(Xy::new(0.0, 0.0)))
    }

    fn assert_hill(clues: &HeightClues) {
        let (rise, known) = rise_to_centre(clues);
        assert!(known && (11.5..=13.5).contains(&rise), "{rise} {known}");
    }

    fn assert_hollow(clues: &HeightClues) {
        let (rise, known) = rise_to_centre(clues);
        assert!(known && (-13.5..=-11.5).contains(&rise), "{rise} {known}");
    }

    #[test]
    fn rings_without_a_clue_keep_their_steepness_but_not_their_direction() {
        let (rise, known) = rise_to_centre(&plain_rings());
        assert!(!known);
        assert!((11.5..=13.5).contains(&rise.abs()), "{rise}");
    }

    #[test]
    fn a_knoll_or_a_pit_inside_the_innermost_ring_sets_the_direction() {
        let mut clues = plain_rings();
        clues.knolls.push(Xy::new(0.0, 0.0));
        assert_hill(&clues);
        let mut clues = plain_rings();
        clues.hollows.push(Xy::new(2.0, 1.0));
        assert_hollow(&clues);
    }

    #[test]
    fn a_knoll_between_two_rings_says_nothing() {
        let mut clues = plain_rings();
        clues.knolls.push(Xy::new(30.0, 0.0));
        assert!(!rise_to_centre(&clues).1);
    }

    #[test]
    fn slope_lines_point_downhill() {
        let mut clues = plain_rings();
        clues.slope_ticks.push(vec![Xy::new(40.0, 0.0), Xy::new(44.0, 0.0)]);
        assert_hill(&clues);
        let mut clues = plain_rings();
        clues.slope_ticks.push(vec![Xy::new(0.0, 36.0), Xy::new(0.0, 40.0)]);
        assert_hollow(&clues);
    }

    #[test]
    fn a_depression_contour_is_lower_inside() {
        let mut clues = plain_rings();
        clues.lines[2].encloses = Some(Relief::Hollow);
        assert_hollow(&clues);
        let mut reversed = plain_rings();
        reversed.lines[2].points.reverse();
        reversed.lines[2].encloses = Some(Relief::Knoll);
        assert_hill(&reversed);
    }

    #[test]
    fn water_lies_below_the_contours_around_it() {
        let mut clues = plain_rings();
        clues.water.push(vec![ring(Xy::new(0.0, 0.0), 10.0)]);
        assert_hollow(&clues);
    }

    #[test]
    fn a_barometric_track_tells_which_way_it_climbed() {
        let mut clues = plain_rings();
        clues.traces.push((0..=80).map(|i| (Xy::new(80.0 - i as f64, 3.0), 50.0 + i as f64 * 0.2)).collect());
        assert_hill(&clues);
        let mut clues = plain_rings();
        clues.traces.push((0..=80).map(|i| (Xy::new(80.0 - i as f64, 3.0), 50.0 - i as f64 * 0.2)).collect());
        assert_hollow(&clues);
    }

    #[test]
    fn an_index_contour_is_never_level_with_its_ordinary_neighbour() {
        let mut clues = rings([LineKind::Contour, LineKind::Index, LineKind::Contour]);
        clues.knolls.push(Xy::new(0.0, 0.0));
        let heights = Heights::build(&clues, 5.0);
        let levels: Vec<f64> = heights.lines.iter().map(|line| line.height_m).collect();
        assert_eq!(levels[1].rem_euclid(25.0), 0.0, "{levels:?}");
        assert_eq!([levels[1] - levels[0], levels[2] - levels[1]], [5.0, 5.0], "{levels:?}");
    }

    #[test]
    fn a_form_line_sits_half_an_interval_from_its_neighbours() {
        let mut clues = rings([LineKind::Contour, LineKind::Form, LineKind::Contour]);
        clues.knolls.push(Xy::new(0.0, 0.0));
        let heights = Heights::build(&clues, 5.0);
        let levels: Vec<f64> = heights.lines.iter().map(|line| line.height_m).collect();
        assert_eq!([levels[1] - levels[0], levels[2] - levels[1]], [2.5, 2.5], "{levels:?}");
    }

    #[test]
    fn a_spot_height_fixes_the_absolute_height() {
        let mut clues = plain_rings();
        clues.knolls.push(Xy::new(0.0, 0.0));
        clues.spot_heights.push((Xy::new(0.0, 40.0), 315.0));
        let heights = Heights::build(&clues, 5.0);
        assert!((heights.height_at(Xy::new(40.0, 0.0)) - 315.0).abs() < 0.5);
        assert!((heights.height_at(Xy::new(0.0, 0.0)) - 322.5).abs() < 1.0);
    }

    #[test]
    fn climb_is_counted_only_where_the_direction_is_known() {
        let mut clues = plain_rings();
        clues.knolls.push(Xy::new(0.0, 0.0));
        let climb = Heights::build(&clues, 5.0).climb_along(&[Xy::new(70.0, 0.0), Xy::new(0.0, 0.0), Xy::new(0.0, -70.0)]);
        assert!((11.5..=13.5).contains(&climb.up_m) && (11.5..=13.5).contains(&climb.down_m) && climb.unsure_m < 0.5, "{climb:?}");
        let unsure = Heights::build(&plain_rings(), 5.0).climb_along(&[Xy::new(70.0, 0.0), Xy::new(0.0, 0.0)]);
        assert!(unsure.up_m + unsure.down_m < 0.5 && (11.5..=13.5).contains(&unsure.unsure_m), "{unsure:?}");
    }

    #[test]
    fn a_map_without_contours_is_flat() {
        let heights = Heights::build(&HeightClues::default(), 5.0);
        assert_eq!(heights.height_at(Xy::new(10.0, 10.0)), 0.0);
        assert_eq!(heights.climb_between(Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)), Climb::default());
    }
}
