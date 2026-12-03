use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::event::{Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use crate::forking::updating_controls;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SplitStartMark {
    #[default]
    Start,
    MapExchange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SplitNumbering {
    #[default]
    Continuing,
    Restarting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseSplit {
    pub start_mark: SplitStartMark,
    pub numbering: SplitNumbering,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SplitRangeReference {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub after: Option<CourseControlID>,
}

impl SplitRangeReference {
    pub const FIRST: SplitRangeReference = SplitRangeReference { after: None };
}

impl Course {
    pub fn split_indices(&self) -> Vec<usize> {
        self.elements
            .iter()
            .enumerate()
            .filter(|(_, element)| element.control().is_some_and(|control| control.split.is_some()))
            .map(|(index, _)| index)
            .collect()
    }

    pub fn split_controls(&self) -> Vec<&CourseControl> {
        self.split_indices().into_iter().filter_map(|index| self.elements[index].control()).collect()
    }

    pub fn has_splits(&self) -> bool {
        !self.split_indices().is_empty()
    }

    pub fn split_placement_allowed(&self, index: usize) -> bool {
        !self.has_forking_elements()
            && index > 0
            && index + 1 < self.elements.len()
            && self.elements.get(index).is_some_and(|element| element.control().is_some())
    }

    pub fn drop_misplaced_splits(&mut self) {
        if self.has_forking_elements() {
            self.elements = updating_controls(&self.elements, &mut |control| control.split = None);
            return;
        }
        for index in 0..self.elements.len() {
            if self.split_placement_allowed(index) {
                continue;
            }
            if let CourseElement::Control(control) = &mut self.elements[index] {
                control.split = None;
            }
        }
    }

    pub fn points_at_a_split_range(&self, reference: &SplitRangeReference) -> bool {
        if !self.has_splits() {
            return false;
        }
        match &reference.after {
            None => true,
            Some(after) => self.split_controls().iter().any(|control| &control.id == after),
        }
    }
}

impl Event {
    pub fn normalize_splits(&mut self) {
        for course in &mut self.courses {
            course.drop_misplaced_splits();
        }
        self.update_fork_controls(&mut |control| control.split = None);
        self.drop_dangling_window_ranges();
    }

    pub fn drop_dangling_window_ranges(&mut self) {
        let mut by_id: HashMap<&CourseID, &Course> = HashMap::new();
        for course in &self.courses {
            by_id.entry(&course.id).or_insert(course);
        }
        let mut cleared: Vec<(usize, usize)> = Vec::new();
        for (s, sheet) in self.sheets.iter().enumerate() {
            for (w, window) in sheet.windows.iter().enumerate() {
                let Some(range) = &window.range else { continue };
                if !by_id.get(&window.course).is_some_and(|course| course.points_at_a_split_range(range)) {
                    cleared.push((s, w));
                }
            }
        }
        for (s, w) in cleared {
            self.sheets[s].windows[w].range = None;
        }
    }
}
