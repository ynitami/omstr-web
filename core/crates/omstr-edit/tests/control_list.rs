use std::cmp::Ordering;

use omstr_edit::control_list::{all_controls_list, compare_numerically, control_list, list_name};
use omstr_edit::description_cell::DescriptionCell;
use omstr_model::control_description::{ControlDescription, DescriptionDimensions, DescriptionInstruction};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbolCatalog};

fn event(repeating: bool) -> Event {
    let mut event = Event::new("Test", 10000);
    event.controls = vec![
        Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0)),
        Control::new(ControlID::new("a"), "31", ControlKind::Control, MapPoint::new(30.0, 40.0)),
        Control::new(ControlID::new("b"), "32", ControlKind::Control, MapPoint::new(30.0, 0.0)),
        Control::new(ControlID::new("f"), "F1", ControlKind::Finish, MapPoint::new(30.0, -12.0)),
    ];
    event.controls[1].description = ControlDescription {
        similar: Some("0.3".into()),
        feature: Some("1.13".into()),
        dimensions: Some(DescriptionDimensions::Text("2m".into())),
        location: Some("12.1NE".into()),
        ..ControlDescription::default()
    };
    let mut course = Course::new(CourseID::new("A"), "A", 10000);
    let order: &[&str] = if repeating { &["s", "a", "b", "a", "f"] } else { &["s", "a", "b", "f"] };
    course.elements = order
        .iter()
        .enumerate()
        .map(|(index, id)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}{index}")), ControlID::new(*id))))
        .collect();
    event.courses = vec![course];
    event
}

fn symbol(id: &str) -> &'static str {
    DescriptionSymbolCatalog::control_descriptions_2024().symbol(id).unwrap().japanese_name()
}

#[test]
fn rows_give_the_order_code_leg_length_and_description_columns() {
    let event = event(false);
    let rows = control_list(&event, &event.courses[0]);
    assert_eq!(rows.iter().map(|row| row.order.as_str()).collect::<Vec<_>>(), ["スタート", "1", "2", "ゴール"]);
    assert_eq!(rows.iter().map(|row| row.code.as_str()).collect::<Vec<_>>(), ["S1", "31", "32", "F1"]);
    assert_eq!(rows.iter().map(|row| row.leg_metres).collect::<Vec<_>>(), [None, Some(500.0), Some(400.0), Some(120.0)]);
    assert_eq!(
        rows[1].cells.iter().map(|cell| cell.column).collect::<Vec<_>>(),
        [DescriptionColumn::C, DescriptionColumn::D, DescriptionColumn::E, DescriptionColumn::F, DescriptionColumn::G, DescriptionColumn::H]
    );
    assert_eq!(
        rows[1].cells.iter().map(|cell| cell.help.clone()).collect::<Vec<_>>(),
        [
            format!("C 欄 0.3 {}", symbol("0.3")),
            format!("D 欄 1.13 {}", symbol("1.13")),
            "E 欄: 空".to_string(),
            "F 欄: 2m".to_string(),
            format!("G 欄 12.1NE {}", symbol("12.1NE")),
            "H 欄: 空".to_string(),
        ]
    );
    assert!(rows[2].cells.iter().all(DescriptionCell::is_empty));
}

#[test]
fn the_start_row_carries_the_start_distance_the_finish_row_the_finish_instruction_and_controls_their_instruction_after() {
    let mut event = event(false);
    event.courses[0].finish_instruction = Some(DescriptionInstruction { symbol: "16.2".into(), length: Some(120.0) });
    if let CourseElement::Control(placed) = &mut event.courses[0].elements[1] {
        placed.instruction_after = Some(DescriptionInstruction { symbol: "15.3".into(), length: Some(80.0) });
    }
    let rows = control_list(&event, &event.courses[0]);
    assert_eq!(
        rows.iter().map(|row| row.instruction.as_ref().map(|cell| cell.column)).collect::<Vec<_>>(),
        [Some(DescriptionColumn::StartDistance), Some(DescriptionColumn::Instruction), None, Some(DescriptionColumn::Finish)]
    );
    assert!(rows[0].instruction.as_ref().is_some_and(DescriptionCell::is_empty));
    assert_eq!(rows[1].instruction.as_ref().and_then(|cell| cell.symbol()).map(|symbol| symbol.id.as_str()), Some("15.3"));
    assert!(rows[1].instruction.as_ref().is_some_and(|cell| cell.help.ends_with("（80 m）")));
    assert_eq!(rows[3].instruction.as_ref().and_then(|cell| cell.symbol()).map(|symbol| symbol.id.as_str()), Some("16.2"));
}

#[test]
fn a_repeated_control_gets_the_number_of_each_visit() {
    let event = event(true);
    let rows = control_list(&event, &event.courses[0]);
    assert_eq!(rows.iter().map(|row| row.order.as_str()).collect::<Vec<_>>(), ["スタート", "1", "2", "3", "ゴール"]);
    assert_eq!(rows[1].control_id, rows[3].control_id);
    assert_ne!(rows[1].id, rows[3].id);
}

#[test]
fn every_kind_has_the_list_name_of_the_swift_source() {
    let swift = [
        (ControlKind::Start, "スタート"),
        (ControlKind::Control, "コントロール"),
        (ControlKind::Finish, "ゴール"),
        (ControlKind::MapIssue, "地図受け取り"),
        (ControlKind::MapExchange, "地図交換"),
    ];
    for (kind, name) in swift {
        assert_eq!(list_name(kind), name, "{kind:?}");
    }
}

#[test]
fn a_start_that_does_not_open_the_course_shows_only_an_instruction_it_has() {
    let mut event = event(false);
    event.courses[0].elements.insert(2, CourseElement::Control(CourseControl::new(CourseControlID::new("s-again"), ControlID::new("s"))));
    let rows = control_list(&event, &event.courses[0]);
    assert_eq!(rows[2].order, "スタート");
    assert_eq!(rows[2].instruction, None);
}

#[test]
fn all_controls_are_listed_in_the_order_of_a_numeric_compare() {
    let codes = ["100", "S1", "9", "F1", "10", "a", "B", "１1", "é", "f", "x01y", "x1z", "٣", "31", "3a", "𝟙", "M2"];
    let mut event = Event::new("Test", 10000);
    event.controls = codes
        .iter()
        .enumerate()
        .map(|(index, code)| Control::new(ControlID::new(format!("c{index}")), *code, ControlKind::Control, MapPoint::new(0.0, 0.0)))
        .collect();
    event.controls[1].kind = ControlKind::Start;
    let rows = all_controls_list(&event);
    let swift = ["9", "10", "100", "B", "F1", "S1", "a", "f", "x01y", "x1z", "é", "𝟙", "٣", "3a", "１1", "31", "M2"];
    assert_eq!(rows.iter().map(|row| row.code.as_str()).collect::<Vec<_>>(), swift);
    let start = rows.iter().find(|row| row.code == "S1").unwrap();
    assert_eq!((start.order.as_str(), start.id.raw_value(), start.leg_metres, &start.instruction), ("スタート", "c1", None, &None));
    assert!(rows.iter().filter(|row| row.code != "S1").all(|row| row.order.is_empty()));
}

#[test]
fn the_numeric_compare_matches_foundation() {
    let swift: [(&str, &str, Ordering); 22] = [
        ("01", "1", Ordering::Equal),
        ("a2", "a10", Ordering::Less),
        ("S1", "31", Ordering::Greater),
        ("a", "B", Ordering::Greater),
        ("１０", "9", Ordering::Greater),
        ("10", "９", Ordering::Greater),
        ("1.5", "1.10", Ordering::Less),
        ("x01y", "x1z", Ordering::Less),
        ("", "1", Ordering::Less),
        ("\u{304C}", "\u{304B}\u{3099}", Ordering::Equal),
        ("31", "3a", Ordering::Greater),
        ("007", "7", Ordering::Equal),
        ("12345678901234567890123", "2", Ordering::Greater),
        ("-1", "1", Ordering::Less),
        ("a", "a1", Ordering::Less),
        ("é", "f", Ordering::Greater),
        ("٣", "4", Ordering::Less),
        ("1２", "13", Ordering::Less),
        ("x", "１", Ordering::Less),
        ("\u{1F600}", "\u{FF01}", Ordering::Greater),
        ("0", "00", Ordering::Equal),
        ("\u{1D7D9}", "2", Ordering::Less),
    ];
    for (a, b, order) in swift {
        assert_eq!(compare_numerically(a, b), order, "{a} {b}");
    }
}
