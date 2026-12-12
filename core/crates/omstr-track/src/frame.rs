use omstr_model::geodesy::{GeographicCoordinate, GridCoordinate, Georeferencer, TransverseMercator};
use omstr_path::{AffineTransform, Point};
use serde::{Deserialize, Serialize};

use crate::geo::Xy;

/// Georeferencer を保存できる形にしたもの。paperToGrid は [a, b, c, d, tx, ty]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapGeoreference {
    pub paper_to_grid: [f64; 6],
    pub projection: TransverseMercator,
}

impl From<&Georeferencer> for MapGeoreference {
    fn from(georeferencer: &Georeferencer) -> Self {
        let t = georeferencer.paper_to_grid;
        MapGeoreference { paper_to_grid: [t.a, t.b, t.c, t.d, t.tx, t.ty], projection: georeferencer.projection }
    }
}

impl MapGeoreference {
    pub fn georeferencer(&self) -> Georeferencer {
        let [a, b, c, d, tx, ty] = self.paper_to_grid;
        Georeferencer::new(AffineTransform::new(a, b, c, d, tx, ty), self.projection)
    }
}

/// 緯度経度と地図の座標を行き来する。計算は地図の mm に縮尺をかけた m（`Xy`）で行う
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapFrame {
    georeferencer: Georeferencer,
    grid_to_paper: AffineTransform,
    metres_per_millimetre: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DegenerateGeoreference;

impl MapFrame {
    pub fn new(georeference: &MapGeoreference) -> Result<MapFrame, DegenerateGeoreference> {
        let georeferencer = georeference.georeferencer();
        let grid_to_paper = georeferencer.paper_to_grid.inverted().ok_or(DegenerateGeoreference)?;
        let metres_per_millimetre = georeferencer.paper_to_grid.determinant().abs().sqrt();
        if !(metres_per_millimetre.is_finite() && metres_per_millimetre > 0.0) {
            return Err(DegenerateGeoreference);
        }
        Ok(MapFrame { georeferencer, grid_to_paper, metres_per_millimetre })
    }

    pub fn metres_per_millimetre(&self) -> f64 {
        self.metres_per_millimetre
    }

    pub fn from_paper(&self, paper: Point) -> Xy {
        Xy::new(paper.x, paper.y).scale(self.metres_per_millimetre)
    }

    pub fn to_paper(&self, xy: Xy) -> Point {
        Point::new(xy.x / self.metres_per_millimetre, xy.y / self.metres_per_millimetre)
    }

    pub fn from_geographic(&self, point: GeographicCoordinate) -> Xy {
        let grid = self.georeferencer.projection.grid(point);
        self.from_paper(self.grid_to_paper.apply(Point::new(grid.easting, grid.northing)))
    }

    pub fn to_geographic(&self, xy: Xy) -> GeographicCoordinate {
        let grid = self.georeferencer.paper_to_grid.apply(self.to_paper(xy));
        self.georeferencer.projection.geographic(GridCoordinate::new(grid.x, grid.y))
    }
}

#[cfg(test)]
mod tests {
    use omstr_model::geodesy::{CoordinateSystemCatalog, GridReference};

    use super::*;

    #[test]
    fn a_point_survives_the_round_trip_and_distances_follow_the_scale() {
        let reference = GridReference { epsg: Some(6674), ..GridReference::new(-91_000.0, -110_000.0, 2.0, 10_000.0) };
        let georeferencer = Georeferencer::from_reference(&reference, CoordinateSystemCatalog::bundled()).unwrap();
        let frame = MapFrame::new(&MapGeoreference::from(&georeferencer)).unwrap();
        assert!((frame.metres_per_millimetre() - 10.0).abs() < 1e-9);

        let here = frame.to_geographic(Xy::new(120.0, -340.0));
        let back = frame.from_geographic(here);
        assert!(back.distance(Xy::new(120.0, -340.0)) < 1e-6);

        let a = Point::new(10.0, 20.0);
        let b = Point::new(40.0, 60.0);
        let ground = georeferencer.ground_distance(a, b);
        assert!((frame.from_paper(a).distance(frame.from_paper(b)) - ground).abs() < 1e-6);
    }
}
