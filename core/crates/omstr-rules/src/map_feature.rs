use std::collections::BTreeSet;

use omstr_model::event::SpecialSymbolID;
use omstr_model::primitives::AffineTransform2D;
use omstr_ocad::{OcadCoordinate, OcadFile, OcadObjectStatus, OcadSymbolKind};
use omstr_path::{CubicBezier, Point, Rect};

#[derive(Clone, Debug, PartialEq)]
pub struct FeaturePolyline {
    pub points: Vec<Point>,
    pub bounds: Rect,
}

impl FeaturePolyline {
    pub fn new(points: Vec<Point>) -> Self {
        let bounds = match points.split_first() {
            Some((first, rest)) => {
                let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x, first.y);
                for p in rest {
                    min_x = min_x.min(p.x);
                    min_y = min_y.min(p.y);
                    max_x = max_x.max(p.x);
                    max_y = max_y.max(p.y);
                }
                Rect { x: min_x, y: min_y, width: max_x - min_x, height: max_y - min_y }
            }
            None => Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 },
        };
        FeaturePolyline { points, bounds }
    }

    pub fn edges(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.points.iter().copied().zip(self.points.iter().copied().skip(1))
    }

    pub fn distance(&self, p: Point) -> f64 {
        self.edges().map(|(a, b)| Self::distance_from_edge(p, a, b)).fold(f64::INFINITY, |best, d| if d < best { d } else { best })
    }

    pub fn distance_from_edge(p: Point, a: Point, b: Point) -> f64 {
        let abx = b.x - a.x;
        let aby = b.y - a.y;
        let len2 = abx * abx + aby * aby;
        #[expect(clippy::manual_clamp, reason = "clamp は NaN をそのまま返すが、ここでは max と min で NaN を範囲の端に寄せる")]
        let u = if len2 > 0.0 { (((p.x - a.x) * abx + (p.y - a.y) * aby) / len2).max(0.0).min(1.0) } else { 0.0 };
        (a.x + u * abx - p.x).hypot(a.y + u * aby - p.y)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeatureShape {
    Line(FeaturePolyline),
    Area { rings: Vec<FeaturePolyline> },
}

impl FeatureShape {
    pub fn bounds(&self) -> Option<Rect> {
        match self {
            FeatureShape::Line(line) => Some(line.bounds),
            FeatureShape::Area { rings } => rings.iter().map(|ring| ring.bounds).reduce(|a, b| a.union(&b)),
        }
    }

    pub fn contains(&self, p: Point) -> bool {
        let FeatureShape::Area { rings } = self else { return false };
        let mut inside = false;
        for ring in rings.iter().filter(|ring| ring.bounds.contains(p)) {
            for (a, b) in ring.edges().filter(|(a, b)| (a.y > p.y) != (b.y > p.y)) {
                if p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                    inside = !inside;
                }
            }
        }
        inside
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FeatureOrigin {
    Underlay { isom: i64, symbol: String },
    Special { id: SpecialSymbolID, code: String },
}

impl FeatureOrigin {
    pub fn code(&self) -> String {
        match self {
            FeatureOrigin::Underlay { isom, .. } => isom.to_string(),
            FeatureOrigin::Special { code, .. } => code.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapFeature {
    pub origin: FeatureOrigin,
    pub shape: FeatureShape,
}

impl MapFeature {
    pub fn new(origin: FeatureOrigin, shape: FeatureShape) -> Self {
        MapFeature { origin, shape }
    }
}

pub enum UnderlayFeatures {}

impl UnderlayFeatures {
    pub fn extract(file: &OcadFile, isom_numbers: &BTreeSet<i64>, to_reference: &AffineTransform2D) -> Vec<MapFeature> {
        let symbols = file.symbols_by_number();
        let transform = to_reference.affine_transform();
        file.objects
            .iter()
            .filter_map(|object| {
                let isom = object.symbol / 1000;
                if object.status != OcadObjectStatus::Normal || !isom_numbers.contains(&isom) {
                    return None;
                }
                let symbol = symbols.get(&object.symbol)?;
                let mut rings = OcadOutline::rings(&object.coordinates)
                    .into_iter()
                    .map(|ring| FeaturePolyline::new(ring.into_iter().map(|p| transform.apply(p)).collect()));
                let origin = FeatureOrigin::Underlay { isom, symbol: symbol.code() };
                match symbol.kind {
                    OcadSymbolKind::Line(_) => rings.next().map(|line| MapFeature::new(origin, FeatureShape::Line(line))),
                    OcadSymbolKind::Area(_) => {
                        let rings: Vec<FeaturePolyline> = rings.collect();
                        (!rings.is_empty()).then(|| MapFeature::new(origin, FeatureShape::Area { rings }))
                    }
                    _ => None,
                }
            })
            .collect()
    }
}

pub enum OcadOutline {}

pub const CURVE_STEPS: usize = 16;

impl OcadOutline {
    pub fn rings(coords: &[OcadCoordinate]) -> Vec<Vec<Point>> {
        let mut rings: Vec<Vec<OcadCoordinate>> = Vec::new();
        for &c in coords {
            match rings.last_mut() {
                Some(ring) if !(c.starts_hole() && !ring.is_empty()) => ring.push(c),
                _ => rings.push(vec![c]),
            }
        }
        rings.iter().map(|ring| Self::flatten(ring)).filter(|ring| ring.len() >= 2).collect()
    }

    pub fn flatten(coords: &[OcadCoordinate]) -> Vec<Point> {
        let point = |c: OcadCoordinate| Point::new(c.x_mm(), c.y_mm());
        let Some(first) = coords.iter().position(|c| !c.is_bezier_control()) else { return Vec::new() };
        let mut result = vec![point(coords[first])];
        let mut i = first + 1;
        while i < coords.len() {
            if coords[i].is_first_bezier_control()
                && i + 2 < coords.len()
                && coords[i + 1].is_second_bezier_control()
                && !coords[i + 2].is_bezier_control()
            {
                let start = result[result.len() - 1];
                let curve = CubicBezier::new(start, point(coords[i]), point(coords[i + 1]), point(coords[i + 2]));
                result.extend((1..=CURVE_STEPS).map(|step| curve.point(step as f64 / CURVE_STEPS as f64)));
                i += 3;
            } else {
                if !coords[i].is_bezier_control() {
                    result.push(point(coords[i]));
                }
                i += 1;
            }
        }
        result
    }
}
