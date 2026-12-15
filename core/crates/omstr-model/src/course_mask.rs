use serde::{Deserialize, Serialize};

use crate::event::{Course, CourseControlID, Event};
use crate::primitives::{EntityID, MapPoint, MapRect};
use crate::symbol_hiding::WhiteContent;
use crate::symbology::CourseSymbolCatalog;

pub enum MaskSectionTag {}
pub enum MaskEditTag {}

pub type MaskSectionID = EntityID<MaskSectionTag>;
pub type MaskEditID = EntityID<MaskEditTag>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LengthUnit {
    GroundMetres,
    MapMillimetres,
    PrintMillimetres,
    PrintMillimetresScaledLikeCourseSymbols,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapLength {
    pub value: f64,
    pub unit: LengthUnit,
}

impl MapLength {
    pub const fn new(value: f64, unit: LengthUnit) -> Self {
        MapLength { value, unit }
    }

    pub const fn metres(value: f64) -> Self {
        MapLength::new(value, LengthUnit::GroundMetres)
    }

    pub fn map_millimetres(&self, map_scale: i64, print_scale: i64, symbol_size_percent: i64, catalog: &CourseSymbolCatalog) -> f64 {
        let print_to_map = print_scale as f64 / map_scale as f64;
        match self.unit {
            LengthUnit::GroundMetres => self.value * 1000.0 / map_scale as f64,
            LengthUnit::MapMillimetres => self.value,
            LengthUnit::PrintMillimetres => self.value * print_to_map,
            LengthUnit::PrintMillimetresScaledLikeCourseSymbols => {
                self.value * catalog.factor_with_symbol_size(print_scale, symbol_size_percent).unwrap_or(1.0) * print_to_map
            }
        }
    }

    pub fn print_millimetres(&self, map_scale: i64, print_scale: i64, symbol_size_percent: i64) -> f64 {
        self.map_millimetres(map_scale, print_scale, symbol_size_percent, CourseSymbolCatalog::isom2017_2()) * map_scale as f64 / print_scale as f64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MaskStyle {
    Window,
    Corridor,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaskSection {
    pub id: MaskSectionID,
    pub first: CourseControlID,
    pub last: CourseControlID,
    pub style: MaskStyle,
    pub radius: MapLength,
    pub width: MapLength,
}

impl MaskSection {
    pub const DEFAULT_RADIUS: MapLength = MapLength::metres(75.0);
    pub const DEFAULT_WIDTH: MapLength = MapLength::metres(100.0);

    pub fn new(id: MaskSectionID, first: CourseControlID, last: CourseControlID, style: MaskStyle) -> Self {
        MaskSection { id, first, last, style, radius: MaskSection::DEFAULT_RADIUS, width: MaskSection::DEFAULT_WIDTH }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MaskEditOperation {
    AddToWhiteRange,
    RemoveFromWhiteRange,
    AddWhite,
    RemoveWhite,
}

impl MaskEditOperation {
    pub fn applies_to_white_range(&self) -> bool {
        matches!(self, MaskEditOperation::AddToWhiteRange | MaskEditOperation::RemoveFromWhiteRange)
    }

    pub fn adds(&self) -> bool {
        matches!(self, MaskEditOperation::AddToWhiteRange | MaskEditOperation::AddWhite)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "MaskShapeWire", into = "MaskShapeWire")]
pub enum MaskShape {
    Polygon(Vec<MapPoint>),
    Circle { center: MapPoint, radius: f64 },
    Rectangle(MapRect),
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum MaskShapeWire {
    Polygon {
        #[serde(rename = "_0")]
        points: Vec<MapPoint>,
    },
    Circle {
        center: MapPoint,
        radius: f64,
    },
    Rectangle {
        #[serde(rename = "_0")]
        rect: MapRect,
    },
}

impl From<MaskShapeWire> for MaskShape {
    fn from(wire: MaskShapeWire) -> Self {
        match wire {
            MaskShapeWire::Polygon { points } => MaskShape::Polygon(points),
            MaskShapeWire::Circle { center, radius } => MaskShape::Circle { center, radius },
            MaskShapeWire::Rectangle { rect } => MaskShape::Rectangle(rect),
        }
    }
}

impl From<MaskShape> for MaskShapeWire {
    fn from(shape: MaskShape) -> Self {
        match shape {
            MaskShape::Polygon(points) => MaskShapeWire::Polygon { points },
            MaskShape::Circle { center, radius } => MaskShapeWire::Circle { center, radius },
            MaskShape::Rectangle(rect) => MaskShapeWire::Rectangle { rect },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaskEdit {
    pub id: MaskEditID,
    pub operation: MaskEditOperation,
    pub shape: MaskShape,
    pub is_enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseMask {
    pub sections: Vec<MaskSection>,
    pub white_opacity_percent: f64,
    pub keep_clear: MapLength,
    pub edits: Vec<MaskEdit>,
    pub white_content: WhiteContent,
}

impl CourseMask {
    pub const DEFAULT_KEEP_CLEAR: MapLength = MapLength::metres(75.0);

    pub fn default_keep_clear(print_scale: i64) -> MapLength {
        MapLength::metres(CourseSymbolCatalog::isom2017_2().control_footprint_metres(print_scale).unwrap_or(CourseMask::DEFAULT_KEEP_CLEAR.value))
    }

    pub fn whitens(&self) -> bool {
        !self.sections.is_empty() && self.white_opacity_percent > 0.0
    }
}

impl Default for CourseMask {
    fn default() -> Self {
        CourseMask {
            sections: Vec::new(),
            white_opacity_percent: 100.0,
            keep_clear: CourseMask::DEFAULT_KEEP_CLEAR,
            edits: Vec::new(),
            white_content: WhiteContent::White,
        }
    }
}

impl Event {
    pub fn map_millimetres(&self, length: &MapLength, course: &Course) -> f64 {
        length.map_millimetres(self.map_scale, course.print_scale, course.symbol_size_percent, CourseSymbolCatalog::isom2017_2())
    }

    pub fn print_millimetres(&self, length: &MapLength, course: &Course) -> f64 {
        length.print_millimetres(self.map_scale, course.print_scale, course.symbol_size_percent)
    }
}
