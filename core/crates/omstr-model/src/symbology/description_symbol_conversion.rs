use super::description_symbols::DescriptionColumn;

pub struct DescriptionSymbolConversion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptionSymbolReference {
    pub id: String,
    pub reference: String,
}

const RENUMBERED: [(&str, &[(&str, &str)]); 9] = [
    ("D", &[("5.23", "5.21"), ("5.24", "5.22"), ("5.25", "5.23"), ("5.26", "5.24")]),
    ("F", &[("11.7", "11.1")]),
    (
        "G",
        &[
            ("11.1", "12.1"),
            ("11.2", "12.2"),
            ("11.3", "12.3"),
            ("11.4", "12.4"),
            ("11.5", "12.5"),
            ("11.6", "12.6"),
            ("11.8", "12.7"),
            ("11.9", "12.8"),
            ("11.10", "12.9"),
            ("11.11", "12.10"),
            ("11.13", "12.11"),
            ("11.14", "12.12"),
            ("11.12", "12.13"),
            ("11.15", "12.14"),
        ],
    ),
    ("H", &[("12.1", "13.1"), ("12.2", "13.2"), ("12.4", "13.3")]),
    ("W", &[("13.1", "15.1"), ("13.2", "15.2"), ("13.5", "15.5")]),
    ("X", &[("13.3", "15.3"), ("13.4", "15.4")]),
    ("Y", &[("15.6", "15.6")]),
    ("Z", &[("14.1", "16.1"), ("14.2", "16.2"), ("14.3", "16.3")]),
    ("V", &[("13.6", "14.1")]),
];

const EVERY_NUMBER_CHANGED: [&str; 7] = ["G", "H", "W", "X", "Y", "Z", "V"];

const COLUMNS: [(&str, DescriptionColumn); 12] = [
    ("A", DescriptionColumn::Start),
    ("C", DescriptionColumn::C),
    ("D", DescriptionColumn::D),
    ("E", DescriptionColumn::E),
    ("F", DescriptionColumn::F),
    ("G", DescriptionColumn::G),
    ("H", DescriptionColumn::H),
    ("W", DescriptionColumn::Instruction),
    ("X", DescriptionColumn::Instruction),
    ("Y", DescriptionColumn::Instruction),
    ("Z", DescriptionColumn::Finish),
    ("V", DescriptionColumn::StartDistance),
];

const DIRECTIONS: [&str; 9] = ["", "N", "NE", "E", "SE", "S", "SW", "W", "NW"];

impl DescriptionSymbolConversion {
    pub const SOURCE_COMMIT: &'static str = "bcd20c43c15a1f7746c68fa1ea9c881228ea5aee";
    pub const SOURCE: &'static str =
        "Purple Pen, src/PurplePenCore/symbols.xml (license text from doc/userdocs/WebSite/license.htm)";

    pub fn reference(kind: &str, purple_pen_id: &str, standard: Option<&str>) -> Option<DescriptionSymbolReference> {
        if standard == Some("2004") {
            return None;
        }
        let column = COLUMNS.iter().find(|(key, _)| *key == kind).map(|(_, column)| *column)?;
        if column == DescriptionColumn::Start {
            return (purple_pen_id == "start")
                .then(|| DescriptionSymbolReference { id: "start".to_string(), reference: "start".to_string() });
        }
        let number_end = purple_pen_id.find(|c: char| !(c.is_numeric() || c == '.')).unwrap_or(purple_pen_id.len());
        let (number, suffix) = purple_pen_id.split_at(number_end);
        if number.is_empty() || !DIRECTIONS.contains(&suffix) {
            return None;
        }
        let renumbered = RENUMBERED
            .iter()
            .find(|(key, _)| *key == kind)
            .and_then(|(_, table)| table.iter().find(|(from, _)| *from == number))
            .map(|(_, to)| *to);
        let mapped = match renumbered {
            Some(found) => found,
            None if EVERY_NUMBER_CHANGED.contains(&kind) => return None,
            None => number,
        };
        if column == DescriptionColumn::F && mapped.starts_with("9.") {
            return None;
        }
        Some(DescriptionSymbolReference { id: format!("{mapped}{suffix}"), reference: mapped.to_string() })
    }
}
