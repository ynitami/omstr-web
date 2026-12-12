use crate::geo::Xy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Vegetation {
    Open,
    Forest,
    Slow,
    Walk,
    Fight,
}

impl Vegetation {
    pub const ALL: [Vegetation; 5] = [Vegetation::Open, Vegetation::Forest, Vegetation::Slow, Vegetation::Walk, Vegetation::Fight];

    /// ISOM 2017 の番号。2000 版とは 407・409 の意味が違うが、走りにくさの段階は同じ並びになる
    pub fn from_isom(isom: i64) -> Option<Vegetation> {
        match isom {
            401..=404 => Some(Vegetation::Open),
            406 | 407 => Some(Vegetation::Slow),
            408 | 409 => Some(Vegetation::Walk),
            410 => Some(Vegetation::Fight),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Vegetation::Open => "open",
            Vegetation::Forest => "forest",
            Vegetation::Slow => "slow",
            Vegetation::Walk => "walk",
            Vegetation::Fight => "fight",
        }
    }

    fn priority(self) -> u8 {
        match self {
            Vegetation::Forest => 0,
            Vegetation::Open => 1,
            Vegetation::Slow => 2,
            Vegetation::Walk => 3,
            Vegetation::Fight => 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Bounded<T> {
    value: T,
    min: Xy,
    max: Xy,
}

fn bounds<'a>(points: impl IntoIterator<Item = &'a Xy>) -> (Xy, Xy) {
    points.into_iter().fold(
        (Xy::new(f64::INFINITY, f64::INFINITY), Xy::new(f64::NEG_INFINITY, f64::NEG_INFINITY)),
        |(min, max), p| (Xy::new(min.x.min(p.x), min.y.min(p.y)), Xy::new(max.x.max(p.x), max.y.max(p.y))),
    )
}

/// 地図の地物を、軌跡と同じ局所の平面座標（m）で持つ
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Terrain {
    pub contour_interval_m: f64,
    contours: Vec<Bounded<Vec<Xy>>>,
    areas: Vec<Bounded<(Vegetation, Vec<Vec<Xy>>)>>,
    paths: Vec<Bounded<Vec<Xy>>>,
    barriers: Vec<Bounded<Vec<Xy>>>,
    impassable: Vec<Bounded<Vec<Vec<Xy>>>>,
}

impl Terrain {
    pub fn new(contour_interval_m: f64) -> Self {
        Terrain { contour_interval_m, ..Default::default() }
    }

    pub fn add_contour(&mut self, points: Vec<Xy>) {
        if points.len() >= 2 {
            let (min, max) = bounds(&points);
            self.contours.push(Bounded { value: points, min, max });
        }
    }

    pub fn add_area(&mut self, class: Vegetation, rings: Vec<Vec<Xy>>) {
        if !rings.is_empty() {
            let (min, max) = bounds(rings.iter().flatten());
            self.areas.push(Bounded { value: (class, rings), min, max });
        }
    }

    /// 道・小径（ISOM 502〜508）。植生より優先して走りやすい所として扱う
    pub fn add_path(&mut self, points: Vec<Xy>) {
        if points.len() >= 2 {
            let (min, max) = bounds(&points);
            self.paths.push(Bounded { value: points, min, max });
        }
    }

    /// 越えられない線（崖など）
    pub fn add_barrier(&mut self, points: Vec<Xy>) {
        if points.len() >= 2 {
            let (min, max) = bounds(&points);
            self.barriers.push(Bounded { value: points, min, max });
        }
    }

    /// 入れない面（深い水域など）
    pub fn add_impassable(&mut self, rings: Vec<Vec<Xy>>) {
        if !rings.is_empty() {
            let (min, max) = bounds(rings.iter().flatten());
            self.impassable.push(Bounded { value: rings, min, max });
        }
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

    pub fn path_count(&self) -> usize {
        self.paths.len()
    }

    pub fn distance_to_path(&self, p: Xy, within: f64) -> Option<f64> {
        self.paths
            .iter()
            .filter(|c| p.x >= c.min.x - within && p.x <= c.max.x + within && p.y >= c.min.y - within && p.y <= c.max.y + within)
            .flat_map(|c| c.value.windows(2).map(move |edge| crate::geo::distance_to_segment(p, edge[0], edge[1])))
            .filter(|d| *d <= within)
            .min_by(f64::total_cmp)
    }

    pub fn is_impassable(&self, p: Xy) -> bool {
        self.impassable
            .iter()
            .any(|area| p.x >= area.min.x && p.x <= area.max.x && p.y >= area.min.y && p.y <= area.max.y && contains(&area.value, p))
    }

    pub fn contour_count(&self) -> usize {
        self.contours.len()
    }

    pub fn area_count(&self) -> usize {
        self.areas.len()
    }

    pub fn vegetation_at(&self, p: Xy) -> Vegetation {
        self.areas
            .iter()
            .filter(|area| p.x >= area.min.x && p.x <= area.max.x && p.y >= area.min.y && p.y <= area.max.y)
            .filter(|area| contains(&area.value.1, p))
            .map(|area| area.value.0)
            .max_by_key(|class| class.priority())
            .unwrap_or(Vegetation::Forest)
    }

    pub fn contour_crossings(&self, a: Xy, b: Xy) -> usize {
        let (min, max) = bounds([&a, &b]);
        self.contours
            .iter()
            .filter(|c| c.min.x <= max.x && c.max.x >= min.x && c.min.y <= max.y && c.max.y >= min.y)
            .map(|c| c.value.windows(2).filter(|edge| segments_cross(a, b, edge[0], edge[1])).count())
            .sum()
    }
}

fn contains(rings: &[Vec<Xy>], p: Xy) -> bool {
    let mut inside = false;
    for ring in rings {
        let count = ring.len();
        for i in 0..count {
            let (a, b) = (ring[i], ring[(i + 1) % count]);
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
    }
    inside
}

fn segments_cross(p1: Xy, p2: Xy, q1: Xy, q2: Xy) -> bool {
    let cross = |o: Xy, a: Xy, b: Xy| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let d1 = cross(q1, q2, p1);
    let d2 = cross(q1, q2, p2);
    let d3 = cross(p1, p2, q1);
    let d4 = cross(p1, p2, q2);
    (d1 > 0.0) != (d2 > 0.0) && (d3 > 0.0) != (d4 > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(cx: f64, cy: f64, half: f64) -> Vec<Xy> {
        vec![
            Xy::new(cx - half, cy - half),
            Xy::new(cx + half, cy - half),
            Xy::new(cx + half, cy + half),
            Xy::new(cx - half, cy + half),
        ]
    }

    #[test]
    fn denser_vegetation_wins_where_areas_overlap() {
        let mut terrain = Terrain::new(5.0);
        terrain.add_area(Vegetation::Slow, vec![square(0.0, 0.0, 50.0)]);
        terrain.add_area(Vegetation::Fight, vec![square(10.0, 10.0, 5.0)]);
        assert_eq!(terrain.vegetation_at(Xy::new(-20.0, 0.0)), Vegetation::Slow);
        assert_eq!(terrain.vegetation_at(Xy::new(10.0, 10.0)), Vegetation::Fight);
        assert_eq!(terrain.vegetation_at(Xy::new(100.0, 0.0)), Vegetation::Forest);
    }

    #[test]
    fn holes_are_outside() {
        let mut terrain = Terrain::new(5.0);
        terrain.add_area(Vegetation::Walk, vec![square(0.0, 0.0, 50.0), square(0.0, 0.0, 10.0)]);
        assert_eq!(terrain.vegetation_at(Xy::new(0.0, 0.0)), Vegetation::Forest);
        assert_eq!(terrain.vegetation_at(Xy::new(30.0, 0.0)), Vegetation::Walk);
    }

    #[test]
    fn counts_each_contour_crossing() {
        let mut terrain = Terrain::new(5.0);
        let mut ring = square(0.0, 0.0, 20.0);
        ring.push(ring[0]);
        terrain.add_contour(ring);
        assert_eq!(terrain.contour_crossings(Xy::new(-50.0, 0.0), Xy::new(50.0, 0.0)), 2);
        assert_eq!(terrain.contour_crossings(Xy::new(-50.0, 0.0), Xy::new(0.0, 0.0)), 1);
        assert_eq!(terrain.contour_crossings(Xy::new(-50.0, 30.0), Xy::new(50.0, 30.0)), 0);
    }
}
