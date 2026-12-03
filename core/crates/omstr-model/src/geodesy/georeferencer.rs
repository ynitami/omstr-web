use omstr_path::registration::{similarity, PointCorrespondence, MINIMUM_POINTS};
use omstr_path::{AffineTransform, Point};
use serde::{Deserialize, Serialize};

use super::coordinate_system_catalog::CoordinateSystemCatalog;
use super::transverse_mercator::{radians, GeographicCoordinate, GridCoordinate, TransverseMercator};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridReference {
    pub origin_easting: f64,
    pub origin_northing: f64,
    pub rotation_degrees: f64,
    pub map_scale: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub epsg: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ocad_grid: Option<i64>,
    pub local_offset_easting: f64,
    pub local_offset_northing: f64,
}

impl GridReference {
    pub fn new(origin_easting: f64, origin_northing: f64, rotation_degrees: f64, map_scale: f64) -> Self {
        GridReference {
            origin_easting,
            origin_northing,
            rotation_degrees,
            map_scale,
            epsg: None,
            ocad_grid: None,
            local_offset_easting: 0.0,
            local_offset_northing: 0.0,
        }
    }

    pub fn paper_to_grid(&self) -> AffineTransform {
        let metres_per_millimetre = self.map_scale / 1000.0;
        AffineTransform::rotation(-radians(self.rotation_degrees))
            .concatenating(&AffineTransform::scale(metres_per_millimetre, metres_per_millimetre))
            .concatenating(&AffineTransform::translation(self.origin_easting, self.origin_northing))
    }

    pub fn resolved_epsg(&self, catalog: &CoordinateSystemCatalog) -> Option<i64> {
        self.epsg.or_else(|| self.ocad_grid.and_then(|grid| catalog.epsg(grid)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeoreferenceProblem {
    NoGridReference,
    UnknownCoordinateSystem { epsg: Option<i64>, ocad_grid: Option<i64> },
    UnverifiedLocalOffset,
    TooFewPoints(usize),
    DegeneratePoints,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Georeferencer {
    pub paper_to_grid: AffineTransform,
    pub projection: TransverseMercator,
}

impl Georeferencer {
    pub fn new(paper_to_grid: AffineTransform, projection: TransverseMercator) -> Self {
        Georeferencer { paper_to_grid, projection }
    }

    pub fn from_reference(reference: &GridReference, catalog: &CoordinateSystemCatalog) -> Result<Self, GeoreferenceProblem> {
        if reference.local_offset_easting != 0.0 || reference.local_offset_northing != 0.0 {
            return Err(GeoreferenceProblem::UnverifiedLocalOffset);
        }
        let system = reference
            .resolved_epsg(catalog)
            .and_then(|epsg| catalog.system(epsg))
            .ok_or(GeoreferenceProblem::UnknownCoordinateSystem { epsg: reference.epsg, ocad_grid: reference.ocad_grid })?;
        Ok(Georeferencer::new(reference.paper_to_grid(), catalog.projection(system)))
    }

    pub fn grid(&self, paper: Point) -> GridCoordinate {
        let p = self.paper_to_grid.apply(paper);
        GridCoordinate::new(p.x, p.y)
    }

    pub fn geographic(&self, paper: Point) -> GeographicCoordinate {
        self.projection.geographic(self.grid(paper))
    }

    pub fn paper(&self, point: GeographicCoordinate) -> Option<Point> {
        let g = self.projection.grid(point);
        self.paper_to_grid.inverted().map(|inverse| inverse.apply(Point::new(g.easting, g.northing)))
    }

    pub fn ground_distance(&self, a: Point, b: Point) -> f64 {
        self.grid(a).distance(&self.grid(b))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoreferencePair {
    pub paper: Point,
    pub geographic: GeographicCoordinate,
}

impl GeoreferencePair {
    pub fn new(paper: Point, geographic: GeographicCoordinate) -> Self {
        GeoreferencePair { paper, geographic }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ManualGeoreference {
    pub georeferencer: Georeferencer,
    pub residuals_metres: Vec<f64>,
}

impl ManualGeoreference {
    pub fn root_mean_square_metres(&self) -> f64 {
        if self.residuals_metres.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.residuals_metres.iter().map(|r| r * r).sum();
        (sum / self.residuals_metres.len() as f64).sqrt()
    }

    pub fn fit(pairs: &[GeoreferencePair]) -> Result<ManualGeoreference, GeoreferenceProblem> {
        if pairs.len() < MINIMUM_POINTS {
            return Err(GeoreferenceProblem::TooFewPoints(pairs.len()));
        }
        let count = pairs.len() as f64;
        let latitude = pairs.iter().map(|pair| pair.geographic.latitude).fold(0.0, |sum, value| sum + value) / count;
        let longitude = pairs.iter().map(|pair| pair.geographic.longitude).fold(0.0, |sum, value| sum + value) / count;
        let projection = TransverseMercator::local(GeographicCoordinate::new(latitude, longitude));
        let correspondences: Vec<PointCorrespondence> = pairs
            .iter()
            .map(|pair| {
                let g = projection.grid(pair.geographic);
                PointCorrespondence::new(pair.paper, Point::new(g.easting, g.northing))
            })
            .collect();
        let fit = similarity(&correspondences)
            .filter(|fit| fit.scale() > 0.0)
            .ok_or(GeoreferenceProblem::DegeneratePoints)?;
        Ok(ManualGeoreference {
            georeferencer: Georeferencer::new(fit.transform, projection),
            residuals_metres: fit.residuals,
        })
    }
}

pub struct DecimalCoordinateParser;

impl DecimalCoordinateParser {
    pub fn parse(text: &str) -> Option<GeographicCoordinate> {
        let separators = [',', ';', ' ', '\t', '\u{3001}', '\u{FF0C}'];
        let pieces: Vec<&str> = text.split(|c| separators.contains(&c)).filter(|piece| !piece.is_empty()).collect();
        if pieces.len() != 2 {
            return None;
        }
        let latitude: f64 = pieces[0].parse().ok()?;
        let longitude: f64 = pieces[1].parse().ok()?;
        if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
            return None;
        }
        Some(GeographicCoordinate::new(latitude, longitude))
    }
}
