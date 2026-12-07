use std::ops::RangeInclusive;

use omstr_model::course_mask::{MaskSection, MaskSectionID};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaskSectionEnd {
    First,
    Last,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaskRangeMove {
    Moved { first: CourseControlID, last: CourseControlID },
    Stopped { first: CourseControlID, last: CourseControlID, by: MaskSectionID },
    Blocked { by: MaskSectionID },
    Refused { by: MaskSectionID },
    RefusedReversed,
    Unchanged,
}

impl MaskRangeMove {
    pub fn range(&self) -> Option<(CourseControlID, CourseControlID)> {
        match self {
            MaskRangeMove::Moved { first, last } | MaskRangeMove::Stopped { first, last, .. } => Some((first.clone(), last.clone())),
            MaskRangeMove::Blocked { .. } | MaskRangeMove::Refused { .. } | MaskRangeMove::RefusedReversed | MaskRangeMove::Unchanged => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskShiftClick {
    Move(MaskSectionEnd),
    EndRow,
    Reversed,
    NotARow,
}

pub fn mask_row_indices(course: &Course) -> Vec<usize> {
    course.elements.iter().enumerate().filter(|(_, element)| element.control().is_some()).map(|(index, _)| index).collect()
}

pub fn mask_sections_in_course_order(course: &Course) -> Vec<OrderedMaskSection> {
    let sections = course.mask.as_ref().map(|mask| mask.sections.as_slice()).unwrap_or_default();
    let mut ordered: Vec<(usize, OrderedMaskSection)> = sections
        .iter()
        .enumerate()
        .filter_map(|(offset, section)| {
            course.element_range(section).map(|range| (offset, OrderedMaskSection { section: section.clone(), range }))
        })
        .collect();
    ordered.sort_by_key(|(offset, entry)| (*entry.range.start(), *entry.range.end(), *offset));
    ordered.into_iter().map(|(_, entry)| entry).collect()
}

pub fn mask_range_clash(course: &Course, range: &RangeInclusive<usize>, excluding: Option<&MaskSectionID>) -> Option<MaskSectionID> {
    mask_sections_in_course_order(course)
        .into_iter()
        .find(|entry| Some(&entry.section.id) != excluding && Course::sections_clash(&entry.range, range))
        .map(|entry| entry.section.id)
}

pub fn mask_range_clash_between(
    course: &Course,
    first: &CourseControlID,
    last: &CourseControlID,
    excluding: Option<&MaskSectionID>,
) -> Option<MaskSectionID> {
    let a = course.top_level_index(first)?;
    let b = course.top_level_index(last)?;
    mask_range_clash(course, &(a.min(b)..=a.max(b)), excluding)
}

fn section_of<'a>(course: &'a Course, id: &MaskSectionID) -> Option<&'a MaskSection> {
    course.mask.as_ref()?.sections.iter().find(|section| &section.id == id)
}

pub fn mask_section_has_problem(course: &Course, id: &MaskSectionID) -> bool {
    let Some(section) = section_of(course, id) else { return false };
    let Some(range) = course.element_range(section) else { return true };
    mask_range_clash(course, &range, Some(id)).is_some()
}

pub fn end_to_move(course: &Course, id: &MaskSectionID, toward: &CourseControlID) -> MaskShiftClick {
    let Some(section) = section_of(course, id) else { return MaskShiftClick::NotARow };
    let (Some(target), Some(first), Some(last)) =
        (course.top_level_index(toward), course.top_level_index(&section.first), course.top_level_index(&section.last))
    else {
        return MaskShiftClick::NotARow;
    };
    if first > last {
        return MaskShiftClick::Reversed;
    }
    if target == first || target == last {
        return MaskShiftClick::EndRow;
    }
    if target < first {
        return MaskShiftClick::Move(MaskSectionEnd::First);
    }
    if target > last {
        return MaskShiftClick::Move(MaskSectionEnd::Last);
    }
    if target - first < last - target {
        MaskShiftClick::Move(MaskSectionEnd::First)
    } else {
        MaskShiftClick::Move(MaskSectionEnd::Last)
    }
}

pub fn moving_end(course: &Course, end: MaskSectionEnd, id: &MaskSectionID, row: &CourseControlID) -> MaskRangeMove {
    let Some(section) = section_of(course, id) else { return MaskRangeMove::Unchanged };
    let (Some(target), Some(first), Some(last)) =
        (course.top_level_index(row), course.top_level_index(&section.first), course.top_level_index(&section.last))
    else {
        return MaskRangeMove::Unchanged;
    };
    let current = if end == MaskSectionEnd::First { first } else { last };
    if target == current {
        return MaskRangeMove::Unchanged;
    }
    let troubled = first > last || mask_range_clash(course, &(first..=last), Some(id)).is_some();
    if troubled {
        return checked_only(course, end, id, (first, last), target);
    }
    let carried = if end == MaskSectionEnd::First { target > last } else { target < first };
    if carried {
        if let Some(clash) = mask_range_clash(course, &(target..=target), Some(id)) {
            return MaskRangeMove::Refused { by: clash };
        }
        return MaskRangeMove::Moved { first: row.clone(), last: row.clone() };
    }
    let fixed = if end == MaskSectionEnd::First { last } else { first };
    let range = |moving: usize| moving.min(fixed)..=moving.max(fixed);
    let Some(clash) = mask_range_clash(course, &range(target), Some(id)) else { return moved(course, end, target, fixed) };
    let rows = mask_row_indices(course);
    let retreat: Vec<usize> = if target < current {
        rows.into_iter().filter(|position| *position > target && *position <= current).collect()
    } else {
        rows.into_iter().filter(|position| *position < target && *position >= current).rev().collect()
    };
    let mut blocker = clash;
    for position in retreat {
        if let Some(again) = mask_range_clash(course, &range(position), Some(id)) {
            blocker = again;
            continue;
        }
        if position == current {
            break;
        }
        let MaskRangeMove::Moved { first, last } = moved(course, end, position, fixed) else { break };
        return MaskRangeMove::Stopped { first, last, by: blocker };
    }
    MaskRangeMove::Blocked { by: blocker }
}

fn checked_only(course: &Course, end: MaskSectionEnd, id: &MaskSectionID, bounds: (usize, usize), target: usize) -> MaskRangeMove {
    let first = if end == MaskSectionEnd::First { target } else { bounds.0 };
    let last = if end == MaskSectionEnd::Last { target } else { bounds.1 };
    if first > last {
        return MaskRangeMove::RefusedReversed;
    }
    if let Some(clash) = mask_range_clash(course, &(first..=last), Some(id)) {
        return MaskRangeMove::Refused { by: clash };
    }
    moved(course, end, target, if end == MaskSectionEnd::First { bounds.1 } else { bounds.0 })
}

fn moved(course: &Course, end: MaskSectionEnd, position: usize, fixed: usize) -> MaskRangeMove {
    let (Some(moving), Some(staying)) = (course.elements[position].control(), course.elements[fixed].control()) else {
        return MaskRangeMove::Unchanged;
    };
    let (moving, staying) = (moving.id.clone(), staying.id.clone());
    match end {
        MaskSectionEnd::First => MaskRangeMove::Moved { first: moving, last: staying },
        MaskSectionEnd::Last => MaskRangeMove::Moved { first: staying, last: moving },
    }
}
