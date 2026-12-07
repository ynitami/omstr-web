use std::collections::HashSet;
use std::ops::RangeInclusive;

use omstr_model::course_mask::MaskSectionID;
use omstr_model::event::Course;
use omstr_model::mask_sections::MaskSectionProblem;

use crate::mask_ranges::mask_sections_in_course_order;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MaskProblemKey {
    NotOnCourse(MaskSectionID),
    Reversed(MaskSectionID),
    Overlap(MaskSectionPair),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MaskSectionPair {
    lower: MaskSectionID,
    upper: MaskSectionID,
}

impl MaskSectionPair {
    pub fn new(a: MaskSectionID, b: MaskSectionID) -> MaskSectionPair {
        if a <= b {
            MaskSectionPair { lower: a, upper: b }
        } else {
            MaskSectionPair { lower: b, upper: a }
        }
    }

    pub fn members(&self) -> [&MaskSectionID; 2] {
        [&self.lower, &self.upper]
    }
}

pub fn mask_problem_keys(course: &Course) -> Vec<MaskProblemKey> {
    let sections = course.mask.as_ref().map(|mask| mask.sections.as_slice()).unwrap_or_default();
    let mut keys = Vec::new();
    let mut ranges: Vec<(&MaskSectionID, RangeInclusive<usize>)> = Vec::new();
    for section in sections {
        let (Some(first), Some(last)) = (course.top_level_index(&section.first), course.top_level_index(&section.last)) else {
            keys.push(MaskProblemKey::NotOnCourse(section.id.clone()));
            continue;
        };
        if first > last {
            keys.push(MaskProblemKey::Reversed(section.id.clone()));
            continue;
        }
        let range = first..=last;
        for (other, existing) in &ranges {
            if Course::sections_clash(existing, &range) {
                keys.push(MaskProblemKey::Overlap(MaskSectionPair::new((*other).clone(), section.id.clone())));
            }
        }
        ranges.push((&section.id, range));
    }
    keys
}

pub fn mask_problems_added(course: &Course, previous: &Course) -> Option<MaskSectionProblem> {
    let known: HashSet<MaskProblemKey> = mask_problem_keys(previous).into_iter().collect();
    let added = mask_problem_keys(course).into_iter().find(|key| !known.contains(key))?;
    let sections = course.mask.as_ref().map(|mask| mask.sections.as_slice()).unwrap_or_default();
    match added {
        MaskProblemKey::NotOnCourse(section) => Some(MaskSectionProblem::BoundaryNotOnCourse { course: course.id.clone(), section }),
        MaskProblemKey::Reversed(section) => Some(MaskSectionProblem::Reversed { course: course.id.clone(), section }),
        MaskProblemKey::Overlap(pair) => {
            let order = |id: &MaskSectionID| sections.iter().position(|section| &section.id == id).unwrap_or(0);
            let previous_sections = previous.mask.as_ref().map(|mask| mask.sections.as_slice()).unwrap_or_default();
            let changed: HashSet<&MaskSectionID> = sections
                .iter()
                .filter(|section| {
                    previous_sections
                        .iter()
                        .find(|old| old.id == section.id)
                        .is_none_or(|old| old.first != section.first || old.last != section.last)
                })
                .map(|section| &section.id)
                .collect();
            let mut sorted: Vec<&MaskSectionID> = pair.members().to_vec();
            sorted.sort_by_key(|id| order(id));
            let subject = sorted.iter().rev().find(|id| changed.contains(**id)).copied().unwrap_or(sorted[sorted.len() - 1]);
            let partner = sorted.iter().find(|id| **id != subject).copied().unwrap_or(subject);
            Some(MaskSectionProblem::Overlapping { course: course.id.clone(), first: partner.clone(), second: subject.clone() })
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaskTrouble {
    NotOnCourse { position: usize },
    Reversed(MaskSectionID),
    SameRange(MaskSectionID, MaskSectionID),
    Overlapping(MaskSectionID, MaskSectionID),
}

pub fn mask_troubles(course: &Course) -> Vec<MaskTrouble> {
    let sections = course.mask.as_ref().map(|mask| mask.sections.as_slice()).unwrap_or_default();
    let ordered = mask_sections_in_course_order(course);
    let rank = |id: &MaskSectionID| ordered.iter().position(|entry| &entry.section.id == id).unwrap_or(0);
    let range_of = |id: &MaskSectionID| ordered.iter().find(|entry| &entry.section.id == id).map(|entry| entry.range.clone());
    mask_problem_keys(course)
        .into_iter()
        .map(|key| match key {
            MaskProblemKey::NotOnCourse(id) => {
                MaskTrouble::NotOnCourse { position: sections.iter().position(|section| section.id == id).unwrap_or(0) + 1 }
            }
            MaskProblemKey::Reversed(id) => MaskTrouble::Reversed(id),
            MaskProblemKey::Overlap(pair) => {
                let mut sorted: Vec<&MaskSectionID> = pair.members().to_vec();
                sorted.sort_by_key(|id| rank(id));
                let a = sorted[0].clone();
                let b = sorted[sorted.len() - 1].clone();
                if range_of(&a) == range_of(&b) {
                    MaskTrouble::SameRange(a, b)
                } else {
                    MaskTrouble::Overlapping(a, b)
                }
            }
        })
        .collect()
}
