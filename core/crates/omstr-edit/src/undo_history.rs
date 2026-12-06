use std::collections::VecDeque;

use omstr_model::event::Event;

pub const UNDO_LIMIT: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct UndoStep {
    event: Event,
    name: String,
}

impl UndoStep {
    pub fn event(&self) -> &Event {
        &self.event
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn into_parts(self) -> (Event, String) {
        (self.event, self.name)
    }
}

#[derive(Clone, Debug, Default)]
pub struct UndoHistory {
    undo: VecDeque<UndoStep>,
    redo: VecDeque<UndoStep>,
    operation_depth: usize,
    operation_recorded: bool,
}

impl UndoHistory {
    pub fn new() -> UndoHistory {
        UndoHistory::default()
    }

    pub fn begin_operation(&mut self) {
        if self.operation_depth == 0 {
            self.operation_recorded = false;
        }
        self.operation_depth += 1;
    }

    pub fn end_operation(&mut self) {
        self.operation_depth = self.operation_depth.saturating_sub(1);
    }

    pub fn record(&mut self, previous: Event, name: &str) {
        if self.operation_depth > 0 && self.operation_recorded {
            if let Some(top) = self.undo.back_mut() {
                top.name = name.to_string();
                return;
            }
        }
        push_bounded(&mut self.undo, UndoStep { event: previous, name: name.to_string() });
        self.redo.clear();
        self.operation_recorded = true;
    }

    pub fn take_undo(&mut self, current: Event) -> Option<UndoStep> {
        let step = self.undo.pop_back()?;
        push_bounded(&mut self.redo, UndoStep { event: current, name: step.name.clone() });
        Some(step)
    }

    pub fn take_redo(&mut self, current: Event) -> Option<UndoStep> {
        let step = self.redo.pop_back()?;
        push_bounded(&mut self.undo, UndoStep { event: current, name: step.name.clone() });
        Some(step)
    }

    pub fn undo_count(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_count(&self) -> usize {
        self.redo.len()
    }

    pub fn undo_action_name(&self) -> Option<&str> {
        self.undo.back().map(|step| step.name.as_str())
    }

    pub fn redo_action_name(&self) -> Option<&str> {
        self.redo.back().map(|step| step.name.as_str())
    }

    pub fn undo_steps(&self) -> impl Iterator<Item = &UndoStep> {
        self.undo.iter()
    }
}

fn push_bounded(steps: &mut VecDeque<UndoStep>, step: UndoStep) {
    steps.push_back(step);
    while steps.len() > UNDO_LIMIT {
        steps.pop_front();
    }
}
