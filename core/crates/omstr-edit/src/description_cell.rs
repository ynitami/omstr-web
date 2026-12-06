use omstr_model::control_description::{ControlDescription, DescriptionInstruction};
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbol, DescriptionSymbolCatalog};

use crate::description_lines::{description_value, DESCRIPTION_COLUMNS};

#[derive(Clone, Debug, PartialEq)]
pub enum DescriptionCellContent {
    Symbol(DescriptionSymbol),
    Text(String),
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionCell {
    pub column: DescriptionColumn,
    pub content: DescriptionCellContent,
    pub help: String,
    pub accessibility_label: String,
}

impl DescriptionCell {
    pub fn new(column: DescriptionColumn, value: Option<&str>) -> Self {
        DescriptionCell::with_catalog(column, value, DescriptionSymbolCatalog::control_descriptions_2024())
    }

    pub fn with_catalog(column: DescriptionColumn, value: Option<&str>, catalog: &DescriptionSymbolCatalog) -> Self {
        let title = cell_title(column);
        match value {
            None => DescriptionCell {
                column,
                content: DescriptionCellContent::Empty,
                help: format!("{title}: 空"),
                accessibility_label: format!("{title}: 空"),
            },
            Some(value) => match catalog.symbol(value).filter(|symbol| symbol.column == column) {
                Some(symbol) => DescriptionCell {
                    column,
                    help: format!("{title} {} {}", symbol.id, symbol.japanese_name()),
                    accessibility_label: format!("{title}: {}（記号番号 {}）", symbol.japanese_name(), symbol.id),
                    content: DescriptionCellContent::Symbol(symbol.clone()),
                },
                None => DescriptionCell {
                    column,
                    content: DescriptionCellContent::Text(value.to_string()),
                    help: format!("{title}: {value}"),
                    accessibility_label: format!("{title}: {value}"),
                },
            },
        }
    }

    pub fn for_instruction(instruction: Option<&DescriptionInstruction>, column: DescriptionColumn) -> Self {
        DescriptionCell::for_instruction_with_catalog(instruction, column, DescriptionSymbolCatalog::control_descriptions_2024())
    }

    pub fn for_instruction_with_catalog(
        instruction: Option<&DescriptionInstruction>,
        column: DescriptionColumn,
        catalog: &DescriptionSymbolCatalog,
    ) -> Self {
        let mut cell = DescriptionCell::with_catalog(column, instruction.map(|instruction| instruction.symbol.as_str()), catalog);
        if let Some(metres) = instruction.and_then(|instruction| instruction.length) {
            let length = format!("{} m", metres.round() as i64);
            cell.help += &format!("（{length}）");
            cell.accessibility_label += &format!("、{length}");
        }
        cell
    }

    pub fn symbol(&self) -> Option<&DescriptionSymbol> {
        match &self.content {
            DescriptionCellContent::Symbol(symbol) => Some(symbol),
            DescriptionCellContent::Text(_) | DescriptionCellContent::Empty => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.content == DescriptionCellContent::Empty
    }

    pub fn is_wide(&self) -> bool {
        matches!(self.column, DescriptionColumn::Instruction | DescriptionColumn::Finish | DescriptionColumn::StartDistance)
    }
}

pub fn column_raw_value(column: DescriptionColumn) -> &'static str {
    match column {
        DescriptionColumn::Start => "start",
        DescriptionColumn::C => "C",
        DescriptionColumn::D => "D",
        DescriptionColumn::E => "E",
        DescriptionColumn::F => "F",
        DescriptionColumn::G => "G",
        DescriptionColumn::H => "H",
        DescriptionColumn::Instruction => "instruction",
        DescriptionColumn::Finish => "finish",
        DescriptionColumn::StartDistance => "startDistance",
    }
}

pub fn cell_title(column: DescriptionColumn) -> String {
    match column {
        DescriptionColumn::Start => "スタート".to_string(),
        DescriptionColumn::Instruction => "この後の特別指示".to_string(),
        DescriptionColumn::Finish => "フィニッシュまでの指示".to_string(),
        DescriptionColumn::StartDistance => "スタート三角までの距離".to_string(),
        DescriptionColumn::C
        | DescriptionColumn::D
        | DescriptionColumn::E
        | DescriptionColumn::F
        | DescriptionColumn::G
        | DescriptionColumn::H => format!("{} 欄", column_raw_value(column)),
    }
}

pub fn description_cells(description: &ControlDescription) -> Vec<DescriptionCell> {
    description_cells_with_catalog(description, DescriptionSymbolCatalog::control_descriptions_2024())
}

pub fn description_cells_with_catalog(description: &ControlDescription, catalog: &DescriptionSymbolCatalog) -> Vec<DescriptionCell> {
    DESCRIPTION_COLUMNS
        .iter()
        .map(|&column| DescriptionCell::with_catalog(column, description_value(description, column), catalog))
        .collect()
}
