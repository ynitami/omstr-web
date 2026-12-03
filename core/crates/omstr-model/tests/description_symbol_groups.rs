use omstr_model::symbology::{DescriptionColumn, DescriptionSymbol, DescriptionSymbolCatalog};

fn catalog() -> &'static DescriptionSymbolCatalog {
    DescriptionSymbolCatalog::control_descriptions_2024()
}

#[test]
fn every_feature_symbol_falls_in_a_named_iof_group() {
    let groups = catalog().groups(DescriptionColumn::D, "");
    let headings: Vec<String> = groups.iter().map(|group| group.heading()).collect();
    assert_eq!(headings, ["1 地形", "2 岩と石", "3 水と湿地", "4 植生", "5 人工物", "6 特殊な地物"]);
    let short_names: Vec<&str> = groups.iter().map(|group| group.short_name.as_str()).collect();
    assert_eq!(short_names, ["地形", "岩と石", "水", "植生", "人工物", "特殊"]);
    let flattened: Vec<&DescriptionSymbol> = groups.iter().flat_map(|group| &group.symbols).collect();
    assert_eq!(flattened, catalog().symbols_in(DescriptionColumn::D));
}

#[test]
fn only_the_feature_and_dimension_columns_have_several_groups() {
    let grouped: Vec<DescriptionColumn> = DescriptionColumn::ALL.into_iter().filter(|column| catalog().is_grouped(*column)).collect();
    assert_eq!(grouped, [DescriptionColumn::D, DescriptionColumn::F]);
    assert_eq!(catalog().groups(DescriptionColumn::G, "").len(), 1);
}

#[test]
fn searching_keeps_only_the_groups_with_matches() {
    let symbol = catalog().symbol("2.1").expect("symbol 2.1");
    let groups = catalog().groups(DescriptionColumn::D, symbol.japanese_name());
    assert!(groups.iter().any(|group| group.number == "2" && group.symbols.contains(symbol)));
    assert!(groups.iter().all(|group| !group.symbols.is_empty()));
    assert!(catalog().groups(DescriptionColumn::D, "zzz").is_empty());
}

#[test]
fn a_symbol_number_picks_that_symbol_even_when_others_start_the_same() {
    assert_eq!(catalog().symbol_typed("1.1", DescriptionColumn::D).map(|symbol| symbol.id.as_str()), Some("1.1"));
    assert_eq!(catalog().symbol_typed(" 2.4 ", DescriptionColumn::D).map(|symbol| symbol.id.as_str()), Some("2.4"));
}

#[test]
fn a_name_that_matches_one_symbol_picks_it_and_an_ambiguous_one_does_not() {
    let gully = catalog().symbol("1.7").expect("symbol 1.7");
    let expected = (catalog().search(gully.japanese_name(), DescriptionColumn::D).len() == 1).then_some(gully);
    assert_eq!(catalog().symbol_typed(gully.japanese_name(), DescriptionColumn::D), expected);
    assert_eq!(catalog().symbol_typed("1", DescriptionColumn::D), None);
    assert_eq!(catalog().symbol_typed("2.4", DescriptionColumn::G), None);
}
