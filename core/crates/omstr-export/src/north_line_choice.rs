use std::collections::{BTreeSet, HashSet};

use omstr_model::north_lines::NorthLineSymbols;

use crate::loaded_underlay::LoadedUnderlay;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NorthLineOption {
    pub code: String,
    pub description: String,
    pub detected: bool,
}

pub fn north_line_symbols(choice: &NorthLineSymbols, underlay: &LoadedUnderlay) -> BTreeSet<i64> {
    if !underlay.is_ocad() {
        return BTreeSet::new();
    }
    match choice {
        NorthLineSymbols::Automatic => underlay.detected_north_lines.clone(),
        NorthLineSymbols::Chosen(codes) => {
            let wanted: HashSet<String> = codes.iter().cloned().collect();
            underlay.symbol_numbers(&wanted)
        }
        NorthLineSymbols::None => BTreeSet::new(),
    }
}

pub fn north_line_codes(choice: &NorthLineSymbols, underlay: &LoadedUnderlay) -> HashSet<String> {
    underlay.codes(&north_line_symbols(choice, underlay))
}

pub fn north_line_options(underlay: &LoadedUnderlay) -> Vec<NorthLineOption> {
    if !underlay.is_ocad() {
        return Vec::new();
    }
    underlay
        .line_symbols
        .iter()
        .filter(|symbol| !symbol.is_hidden)
        .map(|symbol| NorthLineOption {
            code: symbol.code.clone(),
            description: symbol.description.clone(),
            detected: underlay.detected_north_lines.contains(&symbol.number),
        })
        .collect()
}
