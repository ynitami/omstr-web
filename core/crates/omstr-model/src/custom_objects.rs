use serde::{Deserialize, Serialize};

use crate::event::CourseID;
use crate::north_lines::RGBColor;
use crate::primitives::{EntityID, MapPoint};

pub enum CustomColorTag {}
pub enum CustomSymbolTag {}
pub enum CustomObjectTag {}

pub type CustomColorID = EntityID<CustomColorTag>;
pub type CustomSymbolID = EntityID<CustomSymbolTag>;
pub type CustomObjectID = EntityID<CustomObjectTag>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LayerTier {
    BelowUnderlay,
    BetweenUnderlayBands,
    AboveUnderlayBelowUpperPurple,
    Top,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LayerOrder {
    pub tier: LayerTier,
    pub position: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomColor {
    pub id: CustomColorID,
    pub name: String,
    pub rgb: RGBColor,
    pub layer: LayerOrder,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "LineDashWire", into = "LineDashWire")]
pub enum LineDash {
    Solid,
    Dashed { dash: f64, gap: f64 },
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum LineDashWire {
    Solid {},
    Dashed { dash: f64, gap: f64 },
}

impl From<LineDashWire> for LineDash {
    fn from(wire: LineDashWire) -> Self {
        match wire {
            LineDashWire::Solid {} => LineDash::Solid,
            LineDashWire::Dashed { dash, gap } => LineDash::Dashed { dash, gap },
        }
    }
}

impl From<LineDash> for LineDashWire {
    fn from(dash: LineDash) -> Self {
        match dash {
            LineDash::Solid => LineDashWire::Solid {},
            LineDash::Dashed { dash, gap } => LineDashWire::Dashed { dash, gap },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextAlignment {
    Left,
    Centre,
    Right,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CustomSymbolKind {
    Point {
        color: CustomColorID,
        diameter: f64,
    },
    Line {
        color: CustomColorID,
        width: f64,
        dash: LineDash,
    },
    #[serde(rename_all = "camelCase")]
    Area {
        #[serde(skip_serializing_if = "Option::is_none", default)]
        fill: Option<CustomColorID>,
        #[serde(skip_serializing_if = "Option::is_none", default)]
        border: Option<CustomColorID>,
        border_width: f64,
    },
    #[serde(rename_all = "camelCase")]
    Text {
        color: CustomColorID,
        font_name: String,
        size: f64,
        bold: bool,
        italic: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomSymbol {
    pub id: CustomSymbolID,
    pub name: String,
    pub kind: CustomSymbolKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "CustomGeometryWire", into = "CustomGeometryWire")]
pub enum CustomGeometry {
    Point(MapPoint),
    Path { points: Vec<MapPoint>, closed: bool },
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum CustomGeometryWire {
    Point {
        #[serde(rename = "_0")]
        point: MapPoint,
    },
    Path {
        #[serde(rename = "_0")]
        points: Vec<MapPoint>,
        closed: bool,
    },
}

impl From<CustomGeometryWire> for CustomGeometry {
    fn from(wire: CustomGeometryWire) -> Self {
        match wire {
            CustomGeometryWire::Point { point } => CustomGeometry::Point(point),
            CustomGeometryWire::Path { points, closed } => CustomGeometry::Path { points, closed },
        }
    }
}

impl From<CustomGeometry> for CustomGeometryWire {
    fn from(geometry: CustomGeometry) -> Self {
        match geometry {
            CustomGeometry::Point(point) => CustomGeometryWire::Point { point },
            CustomGeometry::Path { points, closed } => CustomGeometryWire::Path { points, closed },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomText {
    pub string: String,
    pub alignment: TextAlignment,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub size: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomObject {
    pub id: CustomObjectID,
    pub symbol: CustomSymbolID,
    pub geometry: CustomGeometry,
    pub rotation_degrees: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub text: Option<CustomText>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub courses: Option<Vec<CourseID>>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct CustomLayers {
    pub colors: Vec<CustomColor>,
    pub symbols: Vec<CustomSymbol>,
    pub objects: Vec<CustomObject>,
}

impl CustomLayers {
    pub fn objects_shown_on(&self, course: &CourseID) -> Vec<&CustomObject> {
        self.objects.iter().filter(|object| object.courses.as_ref().is_none_or(|courses| courses.contains(course))).collect()
    }
}
