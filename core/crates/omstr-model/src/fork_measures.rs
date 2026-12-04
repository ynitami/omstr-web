use crate::event::{Course, CourseElement, Event};
use crate::forking::{referenced_forks, ForkID};

impl Event {
    pub fn forks_in_tree(&self, course: &Course) -> Vec<ForkID> {
        let mut found = Vec::new();
        self.collect_forks_in_tree(&course.elements, &mut found);
        found
    }

    fn collect_forks_in_tree(&self, elements: &[CourseElement], found: &mut Vec<ForkID>) {
        for id in referenced_forks(elements) {
            if found.contains(&id) {
                continue;
            }
            found.push(id.clone());
            if let Some(fork) = self.fork(&id) {
                for branch in &fork.branches {
                    self.collect_forks_in_tree(&branch.elements, found);
                }
            }
        }
    }
}

use std::collections::HashSet;

use crate::competition_class::CompetitionClass;
use crate::event::{CourseControl, CourseID};
use crate::forking::{BranchID, Fork, Loop};
use crate::leg_geometry::CourseLength;
use crate::variations::{Choosing, PathEvent, PathWalk};

#[derive(Clone, Debug, PartialEq)]
pub struct BranchLength {
    pub branch: BranchID,
    pub length: CourseLength,
}

impl Event {
    pub fn course_controls_in_tree(&self, course: &Course) -> Vec<CourseControl> {
        let mut found = Vec::new();
        let mut visited = HashSet::new();
        self.collect_course_controls_in_tree(&course.elements, &mut found, &mut visited);
        found
    }

    fn collect_course_controls_in_tree(&self, elements: &[CourseElement], found: &mut Vec<CourseControl>, visited: &mut HashSet<ForkID>) {
        for element in elements {
            match element {
                CourseElement::Control(control) => found.push(control.clone()),
                CourseElement::Fork(id) => {
                    if !visited.insert(id.clone()) {
                        continue;
                    }
                    let Some(fork) = self.fork(id) else { continue };
                    for branch in &fork.branches {
                        self.collect_course_controls_in_tree(&branch.elements, found, visited);
                    }
                }
                CourseElement::Loop(found_loop) => {
                    found.push(found_loop.center.clone());
                    for branch in &found_loop.branches {
                        self.collect_course_controls_in_tree(&branch.elements, found, visited);
                    }
                }
            }
        }
    }

    pub fn relay_classes(&self, course: &CourseID) -> Vec<&CompetitionClass> {
        self.classes
            .iter()
            .filter(|class| class.relay_legs.as_ref().is_some_and(|legs| legs.iter().any(|leg| leg.course_id.as_ref() == Some(course))))
            .collect()
    }

    pub fn is_relay_leg_course(&self, course: &CourseID) -> bool {
        !self.relay_classes(course).is_empty()
    }

    pub fn branch_lengths(&self, fork_id: &ForkID, course: &Course) -> Option<Vec<BranchLength>> {
        let catalog = self.fork_catalog().ok()?;
        let target = catalog.get(fork_id)?;
        let mut lengths = Vec::new();
        for branch in &target.branches {
            let mut walk = PathWalk::new(&catalog);
            let mut choices = Choosing(
                |fork: &Fork| if &fork.id == fork_id { Some(branch.id.clone()) } else { fork.branches.first().map(|first| first.id.clone()) },
                |found: &Loop| Some(found.branches.iter().map(|each| each.id.clone()).collect()),
            );
            if !walk.walk(&course.elements, &[], &mut choices) {
                return None;
            }
            let enter = walk.events.iter().position(|event| matches!(event, PathEvent::EnterFork { fork, .. } if fork == fork_id))?;
            let leave = walk.events.iter().position(|event| matches!(event, PathEvent::LeaveFork { fork, .. } if fork == fork_id))?;
            let controls_before = |index: usize| walk.events[..index].iter().filter(|event| matches!(event, PathEvent::Control(_))).count() as i64;
            let controls: Vec<CourseControl> = walk
                .events
                .iter()
                .filter_map(|event| match event {
                    PathEvent::Control(control) => Some(control.clone()),
                    _ => None,
                })
                .collect();
            let first_leg = (controls_before(enter) - 1).max(0);
            let last_leg = controls_before(leave).min(controls.len() as i64 - 1);
            let mut flat = course.clone();
            flat.elements = controls.into_iter().map(CourseElement::Control).collect();
            let legs = self.leg_lengths(&flat);
            let millimetres = if first_leg < last_leg {
                legs[first_leg as usize..last_leg as usize].iter().map(|leg| leg.millimetres).sum()
            } else {
                0.0
            };
            lengths.push(BranchLength { branch: branch.id.clone(), length: CourseLength { millimetres, metres: self.metres(millimetres) } });
        }
        Some(lengths)
    }
}
