//! 地図から見た走りやすさ。直線・実際の進路・最も走りやすいルートを同じ物差しで比べる
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::geo::Xy;
use crate::terrain::{Terrain, Vegetation};

/// 森を 1 m 進む手間を 1 とした、1 m あたりの手間と、等高線 1 本あたりの手間
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CostModel {
    pub open: f64,
    pub forest: f64,
    pub slow: f64,
    pub walk: f64,
    pub fight: f64,
    pub path: f64,
    /// 上り 1 m を平地何 m ぶんと見るか。下りはその 1/5
    pub climb_per_m: f64,
    pub path_tolerance_m: f64,
}

impl Default for CostModel {
    fn default() -> Self {
        CostModel { open: 0.9, forest: 1.0, slow: 1.35, walk: 2.0, fight: 4.0, path: 0.8, climb_per_m: 8.0, path_tolerance_m: 8.0 }
    }
}

impl CostModel {
    pub fn vegetation(&self, class: Vegetation) -> f64 {
        match class {
            Vegetation::Open => self.open,
            Vegetation::Forest => self.forest,
            Vegetation::Slow => self.slow,
            Vegetation::Walk => self.walk,
            Vegetation::Fight => self.fight,
        }
    }

    /// 上りか下りか分からない横断 1 本ぶん（上りと下りの平均）
    pub fn contour_crossing(&self, interval_m: f64) -> f64 {
        interval_m * self.climb_per_m * (1.0 + 0.2) / 2.0
    }
}

/// 進路を地図で見た中身。`equivalent_m` は森の平地に直した長さ
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RouteProfile {
    pub distance_m: f64,
    pub path_m: f64,
    pub open_m: f64,
    pub rough_m: f64,
    pub contour_crossings: usize,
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

pub fn profile(terrain: &Terrain, model: &CostModel, line: &[Xy]) -> RouteProfile {
    let mut result = RouteProfile::default();
    for pair in line.windows(2) {
        let length = pair[0].distance(pair[1]);
        let steps = (length / 2.0).ceil().max(1.0) as usize;
        for step in 0..steps {
            let p = pair[0].add(pair[1].sub(pair[0]).scale((step as f64 + 0.5) / steps as f64));
            let piece = length / steps as f64;
            result.distance_m += piece;
            if terrain.distance_to_path(p, model.path_tolerance_m).is_some() {
                result.path_m += piece;
                result.equivalent_m += piece * model.path;
                continue;
            }
            let class = terrain.vegetation_at(p);
            match class {
                Vegetation::Open => result.open_m += piece,
                Vegetation::Slow | Vegetation::Walk | Vegetation::Fight => result.rough_m += piece,
                Vegetation::Forest => {}
            }
            result.equivalent_m += piece * model.vegetation(class);
        }
        let crossings = terrain.contour_crossings(pair[0], pair[1]);
        result.contour_crossings += crossings;
        result.equivalent_m += crossings as f64 * model.contour_crossing(terrain.contour_interval_m);
    }
    result
}

/// コース一帯を格子に分けた手間の表。区間ごとの最も走りやすいルートを探すのに使い回す
pub struct CostGrid {
    origin: Xy,
    cell_m: f64,
    width: usize,
    height: usize,
    factor: Vec<f32>,
    contour: Vec<bool>,
    crossing_cost: f64,
}

impl CostGrid {
    pub fn build(terrain: &Terrain, model: &CostModel, min: Xy, max: Xy, cell_m: f64) -> CostGrid {
        let width = ((max.x - min.x) / cell_m).ceil() as usize + 1;
        let height = ((max.y - min.y) / cell_m).ceil() as usize + 1;
        let mut grid = CostGrid {
            origin: min,
            cell_m,
            width,
            height,
            factor: vec![0.0; width * height],
            contour: vec![false; width * height],
            crossing_cost: model.contour_crossing(terrain.contour_interval_m),
        };
        for row in 0..height {
            for column in 0..width {
                let p = grid.center(column, row);
                let factor = if terrain.is_impassable(p) { f64::INFINITY } else { model.vegetation(terrain.vegetation_at(p)) };
                grid.factor[row * width + column] = factor as f32;
            }
        }
        for path in terrain.paths() {
            for cell in grid.cells_along(path) {
                if grid.factor[cell].is_finite() {
                    grid.factor[cell] = grid.factor[cell].min(model.path as f32);
                }
            }
        }
        for contour in terrain.contours() {
            for cell in grid.cells_along(contour) {
                grid.contour[cell] = true;
            }
        }
        for barrier in terrain.barriers() {
            for cell in grid.cells_along(barrier) {
                grid.factor[cell] = f32::INFINITY;
            }
        }
        grid
    }

    fn center(&self, column: usize, row: usize) -> Xy {
        Xy::new(self.origin.x + (column as f64 + 0.5) * self.cell_m, self.origin.y + (row as f64 + 0.5) * self.cell_m)
    }

    fn cell_of(&self, p: Xy) -> Option<(usize, usize)> {
        let column = ((p.x - self.origin.x) / self.cell_m).floor();
        let row = ((p.y - self.origin.y) / self.cell_m).floor();
        (column >= 0.0 && row >= 0.0 && (column as usize) < self.width && (row as usize) < self.height)
            .then(|| (column as usize, row as usize))
    }

    /// 線が通る格子を、斜めにすり抜けられないよう辺でつながる形で拾う
    fn cells_along(&self, line: &[Xy]) -> Vec<usize> {
        let mut cells = Vec::new();
        for pair in line.windows(2) {
            let steps = (pair[0].distance(pair[1]) / (self.cell_m * 0.25)).ceil().max(1.0) as usize;
            let mut previous: Option<(usize, usize)> = None;
            for step in 0..=steps {
                let p = pair[0].add(pair[1].sub(pair[0]).scale(step as f64 / steps as f64));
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

    /// 8 方向に動く A*。入れない所に置かれたコントロールは、近くの入れる格子から始める
    pub fn easiest_route(&self, from: Xy, to: Xy) -> Option<Vec<Xy>> {
        let start = self.nearest_open(from)?;
        let goal = self.nearest_open(to)?;
        let index = |(c, r): (usize, usize)| r * self.width + c;
        let goal_center = self.center(goal.0, goal.1);
        let fastest = self.factor.iter().copied().fold(f32::INFINITY, f32::min) as f64;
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
                if !factor.is_finite() {
                    continue;
                }
                let length = if dc != 0 && dr != 0 { std::f64::consts::SQRT_2 } else { 1.0 } * self.cell_m;
                let mut cost = best[current] + length * (factor + self.factor[current] as f64) / 2.0;
                if self.contour[next] && !self.contour[current] {
                    cost += self.crossing_cost;
                }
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
        line[0] = from;
        *line.last_mut().unwrap() = to;
        Some(self.pull_taut(&line))
    }

    /// 格子の 8 方向の折れを、手間が増えない範囲でまっすぐにする
    fn pull_taut(&self, line: &[Xy]) -> Vec<Xy> {
        let along: Vec<f64> = std::iter::once(0.0)
            .chain(line.windows(2).scan(0.0, |total, pair| {
                *total += self.segment_cost(pair[0], pair[1]);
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
        let mut cost = 0.0;
        let mut previous_contour = self.cell_of(a).is_some_and(|(c, r)| self.contour[r * self.width + c]);
        for step in 1..=steps {
            let p = a.add(b.sub(a).scale((step as f64 - 0.5) / steps as f64));
            let Some((c, r)) = self.cell_of(p) else { return f64::INFINITY };
            let cell = r * self.width + c;
            cost += self.factor[cell] as f64 * length / steps as f64;
            if self.contour[cell] && !previous_contour {
                cost += self.crossing_cost;
            }
            previous_contour = self.contour[cell];
        }
        cost
    }

    fn nearest_open(&self, p: Xy) -> Option<(usize, usize)> {
        let (column, row) = self.cell_of(p)?;
        (0..20isize).find_map(|radius| {
            (-radius..=radius)
                .flat_map(|dc| (-radius..=radius).map(move |dr| (dc, dr)))
                .filter_map(|(dc, dr)| {
                    let (c, r) = (column as isize + dc, row as isize + dr);
                    (c >= 0 && r >= 0 && (c as usize) < self.width && (r as usize) < self.height).then(|| (c as usize, r as usize))
                })
                .find(|&(c, r)| self.factor[r * self.width + c].is_finite())
        })
    }
}

/// Douglas–Peucker
pub fn simplify(line: &[Xy], tolerance: f64) -> Vec<Xy> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let (first, last) = (line[0], line[line.len() - 1]);
    let (index, distance) = line[1..line.len() - 1]
        .iter()
        .enumerate()
        .map(|(i, p)| (i + 1, crate::geo::distance_to_segment(*p, first, last)))
        .fold((0, 0.0), |acc, item| if item.1 > acc.1 { item } else { acc });
    if distance <= tolerance {
        return vec![first, last];
    }
    let mut left = simplify(&line[..=index], tolerance);
    left.pop();
    left.extend(simplify(&line[index..], tolerance));
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thicket_between() -> Terrain {
        let mut terrain = Terrain::new(5.0);
        terrain.add_area(
            Vegetation::Fight,
            vec![vec![Xy::new(40.0, -30.0), Xy::new(60.0, -30.0), Xy::new(60.0, 30.0), Xy::new(40.0, 30.0)]],
        );
        terrain
    }

    #[test]
    fn the_easiest_route_goes_round_a_thicket_on_the_straight_line() {
        let terrain = thicket_between();
        let model = CostModel::default();
        let grid = CostGrid::build(&terrain, &model, Xy::new(-50.0, -100.0), Xy::new(150.0, 100.0), 5.0);
        let route = grid.easiest_route(Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)).unwrap();
        let easiest = profile(&terrain, &model, &route);
        let straight = profile(&terrain, &model, &[Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)]);
        assert_eq!(easiest.rough_m, 0.0);
        assert!(easiest.distance_m > 105.0);
        assert!(easiest.equivalent_m < straight.equivalent_m, "{easiest:?} vs {straight:?}");
    }

    #[test]
    fn a_path_is_worth_a_short_detour() {
        let mut terrain = Terrain::new(5.0);
        terrain.add_path(vec![Xy::new(0.0, 0.0), Xy::new(50.0, 25.0), Xy::new(100.0, 0.0)]);
        terrain.add_area(Vegetation::Slow, vec![vec![Xy::new(-50.0, -100.0), Xy::new(150.0, -100.0), Xy::new(150.0, 100.0), Xy::new(-50.0, 100.0)]]);
        let model = CostModel::default();
        let grid = CostGrid::build(&terrain, &model, Xy::new(-50.0, -100.0), Xy::new(150.0, 100.0), 5.0);
        let route = grid.easiest_route(Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)).unwrap();
        assert!(profile(&terrain, &model, &route).path_share() > 0.9);
    }

    #[test]
    fn a_barrier_cannot_be_crossed() {
        let mut terrain = Terrain::new(5.0);
        terrain.add_barrier(vec![Xy::new(50.0, -60.0), Xy::new(50.0, 60.0)]);
        let model = CostModel::default();
        let grid = CostGrid::build(&terrain, &model, Xy::new(-50.0, -100.0), Xy::new(150.0, 100.0), 5.0);
        let route = grid.easiest_route(Xy::new(0.0, 0.0), Xy::new(100.0, 0.0)).unwrap();
        let reach = route.iter().map(|p| p.y.abs()).fold(0.0, f64::max);
        assert!(reach >= 60.0, "{route:?}");
    }
}
