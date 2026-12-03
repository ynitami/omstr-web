use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::event::{ControlID, Course, CourseControl, CourseElement, Event};
use crate::primitives::EntityID;

pub enum ForkTag {}
pub enum BranchTag {}
pub enum LoopTag {}

pub type ForkID = EntityID<ForkTag>;
pub type BranchID = EntityID<BranchTag>;
pub type LoopID = EntityID<LoopTag>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Branch {
    pub id: BranchID,
    pub elements: Vec<CourseElement>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fork {
    pub id: ForkID,
    pub branches: Vec<Branch>,
}

impl Fork {
    pub fn branch(&self, id: &BranchID) -> Option<&Branch> {
        self.branches.iter().find(|branch| &branch.id == id)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loop {
    pub id: LoopID,
    pub center: CourseControl,
    pub branches: Vec<Branch>,
}

impl Loop {
    pub fn branch(&self, id: &BranchID) -> Option<&Branch> {
        self.branches.iter().find(|branch| &branch.id == id)
    }

    pub fn elements_in_order(&self, order: &[BranchID]) -> Vec<CourseElement> {
        let mut result = vec![CourseElement::Control(self.center.clone())];
        for id in order {
            if let Some(branch) = self.branch(id) {
                result.extend(branch.elements.iter().cloned());
            }
            result.push(CourseElement::Control(self.center.clone()));
        }
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForkingError {
    UnknownFork(ForkID),
    ContainsItself(ForkID),
    StillReferenced(ForkID),
}

impl ForkingError {
    pub fn message(&self) -> String {
        match self {
            ForkingError::UnknownFork(id) => format!("分岐 {id} は定義されていません"),
            ForkingError::ContainsItself(id) => format!("分岐 {id} が自分自身を（直接または別の分岐を通して）含んでいます"),
            ForkingError::StillReferenced(id) => format!("分岐 {id} はまだコースか別の分岐から参照されています"),
        }
    }
}

impl fmt::Display for ForkingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for ForkingError {}

pub fn referenced_forks(elements: &[CourseElement]) -> Vec<ForkID> {
    elements
        .iter()
        .flat_map(|element| match element {
            CourseElement::Control(_) => Vec::new(),
            CourseElement::Fork(id) => vec![id.clone()],
            CourseElement::Loop(found) => found.branches.iter().flat_map(|branch| referenced_forks(&branch.elements)).collect(),
        })
        .collect()
}

pub fn loops(elements: &[CourseElement]) -> Vec<&Loop> {
    elements
        .iter()
        .flat_map(|element| match element {
            CourseElement::Loop(found) => {
                let mut result = vec![found];
                result.extend(found.branches.iter().flat_map(|branch| loops(&branch.elements)));
                result
            }
            _ => Vec::new(),
        })
        .collect()
}

pub fn removing_controls<F: FnMut(&CourseControl) -> bool>(elements: &[CourseElement], should_remove: &mut F) -> Vec<CourseElement> {
    elements
        .iter()
        .filter_map(|element| match element {
            CourseElement::Control(control) => (!should_remove(control)).then(|| element.clone()),
            CourseElement::Fork(_) => Some(element.clone()),
            CourseElement::Loop(found) => {
                if should_remove(&found.center) {
                    return None;
                }
                let mut updated = found.clone();
                for branch in &mut updated.branches {
                    branch.elements = removing_controls(&branch.elements, should_remove);
                }
                Some(CourseElement::Loop(updated))
            }
        })
        .collect()
}

pub fn updating_controls<F: FnMut(&mut CourseControl)>(elements: &[CourseElement], update: &mut F) -> Vec<CourseElement> {
    elements
        .iter()
        .map(|element| match element {
            CourseElement::Control(control) => {
                let mut control = control.clone();
                update(&mut control);
                CourseElement::Control(control)
            }
            CourseElement::Fork(_) => element.clone(),
            CourseElement::Loop(found) => {
                let mut updated = found.clone();
                update(&mut updated.center);
                for branch in &mut updated.branches {
                    branch.elements = updating_controls(&branch.elements, update);
                }
                CourseElement::Loop(updated)
            }
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct ForkCatalog {
    forks: HashMap<ForkID, Fork>,
    outer_first: Vec<ForkID>,
}

impl ForkCatalog {
    pub fn new(forks: &[Fork]) -> Result<ForkCatalog, ForkingError> {
        let mut by_id: HashMap<ForkID, Fork> = HashMap::new();
        for fork in forks {
            by_id.insert(fork.id.clone(), fork.clone());
        }
        let mut state: HashMap<ForkID, bool> = HashMap::new();
        let mut finished: Vec<ForkID> = Vec::new();
        for fork in forks {
            ForkCatalog::visit(&fork.id, &by_id, &mut state, &mut finished)?;
        }
        finished.reverse();
        Ok(ForkCatalog { forks: by_id, outer_first: finished })
    }

    fn visit(
        id: &ForkID,
        by_id: &HashMap<ForkID, Fork>,
        state: &mut HashMap<ForkID, bool>,
        finished: &mut Vec<ForkID>,
    ) -> Result<(), ForkingError> {
        if let Some(done) = state.get(id) {
            return if *done { Ok(()) } else { Err(ForkingError::ContainsItself(id.clone())) };
        }
        let fork = by_id.get(id).ok_or_else(|| ForkingError::UnknownFork(id.clone()))?;
        state.insert(id.clone(), false);
        for branch in &fork.branches {
            for inner in referenced_forks(&branch.elements) {
                ForkCatalog::visit(&inner, by_id, state, finished)?;
            }
        }
        state.insert(id.clone(), true);
        finished.push(id.clone());
        Ok(())
    }

    pub fn get(&self, id: &ForkID) -> Option<&Fork> {
        self.forks.get(id)
    }

    pub fn outer_first(&self) -> &[ForkID] {
        &self.outer_first
    }

    pub fn contained(&self, id: &ForkID) -> Vec<ForkID> {
        self.forks
            .get(id)
            .map(|fork| fork.branches.iter().flat_map(|branch| referenced_forks(&branch.elements)).collect())
            .unwrap_or_default()
    }
}

impl Event {
    pub fn fork(&self, id: &ForkID) -> Option<&Fork> {
        self.forks.iter().find(|fork| &fork.id == id)
    }

    pub fn fork_catalog(&self) -> Result<ForkCatalog, ForkingError> {
        ForkCatalog::new(&self.forks)
    }

    pub fn remove_control_from_forks(&mut self, id: &ControlID) {
        for fork in &mut self.forks {
            for branch in &mut fork.branches {
                branch.elements = removing_controls(&branch.elements, &mut |control| &control.control_id == id);
            }
        }
    }

    pub fn control_ids_used_by(&self, course: &Course) -> HashSet<ControlID> {
        let mut used = HashSet::new();
        let mut visited = HashSet::new();
        self.collect_control_ids(&course.elements, &mut used, &mut visited);
        used
    }

    fn collect_control_ids(&self, elements: &[CourseElement], used: &mut HashSet<ControlID>, visited: &mut HashSet<ForkID>) {
        for element in elements {
            match element {
                CourseElement::Control(control) => {
                    used.insert(control.control_id.clone());
                }
                CourseElement::Fork(id) => {
                    if !visited.insert(id.clone()) {
                        continue;
                    }
                    let Some(fork) = self.fork(id) else { continue };
                    for branch in &fork.branches {
                        self.collect_control_ids(&branch.elements, used, visited);
                    }
                }
                CourseElement::Loop(found) => {
                    used.insert(found.center.control_id.clone());
                    for branch in &found.branches {
                        self.collect_control_ids(&branch.elements, used, visited);
                    }
                }
            }
        }
    }

    pub fn update_fork_controls<F: FnMut(&mut CourseControl)>(&mut self, update: &mut F) {
        for fork in &mut self.forks {
            for branch in &mut fork.branches {
                branch.elements = updating_controls(&branch.elements, update);
            }
        }
    }
}
