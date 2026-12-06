use omstr_edit::description_cell::{cell_title, description_cells, DescriptionCell, DescriptionCellContent};
use omstr_model::control_description::{ControlDescription, DescriptionDimensions, DescriptionInstruction};
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbolCatalog};

fn catalog() -> &'static DescriptionSymbolCatalog {
    DescriptionSymbolCatalog::control_descriptions_2024()
}

#[test]
fn a_symbol_of_the_column_is_drawn_and_named_with_its_number_in_the_help_and_label() {
    let cell = DescriptionCell::new(DescriptionColumn::D, Some("1.7"));
    let symbol = catalog().symbol("1.7").unwrap();
    assert_eq!(cell.content, DescriptionCellContent::Symbol(symbol.clone()));
    assert_eq!(cell.help, format!("D 欄 1.7 {}", symbol.japanese_name()));
    assert_eq!(cell.accessibility_label, format!("D 欄: {}（記号番号 1.7）", symbol.japanese_name()));
}

#[test]
fn a_value_that_is_not_a_symbol_of_the_column_stays_text() {
    assert_eq!(DescriptionCell::new(DescriptionColumn::F, Some("2|3")).content, DescriptionCellContent::Text("2|3".into()));
    assert_eq!(DescriptionCell::new(DescriptionColumn::G, Some("1.7")).content, DescriptionCellContent::Text("1.7".into()));
    assert_eq!(DescriptionCell::new(DescriptionColumn::F, Some("2|3")).accessibility_label, "F 欄: 2|3");
}

#[test]
fn an_empty_column_says_so() {
    let cell = DescriptionCell::new(DescriptionColumn::H, None);
    assert!(cell.is_empty());
    assert_eq!(cell.help, "H 欄: 空");
}

#[test]
fn an_instruction_adds_its_length() {
    let instruction = DescriptionInstruction { symbol: "15.3".into(), length: Some(120.4) };
    let cell = DescriptionCell::for_instruction(Some(&instruction), DescriptionColumn::Instruction);
    assert_eq!(cell.symbol().map(|symbol| symbol.id.as_str()), Some("15.3"));
    assert!(cell.help.starts_with("この後の特別指示 15.3 "));
    assert!(cell.help.ends_with("（120 m）"));
    assert!(cell.accessibility_label.ends_with("、120 m"));
    assert!(DescriptionCell::for_instruction(None, DescriptionColumn::StartDistance).is_empty());
}

#[test]
fn a_control_description_gives_the_six_columns_in_order() {
    let description =
        ControlDescription { feature: Some("1.7".into()), dimensions: Some(DescriptionDimensions::Text("2m".into())), ..ControlDescription::default() };
    let cells = description_cells(&description);
    assert_eq!(
        cells.iter().map(|cell| cell.column).collect::<Vec<_>>(),
        [DescriptionColumn::C, DescriptionColumn::D, DescriptionColumn::E, DescriptionColumn::F, DescriptionColumn::G, DescriptionColumn::H]
    );
    assert_eq!(cells.iter().map(DescriptionCell::is_empty).collect::<Vec<_>>(), [true, false, true, false, true, true]);
}

#[test]
fn every_column_has_the_cell_title_of_the_swift_source() {
    let swift = [
        (DescriptionColumn::Start, "スタート"),
        (DescriptionColumn::Instruction, "この後の特別指示"),
        (DescriptionColumn::Finish, "フィニッシュまでの指示"),
        (DescriptionColumn::StartDistance, "スタート三角までの距離"),
        (DescriptionColumn::C, "C 欄"),
        (DescriptionColumn::D, "D 欄"),
        (DescriptionColumn::E, "E 欄"),
        (DescriptionColumn::F, "F 欄"),
        (DescriptionColumn::G, "G 欄"),
        (DescriptionColumn::H, "H 欄"),
    ];
    assert_eq!(swift.len(), DescriptionColumn::ALL.len());
    for (column, title) in swift {
        assert_eq!(cell_title(column), title, "{column:?}");
    }
}

#[test]
fn the_texts_of_a_cell_are_the_swift_wording() {
    let symbol = catalog().symbol("16.2").unwrap();
    let finish = DescriptionCell::for_instruction(
        Some(&DescriptionInstruction { symbol: "16.2".into(), length: Some(80.5) }),
        DescriptionColumn::Finish,
    );
    assert_eq!(finish.help, format!("フィニッシュまでの指示 16.2 {}（81 m）", symbol.japanese_name()));
    assert_eq!(finish.accessibility_label, format!("フィニッシュまでの指示: {}（記号番号 16.2）、81 m", symbol.japanese_name()));
    let empty = DescriptionCell::for_instruction(None, DescriptionColumn::StartDistance);
    assert_eq!((empty.help.as_str(), empty.accessibility_label.as_str()), ("スタート三角までの距離: 空", "スタート三角までの距離: 空"));
    let text = DescriptionCell::for_instruction(Some(&DescriptionInstruction { symbol: "x".into(), length: Some(2.5) }), DescriptionColumn::Instruction);
    assert_eq!((text.help.as_str(), text.accessibility_label.as_str()), ("この後の特別指示: x（3 m）", "この後の特別指示: x、3 m"));
}

#[test]
fn only_the_instruction_columns_are_wide() {
    let wide: Vec<DescriptionColumn> =
        DescriptionColumn::ALL.into_iter().filter(|&column| DescriptionCell::new(column, None).is_wide()).collect();
    assert_eq!(wide, [DescriptionColumn::Instruction, DescriptionColumn::Finish, DescriptionColumn::StartDistance]);
}
