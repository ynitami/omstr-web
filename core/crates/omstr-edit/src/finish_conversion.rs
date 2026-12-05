use omstr_model::control_description::ControlDescription;
use omstr_model::event::{ControlID, ControlKind, Course, CourseControlID, CourseElement, CourseID, Event};

use crate::event_editing::{next_code, EditError};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FinishRefusal {
    NotLast,
    CourseHasFinish,
    UsedByOtherCourses(usize),
}

impl FinishRefusal {
    pub fn reason(self) -> String {
        match self {
            FinishRefusal::NotLast => "コースの最後のコントロールだけをゴールにできます".to_string(),
            FinishRefusal::CourseHasFinish => "このコースにはもうゴールがあります".to_string(),
            FinishRefusal::UsedByOtherCourses(count) => format!("ほかに {count} コースで使っているので、種類を替えられません"),
        }
    }
}

pub fn courses_using(event: &Event, control: &ControlID, except: Option<&CourseID>) -> Vec<CourseID> {
    event
        .courses
        .iter()
        .filter(|course| Some(&course.id) != except)
        .filter(|course| event.course_controls_in_tree(course).iter().any(|placed| &placed.control_id == control))
        .map(|course| course.id.clone())
        .collect()
}

pub fn finish_refusal(event: &Event, course_control: &CourseControlID, course: &Course) -> Option<FinishRefusal> {
    let Some(CourseElement::Control(last)) = course.elements.last() else { return Some(FinishRefusal::NotLast) };
    if &last.id != course_control {
        return Some(FinishRefusal::NotLast);
    }
    if event
        .course_controls_in_tree(course)
        .iter()
        .any(|placed| event.control(&placed.control_id).is_some_and(|control| control.kind == ControlKind::Finish))
    {
        return Some(FinishRefusal::CourseHasFinish);
    }
    let others = courses_using(event, &last.control_id, Some(&course.id)).len();
    (others > 0).then_some(FinishRefusal::UsedByOtherCourses(others))
}

pub fn make_finish(event: &mut Event, course_control: &CourseControlID, course_id: &CourseID) -> Result<(), EditError> {
    let course = event.course(course_id).ok_or(EditError::NoSuchCourse)?;
    let last = match course.elements.last() {
        Some(CourseElement::Control(last)) if finish_refusal(event, course_control, course).is_none() => last.control_id.clone(),
        _ => return Err(EditError::NoSuchCourseControl),
    };
    let code = next_code(event, ControlKind::Finish);
    let control = event.controls.iter_mut().find(|control| control.id == last).ok_or(EditError::NoSuchCourseControl)?;
    control.code = code;
    control.kind = ControlKind::Finish;
    control.description = ControlDescription::default();
    Ok(())
}
