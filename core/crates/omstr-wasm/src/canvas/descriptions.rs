use omstr_edit::description_cell::cell_title;
use omstr_edit::description_lines::{description_value, DESCRIPTION_COLUMNS};
use omstr_model::control_description::DescriptionDimensions;
use omstr_model::event::ControlID;
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbol, DescriptionSymbolCatalog};
use omstr_path::{LineCap, LineJoin, Path, PathElement, Point};
use omstr_pdf::course_map::CORE_GRAPHICS_MITER_LIMIT;
use omstr_pdf::description::{description_symbol_marks, DescriptionMark};
use wasm_bindgen::prelude::*;

use super::course_pages::{cell_view, column_name, number_of};
use super::editor::to_json;
use super::views::{CardDescriptionView, DescriptionGridView, DescriptionGroupView, DescriptionMarkView, DescriptionSymbolPictureView, DescriptionSymbolView, InstructionFieldView};
use super::CanvasSession;

const COLUMNS: [DescriptionColumn; 10] = [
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

fn column_named(name: &str) -> Result<DescriptionColumn, JsError> {
    COLUMNS.into_iter().find(|column| column_name(*column) == name).ok_or_else(|| JsError::new(&format!("定義の欄 {name} は無い")))
}

fn symbol_view(symbol: &DescriptionSymbol) -> DescriptionSymbolView {
    let name = symbol.japanese_name().to_string();
    DescriptionSymbolView { help: format!("{} {name}", symbol.id), label: format!("{name}（記号番号 {}）", symbol.id), id: symbol.id.clone(), name }
}

fn is_wide(column: DescriptionColumn) -> bool {
    matches!(column, DescriptionColumn::Instruction | DescriptionColumn::Finish | DescriptionColumn::StartDistance)
}

impl CanvasSession {
    pub(crate) fn card_description_view(&self) -> Option<CardDescriptionView> {
        let state = &self.state;
        let target = state.description_target()?;
        let selected = state.selected_description_field();
        let dimensions = (selected == Some(DescriptionColumn::F)).then(|| match &target.control.description.dimensions {
            Some(DescriptionDimensions::Text(text)) => text.clone(),
            Some(DescriptionDimensions::Symbol(_)) | None => String::new(),
        });
        Some(CardDescriptionView {
            code: target.control.code.clone(),
            code_sharing_note: state.code_sharing_note(&target.control.id),
            warns: self.missing_descriptions.contains(&target.control.id),
            cells: state.description_cells_of_target().iter().map(cell_view).collect(),
            instruction: state.instruction_cell_of_target().map(|cell| InstructionFieldView {
                caption: if cell.column == DescriptionColumn::StartDistance { "スタート三角までの距離" } else { "この後の指示" }.to_string(),
                cell: cell_view(&cell),
                length: target.instruction_after.as_ref().and_then(|instruction| instruction.length).map(|metres| format!("{metres:.0}")),
            }),
            selected_field: selected.map(column_name),
            dimensions,
            moves_between_controls: state.selected_course_control().is_some(),
        })
    }

    fn grid_current(&self, column: DescriptionColumn) -> Option<String> {
        let state = &self.state;
        if column == DescriptionColumn::Finish {
            return state.course().and_then(|course| course.finish_instruction.as_ref()).map(|instruction| instruction.symbol.clone());
        }
        let target = state.description_target()?;
        if DESCRIPTION_COLUMNS.contains(&column) {
            return description_value(&target.control.description, column).map(str::to_string);
        }
        target.instruction_after.map(|instruction| instruction.symbol)
    }

    fn grid_view(&self, column: DescriptionColumn, query: &str) -> DescriptionGridView {
        let state = &self.state;
        let catalog = state.description_catalog();
        let recent = if query.trim().is_empty() { state.recent_description_symbols().symbols_in_catalog(column, catalog) } else { Vec::new() };
        DescriptionGridView {
            column: column_name(column),
            title: format!("{}の記号", cell_title(column)),
            current: self.grid_current(column),
            wide: is_wide(column),
            grouped: catalog.is_grouped(column) && query.trim().is_empty(),
            recent: recent.into_iter().map(symbol_view).collect(),
            groups: catalog
                .groups(column, query)
                .iter()
                .map(|group| DescriptionGroupView {
                    id: group.id().to_string(),
                    short_name: group.short_name.clone(),
                    heading: group.heading(),
                    symbols: group.symbols.iter().map(symbol_view).collect(),
                })
                .collect(),
        }
    }

    fn catalog_symbol(&self, column: DescriptionColumn, id: &str) -> Result<DescriptionSymbol, JsError> {
        self.state
            .description_catalog()
            .symbols_in(column)
            .into_iter()
            .find(|symbol| symbol.id == id)
            .cloned()
            .ok_or_else(|| JsError::new(&format!("{} の欄に記号 {id} は無い", column_name(column))))
    }
}

const PICTURE_CELL: f64 = 1.0;

fn path_data(path: &Path) -> String {
    let point = |point: &Point| format!("{} {}", point.x, point.y);
    path.elements()
        .iter()
        .map(|element| match element {
            PathElement::MoveTo(to) => format!("M{}", point(to)),
            PathElement::LineTo(to) => format!("L{}", point(to)),
            PathElement::QuadTo(control, to) => format!("Q{} {}", point(control), point(to)),
            PathElement::CubicTo(first, second, to) => format!("C{} {} {}", point(first), point(second), point(to)),
            PathElement::Close => "Z".to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn cap_name(cap: LineCap) -> &'static str {
    match cap {
        LineCap::Butt => "butt",
        LineCap::Round => "round",
        LineCap::Square => "square",
    }
}

fn join_name(join: LineJoin) -> &'static str {
    match join {
        LineJoin::Miter => "miter",
        LineJoin::Round => "round",
        LineJoin::Bevel => "bevel",
    }
}

pub(crate) const INK: &str = "#000000";

pub(crate) fn fill_view(path: &Path, color: String) -> DescriptionMarkView {
    DescriptionMarkView { fill: true, d: path_data(path), width: 0.0, cap: "butt", join: "miter", miter_limit: CORE_GRAPHICS_MITER_LIMIT, color }
}

pub(crate) fn stroke_view(path: &Path, width: f64, cap: LineCap, join: LineJoin, miter_limit: f64, color: String) -> DescriptionMarkView {
    DescriptionMarkView { fill: false, d: path_data(path), width, cap: cap_name(cap), join: join_name(join), miter_limit, color }
}

fn mark_view(mark: &DescriptionMark) -> DescriptionMarkView {
    match mark {
        DescriptionMark::Fill(path) => fill_view(path, INK.to_string()),
        DescriptionMark::Stroke { path, width, cap, join } => stroke_view(path, *width, *cap, *join, CORE_GRAPHICS_MITER_LIMIT, INK.to_string()),
    }
}

pub(crate) fn description_symbol_pictures(catalog: &DescriptionSymbolCatalog) -> Vec<DescriptionSymbolPictureView> {
    catalog
        .symbols
        .iter()
        .map(|symbol| DescriptionSymbolPictureView {
            id: symbol.id.clone(),
            wide: symbol.is_instruction_wide(),
            marks: description_symbol_marks(symbol, Point::new(0.0, 0.0), PICTURE_CELL).iter().map(mark_view).collect(),
        })
        .collect()
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn description_symbol_pictures() -> String {
        to_json(&description_symbol_pictures(DescriptionSymbolCatalog::control_descriptions_2024()))
    }

    pub fn description_grid(&self, column: &str, query: &str) -> Result<String, JsError> {
        Ok(to_json(&self.grid_view(column_named(column)?, query)))
    }

    pub fn set_card_code(&mut self, text: &str) -> Option<String> {
        let control: ControlID = self.state.description_target()?.control.id;
        let refusal = self.state.set_code(text, &control);
        self.after_change();
        refusal.map(|refusal| refusal.reason())
    }

    pub fn select_description_field(&mut self, column: &str) -> Result<(), JsError> {
        self.state.select_description_field(column_named(column)?);
        self.after_change();
        Ok(())
    }

    pub fn choose_description_symbol(&mut self, column: &str, id: &str) -> Result<(), JsError> {
        let column = column_named(column)?;
        let symbol = self.catalog_symbol(column, id)?;
        if column == DescriptionColumn::Finish {
            self.state.choose_finish_instruction(Some(&symbol));
        } else {
            self.state.choose_description_symbol(&symbol);
        }
        self.after_change();
        Ok(())
    }

    pub fn typed_description_symbol(&self, column: &str, query: &str) -> Result<Option<String>, JsError> {
        Ok(self.state.description_catalog().symbol_typed(query, column_named(column)?).map(|symbol| symbol.id.clone()))
    }

    pub fn clear_description_field(&mut self, column: &str) -> Result<(), JsError> {
        let column = column_named(column)?;
        if column == DescriptionColumn::Finish {
            self.state.choose_finish_instruction(None);
        } else {
            self.state.clear_description_field(column);
        }
        self.after_change();
        Ok(())
    }

    pub fn set_dimensions(&mut self, text: &str) {
        self.state.set_dimensions(text);
        self.after_change();
    }

    pub fn set_instruction_length(&mut self, text: &str) {
        self.state.set_instruction_length(number_of(text));
        self.after_change();
    }

    pub fn show_adjacent_control(&mut self, step: i32) -> bool {
        let moved = self.state.show_adjacent_control(step as isize);
        self.after_change();
        moved
    }
}
