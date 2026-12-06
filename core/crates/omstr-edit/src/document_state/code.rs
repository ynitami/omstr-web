use omstr_model::event::{ControlID, CourseControlID};

use super::DocumentState;
use crate::control_code::{code_refusal, set_code, CodeRefusal};
use crate::finish_conversion::courses_using;

impl DocumentState {
    pub fn set_code(&mut self, text: &str, control: &ControlID) -> Option<CodeRefusal> {
        if let Some(refusal) = code_refusal(&self.event, text, control) {
            return Some(refusal);
        }
        self.perform("コードを変える", |event, _| set_code(event, text, control));
        None
    }

    pub fn code_sharing_note(&self, control: &ControlID) -> Option<String> {
        let others: Vec<String> = courses_using(&self.event, control, self.course_id.as_ref())
            .iter()
            .filter_map(|id| self.event.course(id).map(|course| course.name.clone()))
            .collect();
        if others.is_empty() {
            return None;
        }
        Some(format!("コース {} のコードも変わります", others.join("・")))
    }

    pub fn courses_using_pool_control(&self, control: &ControlID) -> usize {
        courses_using(&self.event, control, None).len()
    }

    pub fn leg_metres(&self, to: &CourseControlID) -> Option<f64> {
        let view = self.view();
        let shown = view.shown_course.as_ref()?;
        let controls = shown.course_controls();
        let index = controls.iter().position(|placed| &placed.id == to)?;
        if index == 0 {
            return None;
        }
        self.event.leg_lengths(shown).get(index - 1).map(|length| length.metres)
    }
}
