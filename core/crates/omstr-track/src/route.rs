use std::cmp::Reverse;
use std::collections::BinaryHeap;

use serde::{Deserialize, Serialize};

use crate::elevation::{Climb, Heights};
use crate::geo::Xy;
use crate::map::Vegetation;
use crate::terrain::{segments_cross, Terrain};

pub const GENTLE_DESCENT_GAIN: f64 = 1.5;
pub const STEEP_DESCENT_FROM: f64 = 0.2;
pub const STEEP_DESCENT_PER_GRADIENT: f64 = 6.0;
pub const TOO_STEEP_GRADIENT: f64 = 0.6;
pub const TOO_STEEP_FACTOR: f64 = 25.0;

pub const MAX_GRID_CELLS: f64 = 20_000_000.0;

const NEAREST_OPEN_REACH: isize = 20;

const BLOCKED_STEP_COST: f64 = 1e9;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CostModel {
    pub open: f64,
    pub forest: f64,
    pub slow: f64,
    pub walk: f64,
    pub fight: f64,
    pub path: f64,
    pub climb_per_m: f64,
    pub path_tolerance_m: f64,
}

impl Default for CostModel {
    fn default() -> Self {
        CostModel { open: 0.9, forest: 1.0, slow: 1.35, walk: 2.0, fight: 4.0, path: 0.8, climb_per_m: 8.0, path_tolerance_m: 8.0 }
    }
}

impl CostModel {
    pub fn per_metre(&self, class: Vegetation) -> f64 {
        match class {
            Vegetation::Open => self.open,
            Vegetation::Forest => self.forest,
            Vegetation::Slow => self.slow,
            Vegetation::Walk => self.walk,
            Vegetation::Fight => self.fight,
        }
    }

    pub fn along_slope(&self, gradient: f64) -> f64 {
        let descent = -gradient;
        if gradient >= 0.0 {
            1.0 + self.climb_per_m * gradient
        } else if descent <= STEEP_DESCENT_FROM {
            1.0 - GENTLE_DESCENT_GAIN * descent
        } else {
            1.0 - GENTLE_DESCENT_GAIN * STEEP_DESCENT_FROM + STEEP_DESCENT_PER_GRADIENT * (descent - STEEP_DESCENT_FROM)
        }
    }

    pub fn slope_factor(&self, gradient: f64, steepness: f64, direction_known: bool) -> f64 {
        if steepness.max(gradient.abs()) > TOO_STEEP_GRADIENT {
            return TOO_STEEP_FACTOR;
        }
        let along = if direction_known { self.along_slope(gradient) } else { (self.along_slope(gradient) + self.along_slope(-gradient)) / 2.0 };
        let across = (steepness * steepness - gradient * gradient).max(0.0).sqrt();
        along * (1.0 + across)
    }

    pub fn least_slope_factor(&self) -> f64 {
        (1.0 - GENTLE_DESCENT_GAIN * STEEP_DESCENT_FROM).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RouteProfile {
    pub distance_m: f64,
    pub path_m: f64,
    pub open_m: f64,
    pub rough_m: f64,
    pub contour_crossings: usize,
    pub climb: Climb,
    pub equivalent_m: f64,
}

impl RouteProfile {
    pub fn path_share(&self) -> f64 {
        self.path_m / self.distance_m.max(1.0)
    }

    pub fn rough_share(&self) -> f64 {
        self.rough_m / self.distance_m.max(1.0)
    }
}

fn slope_between(heights: &Heights, model: &CostModel, a: Xy, b: Xy) -> f64 {
    let length = a.distance(b);
    if !(length > 0.0) {
        return 1.0;
    }
    let middle = (a + b).scale(0.5);
    let gradient = (heights.height_at(b) - heights.height_at(a)) / length;
    model.slope_factor(gradient, heights.gradient_at(middle).length(), heights.direction_known_at(middle))
}

pub fn profile(terrain: &Terrain, model: &CostModel, line: &[Xy]) -> RouteProfile {
    let mut result = RouteProfile::default();
    let heights = terrain.heights();
    for pair in line.windows(2) {
        let length = pair[0].distance(pair[1]);
        let steps = (length / 2.0).ceil().max(1.0) as usize;
        for step in 0..steps {
            let at = |share: f64| pair[0] + (pair[1] - pair[0]).scale(share / steps as f64);
            let p = at(step as f64 + 0.5);
            let piece = length / steps as f64;
            let slope = slope_between(heights, model, at(step as f64), at(step as f64 + 1.0));
            result.distance_m += piece;
            if terrain.distance_to_path(p, model.path_tolerance_m).is_some() {
                result.path_m += piece;
                result.equivalent_m += piece * model.path * slope;
                continue;
            }
            let class = terrain.vegetation_at(p);
            match class {
                Vegetation::Open => result.open_m += piece,
                Vegetation::Slow | Vegetation::Walk | Vegetation::Fight => result.rough_m += piece,
                Vegetation::Forest => {}
            }
            result.equivalent_m += piece * model.per_metre(class) * slope;
        }
        result.contour_crossings += terrain.contour_crossings(pair[0], pair[1]);
    }
    result.climb = heights.climb_along(line);
    result
}

pub struct CostGrid {
    origin: Xy,
    cell_m: f64,
    width: usize,
    height: usize,
    factor: Vec<f32>,
    elevation: Vec<f32>,
    slope: Vec<(f32, f32)>,
    known: Vec<bool>,
    model: CostModel,
    blocking_edges: Vec<(Xy, Xy)>,
    edges_near_cell: Vec<Vec<u32>>,
}

impl CostGrid {
    pub fn cell_count(min: Xy, max: Xy, cell_m: f64) -> f64 {
        (((max.x - min.x) / cell_m).ceil() + 1.0) * (((max.y - min.y) / cell_m).ceil() + 1.0)
    }

    pub fn build(terrain: &Terrain, model: &CostModel, min: Xy, max: Xy, cell_m: f64) -> CostGrid {
        let width = ((max.x - min.x) / cell_m).ceil() as usize + 1;
        let height = ((max.y - min.y) / cell_m).ceil() as usize + 1;
        let mut grid = CostGrid {
            origin: min,
            cell_m,
            width,
            height,
            factor: vec![0.0; width * height],
            elevation: vec![0.0; width * height],
            slope: vec![(0.0, 0.0); width * height],
            known: vec![false; width * height],
            model: *model,
            blocking_edges: terrain.blocking_edges().collect(),
            edges_near_cell: vec![Vec::new(); width * height],
        };
        for row in 0..height {
            for column in 0..width {
                let p = grid.center(column, row);
                let factor = if terrain.is_impassable(p) { f64::INFINITY } else { model.per_metre(terrain.vegetation_at(p)) };
                let cell = row * width + column;
                let heights = terrain.heights();
                let slope = heights.gradient_at(p);
                grid.factor[cell] = factor as f32;
                grid.elevation[cell] = heights.height_at(p) as f32;
                grid.slope[cell] = (slope.x as f32, slope.y as f32);
                grid.known[cell] = heights.direction_known_at(p);
            }
        }
        for path in terrain.paths() {
            for cell in grid.cells_along(path) {
                if grid.factor[cell].is_finite() {
                    grid.factor[cell] = grid.factor[cell].min(model.path as f32);
                }
            }
        }
        for (index, &(p, q)) in grid.blocking_edges.iter().enumerate() {
            let mut near: Vec<usize> = grid.cells_along(&[p, q]).into_iter().flat_map(|cell| grid.neighbourhood(cell)).collect();
            near.sort_unstable();
            near.dedup();
            for cell in near {
                grid.edges_near_cell[cell].push(index as u32);
            }
        }
        let outlines: Vec<Vec<Xy>> = terrain.impassable_rings().map(|ring| ring.iter().chain(ring.first()).copied().collect()).collect();
        for line in terrain.barriers().chain(outlines.iter().map(Vec::as_slice)) {
            for cell in grid.cells_along(line) {
                grid.factor[cell] = f32::INFINITY;
            }
        }
        grid
    }

    pub fn scale_cells(&mut self, by: impl Fn(Xy) -> f64) {
        for row in 0..self.height {
            for column in 0..self.width {
                let cell = row * self.width + column;
                self.factor[cell] = (self.factor[cell] as f64 * by(self.center(column, row))) as f32;
            }
        }
    }

    fn slope_factor(&self, from: usize, to: usize, rise: f64, length: f64) -> f64 {
        let (a, b) = (self.slope[from], self.slope[to]);
        let steepness = Xy::new((a.0 + b.0) as f64 / 2.0, (a.1 + b.1) as f64 / 2.0).length();
        self.model.slope_factor(rise / length, steepness, self.known[from] && self.known[to])
    }

    fn elevation_at(&self, p: Xy) -> f64 {
        let x = ((p.x - self.origin.x) / self.cell_m - 0.5).clamp(0.0, (self.width - 1) as f64);
        let y = ((p.y - self.origin.y) / self.cell_m - 0.5).clamp(0.0, (self.height - 1) as f64);
        let (c0, r0) = (x.floor() as usize, y.floor() as usize);
        let (c1, r1) = ((c0 + 1).min(self.width - 1), (r0 + 1).min(self.height - 1));
        let (fx, fy) = (x - c0 as f64, y - r0 as f64);
        let at = |c: usize, r: usize| self.elevation[r * self.width + c] as f64;
        (at(c0, r0) * (1.0 - fx) + at(c1, r0) * fx) * (1.0 - fy) + (at(c0, r1) * (1.0 - fx) + at(c1, r1) * fx) * fy
    }

    fn center(&self, column: usize, row: usize) -> Xy {
        Xy::new(self.origin.x + (column as f64 + 0.5) * self.cell_m, self.origin.y + (row as f64 + 0.5) * self.cell_m)
    }

    fn cell_of(&self, p: Xy) -> Option<(usize, usize)> {
        let column = ((p.x - self.origin.x) / self.cell_m).floor();
        let row = ((p.y - self.origin.y) / self.cell_m).floor();
        (column >= 0.0 && row >= 0.0 && (column as usize) < self.width && (row as usize) < self.height)
            .then_some((column as usize, row as usize))
    }

    fn neighbourhood(&self, cell: usize) -> impl Iterator<Item = usize> + '_ {
        let (column, row) = (cell % self.width, cell / self.width);
        (row.saturating_sub(1)..=(row + 1).min(self.height - 1))
            .flat_map(move |r| (column.saturating_sub(1)..=(column + 1).min(self.width - 1)).map(move |c| r * self.width + c))
    }

    fn crosses_blocking_edge_near(&self, cell: usize, a: Xy, b: Xy) -> bool {
        self.neighbourhood(cell).flat_map(|near| &self.edges_near_cell[near]).any(|&edge| {
            let (p, q) = self.blocking_edges[edge as usize];
            segments_cross(a, b, p, q)
        })
    }

    fn crosses_blocking_edge(&self, a: Xy, b: Xy) -> bool {
        self.cells_along(&[a, b]).into_iter().any(|cell| self.crosses_blocking_edge_near(cell, a, b))
    }

    fn cells_along(&self, line: &[Xy]) -> Vec<usize> {
        let mut cells = Vec::new();
        for pair in line.windows(2) {
            let steps = (pair[0].distance(pair[1]) / (self.cell_m * 0.25)).ceil().max(1.0) as usize;
            let mut previous: Option<(usize, usize)> = None;
            for step in 0..=steps {
                let p = pair[0] + (pair[1] - pair[0]).scale(step as f64 / steps as f64);
                let Some(cell) = self.cell_of(p) else { continue };
                if let Some(before) = previous {
                    if before.0 != cell.0 && before.1 != cell.1 {
                        cells.push(before.1 * self.width + cell.0);
                    }
                }
                cells.push(cell.1 * self.width + cell.0);
                previous = Some(cell);
            }
        }
        cells
    }

    pub fn easiest_route(&self, from: Xy, to: Xy) -> Option<Vec<Xy>> {
        let start = self.nearest_open(from)?;
        let goal = self.nearest_open(to)?;
        let index = |(c, r): (usize, usize)| r * self.width + c;
        let goal_center = self.center(goal.0, goal.1);
        let fastest = self.factor.iter().copied().fold(f32::INFINITY, f32::min) as f64 * self.model.least_slope_factor();
        let heuristic = |cell: (usize, usize)| self.center(cell.0, cell.1).distance(goal_center) * fastest;
        let scale = 100.0;
        let mut best = vec![f64::INFINITY; self.width * self.height];
        let mut came_from = vec![usize::MAX; self.width * self.height];
        let mut queue = BinaryHeap::new();
        best[index(start)] = 0.0;
        queue.push(Reverse(((heuristic(start) * scale) as u64, index(start))));
        while let Some(Reverse((_, current))) = queue.pop() {
            if current == index(goal) {
                break;
            }
            let (column, row) = (current % self.width, current / self.width);
            for (dc, dr) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (c, r) = (column as isize + dc, row as isize + dr);
                if c < 0 || r < 0 || c as usize >= self.width || r as usize >= self.height {
                    continue;
                }
                let next = r as usize * self.width + c as usize;
                let factor = self.factor[next] as f64;
                let cuts_corner = dc != 0 && dr != 0 && {
                    let side = |c: isize, r: isize| !self.factor[r as usize * self.width + c as usize].is_finite();
                    side(c, row as isize) || side(column as isize, r)
                };
                if !factor.is_finite() || cuts_corner {
                    continue;
                }
                let length = if dc != 0 && dr != 0 { std::f64::consts::SQRT_2 } else { 1.0 } * self.cell_m;
                let rise = (self.elevation[next] - self.elevation[current]) as f64;
                let cost = best[current] + length * (factor + self.factor[current] as f64) / 2.0 * self.slope_factor(current, next, rise, length);
                if cost < best[next] {
                    best[next] = cost;
                    came_from[next] = current;
                    let estimate = cost + heuristic((c as usize, r as usize));
                    queue.push(Reverse(((estimate * scale) as u64, next)));
                }
            }
        }
        if !best[index(goal)].is_finite() {
            return None;
        }
        let mut cells = vec![index(goal)];
        while *cells.last().unwrap() != index(start) {
            cells.push(came_from[*cells.last().unwrap()]);
        }
        cells.reverse();
        let mut line: Vec<Xy> = cells.iter().map(|&cell| self.center(cell % self.width, cell / self.width)).collect();
        if self.cell_of(from) == Some(start) {
            line[0] = from;
        } else {
            line.insert(0, from);
        }
        if self.cell_of(to) == Some(goal) {
            *line.last_mut().unwrap() = to;
        } else {
            line.push(to);
        }
        Some(self.pull_taut(&line))
    }

    fn pull_taut(&self, line: &[Xy]) -> Vec<Xy> {
        let along: Vec<f64> = std::iter::once(0.0)
            .chain(line.windows(2).scan(0.0, |total, pair| {
                *total += self.segment_cost(pair[0], pair[1]).min(BLOCKED_STEP_COST);
                Some(*total)
            }))
            .collect();
        let mut result = vec![line[0]];
        let mut anchor = 0;
        while anchor < line.len() - 1 {
            let next = (anchor + 1..line.len())
                .rev()
                .find(|&j| {
                    j == anchor + 1 || {
                        let cost = self.segment_cost(line[anchor], line[j]);
                        cost.is_finite() && cost <= along[j] - along[anchor] + 0.5
                    }
                })
                .unwrap();
            result.push(line[next]);
            anchor = next;
        }
        result
    }

    fn segment_cost(&self, a: Xy, b: Xy) -> f64 {
        let length = a.distance(b);
        let steps = (length / (self.cell_m * 0.5)).ceil().max(1.0) as usize;
        let piece = length / steps as f64;
        let mut cost = 0.0;
        for step in 1..=steps {
            let at = |share: f64| a + (b - a).scale(share / steps as f64);
            let p = at(step as f64 - 0.5);
            let Some((c, r)) = self.cell_of(p) else { return f64::INFINITY };
            let cell = r * self.width + c;
            if self.crosses_blocking_edge_near(cell, a, b) {
                return f64::INFINITY;
            }
            let rise = self.elevation_at(at(step as f64)) - self.elevation_at(at(step as f64 - 1.0));
            cost += self.factor[cell] as f64 * piece * self.slope_factor(cell, cell, rise, piece);
        }
        cost
    }

    fn nearest_open(&self, p: Xy) -> Option<(usize, usize)> {
        let (column, row) = self.cell_of(p)?;
        let reach = -NEAREST_OPEN_REACH..=NEAREST_OPEN_REACH;
        let mut open: Vec<(f64, isize, (usize, usize))> = reach
            .clone()
            .flat_map(|dc| reach.clone().map(move |dr| (dc, dr)))
            .filter_map(|(dc, dr)| {
                let (c, r) = (column as isize + dc, row as isize + dr);
                (c >= 0 && r >= 0 && (c as usize) < self.width && (r as usize) < self.height)
                    .then_some((dc.abs().max(dr.abs()), (c as usize, r as usize)))
            })
            .filter(|&(_, (c, r))| self.factor[r * self.width + c].is_finite())
            .map(|(ring, (c, r))| (self.center(c, r).distance(p), ring, (c, r)))
            .collect();
        open.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        open.into_iter().map(|(_, _, cell)| cell).find(|&(c, r)| !self.crosses_blocking_edge(p, self.center(c, r)))
    }
}

#[cfg(test)]
mod tests {
    use omstr_model::primitives::MapPoint;

    use super::*;
    use crate::map::{MapFeatures, VegetationArea};
    use crate::synth;

    fn at(x: f64, y: f64) -> MapPoint {
        MapPoint::new(x / 10.0, y / 10.0)
    }

    fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<MapPoint> {
        vec![at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)]
    }

    fn route_over(features: &MapFeatures) -> (Terrain, Vec<Xy>) {
        let terrain = Terrain::new(features, &synth::frame());
        let grid = CostGrid::build(&terrain, &CostModel::default(), Xy::new(-50.0, -100.0), Xy::new(150.0, 100.0), 5.0);
        let route = grid.easiest_route(Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)).unwrap();
        (terrain, route)
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn climbing_one_metre_costs_eight_flat_metres_and_a_gentle_descent_is_faster_than_flat() {
        let model = CostModel::default();
        assert!(close(model.along_slope(0.1), 1.8));
        assert!(close(model.along_slope(0.0), 1.0));
        assert!(close(model.along_slope(-0.1), 0.85));
        assert!(close(model.along_slope(-0.2), 0.7));
    }

    #[test]
    fn a_steep_descent_slows_again_and_matches_flat_at_a_quarter() {
        let model = CostModel::default();
        assert!(close(model.along_slope(-0.25), 1.0));
        assert!(close(model.along_slope(-0.3), 1.3));
        assert!(model.along_slope(-0.3) > model.along_slope(-0.1));
    }

    #[test]
    fn crossing_a_slope_and_a_too_steep_slope_cost_more() {
        let model = CostModel::default();
        assert!(close(model.slope_factor(0.0, 0.3, true), 1.3));
        assert!(close(model.slope_factor(0.3, 0.3, true), model.along_slope(0.3)));
        assert_eq!(model.slope_factor(0.0, 0.65, true), TOO_STEEP_FACTOR);
        assert_eq!(model.slope_factor(-0.65, 0.65, true), TOO_STEEP_FACTOR);
    }

    #[test]
    fn where_the_direction_is_unknown_only_the_steepness_counts() {
        let model = CostModel::default();
        let unknown = model.slope_factor(0.1, 0.1, false);
        assert!(close(unknown, model.slope_factor(-0.1, 0.1, false)));
        assert!(close(unknown, (1.8 + 0.85) / 2.0));
    }

    #[test]
    fn doubling_the_climb_parameter_doubles_only_the_uphill_part() {
        let model = CostModel { climb_per_m: 16.0, ..CostModel::default() };
        assert!(close(model.along_slope(0.1), 2.6));
        assert!(close(model.along_slope(-0.1), CostModel::default().along_slope(-0.1)));
    }

    #[test]
    fn the_easiest_route_goes_round_a_thicket_on_the_straight_line() {
        let mut features = MapFeatures::new(5.0);
        features.vegetation.push(VegetationArea { class: Vegetation::Fight, rings: vec![rectangle(40.0, -30.0, 60.0, 30.0)] });
        let (terrain, route) = route_over(&features);
        let model = CostModel::default();
        let easiest = profile(&terrain, &model, &route);
        let straight = profile(&terrain, &model, &[Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)]);
        assert_eq!(easiest.rough_m, 0.0);
        assert!(easiest.distance_m > 105.0);
        assert!(easiest.equivalent_m < straight.equivalent_m, "{easiest:?} vs {straight:?}");
    }

    #[test]
    fn a_path_is_worth_a_short_detour() {
        let mut features = MapFeatures::new(5.0);
        features.paths.push(vec![at(0.0, 0.0), at(50.0, 25.0), at(100.0, 0.0)]);
        features.vegetation.push(VegetationArea { class: Vegetation::Slow, rings: vec![rectangle(-50.0, -100.0, 150.0, 100.0)] });
        let (terrain, route) = route_over(&features);
        assert!(profile(&terrain, &CostModel::default(), &route).path_share() > 0.9);
    }

    #[test]
    fn a_narrow_river_on_the_straight_line_cannot_be_crossed() {
        let mut features = MapFeatures::new(5.0);
        features.impassable.push(vec![rectangle(48.5, -60.0, 52.0, 60.0)]);
        let (terrain, route) = route_over(&features);
        assert!(terrain.crosses_impassable(&[Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)]));
        let reach = route.iter().map(|p| p.y.abs()).fold(0.0, f64::max);
        assert!(reach >= 60.0, "{route:?}");
        assert!(!terrain.crosses_impassable(&route), "{route:?}");
    }

    #[test]
    fn a_short_cut_that_nicks_water_between_its_samples_is_refused() {
        let mut features = MapFeatures::new(5.0);
        features.impassable.push(vec![vec![at(10.2, 10.2), at(11.0, 10.2), at(10.2, 11.0)]]);
        let terrain = Terrain::new(&features, &synth::frame());
        let grid = CostGrid::build(&terrain, &CostModel::default(), Xy::new(-50.0, -100.0), Xy::new(150.0, 100.0), 5.0);
        let (a, b) = (Xy::new(0.0, 20.6), Xy::new(30.0, -9.4));
        assert!(terrain.crosses_impassable(&[a, b]));
        assert_eq!(grid.segment_cost(a, b), f64::INFINITY);
        assert!(grid.segment_cost(Xy::new(0.0, 19.0), Xy::new(30.0, -11.0)).is_finite());
    }

    #[test]
    fn a_route_from_beside_a_cliff_starts_on_its_own_side() {
        let mut features = MapFeatures::new(5.0);
        features.barriers.push(vec![at(-30.0, 2.0), at(30.0, 2.0)]);
        let terrain = Terrain::new(&features, &synth::frame());
        let grid = CostGrid::build(&terrain, &CostModel::default(), Xy::new(-50.0, -100.0), Xy::new(150.0, 100.0), 5.0);
        for from in [Xy::new(0.0, 4.0), Xy::new(0.0, 2.4)] {
            let to = Xy::new(0.0, -60.0);
            assert!(terrain.crosses_impassable(&[from, to]));
            let route = grid.easiest_route(from, to).unwrap();
            assert!(!terrain.crosses_impassable(&route), "{route:?}");
            assert_eq!((route[0], *route.last().unwrap()), (from, to));
            let reach = route.iter().map(|p| p.x.abs()).fold(0.0, f64::max);
            assert!(reach >= 30.0, "{route:?}");
            assert!(route.len() <= 6, "{route:?}");
        }
    }

    #[test]
    fn a_cliff_cannot_be_crossed() {
        let mut features = MapFeatures::new(5.0);
        features.barriers.push(vec![at(50.0, -60.0), at(50.0, 60.0)]);
        let (terrain, route) = route_over(&features);
        let reach = route.iter().map(|p| p.y.abs()).fold(0.0, f64::max);
        assert!(reach >= 60.0, "{route:?}");
        assert!(!terrain.crosses_impassable(&route), "{route:?}");
    }
}
