use omstr_model::event::{Course, CourseID, Event};

use crate::event_editing::{update_course, EditError};
use crate::press_rules::Stage;

pub fn shown_course(course: &Course, stage: Stage, draws_hidden_symbols: bool) -> Course {
    if stage == Stage::Map || !draws_hidden_symbols || !course.omits_north_lines {
        return course.clone();
    }
    let mut shown = course.clone();
    shown.omits_north_lines = false;
    shown
}

pub fn set_omits_north_lines(event: &mut Event, omits: bool, course: &CourseID) -> Result<(), EditError> {
    update_course(event, course, |found| {
        found.omits_north_lines = omits;
        Ok(())
    })
}
