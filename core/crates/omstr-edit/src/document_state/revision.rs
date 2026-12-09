use omstr_model::event::Event;

use super::DocumentState;

impl DocumentState {
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn committed_event(&self) -> &Event {
        self.drag_origin.as_ref().unwrap_or(&self.event)
    }
}
