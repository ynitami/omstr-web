use std::collections::{BTreeMap, BTreeSet};

use omstr_model::symbology::{DescriptionColumn, DescriptionDrawingSource, DescriptionSymbolCatalog, DescriptionSymbolConversion};

fn catalog() -> &'static DescriptionSymbolCatalog {
    DescriptionSymbolCatalog::control_descriptions_2024()
}

fn ids(symbols: &[&omstr_model::symbology::DescriptionSymbol]) -> Vec<String> {
    symbols.iter().map(|symbol| symbol.id.clone()).collect()
}

#[test]
fn every_column_has_symbols_named_in_english_and_japanese() {
    let mut counts: BTreeMap<DescriptionColumn, usize> = BTreeMap::new();
    for symbol in &catalog().symbols {
        *counts.entry(symbol.column).or_default() += 1;
    }
    use DescriptionColumn::*;
    let expected = BTreeMap::from([(Start, 1), (C, 11), (D, 73), (E, 11), (F, 3), (G, 70), (H, 3), (Instruction, 6), (Finish, 3), (StartDistance, 1)]);
    assert_eq!(counts, expected);
    for symbol in &catalog().symbols {
        assert!(symbol.names.contains_key("en"), "{}", symbol.id);
        assert!(symbol.names.contains_key("ja"), "{}", symbol.id);
        assert!(!symbol.shapes.is_empty(), "{}", symbol.id);
    }
    let unique: BTreeSet<&str> = catalog().symbols.iter().map(|symbol| symbol.id.as_str()).collect();
    assert_eq!(unique.len(), catalog().symbols.len());
}

#[test]
fn the_converted_data_carries_the_purple_pen_notice_and_its_source_commit() {
    let converted = &catalog().converted;
    let copyright = converted.copyright.as_deref().expect("a copyright line");
    let license = converted.license.as_deref().expect("a licence text");
    assert!(copyright.starts_with("Copyright © 2006-2007, "));
    assert_eq!(license.lines().next(), Some(copyright));
    assert!(license[copyright.len()..].starts_with("\nAll rights reserved.\n\nRedistribution"));
    assert!(license.contains("THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS"));
    assert_eq!(converted.source_commit.as_deref(), Some("bcd20c43c15a1f7746c68fa1ea9c881228ea5aee"));
    assert!(converted.symbols.iter().all(|symbol| symbol.drawing == DescriptionDrawingSource::SymbolsXML && symbol.purple_pen_id.is_some()));
}

#[test]
fn only_the_distance_to_the_start_triangle_is_drawn_by_omstr() {
    let drawn: Vec<&str> =
        catalog().symbols.iter().filter(|symbol| symbol.drawing == DescriptionDrawingSource::Omstr).map(|symbol| symbol.id.as_str()).collect();
    assert_eq!(drawn, ["14.1"]);
    assert_eq!(catalog().symbol("14.1").map(|symbol| symbol.column), Some(DescriptionColumn::StartDistance));
    let named_by_omstr: Vec<&str> = catalog()
        .symbols
        .iter()
        .filter(|symbol| symbol.name_sources.as_ref().and_then(|sources| sources.get("ja")).map(String::as_str) == Some("omstr"))
        .map(|symbol| symbol.id.as_str())
        .collect();
    assert_eq!(named_by_omstr, ["2.10", "5.23", "5.24", "13.3", "14.1", "15.6"]);
}

#[test]
fn purple_pen_numbers_are_renumbered_to_2024() {
    let id = |kind, purple_pen_id, standard| DescriptionSymbolConversion::reference(kind, purple_pen_id, standard).map(|reference| reference.id);
    assert_eq!(id("G", "11.1NE", None).as_deref(), Some("12.1NE"));
    assert_eq!(id("G", "11.12", Some("2018")).as_deref(), Some("12.13"));
    assert_eq!(id("D", "5.23", None).as_deref(), Some("5.21"));
    assert_eq!(id("D", "1.8", None).as_deref(), Some("1.8"));
    assert_eq!(id("Z", "14.3", None).as_deref(), Some("16.3"));
    assert_eq!(id("D", "1.8", Some("2004")), None);
    assert_eq!(id("F", "9.1", None), None);
    assert_eq!(id("G", "11.99", None), None);
}

#[test]
fn the_renumbered_symbols_keep_their_2024_names() {
    assert_eq!(catalog().symbol("12.14").map(|symbol| symbol.english_name()), Some("Between"));
    assert_eq!(catalog().symbol("11.1").map(|symbol| symbol.english_name()), Some("Bend"));
    assert_eq!(catalog().symbol("16.3").map(|symbol| symbol.column), Some(DescriptionColumn::Finish));
    assert_eq!(catalog().symbol("15.6").map(|symbol| symbol.japanese_name()), Some("地図を裏返す"));
    assert!(catalog().symbol("5.24").and_then(|symbol| symbol.change_from_2018.as_ref()).is_some());
}

#[test]
fn search_matches_japanese_names_and_number_prefixes_within_a_column() {
    assert_eq!(ids(&catalog().search("きれつ", DescriptionColumn::D)), ["1.7", "1.8"]);
    let prefixed = catalog().search("12.1", DescriptionColumn::G);
    assert!(prefixed.iter().all(|symbol| symbol.id.starts_with("12.1")));
    assert_eq!(prefixed.len(), 8 + 1 + 1 + 1 + 1 + 8);
    assert!(catalog().search("きれつ", DescriptionColumn::G).is_empty());
    assert_eq!(catalog().search("", DescriptionColumn::H).len(), 3);
    assert_eq!(catalog().search("cliff", DescriptionColumn::D).first().map(|symbol| symbol.id.as_str()), Some("2.1"));
}

#[test]
fn a_query_with_zero_width_spaces_at_its_ends_finds_the_same_symbols() {
    for (query, column) in [("きれつ", DescriptionColumn::D), ("12.1", DescriptionColumn::G), ("cliff", DescriptionColumn::D)] {
        let padded = format!("\u{200B}{query}\u{200B}");
        assert_eq!(ids(&catalog().search(&padded, column)), ids(&catalog().search(query, column)), "{query}");
    }
    let mut greek = catalog().clone();
    let index = greek.symbols.iter().position(|symbol| symbol.id == "2.1").unwrap();
    greek.symbols[index].names.insert("el".to_string(), "ΟΔΟΣ".to_string());
    assert_eq!(ids(&greek.search("οδοσ", DescriptionColumn::D)), ["2.1"]);
    assert_eq!(ids(&greek.search("\u{200B}ΟΔΟΣ", DescriptionColumn::D)), ["2.1"]);
}
