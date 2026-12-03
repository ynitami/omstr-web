use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::text::{lowercased, trimming_whitespaces};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DescriptionColumn {
    #[serde(rename = "start")]
    Start,
    #[serde(rename = "C")]
    C,
    #[serde(rename = "D")]
    D,
    #[serde(rename = "E")]
    E,
    #[serde(rename = "F")]
    F,
    #[serde(rename = "G")]
    G,
    #[serde(rename = "H")]
    H,
    #[serde(rename = "instruction")]
    Instruction,
    #[serde(rename = "finish")]
    Finish,
    #[serde(rename = "startDistance")]
    StartDistance,
}

impl DescriptionColumn {
    pub const ALL: [DescriptionColumn; 10] = [
        DescriptionColumn::Start,
        DescriptionColumn::C,
        DescriptionColumn::D,
        DescriptionColumn::E,
        DescriptionColumn::F,
        DescriptionColumn::G,
        DescriptionColumn::H,
        DescriptionColumn::Instruction,
        DescriptionColumn::Finish,
        DescriptionColumn::StartDistance,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DescriptionShapeKind {
    #[serde(rename = "lines")]
    Lines,
    #[serde(rename = "polygon")]
    Polygon,
    #[serde(rename = "filled-polygon")]
    FilledPolygon,
    #[serde(rename = "circle")]
    Circle,
    #[serde(rename = "filled-circle")]
    FilledCircle,
    #[serde(rename = "beziers")]
    Beziers,
    #[serde(rename = "filled-beziers")]
    FilledBeziers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DescriptionLineEnd {
    Round,
    Flat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DescriptionLineCorner {
    Round,
    Sharp,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DescriptionShape {
    pub kind: DescriptionShapeKind,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub thickness: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ends: Option<DescriptionLineEnd>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub corners: Option<DescriptionLineCorner>,
    pub points: Vec<f64>,
}

impl DescriptionShape {
    pub fn coordinates(&self) -> Vec<(f64, f64)> {
        self.points.chunks_exact(2).map(|pair| (pair[0], pair[1])).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DescriptionDrawingSource {
    #[serde(rename = "symbolsXML")]
    SymbolsXML,
    #[serde(rename = "omstr")]
    Omstr,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionSymbol {
    pub id: String,
    pub reference: String,
    pub column: DescriptionColumn,
    pub names: BTreeMap<String, String>,
    pub shapes: Vec<DescriptionShape>,
    pub drawing: DescriptionDrawingSource,
    #[serde(rename = "purplePenID", skip_serializing_if = "Option::is_none", default)]
    pub purple_pen_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub name_sources: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub change_from_2018: Option<String>,
}

impl DescriptionSymbol {
    pub fn japanese_name(&self) -> &str {
        self.names.get("ja").or_else(|| self.names.get("en")).unwrap_or(&self.id)
    }

    pub fn english_name(&self) -> &str {
        self.names.get("en").unwrap_or(&self.id)
    }

    pub fn is_instruction_wide(&self) -> bool {
        matches!(self.column, DescriptionColumn::Instruction | DescriptionColumn::Finish | DescriptionColumn::StartDistance)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionSymbolFile {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub copyright: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub license: Option<String>,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source_commit: Option<String>,
    pub symbols: Vec<DescriptionSymbol>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionSymbolAmendment {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub names: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub name_sources: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub change_from_2018: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DescriptionSymbolAmendments {
    pub source: String,
    pub amendments: Vec<DescriptionSymbolAmendment>,
    pub symbols: Vec<DescriptionSymbol>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionSymbolCatalog {
    pub symbols: Vec<DescriptionSymbol>,
    pub converted: DescriptionSymbolFile,
}

const CONVERTED_JSON: &str = include_str!("../../resources/control-description-symbols.json");
const AMENDMENTS_JSON: &str = include_str!("../../resources/control-description-symbols-omstr.json");

impl DescriptionSymbolCatalog {
    pub fn control_descriptions_2024() -> &'static DescriptionSymbolCatalog {
        static CATALOG: OnceLock<DescriptionSymbolCatalog> = OnceLock::new();
        CATALOG.get_or_init(|| {
            let converted = serde_json::from_str(CONVERTED_JSON).expect("control-description-symbols.json is embedded at build time");
            let amendments =
                serde_json::from_str(AMENDMENTS_JSON).expect("control-description-symbols-omstr.json is embedded at build time");
            DescriptionSymbolCatalog::new(converted, amendments)
        })
    }

    pub fn new(converted: DescriptionSymbolFile, amendments: DescriptionSymbolAmendments) -> Self {
        let replaced: BTreeSet<&str> = amendments.symbols.iter().map(|symbol| symbol.id.as_str()).collect();
        let mut merged: Vec<DescriptionSymbol> =
            converted.symbols.iter().filter(|symbol| !replaced.contains(symbol.id.as_str())).cloned().collect();
        merged.extend(amendments.symbols.iter().cloned());
        for amendment in &amendments.amendments {
            let Some(symbol) = merged.iter_mut().find(|symbol| symbol.id == amendment.id) else { continue };
            for (language, name) in amendment.names.iter().flatten() {
                symbol.names.insert(language.clone(), name.clone());
            }
            if let Some(sources) = &amendment.name_sources {
                let combined = symbol.name_sources.get_or_insert_with(BTreeMap::new);
                for (language, source) in sources {
                    combined.insert(language.clone(), source.clone());
                }
            }
            if let Some(change) = &amendment.change_from_2018 {
                symbol.change_from_2018 = Some(change.clone());
            }
        }
        merged.sort_by(|a, b| order(&a.id).cmp(&order(&b.id)));
        DescriptionSymbolCatalog { symbols: merged, converted }
    }

    pub fn symbol(&self, id: &str) -> Option<&DescriptionSymbol> {
        self.symbols.iter().find(|symbol| symbol.id == id)
    }

    pub fn symbols_in(&self, column: DescriptionColumn) -> Vec<&DescriptionSymbol> {
        self.symbols.iter().filter(|symbol| symbol.column == column).collect()
    }

    pub fn search(&self, query: &str, column: DescriptionColumn) -> Vec<&DescriptionSymbol> {
        let needle = lowercased(trimming_whitespaces(query));
        let candidates = self.symbols_in(column);
        if needle.is_empty() {
            return candidates;
        }
        candidates
            .into_iter()
            .filter(|symbol| {
                lowercased(&symbol.id).starts_with(&needle) || symbol.names.values().any(|name| lowercased(name).contains(&needle))
            })
            .collect()
    }

    pub fn symbol_typed(&self, query: &str, column: DescriptionColumn) -> Option<&DescriptionSymbol> {
        let typed = lowercased(trimming_whitespaces(query));
        if let Some(exact) = self.symbols_in(column).into_iter().find(|symbol| lowercased(&symbol.id) == typed) {
            return Some(exact);
        }
        let found = self.search(query, column);
        if found.len() == 1 {
            found.into_iter().next()
        } else {
            None
        }
    }
}

const ORDER_DIRECTIONS: [&str; 9] = ["", "N", "NE", "E", "SE", "S", "SW", "W", "NW"];

fn order(id: &str) -> Vec<i64> {
    if id == "start" {
        return vec![-1];
    }
    let digits_end = id.find(|c: char| !(c.is_numeric() || c == '.')).unwrap_or(id.len());
    let (digits, suffix) = id.split_at(digits_end);
    let mut key: Vec<i64> = digits.split('.').filter(|part| !part.is_empty()).filter_map(|part| part.parse().ok()).collect();
    key.push(ORDER_DIRECTIONS.iter().position(|direction| *direction == suffix).unwrap_or(ORDER_DIRECTIONS.len()) as i64);
    key
}
