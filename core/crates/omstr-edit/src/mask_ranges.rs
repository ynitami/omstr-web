use std::ops::RangeInclusive;

use omstr_model::course_mask::MaskSection;
use omstr_model::event::{Course, CourseControlID};

#[derive(Clone, Debug, PartialEq)]
pub struct OrderedMaskSection {
    pub section: MaskSection,
    pub range: RangeInclusive<usize>,
}

pub fn mask_section_spans(course: &Course) -> Vec<OrderedMaskSection> {
    let sections = course.mask.as_ref().map(|mask| mask.sections.as_slice()).unwrap_or_default();
    let mut spans: Vec<(usize, OrderedMaskSection)> = sections
        .iter()
        .enumerate()
        .filter_map(|(offset, section)| {
            let a = course.top_level_index(&section.first)?;
            let b = course.top_level_index(&section.last)?;
            Some((offset, OrderedMaskSection { section: section.clone(), range: a.min(b)..=a.max(b) }))
        })
        .collect();
    spans.sort_by_key(|(offset, ordered)| (*ordered.range.start(), *ordered.range.end(), *offset));
    spans.into_iter().map(|(_, ordered)| ordered).collect()
}

pub fn mask_section_holding(course: &Course, from: &CourseControlID, to: &CourseControlID) -> Option<OrderedMaskSection> {
    let a = course.top_level_index(from)?;
    let b = course.top_level_index(to)?;
    mask_section_spans(course).into_iter().find(|ordered| ordered.range.contains(&a) && ordered.range.contains(&b))
}

pub fn leg_leaves_main_line(course: &Course, from: &CourseControlID, to: &CourseControlID) -> bool {
    course.top_level_index(from).is_none() || course.top_level_index(to).is_none()
}
