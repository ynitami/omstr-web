use std::collections::HashMap;

use omstr_model::primitives::MapPoint;

use crate::elevation::{Climb, HeightClues, HeightLine, Heights, LineKind};
use crate::frame::MapFrame;
use crate::geo::{distance_to_segment, Xy};
use crate::map::{MapFeatures, Vegetation};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    min: Xy,
    max: Xy,
}

impl Bounds {
    fn of<'a>(points: impl IntoIterator<Item = &'a Xy>) -> Bounds {
        points.into_iter().fold(
            Bounds { min: Xy::new(f64::INFINITY, f64::INFINITY), max: Xy::new(f64::NEG_INFINITY, f64::NEG_INFINITY) },
            |b, p| Bounds { min: Xy::new(b.min.x.min(p.x), b.min.y.min(p.y)), max: Xy::new(b.max.x.max(p.x), b.max.y.max(p.y)) },
        )
    }

    fn contains(&self, p: Xy, margin: f64) -> bool {
        p.x >= self.min.x - margin && p.x <= self.max.x + margin && p.y >= self.min.y - margin && p.y <= self.max.y + margin
    }

    fn overlaps(&self, other: &Bounds) -> bool {
        self.min.x <= other.max.x && self.max.x >= other.min.x && self.min.y <= other.max.y && self.max.y >= other.min.y
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Bounded<T> {
    value: T,
    bounds: Bounds,
}

const BUCKET_M: f64 = 100.0;
const EDGE_STEP_M: f64 = 1.0;

#[derive(Clone, Debug, PartialEq, Default)]
struct Buckets(HashMap<(i64, i64), Vec<usize>>);

impl Buckets {
    fn key(p: Xy) -> (i64, i64) {
        ((p.x / BUCKET_M).floor() as i64, (p.y / BUCKET_M).floor() as i64)
    }

    fn keys(bounds: &Bounds) -> impl Iterator<Item = (i64, i64)> {
        let (min, max) = (Buckets::key(bounds.min), Buckets::key(bounds.max));
        (min.0..=max.0).flat_map(move |x| (min.1..=max.1).map(move |y| (x, y)))
    }

    fn of<T>(items: &[Bounded<T>]) -> Buckets {
        let mut buckets = Buckets::default();
        for (index, item) in items.iter().enumerate() {
            for key in Buckets::keys(&item.bounds) {
                buckets.0.entry(key).or_default().push(index);
            }
        }
        buckets
    }

    fn at(&self, p: Xy) -> &[usize] {
        self.0.get(&Buckets::key(p)).map_or(&[], Vec::as_slice)
    }

    fn within(&self, bounds: &Bounds) -> Vec<usize> {
        let mut found: Vec<usize> = Buckets::keys(bounds).filter_map(|key| self.0.get(&key)).flatten().copied().collect();
        found.sort_unstable();
        found.dedup();
        found
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureCounts {
    pub contours: usize,
    pub vegetation: usize,
    pub paths: usize,
    pub barriers: usize,
    pub impassable: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    pub contour_interval_m: f64,
    contours: Vec<Bounded<Vec<Xy>>>,
    areas: Vec<Bounded<(Vegetation, Vec<Vec<Xy>>)>>,
    paths: Vec<Bounded<Vec<Xy>>>,
    barriers: Vec<Bounded<Vec<Xy>>>,
    impassable: Vec<Bounded<Vec<Vec<Xy>>>>,
    area_buckets: Buckets,
    contour_buckets: Buckets,
    path_buckets: Buckets,
    impassable_buckets: Buckets,
    heights: Heights,
}

fn lines(lines: &[Vec<MapPoint>], frame: &MapFrame) -> Vec<Bounded<Vec<Xy>>> {
    lines
        .iter()
        .map(|line| line.iter().map(|p| frame.from_paper(p.point())).collect::<Vec<Xy>>())
        .filter(|line| line.len() >= 2)
        .map(|line| Bounded { bounds: Bounds::of(&line), value: line })
        .collect()
}

fn rings(rings: &[Vec<MapPoint>], frame: &MapFrame) -> Option<(Vec<Vec<Xy>>, Bounds)> {
    let rings: Vec<Vec<Xy>> = rings
        .iter()
        .map(|ring| ring.iter().map(|p| frame.from_paper(p.point())).collect::<Vec<Xy>>())
        .filter(|ring| ring.len() >= 3)
        .collect();
    (!rings.is_empty()).then(|| {
        let bounds = Bounds::of(rings.iter().flatten());
        (rings, bounds)
    })
}

fn height_clues(features: &MapFeatures, frame: &MapFrame, traces: &[Vec<(Xy, f64)>]) -> HeightClues {
    let points = |line: &[MapPoint]| line.iter().map(|p| frame.from_paper(p.point())).collect::<Vec<Xy>>();
    let height_line = |line: &[MapPoint], kind: LineKind, encloses| HeightLine { points: points(line), kind, encloses };
    let lines = features
        .contours
        .iter()
        .map(|line| height_line(line, LineKind::Contour, None))
        .chain(features.index_contours.iter().map(|line| height_line(line, LineKind::Index, None)))
        .chain(features.relief_contours.iter().map(|contour| height_line(&contour.line, LineKind::Contour, Some(contour.relief))))
        .chain(features.form_lines.iter().map(|line| height_line(line, LineKind::Form, None)))
        .collect();
    HeightClues {
        lines,
        slope_ticks: features.slope_lines.iter().map(|line| points(line)).collect(),
        knolls: features.knolls.iter().map(|p| frame.from_paper(p.point())).collect(),
        hollows: features.hollows.iter().map(|p| frame.from_paper(p.point())).collect(),
        water: features.water.iter().map(|rings| rings.iter().map(|ring| points(ring)).collect()).collect(),
        spot_heights: features.spot_heights.iter().map(|spot| (frame.from_paper(spot.at.point()), spot.height_m)).collect(),
        traces: traces.to_vec(),
    }
}

impl Terrain {
    pub fn new(features: &MapFeatures, frame: &MapFrame) -> Terrain {
        Terrain::with_height_traces(features, frame, &[])
    }

    pub fn with_height_traces(features: &MapFeatures, frame: &MapFrame, traces: &[Vec<(Xy, f64)>]) -> Terrain {
        let all_contours: Vec<Vec<MapPoint>> = features.all_contours().cloned().collect();
        let mut terrain = Terrain {
            contour_interval_m: features.contour_interval_m,
            contours: lines(&all_contours, frame),
            areas: features
                .vegetation
                .iter()
                .filter_map(|area| rings(&area.rings, frame).map(|(value, bounds)| Bounded { value: (area.class, value), bounds }))
                .collect(),
            paths: lines(&features.paths, frame),
            barriers: lines(&features.barriers, frame),
            impassable: features.impassable.iter().filter_map(|area| rings(area, frame).map(|(value, bounds)| Bounded { value, bounds })).collect(),
            area_buckets: Buckets::default(),
            contour_buckets: Buckets::default(),
            path_buckets: Buckets::default(),
            impassable_buckets: Buckets::default(),
            heights: Heights::build(&height_clues(features, frame, traces), features.contour_interval_m),
        };
        terrain.area_buckets = Buckets::of(&terrain.areas);
        terrain.contour_buckets = Buckets::of(&terrain.contours);
        terrain.path_buckets = Buckets::of(&terrain.paths);
        terrain.impassable_buckets = Buckets::of(&terrain.impassable);
        terrain
    }

    pub fn counts(&self) -> FeatureCounts {
        FeatureCounts {
            contours: self.contours.len(),
            vegetation: self.areas.len(),
            paths: self.paths.len(),
            barriers: self.barriers.len(),
            impassable: self.impassable.len(),
        }
    }

    pub fn heights(&self) -> &Heights {
        &self.heights
    }

    pub fn climb_between(&self, a: Xy, b: Xy) -> Climb {
        self.heights.climb_between(a, b)
    }

    pub fn climb_along(&self, line: &[Xy]) -> Climb {
        self.heights.climb_along(line)
    }

    pub fn contours(&self) -> impl Iterator<Item = &[Xy]> {
        self.contours.iter().map(|c| c.value.as_slice())
    }

    pub fn paths(&self) -> impl Iterator<Item = &[Xy]> {
        self.paths.iter().map(|c| c.value.as_slice())
    }

    pub fn barriers(&self) -> impl Iterator<Item = &[Xy]> {
        self.barriers.iter().map(|c| c.value.as_slice())
    }

    pub fn impassable_rings(&self) -> impl Iterator<Item = &[Xy]> {
        self.impassable.iter().flat_map(|area| area.value.iter().map(Vec::as_slice))
    }

    pub fn blocking_edges(&self) -> impl Iterator<Item = (Xy, Xy)> + '_ {
        let barrier_edges = self.barriers().flat_map(|barrier| barrier.windows(2).map(|edge| (edge[0], edge[1])));
        let ring_edges = self.impassable_rings().flat_map(|ring| (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()])));
        barrier_edges.chain(ring_edges)
    }

    pub fn distance_to_path(&self, p: Xy, within: f64) -> Option<f64> {
        let around = Bounds { min: p - Xy::new(within, within), max: p + Xy::new(within, within) };
        self.path_buckets
            .within(&around)
            .into_iter()
            .map(|index| &self.paths[index])
            .filter(|path| path.bounds.contains(p, within))
            .flat_map(|path| path.value.windows(2).map(move |edge| distance_to_segment(p, edge[0], edge[1])))
            .filter(|d| *d <= within)
            .min_by(f64::total_cmp)
    }

    pub fn is_impassable(&self, p: Xy) -> bool {
        self.impassable_buckets.at(p).iter().map(|index| &self.impassable[*index]).any(|area| area.bounds.contains(p, 0.0) && contains(&area.value, p))
    }

    pub fn crosses_impassable(&self, line: &[Xy]) -> bool {
        line.windows(2).any(|pair| {
            let steps = (pair[0].distance(pair[1]) / 2.0).ceil().max(1.0) as usize;
            (0..=steps).any(|step| self.is_impassable(pair[0] + (pair[1] - pair[0]).scale(step as f64 / steps as f64)))
        }) || self.blocking_edges().any(|(p, q)| line.windows(2).any(|pair| segments_cross(pair[0], pair[1], p, q)))
    }

    pub fn open_point_near(&self, p: Xy, within: f64) -> Option<Xy> {
        if !self.is_impassable(p) {
            return Some(p);
        }
        let mut edges: Vec<(f64, Xy, Xy)> = self
            .impassable_rings()
            .flat_map(|ring| (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()])))
            .map(|(a, b)| (distance_to_segment(p, a, b), a, b))
            .filter(|(d, _, _)| *d <= within)
            .collect();
        edges.sort_by(|x, y| x.0.total_cmp(&y.0));
        edges.into_iter().find_map(|(_, a, b)| {
            let along = (b - a).normalized()?;
            let foot = a + along.scale((p - a).dot(along).clamp(0.0, a.distance(b)));
            let across = Xy::new(-along.y, along.x).scale(EDGE_STEP_M);
            [foot + across, foot - across].into_iter().find(|q| !self.is_impassable(*q))
        })
    }

    pub fn vegetation_at(&self, p: Xy) -> Vegetation {
        self.area_buckets
            .at(p)
            .iter()
            .map(|index| &self.areas[*index])
            .filter(|area| area.bounds.contains(p, 0.0) && contains(&area.value.1, p))
            .map(|area| area.value.0)
            .max_by_key(|class| class.priority())
            .unwrap_or(Vegetation::Forest)
    }

    pub fn contour_crossings(&self, a: Xy, b: Xy) -> usize {
        let segment = Bounds::of([&a, &b]);
        self.contour_buckets
            .within(&segment)
            .into_iter()
            .map(|index| &self.contours[index])
            .filter(|contour| contour.bounds.overlaps(&segment))
            .map(|contour| contour.value.windows(2).filter(|edge| segments_cross(a, b, edge[0], edge[1])).count())
            .sum()
    }
}

fn contains(rings: &[Vec<Xy>], p: Xy) -> bool {
    let mut inside = false;
    for ring in rings {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
    }
    inside
}

pub(crate) fn segments_cross(p1: Xy, p2: Xy, q1: Xy, q2: Xy) -> bool {
    let cross = |o: Xy, a: Xy, b: Xy| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    (cross(q1, q2, p1) > 0.0) != (cross(q1, q2, p2) > 0.0) && (cross(p1, p2, q1) > 0.0) != (cross(p1, p2, q2) > 0.0)
}

#[cfg(test)]
pub(crate) mod tests {
    use omstr_model::primitives::MapPoint;

    use super::*;
    use crate::map::VegetationArea;
    use crate::synth;

    pub(crate) fn square(cx: f64, cy: f64, half: f64) -> Vec<MapPoint> {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|(dx, dy)| MapPoint::new((cx + dx * half) / 10.0, (cy + dy * half) / 10.0))
            .collect()
    }

    fn terrain(features: MapFeatures) -> Terrain {
        Terrain::new(&features, &synth::frame())
    }

    #[test]
    fn denser_vegetation_wins_where_areas_overlap() {
        let mut features = MapFeatures::new(5.0);
        features.vegetation.push(VegetationArea { class: Vegetation::Slow, rings: vec![square(0.0, 0.0, 50.0)] });
        features.vegetation.push(VegetationArea { class: Vegetation::Fight, rings: vec![square(10.0, 10.0, 5.0)] });
        let terrain = terrain(features);
        assert_eq!(terrain.vegetation_at(Xy::new(-20.0, 0.0)), Vegetation::Slow);
        assert_eq!(terrain.vegetation_at(Xy::new(10.0, 10.0)), Vegetation::Fight);
        assert_eq!(terrain.vegetation_at(Xy::new(100.0, 0.0)), Vegetation::Forest);
    }

    #[test]
    fn a_hole_is_outside_its_area() {
        let mut features = MapFeatures::new(5.0);
        features.vegetation.push(VegetationArea { class: Vegetation::Walk, rings: vec![square(0.0, 0.0, 50.0), square(0.0, 0.0, 10.0)] });
        let terrain = terrain(features);
        assert_eq!(terrain.vegetation_at(Xy::new(0.0, 0.0)), Vegetation::Forest);
        assert_eq!(terrain.vegetation_at(Xy::new(30.0, 0.0)), Vegetation::Walk);
    }

    #[test]
    fn each_contour_crossing_is_counted() {
        let mut features = MapFeatures::new(5.0);
        let mut ring = square(0.0, 0.0, 20.0);
        ring.push(ring[0]);
        features.contours.push(ring);
        let terrain = terrain(features);
        assert_eq!(terrain.contour_crossings(Xy::new(-50.0, 0.0), Xy::new(50.0, 0.0)), 2);
        assert_eq!(terrain.contour_crossings(Xy::new(-50.0, 0.0), Xy::new(0.0, 0.0)), 1);
        assert_eq!(terrain.contour_crossings(Xy::new(-50.0, 30.0), Xy::new(50.0, 30.0)), 0);
    }

    #[test]
    fn a_line_through_water_or_over_a_cliff_is_blocked() {
        let mut features = MapFeatures::new(5.0);
        features.impassable.push(vec![square(0.0, 0.0, 20.0)]);
        features.barriers.push(vec![MapPoint::new(10.0, -5.0), MapPoint::new(10.0, 5.0)]);
        let terrain = terrain(features);
        assert!(terrain.crosses_impassable(&[Xy::new(-50.0, 0.0), Xy::new(50.0, 0.0)]));
        assert!(terrain.crosses_impassable(&[Xy::new(80.0, 0.0), Xy::new(120.0, 0.0)]));
        assert!(!terrain.crosses_impassable(&[Xy::new(-50.0, 40.0), Xy::new(50.0, 40.0)]));
    }
}
