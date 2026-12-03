use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::primitives::MapPoint;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DescriptionDimensions {
    Symbol(String),
    Text(String),
}

#[derive(Serialize, Deserialize)]
struct DescriptionDimensionsWire {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    text: Option<String>,
}

impl Serialize for DescriptionDimensions {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let wire = match self {
            DescriptionDimensions::Symbol(symbol) => DescriptionDimensionsWire { symbol: Some(symbol.clone()), text: None },
            DescriptionDimensions::Text(text) => DescriptionDimensionsWire { symbol: None, text: Some(text.clone()) },
        };
        wire.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for DescriptionDimensions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = DescriptionDimensionsWire::deserialize(deserializer)?;
        match (wire.symbol, wire.text) {
            (Some(symbol), _) => Ok(DescriptionDimensions::Symbol(symbol)),
            (None, Some(text)) => Ok(DescriptionDimensions::Text(text)),
            (None, None) => Err(D::Error::missing_field("text")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ControlDescription {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub similar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub feature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub appearance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub dimensions: Option<DescriptionDimensions>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub other: Option<String>,
}

impl ControlDescription {
    pub fn is_empty(&self) -> bool {
        *self == ControlDescription::default()
    }

    pub fn has_feature(&self) -> bool {
        self.feature.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DescriptionInstruction {
    pub symbol: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub length: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionPlacement {
    pub top_left: MapPoint,
    pub cell_size: f64,
}
