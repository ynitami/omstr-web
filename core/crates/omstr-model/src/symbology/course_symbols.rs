use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CourseSymbolID {
    Start,
    MapIssuePoint,
    Control,
    ControlNumber,
    CourseLine,
    Finish,
    MarkedRoute,
    OutOfBoundsBoundary,
    OutOfBoundsArea,
    CrossingPoint,
    OutOfBoundsRoute,
    FirstAidPost,
    RefreshmentPoint,
    TemporaryConstruction,
    MapExchange,
}

impl CourseSymbolID {
    pub const ALL: [CourseSymbolID; 15] = [
        CourseSymbolID::Start,
        CourseSymbolID::MapIssuePoint,
        CourseSymbolID::Control,
        CourseSymbolID::ControlNumber,
        CourseSymbolID::CourseLine,
        CourseSymbolID::Finish,
        CourseSymbolID::MarkedRoute,
        CourseSymbolID::OutOfBoundsBoundary,
        CourseSymbolID::OutOfBoundsArea,
        CourseSymbolID::CrossingPoint,
        CourseSymbolID::OutOfBoundsRoute,
        CourseSymbolID::FirstAidPost,
        CourseSymbolID::RefreshmentPoint,
        CourseSymbolID::TemporaryConstruction,
        CourseSymbolID::MapExchange,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PurpleLayer {
    Upper,
    Lower,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verification {
    Verified,
    Interpreted,
    Unverified,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CourseSymbolSpec {
    pub id: CourseSymbolID,
    pub code: String,
    pub layer: PurpleLayer,
    pub dimensions: BTreeMap<String, f64>,
    pub verification: Verification,
    pub source: String,
    pub note: String,
}

impl CourseSymbolSpec {
    pub fn dimension(&self, name: &str) -> Option<f64> {
        self.dimensions.get(name).copied()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaleFactor {
    pub print_scale: i64,
    pub factor: f64,
    pub verification: Verification,
    pub source: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedPrintScale {
    pub print_scale: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseSymbolCatalog {
    pub standard: String,
    pub edition: String,
    pub checked: String,
    pub base_scale: i64,
    pub scale_factors: Vec<ScaleFactor>,
    pub symbols: Vec<CourseSymbolSpec>,
}

const ISOM_2017_2_JSON: &str = include_str!("../../resources/isom-2017-2-course-symbols.json");

impl CourseSymbolCatalog {
    pub fn isom2017_2() -> &'static CourseSymbolCatalog {
        static CATALOG: OnceLock<CourseSymbolCatalog> = OnceLock::new();
        CATALOG.get_or_init(|| serde_json::from_str(ISOM_2017_2_JSON).expect("isom-2017-2-course-symbols.json is embedded at build time"))
    }

    pub fn supported_print_scales(&self) -> Vec<i64> {
        self.scale_factors.iter().map(|entry| entry.print_scale).collect()
    }

    pub fn spec(&self, id: CourseSymbolID) -> Option<&CourseSymbolSpec> {
        self.symbols.iter().find(|spec| spec.id == id)
    }

    pub fn factor(&self, print_scale: i64) -> Result<f64, UnsupportedPrintScale> {
        self.scale_factors
            .iter()
            .find(|entry| entry.print_scale == print_scale)
            .map(|entry| entry.factor)
            .ok_or(UnsupportedPrintScale { print_scale })
    }

    pub fn factor_with_symbol_size(&self, print_scale: i64, symbol_size_percent: i64) -> Result<f64, UnsupportedPrintScale> {
        Ok(self.factor(print_scale)? * symbol_size_percent as f64 / 100.0)
    }

    pub fn sizing(&self, map_scale: i64, print_scale: i64, symbol_size_percent: i64) -> Result<SymbolSizing<'_>, UnsupportedPrintScale> {
        Ok(SymbolSizing {
            catalog: self,
            print_factor: self.factor_with_symbol_size(print_scale, symbol_size_percent)?,
            map_to_print: map_scale as f64 / print_scale as f64,
        })
    }

    pub fn control_footprint_metres(&self, print_scale: i64) -> Result<f64, UnsupportedPrintScale> {
        let diameter = self.spec(CourseSymbolID::Control).and_then(|spec| spec.dimension("circleDiameter")).unwrap_or(0.0);
        Ok(diameter * self.factor(print_scale)? * print_scale as f64 / 1000.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SymbolSizing<'a> {
    pub catalog: &'a CourseSymbolCatalog,
    pub print_factor: f64,
    pub map_to_print: f64,
}

impl SymbolSizing<'_> {
    pub fn print_size(&self, id: CourseSymbolID, dimension: &str) -> Option<f64> {
        Some(self.catalog.spec(id)?.dimension(dimension)? * self.print_factor)
    }

    pub fn canonical_size(&self, id: CourseSymbolID, dimension: &str) -> Option<f64> {
        Some(self.print_size(id, dimension)? / self.map_to_print)
    }

    pub fn layer(&self, id: CourseSymbolID) -> Option<PurpleLayer> {
        self.catalog.spec(id).map(|spec| spec.layer)
    }
}
