use omstr_model::control_description::{ControlDescription, DescriptionInstruction, DescriptionPlacement};
use omstr_model::event::{ControlID, CourseControlID, CourseElement, CourseID, Event};

use crate::event_editing::{update_course, EditError};

pub fn set_description(event: &mut Event, description: ControlDescription, control: &ControlID) -> Result<(), EditError> {
    let control = event.controls.iter_mut().find(|found| &found.id == control).ok_or(EditError::NoSuchControl)?;
    control.description = description;
    Ok(())
}

pub fn set_instruction(
    event: &mut Event,
    instruction: Option<DescriptionInstruction>,
    after: &CourseControlID,
    course: &CourseID,
) -> Result<(), EditError> {
    update_course(event, course, |course| {
        let placed = course
            .elements
            .iter_mut()
            .find_map(|element| match element {
                CourseElement::Control(control) if &control.id == after => Some(control),
                CourseElement::Control(_) | CourseElement::Fork(_) | CourseElement::Loop(_) => None,
            })
            .ok_or(EditError::NoSuchCourseControl)?;
        placed.instruction_after = instruction;
        Ok(())
    })
}

pub fn set_finish_instruction(event: &mut Event, instruction: Option<DescriptionInstruction>, course: &CourseID) -> Result<(), EditError> {
    update_course(event, course, |course| {
        course.finish_instruction = instruction;
        Ok(())
    })
}

pub fn place_descriptions(event: &mut Event, placement: Option<DescriptionPlacement>, course: &CourseID) -> Result<(), EditError> {
    if let Some(placement) = &placement {
        if !(placement.cell_size > 0.0) {
            return Err(EditError::InvalidCellSize(placement.cell_size));
        }
    }
    update_course(event, course, |course| {
        course.description_placement = placement;
        Ok(())
    })
}
