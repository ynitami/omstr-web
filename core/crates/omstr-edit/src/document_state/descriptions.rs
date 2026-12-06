use omstr_model::control_description::DescriptionInstruction;
use omstr_model::event::{Control, ControlKind, CourseControlID};
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbol, DescriptionSymbolCatalog};
use omstr_model::text::trimming_whitespaces;

use super::DocumentState;
use crate::description_cell::{description_cells_with_catalog, DescriptionCell};
use crate::description_editing::{set_description, set_finish_instruction, set_instruction};
use crate::description_lines::{set_description_value, DESCRIPTION_COLUMNS};
use crate::map_press::MapCard;
use crate::recent_description_symbols::RecentDescriptionSymbols;
use crate::picking::Selection;

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionTarget {
    pub control: Control,
    pub course_control: Option<CourseControlID>,
    pub instruction_after: Option<DescriptionInstruction>,
    pub starts_the_course: bool,
}

impl DocumentState {
    pub fn description_catalog(&self) -> &'static DescriptionSymbolCatalog {
        DescriptionSymbolCatalog::control_descriptions_2024()
    }

    pub fn description_target(&self) -> Option<DescriptionTarget> {
        match self.selection.as_ref()? {
            Selection::Control(id) | Selection::Number(id) => {
                let view = self.view();
                let placed = view.shown_course.as_ref()?.course_controls().into_iter().find(|placed| &placed.id == id)?.clone();
                let control = self.event.control(&placed.control_id)?.clone();
                let course = self.course();
                let original = course.and_then(|course| course.course_controls().into_iter().find(|placed| &placed.id == id).cloned());
                let first = course.and_then(|course| course.course_controls().first().map(|placed| placed.id.clone()));
                let starts_the_course = control.kind == ControlKind::Start && original.is_some() && first.as_ref() == Some(id);
                Some(DescriptionTarget {
                    course_control: original.as_ref().map(|placed| placed.id.clone()),
                    instruction_after: original.and_then(|placed| placed.instruction_after),
                    control,
                    starts_the_course,
                })
            }
            Selection::PoolControl(id) => self.event.control(id).map(|control| DescriptionTarget {
                control: control.clone(),
                course_control: None,
                instruction_after: None,
                starts_the_course: false,
            }),
            Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } | Selection::Special(_) => None,
        }
    }

    pub fn set_description(&mut self, column: DescriptionColumn, value: Option<String>) {
        let Some(target) = self.description_target() else { return };
        let mut description = target.control.description.clone();
        set_description_value(&mut description, column, value, self.description_catalog());
        let name = format!("定義の {} 欄を変える", crate::description_cell::column_raw_value(column));
        let control = target.control.id.clone();
        self.perform(&name, |event, _| set_description(event, description, &control));
    }

    pub fn set_instruction_after_selection(&mut self, instruction: Option<DescriptionInstruction>) {
        let (Some(course), Some(placed)) = (self.course_id.clone(), self.description_target().and_then(|target| target.course_control)) else {
            return;
        };
        self.perform("特別指示を変える", |event, _| set_instruction(event, instruction, &placed, &course));
    }

    pub fn set_finish_instruction(&mut self, instruction: Option<DescriptionInstruction>) {
        let Some(course) = self.course_id.clone() else { return };
        self.perform("フィニッシュへの指示を変える", |event, _| set_finish_instruction(event, instruction, &course));
    }

    pub fn instruction_column_of_target(&self) -> Option<DescriptionColumn> {
        let target = self.description_target()?;
        if target.course_control.is_none() || target.control.kind == ControlKind::Finish {
            return None;
        }
        Some(if target.starts_the_course { DescriptionColumn::StartDistance } else { DescriptionColumn::Instruction })
    }

    pub fn description_cells_of_target(&self) -> Vec<DescriptionCell> {
        self.description_target().map(|target| description_cells_with_catalog(&target.control.description, self.description_catalog())).unwrap_or_default()
    }

    pub fn instruction_cell_of_target(&self) -> Option<DescriptionCell> {
        let column = self.instruction_column_of_target()?;
        let target = self.description_target();
        Some(DescriptionCell::for_instruction_with_catalog(target.as_ref().and_then(|target| target.instruction_after.as_ref()), column, self.description_catalog()))
    }

    pub fn selected_description_field(&self) -> Option<DescriptionColumn> {
        if self.card != Some(MapCard::Selection) {
            return None;
        }
        let field = self.description_field?;
        self.description_target()?;
        (DESCRIPTION_COLUMNS.contains(&field) || Some(field) == self.instruction_column_of_target()).then_some(field)
    }

    pub fn recent_symbols_of_selected_field(&self) -> Vec<DescriptionSymbol> {
        self.selected_description_field()
            .map(|field| self.recent_description_symbols.symbols_in_catalog(field, self.description_catalog()).into_iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn recent_description_symbols(&self) -> &RecentDescriptionSymbols {
        &self.recent_description_symbols
    }

    pub fn finish_instruction_cell(&self) -> Option<DescriptionCell> {
        self.course().map(|course| DescriptionCell::for_instruction_with_catalog(course.finish_instruction.as_ref(), DescriptionColumn::Finish, self.description_catalog()))
    }

    pub fn select_description_field(&mut self, column: DescriptionColumn) {
        self.description_field = if self.selected_description_field() == Some(column) { None } else { Some(column) };
    }

    pub fn choose_description_symbol(&mut self, symbol: &DescriptionSymbol) {
        let Some(field) = self.selected_description_field() else { return };
        if symbol.column != field {
            return;
        }
        if DESCRIPTION_COLUMNS.contains(&field) {
            self.set_description(field, Some(symbol.id.clone()));
        } else {
            let length = self.description_target().and_then(|target| target.instruction_after).and_then(|instruction| instruction.length);
            self.set_instruction_after_selection(Some(DescriptionInstruction { symbol: symbol.id.clone(), length }));
        }
        self.recent_description_symbols.use_symbol(symbol);
        self.description_field = None;
    }

    pub fn clear_description_field(&mut self, column: DescriptionColumn) {
        if DESCRIPTION_COLUMNS.contains(&column) {
            self.set_description(column, None);
        } else if Some(column) == self.instruction_column_of_target() {
            self.set_instruction_after_selection(None);
        }
    }

    pub fn set_dimensions(&mut self, text: &str) {
        let trimmed = trimming_whitespaces(text);
        self.set_description(DescriptionColumn::F, (!trimmed.is_empty()).then(|| trimmed.to_string()));
    }

    pub fn set_instruction_length(&mut self, metres: Option<f64>) {
        let Some(instruction) = self.description_target().and_then(|target| target.instruction_after) else { return };
        self.set_instruction_after_selection(Some(DescriptionInstruction { symbol: instruction.symbol, length: metres.filter(|metres| *metres > 0.0) }));
    }

    pub fn choose_finish_instruction(&mut self, symbol: Option<&DescriptionSymbol>) {
        let length = self.course().and_then(|course| course.finish_instruction.as_ref()).and_then(|instruction| instruction.length);
        self.set_finish_instruction(symbol.map(|symbol| DescriptionInstruction { symbol: symbol.id.clone(), length }));
        if let Some(symbol) = symbol {
            self.recent_description_symbols.use_symbol(symbol);
        }
    }

    pub fn set_finish_instruction_length(&mut self, metres: Option<f64>) {
        let Some(instruction) = self.course().and_then(|course| course.finish_instruction.clone()) else { return };
        self.set_finish_instruction(Some(DescriptionInstruction { symbol: instruction.symbol, length: metres.filter(|metres| *metres > 0.0) }));
    }

    pub fn show_adjacent_control(&mut self, step: isize) -> bool {
        if self.card != Some(MapCard::Selection) {
            return false;
        }
        let Some(id) = self.selected_course_control() else { return false };
        let view = self.view();
        let Some(controls) = view.shown_course.as_ref().map(|shown| shown.course_controls().into_iter().map(|placed| placed.id.clone()).collect::<Vec<_>>())
        else {
            return false;
        };
        let Some(index) = controls.iter().position(|placed| placed == &id) else { return false };
        let Some(next) = index.checked_add_signed(step).and_then(|next| controls.get(next)).cloned() else { return true };
        let field = self.description_field;
        self.open_card_on(Selection::Control(next));
        self.description_field = field;
        true
    }
}
