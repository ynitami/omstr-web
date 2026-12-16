use std::collections::HashSet;

use omstr_edit::control_list::ControlListRow;
use omstr_edit::description_cell::{DescriptionCell, DescriptionCellContent};
use omstr_model::event::{ControlID, ControlKind, CourseControlID};
use omstr_model::symbology::DescriptionColumn;
use wasm_bindgen::prelude::*;

use super::views::{ControlRowView, ControlsPageView, CourseSettingsView, DescriptionCellView};
use super::CanvasSession;

pub fn column_name(column: DescriptionColumn) -> &'static str {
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

pub fn cell_view(cell: &DescriptionCell) -> DescriptionCellView {
    let (symbol, name, text, wide) = match &cell.content {
        DescriptionCellContent::Symbol(symbol) => (Some(symbol.id.clone()), Some(symbol.japanese_name().to_string()), None, symbol.is_instruction_wide()),
        DescriptionCellContent::Text(text) => (None, None, Some(text.clone()), false),
        DescriptionCellContent::Empty => (None, None, None, matches!(cell.column, DescriptionColumn::Instruction | DescriptionColumn::Finish)),
    };
    DescriptionCellView { column: column_name(cell.column), symbol, name, text, wide, help: cell.help.clone(), label: cell.accessibility_label.clone() }
}

fn kind_name(kind: ControlKind) -> &'static str {
    match kind {
        ControlKind::Start => "start",
        ControlKind::Control => "control",
        ControlKind::Finish => "finish",
        ControlKind::MapExchange => "mapExchange",
        ControlKind::MapIssue => "mapIssue",
    }
}

fn order_mark(row: &ControlListRow) -> String {
    match row.kind {
        ControlKind::Start => "S".to_string(),
        ControlKind::Finish => "F".to_string(),
        ControlKind::MapExchange => "X".to_string(),
        ControlKind::MapIssue => "I".to_string(),
        ControlKind::Control => row.order.clone(),
    }
}

impl CanvasSession {
    fn course_length_metres(&self) -> Option<f64> {
        let view = self.state.view();
        let shown = view.shown_course.as_ref()?;
        self.state.course()?;
        Some(self.state.event().length(shown).metres)
    }

    pub(crate) fn controls_page_view(&self) -> ControlsPageView {
        let state = &self.state;
        let rows = state.control_list();
        let length = self.course_length_metres();
        let controls = rows.iter().filter(|row| row.kind == ControlKind::Control).count();
        let summary = length.filter(|_| !rows.is_empty()).map(|metres| format!("{} m・{controls} 個", metres.round() as i64));
        ControlsPageView {
            rows: rows
                .iter()
                .map(|row| ControlRowView {
                    id: row.id.raw_value().to_owned(),
                    control: row.control_id.raw_value().to_owned(),
                    kind: kind_name(row.kind),
                    kind_title: omstr_edit::control_list::list_name(row.kind),
                    mark: order_mark(row),
                    code: row.code.clone(),
                    leg_metres: row.leg_metres,
                    cells: row.cells.iter().map(cell_view).collect(),
                    instruction: row.instruction.as_ref().map(cell_view),
                    selected: state.is_control_list_row_selected(row),
                    warns: self.missing_descriptions.contains(&row.control_id),
                    insertion_after: state.inserts_after_row(row),
                    split_after: state.split_divider_after(row).map(super::splits_page::range_mark),
                })
                .collect(),
            summary,
            insertion_before_first: state.inserts_before_first_row(),
            insertion_title: state.insertion_mark_title(),
            shows_pool_controls: state.shows_pool_controls(),
        }
    }

    pub(crate) fn course_settings_view(&self) -> Option<CourseSettingsView> {
        let state = &self.state;
        let course = state.course()?;
        Some(CourseSettingsView {
            name: course.name.clone(),
            print_scale: course.print_scale,
            print_scales: state.supported_print_scales(),
            climb: course.climb,
            length_metres: self.course_length_metres(),
            finish_instruction: state.finish_instruction_cell().as_ref().map(cell_view),
            finish_length: course.finish_instruction.as_ref().and_then(|instruction| instruction.length),
            symbol_size_percent: course.symbol_size_percent,
        })
    }
}

pub fn number_of(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|value| value.is_finite())
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn set_missing_descriptions(&mut self, controls: Vec<String>) {
        self.missing_descriptions = controls.into_iter().map(ControlID::new).collect::<HashSet<_>>();
    }

    pub fn select_control_row(&mut self, id: &str) -> Result<Vec<f64>, JsError> {
        let rows = self.state.control_list();
        let row = rows.iter().find(|row| row.id == CourseControlID::new(id)).ok_or_else(|| JsError::new(&format!("一覧の行 {id} は無い")))?;
        self.state.select_control_list_row(row);
        let focus = self.state.position_of(&omstr_edit::picking::Selection::Control(row.id.clone())).or_else(|| self.state.event().control(&row.control_id).map(|control| control.position));
        self.after_change();
        Ok(focus.map_or_else(Vec::new, |point| vec![point.x, point.y]))
    }

    pub fn set_shows_pool_controls(&mut self, shows: bool) {
        self.state.set_shows_pool_controls(shows);
        self.after_change();
    }

    pub fn rename_course(&mut self, name: &str) {
        self.state.rename_course(name);
        self.after_change();
    }

    pub fn set_print_scale(&mut self, scale: f64) {
        self.state.set_current_print_scale(scale as i64);
        self.after_change();
    }

    pub fn set_symbol_size_percent(&mut self, text: &str) {
        self.state.set_current_symbol_size_percent(text);
        self.after_change();
    }

    pub fn set_climb(&mut self, text: &str) {
        self.state.set_current_climb(number_of(text));
        self.after_change();
    }

    pub fn set_finish_instruction_length(&mut self, text: &str) {
        self.state.set_finish_instruction_length(number_of(text));
        self.after_change();
    }
}
