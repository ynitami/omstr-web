use omstr_edit::recent_description_symbols::RecentDescriptionSymbols;
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbolCatalog};

fn ids(symbols: Vec<&omstr_model::symbology::DescriptionSymbol>) -> Vec<&str> {
    symbols.into_iter().map(|symbol| symbol.id.as_str()).collect()
}

#[test]
fn the_last_used_comes_first_once_and_only_in_its_own_column() {
    let catalog = DescriptionSymbolCatalog::control_descriptions_2024();
    let mut recent = RecentDescriptionSymbols::new();
    for id in ["1.1", "2.1", "1.1", "12.1NE"] {
        recent.use_symbol(catalog.symbol(id).unwrap());
    }
    assert_eq!(ids(recent.symbols(DescriptionColumn::D)), ["1.1", "2.1"]);
    assert_eq!(ids(recent.symbols(DescriptionColumn::G)), ["12.1NE"]);
    assert!(recent.symbols(DescriptionColumn::C).is_empty());
}

#[test]
fn only_the_last_eight_are_kept() {
    let catalog = DescriptionSymbolCatalog::control_descriptions_2024();
    let mut recent = RecentDescriptionSymbols::new();
    let symbols: Vec<_> = catalog.symbols_in(DescriptionColumn::D).into_iter().take(10).collect();
    assert_eq!(symbols.len(), 10);
    for symbol in &symbols {
        recent.use_symbol(symbol);
    }
    let expected: Vec<&str> = symbols.iter().rev().take(RecentDescriptionSymbols::LIMIT).map(|symbol| symbol.id.as_str()).collect();
    assert_eq!(RecentDescriptionSymbols::LIMIT, 8);
    assert_eq!(ids(recent.symbols(DescriptionColumn::D)), expected);
}
