use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::transverse_mercator::{Ellipsoid, TransverseMercator};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedCoordinateSystem {
    pub epsg: i64,
    pub name: String,
    pub datum: String,
    pub latitude_of_origin: f64,
    pub central_meridian: f64,
    pub scale_factor: f64,
    pub false_easting: f64,
    pub false_northing: f64,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OcadGridAlias {
    pub ocad_grid: i64,
    pub epsg: i64,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EllipsoidEntry {
    pub name: String,
    pub semi_major_axis: f64,
    pub inverse_flattening: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoordinateSystemCatalog {
    pub version: i64,
    pub ellipsoid: EllipsoidEntry,
    pub systems: Vec<ProjectedCoordinateSystem>,
    pub ocad_grids: Vec<OcadGridAlias>,
}

const BUNDLED_JSON: &str = include_str!("../../resources/coordinate-systems.json");

impl CoordinateSystemCatalog {
    pub fn bundled() -> &'static CoordinateSystemCatalog {
        static BUNDLED: OnceLock<CoordinateSystemCatalog> = OnceLock::new();
        BUNDLED.get_or_init(|| serde_json::from_str(BUNDLED_JSON).expect("coordinate-systems.json is embedded at build time"))
    }

    pub fn system(&self, epsg: i64) -> Option<&ProjectedCoordinateSystem> {
        self.systems.iter().find(|system| system.epsg == epsg)
    }

    pub fn epsg(&self, ocad_grid: i64) -> Option<i64> {
        self.ocad_grids.iter().find(|alias| alias.ocad_grid == ocad_grid).map(|alias| alias.epsg)
    }

    pub fn projection(&self, system: &ProjectedCoordinateSystem) -> TransverseMercator {
        TransverseMercator {
            ellipsoid: Ellipsoid {
                semi_major_axis: self.ellipsoid.semi_major_axis,
                inverse_flattening: self.ellipsoid.inverse_flattening,
            },
            latitude_of_origin: system.latitude_of_origin,
            central_meridian: system.central_meridian,
            scale_factor: system.scale_factor,
            false_easting: system.false_easting,
            false_northing: system.false_northing,
        }
    }
}
