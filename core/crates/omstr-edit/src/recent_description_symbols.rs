use std::collections::HashMap;

use omstr_model::symbology::{DescriptionColumn, DescriptionSymbol, DescriptionSymbolCatalog};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentDescriptionSymbols {
    ids: HashMap<DescriptionColumn, Vec<String>>,
}

impl RecentDescriptionSymbols {
    pub const LIMIT: usize = 8;

    pub fn new() -> Self {
        RecentDescriptionSymbols::default()
    }

    pub fn use_symbol(&mut self, symbol: &DescriptionSymbol) {
        let list = self.ids.entry(symbol.column).or_default();
        list.retain(|id| id != &symbol.id);
        list.insert(0, symbol.id.clone());
        list.truncate(RecentDescriptionSymbols::LIMIT);
    }

    pub fn symbols(&self, column: DescriptionColumn) -> Vec<&'static DescriptionSymbol> {
        self.symbols_in_catalog(column, DescriptionSymbolCatalog::control_descriptions_2024())
    }

    pub fn symbols_in_catalog<'c>(&self, column: DescriptionColumn, catalog: &'c DescriptionSymbolCatalog) -> Vec<&'c DescriptionSymbol> {
        self.ids.get(&column).into_iter().flatten().filter_map(|id| catalog.symbol(id)).collect()
    }
}
