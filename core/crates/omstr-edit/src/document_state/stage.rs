use super::DocumentState;
use crate::press_rules::Stage;
use crate::selection_group::SelectionGroup;
use crate::tool::Tool;
use crate::map_press::MapCard;

impl DocumentState {
    pub fn stage(&self) -> Stage {
        self.stage
    }

    pub fn tool(&self) -> &Tool {
        &self.tool
    }

    pub fn pinned_tool(&self) -> Option<&Tool> {
        self.pinned_tool.as_ref()
    }

    pub fn tool_before_one_shot(&self) -> Option<&Tool> {
        self.tool_before_one_shot.as_ref()
    }

    pub fn set_stage(&mut self, stage: Stage) {
        if self.stage == stage {
            return;
        }
        self.stage = stage;
        self.stage_did_change();
    }

    pub fn enter(&mut self, next: Stage) {
        if self.stage == next {
            return;
        }
        self.set_stage(next);
        self.restore_remembered_tool();
    }

    pub fn tool_fits(&self, tool: &Tool) -> bool {
        tool.stage().is_none_or(|owner| owner == self.stage)
    }

    pub fn remembered_tool(&self, stage: Stage) -> Option<&Tool> {
        self.tool_memory.get(&stage)
    }

    fn restore_remembered_tool(&mut self) {
        let remembered = self.tool_memory.get(&self.stage).filter(|tool| self.tool_fits(tool)).cloned().unwrap_or(Tool::Select);
        if self.tool == remembered {
            return;
        }
        self.is_restoring_tool = true;
        self.set_tool(remembered);
        self.is_restoring_tool = false;
    }

    fn stage_did_change(&mut self) {
        self.kept_trace = None;
        self.moved_gap_legs.clear();
        self.set_selection(None);
        self.group = SelectionGroup::default();
        self.selected_custom_object = None;
        self.set_card(None);
        self.selected_mask_section = None;
        self.pending_points.clear();
        self.focused_fork = None;
    }

    pub fn set_tool(&mut self, tool: Tool) {
        let previous = std::mem::replace(&mut self.tool, tool);
        self.pending_points.clear();
        self.pending_georeference_point = None;
        self.tool_did_change();
        self.remember_tool_before_one_shot(&previous);
    }

    fn tool_did_change(&mut self) {
        self.tracing = None;
        self.kept_trace = None;
        if self.card == Some(MapCard::Trace) {
            self.set_card(None);
        }
        if !self.is_restoring_tool {
            if let Some(owner) = self.tool.stage() {
                self.set_stage(owner);
            }
        }
        self.tool_memory.insert(self.stage, self.tool.clone());
    }

    fn remember_tool_before_one_shot(&mut self, previous: &Tool) {
        if self.pinned_tool.as_ref() != Some(&self.tool) {
            self.pinned_tool = None;
        }
        if !self.tool.is_one_shot() || previous.is_one_shot() {
            return;
        }
        let keeps = previous.stage().is_none_or(|owner| Some(owner) == self.tool.stage());
        self.tool_before_one_shot = Some(if keeps { previous.clone() } else { Tool::Select });
    }

    pub fn pin_tool(&mut self, tool: Tool) {
        if tool.is_one_shot() {
            self.pinned_tool = Some(tool.clone());
        }
        self.set_tool(tool);
    }

    pub fn finish_one_shot(&mut self) {
        if !self.tool.is_one_shot() || self.pinned_tool.as_ref() == Some(&self.tool) {
            return;
        }
        let back = self.tool_before_one_shot.clone().unwrap_or(Tool::Select);
        self.set_tool(back);
    }
}
