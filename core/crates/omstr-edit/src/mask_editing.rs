use std::collections::HashSet;

use omstr_model::event::{Course, CourseControlID, CourseElement};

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
