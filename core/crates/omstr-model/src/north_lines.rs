use serde::{Deserialize, Serialize};

use crate::course_mask::{LengthUnit, MapLength};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "NorthLineSymbolsWire", into = "NorthLineSymbolsWire")]
pub enum NorthLineSymbols {
    Automatic,
    Chosen(Vec<String>),
    None,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum NorthLineSymbolsWire {
    Automatic {},
    Chosen {
        #[serde(rename = "_0")]
        codes: Vec<String>,
    },
    None {},
}

impl From<NorthLineSymbolsWire> for NorthLineSymbols {
    fn from(wire: NorthLineSymbolsWire) -> Self {
        match wire {
            NorthLineSymbolsWire::Automatic {} => NorthLineSymbols::Automatic,
            NorthLineSymbolsWire::Chosen { codes } => NorthLineSymbols::Chosen(codes),
            NorthLineSymbolsWire::None {} => NorthLineSymbols::None,
        }
    }
}

impl From<NorthLineSymbols> for NorthLineSymbolsWire {
    fn from(symbols: NorthLineSymbols) -> Self {
        match symbols {
            NorthLineSymbols::Automatic => NorthLineSymbolsWire::Automatic {},
            NorthLineSymbols::Chosen(codes) => NorthLineSymbolsWire::Chosen { codes },
            NorthLineSymbols::None => NorthLineSymbolsWire::None {},
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RGBColor {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
}

impl RGBColor {
    pub const BLACK: RGBColor = RGBColor { red: 0.0, green: 0.0, blue: 0.0 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NorthAngleReference {
    MapUp,
    TrueNorth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PurpleSide {
    BelowPurple,
    AbovePurple,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawnNorthLineExtent {
    Off,
    WhiteAreaWhenUnderlayHasNone,
    WhiteArea,
    WholeMap,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawnNorthLines {
    pub extent: DrawnNorthLineExtent,
    pub angle_degrees: f64,
    pub angle_reference: NorthAngleReference,
    pub spacing: MapLength,
    pub line_width: MapLength,
    pub color: RGBColor,
    pub purple_side: PurpleSide,
}

impl Default for DrawnNorthLines {
    fn default() -> Self {
        DrawnNorthLines {
            extent: DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone,
            angle_degrees: 0.0,
            angle_reference: NorthAngleReference::MapUp,
            spacing: MapLength::new(30.0, LengthUnit::MapMillimetres),
            line_width: MapLength::new(0.25, LengthUnit::PrintMillimetres),
            color: RGBColor::BLACK,
            purple_side: PurpleSide::BelowPurple,
        }
    }
}
