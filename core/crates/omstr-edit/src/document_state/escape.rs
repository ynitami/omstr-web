use super::DocumentState;
use crate::map_press::MapCard;
use crate::tool::Tool;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EscapeStep {
    Tracing,
    KeptTrace,
    Registration,
    PendingPoints,
    DescriptionField,
    TraceCard,
    CardOrSelection,
    MaskSection,
    InsertionTarget,
    Tool,
    Nothing,
}

impl DocumentState {
    pub fn escape_step(&self) -> EscapeStep {
        if self.tracing.is_some() {
            EscapeStep::Tracing
        } else if self.kept_trace.is_some() {
            EscapeStep::KeptTrace
        } else if self.registration.is_some() {
            EscapeStep::Registration
        } else if !self.pending_points.is_empty() {
            EscapeStep::PendingPoints
        } else if self.selected_description_field().is_some() {
            EscapeStep::DescriptionField
        } else if self.card == Some(MapCard::Trace) {
            EscapeStep::TraceCard
        } else if self.card.is_some() || self.selection.is_some() || self.selected_custom_object.is_some() {
            EscapeStep::CardOrSelection
        } else if self.mask_rows.is_some() || self.selected_mask_section.is_some() {
            EscapeStep::MaskSection
        } else if !self.is_inserting_at_end() {
            EscapeStep::InsertionTarget
        } else if self.tool != Tool::Select {
            EscapeStep::Tool
        } else {
            EscapeStep::Nothing
        }
    }

    pub fn cancel_on_escape(&mut self) -> EscapeStep {
        let step = self.escape_step();
        match step {
            EscapeStep::Tracing => self.tracing = None,
            EscapeStep::KeptTrace => {
                self.kept_trace = None;
                self.press_note = None;
            }
            EscapeStep::Registration => self.cancel_registration(),
            EscapeStep::PendingPoints => self.pending_points.clear(),
            EscapeStep::DescriptionField => self.description_field = None,
            EscapeStep::TraceCard => self.set_card(None),
            EscapeStep::CardOrSelection => self.close_card(),
            EscapeStep::MaskSection => {
                self.selected_mask_section = None;
                self.clear_mask_list();
            }
            EscapeStep::InsertionTarget => self.insertion_target = None,
            EscapeStep::Tool => self.set_tool(Tool::Select),
            EscapeStep::Nothing => {}
        }
        step
    }
}
