use std::collections::HashSet;

use omstr_model::course_mask::{CourseMask, LengthUnit, MapLength, MaskEdit, MaskEditID, MaskSection, MaskSectionID};
use omstr_model::event::{Course, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::mask_sections::MaskSectionProblem;

use crate::event_editing::{update_course, EditError};
use crate::mask_problems::mask_problems_added;
use crate::swift_text::swift_double_description;

#[derive(Clone, Debug, PartialEq)]
pub enum MaskEditError {
    NoSuchSection,
    NoSuchEdit,
    InvalidSection(MaskSectionProblem),
    OpacityOutOfRange(f64),
    NonPositiveLength(MapLength),
    Edit(EditError),
}

impl From<EditError> for MaskEditError {
    fn from(error: EditError) -> Self {
        MaskEditError::Edit(error)
    }
}

impl MaskEditError {
    pub fn error_description(&self) -> String {
        match self {
            MaskEditError::NoSuchSection => "そのマスク区間はもうありません".to_string(),
            MaskEditError::NoSuchEdit => "その手修正はもうありません".to_string(),
            MaskEditError::InvalidSection(MaskSectionProblem::BoundaryNotOnCourse { .. }) => {
                "マスク区間の始めか終わりが、コースのコントロールではありません".to_string()
            }
            MaskEditError::InvalidSection(MaskSectionProblem::Reversed { .. }) => "マスク区間の終わりが始めより前にあります".to_string(),
            MaskEditError::InvalidSection(MaskSectionProblem::Overlapping { .. }) => "マスク区間がほかのマスク区間と重なります".to_string(),
            MaskEditError::OpacityOutOfRange(_) => "白の濃さは 0〜100 % で決めます".to_string(),
            MaskEditError::NonPositiveLength(_) => "長さは 0 より大きくします".to_string(),
            MaskEditError::Edit(error) => error.description(),
        }
    }

    pub fn swift_description(&self) -> String {
        match self {
            MaskEditError::NoSuchSection => "noSuchSection".to_string(),
            MaskEditError::NoSuchEdit => "noSuchEdit".to_string(),
            MaskEditError::InvalidSection(problem) => format!("invalidSection({})", problem_description(problem)),
            MaskEditError::OpacityOutOfRange(percent) => format!("opacityOutOfRange({})", swift_double_description(*percent)),
            MaskEditError::NonPositiveLength(length) => format!("nonPositiveLength({})", length_description(length)),
            MaskEditError::Edit(error) => error.description(),
        }
    }
}

fn problem_description(problem: &MaskSectionProblem) -> String {
    match problem {
        MaskSectionProblem::BoundaryNotOnCourse { course, section } => format!("boundaryNotOnCourse(course: {course}, section: {section})"),
        MaskSectionProblem::Reversed { course, section } => format!("reversed(course: {course}, section: {section})"),
        MaskSectionProblem::Overlapping { course, first, second } => {
            format!("overlapping(course: {course}, first: {first}, second: {second})")
        }
    }
}

fn length_description(length: &MapLength) -> String {
    let unit = match length.unit {
        LengthUnit::GroundMetres => "groundMetres",
        LengthUnit::MapMillimetres => "mapMillimetres",
        LengthUnit::PrintMillimetres => "printMillimetres",
        LengthUnit::PrintMillimetresScaledLikeCourseSymbols => "printMillimetresScaledLikeCourseSymbols",
    };
    format!("MapLength(value: {}, unit: {unit})", swift_double_description(length.value))
}

pub(crate) fn keep_mask_sections_on_course(course: &mut Course, previous: &[CourseElement]) {
    let Some(mask) = &mut course.mask else { return };
    if mask.sections.is_empty() {
        return;
    }
    let before: Vec<&CourseControlID> = previous.iter().filter_map(|element| element.control().map(|control| &control.id)).collect();
    let after: HashSet<&CourseControlID> = course.elements.iter().filter_map(|element| element.control().map(|control| &control.id)).collect();
    mask.sections.retain_mut(|section| {
        let first = before.iter().position(|id| **id == section.first);
        let last = before.iter().position(|id| **id == section.last);
        let (Some(first), Some(last)) = (first, last) else { return true };
        if first > last {
            return true;
        }
        let remaining: Vec<&CourseControlID> = before[first..=last].iter().copied().filter(|id| after.contains(id)).collect();
        let shrank_to_one_control = remaining.len() == 1 && section.first != section.last;
        let (Some(new_first), Some(new_last)) = (remaining.first(), remaining.last()) else { return false };
        if shrank_to_one_control {
            return false;
        }
        section.first = (*new_first).clone();
        section.last = (*new_last).clone();
        true
    });
}

pub fn update_mask(
    event: &mut Event,
    course: &CourseID,
    body: impl FnOnce(&mut CourseMask) -> Result<(), MaskEditError>,
) -> Result<(), MaskEditError> {
    let mut failure = None;
    let result = update_course(event, course, |found| {
        let mut updated = found.clone();
        let mut mask = updated.mask.clone().unwrap_or_else(|| CourseMask { keep_clear: CourseMask::default_keep_clear(found.print_scale), ..CourseMask::default() });
        if let Err(error) = body(&mut mask) {
            failure = Some(error);
            return Err(EditError::NoSuchCourse);
        }
        updated.mask = Some(mask);
        if let Some(problem) = mask_problems_added(&updated, found) {
            failure = Some(MaskEditError::InvalidSection(problem));
            return Err(EditError::NoSuchCourse);
        }
        *found = updated;
        Ok(())
    });
    match (result, failure) {
        (_, Some(error)) => Err(error),
        (Err(error), None) => Err(MaskEditError::Edit(error)),
        (Ok(()), None) => Ok(()),
    }
}

fn require_positive(length: MapLength) -> Result<(), MaskEditError> {
    if length.value > 0.0 {
        Ok(())
    } else {
        Err(MaskEditError::NonPositiveLength(length))
    }
}

pub fn add_mask_section(event: &mut Event, section: MaskSection, course: &CourseID) -> Result<MaskSectionID, MaskEditError> {
    require_positive(section.radius)?;
    require_positive(section.width)?;
    let id = section.id.clone();
    update_mask(event, course, |mask| {
        mask.sections.push(section);
        Ok(())
    })?;
    Ok(id)
}

pub fn update_mask_section(
    event: &mut Event,
    id: &MaskSectionID,
    course: &CourseID,
    body: impl FnOnce(&mut MaskSection),
) -> Result<(), MaskEditError> {
    update_mask(event, course, |mask| {
        let index = mask.sections.iter().position(|section| &section.id == id).ok_or(MaskEditError::NoSuchSection)?;
        body(&mut mask.sections[index]);
        require_positive(mask.sections[index].radius)?;
        require_positive(mask.sections[index].width)
    })
}

pub fn remove_mask_section(event: &mut Event, id: &MaskSectionID, course: &CourseID) -> Result<(), MaskEditError> {
    update_mask(event, course, |mask| {
        if !mask.sections.iter().any(|section| &section.id == id) {
            return Err(MaskEditError::NoSuchSection);
        }
        mask.sections.retain(|section| &section.id != id);
        Ok(())
    })
}

pub fn set_white_opacity(event: &mut Event, percent: f64, course: &CourseID) -> Result<(), MaskEditError> {
    if !(0.0..=100.0).contains(&percent) {
        return Err(MaskEditError::OpacityOutOfRange(percent));
    }
    update_mask(event, course, |mask| {
        mask.white_opacity_percent = percent;
        Ok(())
    })
}

pub fn set_keep_clear(event: &mut Event, length: MapLength, course: &CourseID) -> Result<(), MaskEditError> {
    if length.value.is_nan() || length.value < 0.0 {
        return Err(MaskEditError::NonPositiveLength(length));
    }
    update_mask(event, course, |mask| {
        mask.keep_clear = length;
        Ok(())
    })
}

pub fn add_mask_edit(event: &mut Event, edit: MaskEdit, course: &CourseID, index: Option<usize>) -> Result<MaskEditID, MaskEditError> {
    let id = edit.id.clone();
    update_mask(event, course, |mask| {
        let at = index.unwrap_or(mask.edits.len()).min(mask.edits.len());
        mask.edits.insert(at, edit);
        Ok(())
    })?;
    Ok(id)
}

pub fn update_mask_edit(event: &mut Event, id: &MaskEditID, course: &CourseID, body: impl FnOnce(&mut MaskEdit)) -> Result<(), MaskEditError> {
    update_mask(event, course, |mask| {
        let index = mask.edits.iter().position(|edit| &edit.id == id).ok_or(MaskEditError::NoSuchEdit)?;
        body(&mut mask.edits[index]);
        mask.edits[index].id = id.clone();
        Ok(())
    })
}

pub fn remove_mask_edit(event: &mut Event, id: &MaskEditID, course: &CourseID) -> Result<(), MaskEditError> {
    update_mask(event, course, |mask| {
        if !mask.edits.iter().any(|edit| &edit.id == id) {
            return Err(MaskEditError::NoSuchEdit);
        }
        mask.edits.retain(|edit| &edit.id != id);
        Ok(())
    })
}

pub fn move_mask_edit(event: &mut Event, id: &MaskEditID, index: usize, course: &CourseID) -> Result<(), MaskEditError> {
    update_mask(event, course, |mask| {
        let from = mask.edits.iter().position(|edit| &edit.id == id).ok_or(MaskEditError::NoSuchEdit)?;
        let edit = mask.edits.remove(from);
        let at = index.min(mask.edits.len());
        mask.edits.insert(at, edit);
        Ok(())
    })
}

pub fn set_mask_edit_enabled(event: &mut Event, id: &MaskEditID, enabled: bool, course: &CourseID) -> Result<(), MaskEditError> {
    update_mask_edit(event, id, course, |edit| edit.is_enabled = enabled)
}
