use std::ops::RangeInclusive;

use crate::course_mask::{MaskSection, MaskSectionID, MaskStyle};
use crate::event::{Course, CourseControlID, CourseID, Event};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaskSectionProblem {
    BoundaryNotOnCourse { course: CourseID, section: MaskSectionID },
    Reversed { course: CourseID, section: MaskSectionID },
    Overlapping { course: CourseID, first: MaskSectionID, second: MaskSectionID },
}

impl Course {
    pub fn top_level_index(&self, id: &CourseControlID) -> Option<usize> {
        self.elements.iter().position(|element| element.control().is_some_and(|control| &control.id == id))
    }

    pub fn element_range(&self, section: &MaskSection) -> Option<RangeInclusive<usize>> {
        let first = self.top_level_index(&section.first)?;
        let last = self.top_level_index(&section.last)?;
        (first <= last).then_some(first..=last)
    }

    pub fn corridor(&self, from: &CourseControlID, to: &CourseControlID) -> Option<&MaskSection> {
        let a = self.top_level_index(from)?;
        let b = self.top_level_index(to)?;
        self.mask.as_ref()?.sections.iter().find(|section| {
            section.style == MaskStyle::Corridor
                && self.element_range(section).is_some_and(|range| range.contains(&a) && range.contains(&b))
        })
    }

    pub fn sections_clash(a: &RangeInclusive<usize>, b: &RangeInclusive<usize>) -> bool {
        a == b || !(a.end() <= b.start() || b.end() <= a.start())
    }

    pub fn mask_section_problems(&self) -> Vec<MaskSectionProblem> {
        let Some(mask) = &self.mask else { return Vec::new() };
        let mut problems = Vec::new();
        let mut ranges: Vec<(&MaskSectionID, RangeInclusive<usize>)> = Vec::new();
        for section in &mask.sections {
            let (Some(first), Some(last)) = (self.top_level_index(&section.first), self.top_level_index(&section.last)) else {
                problems.push(MaskSectionProblem::BoundaryNotOnCourse { course: self.id.clone(), section: section.id.clone() });
                continue;
            };
            if first > last {
                problems.push(MaskSectionProblem::Reversed { course: self.id.clone(), section: section.id.clone() });
                continue;
            }
            let range = first..=last;
            if let Some((clash, _)) = ranges.iter().find(|(_, existing)| Course::sections_clash(existing, &range)) {
                problems.push(MaskSectionProblem::Overlapping {
                    course: self.id.clone(),
                    first: (*clash).clone(),
                    second: section.id.clone(),
                });
            }
            ranges.push((&section.id, range));
        }
        problems
    }
}

impl Event {
    pub fn mask_section_problems(&self) -> Vec<MaskSectionProblem> {
        self.courses.iter().flat_map(Course::mask_section_problems).collect()
    }
}
