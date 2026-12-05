use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::event::{ControlID, Course, CourseControl, CourseElement, CourseID, Event};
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
        start: &ForkID,
        by_id: &HashMap<ForkID, Fork>,
        state: &mut HashMap<ForkID, bool>,
        finished: &mut Vec<ForkID>,
    ) -> Result<(), ForkingError> {
        let mut path: Vec<(ForkID, std::vec::IntoIter<ForkID>)> = Vec::new();
        ForkCatalog::enter(start, by_id, state, &mut path)?;
        loop {
            let next = match path.last_mut() {
                None => return Ok(()),
                Some((_, inner)) => inner.next(),
            };
            match next {
                Some(inner) => ForkCatalog::enter(&inner, by_id, state, &mut path)?,
                None => {
                    if let Some((id, _)) = path.pop() {
                        state.insert(id.clone(), true);
                        finished.push(id);
                    }
                }
            }
        }
    }

    fn enter(
        id: &ForkID,
        by_id: &HashMap<ForkID, Fork>,
        state: &mut HashMap<ForkID, bool>,
        path: &mut Vec<(ForkID, std::vec::IntoIter<ForkID>)>,
    ) -> Result<(), ForkingError> {
        if let Some(done) = state.get(id) {
            return if *done { Ok(()) } else { Err(ForkingError::ContainsItself(id.clone())) };
        }
        let fork = by_id.get(id).ok_or_else(|| ForkingError::UnknownFork(id.clone()))?;
        state.insert(id.clone(), false);
        let inner: Vec<ForkID> = fork.branches.iter().flat_map(|branch| referenced_forks(&branch.elements)).collect();
        path.push((id.clone(), inner.into_iter()));
        Ok(())
    }

    pub fn nesting_depth(&self) -> usize {
        let mut depths: HashMap<&ForkID, usize> = HashMap::new();
        for id in self.outer_first.iter().rev() {
            let inner = self.forks[id]
                .branches
                .iter()
                .flat_map(|branch| referenced_forks(&branch.elements))
                .map(|inner| depths.get(&inner).copied().unwrap_or(0))
                .max()
                .unwrap_or(0);
            depths.insert(id, inner + 1);
        }
        depths.into_values().max().unwrap_or(0)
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

impl Event {
    pub fn set_fork(&mut self, fork: Fork) -> Result<(), ForkingError> {
        let mut candidate = self.forks.clone();
        match candidate.iter().position(|existing| existing.id == fork.id) {
            Some(index) => candidate[index] = fork,
            None => candidate.push(fork),
        }
        ForkCatalog::new(&candidate)?;
        self.forks = candidate;
        Ok(())
    }

    pub fn remove_fork(&mut self, id: &ForkID) -> Result<(), ForkingError> {
        let used_by_courses = self.courses.iter().any(|course| referenced_forks(&course.elements).contains(id));
        let used_by_forks = self
            .forks
            .iter()
            .filter(|fork| &fork.id != id)
            .any(|fork| fork.branches.iter().any(|branch| referenced_forks(&branch.elements).contains(id)));
        if used_by_courses || used_by_forks {
            return Err(ForkingError::StillReferenced(id.clone()));
        }
        self.forks.retain(|fork| &fork.id != id);
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForkingProblem {
    InvalidForks(ForkingError),
    UnknownFork { course: CourseID, fork: ForkID },
    TooDeep { course: CourseID, depth: usize, limit: usize },
    ForkWithoutBranches(ForkID),
    LoopWithoutBranches(LoopID),
    EmptyLoopBranch(LoopID),
}

impl ForkingProblem {
    pub fn message(&self) -> String {
        match self {
            ForkingProblem::InvalidForks(error) => error.message(),
            ForkingProblem::UnknownFork { fork, .. } => format!("コースが定義されていない分岐 {fork} を参照しています"),
            ForkingProblem::TooDeep { depth, limit, .. } => {
                format!("分岐と周回の入れ子が {depth} 段あり、上限の {limit} 段を超えています")
            }
            ForkingProblem::ForkWithoutBranches(id) => format!("分岐 {id} に枝がありません"),
            ForkingProblem::LoopWithoutBranches(id) => format!("周回 {id} に枝がありません"),
            ForkingProblem::EmptyLoopBranch(id) => format!("周回 {id} に空の枝があります（中心から中心へ戻るだけになります）"),
        }
    }
}

pub enum ForkingLimits {}

impl ForkingLimits {
    pub const NESTING_DEPTH: usize = 4;
    pub const VARIATIONS_PER_COURSE: usize = 1_000;
}

impl Event {
    pub fn forking_problems(&self) -> Vec<ForkingProblem> {
        let catalog = match self.fork_catalog() {
            Ok(catalog) => catalog,
            Err(error) => return vec![ForkingProblem::InvalidForks(error)],
        };
        let mut problems = Vec::new();
        for fork in self.forks.iter().filter(|fork| fork.branches.is_empty()) {
            problems.push(ForkingProblem::ForkWithoutBranches(fork.id.clone()));
        }
        let all_loops = self
            .courses
            .iter()
            .flat_map(|course| loops(&course.elements))
            .chain(self.forks.iter().flat_map(|fork| fork.branches.iter().flat_map(|branch| loops(&branch.elements))));
        let mut seen_loops: HashSet<LoopID> = HashSet::new();
        for found in all_loops {
            if !seen_loops.insert(found.id.clone()) {
                continue;
            }
            if found.branches.is_empty() {
                problems.push(ForkingProblem::LoopWithoutBranches(found.id.clone()));
            }
            if found.branches.iter().any(|branch| branch.elements.is_empty()) {
                problems.push(ForkingProblem::EmptyLoopBranch(found.id.clone()));
            }
        }
        let mut depths = ForkDepth::default();
        for course in &self.courses {
            for id in referenced_forks(&course.elements) {
                if catalog.get(&id).is_none() {
                    problems.push(ForkingProblem::UnknownFork { course: course.id.clone(), fork: id });
                }
            }
            let depth = depths.of(&course.elements, &catalog);
            if depth > ForkingLimits::NESTING_DEPTH {
                problems.push(ForkingProblem::TooDeep {
                    course: course.id.clone(),
                    depth,
                    limit: ForkingLimits::NESTING_DEPTH,
                });
            }
        }
        problems
    }
}

#[derive(Default)]
pub(crate) struct ForkDepth {
    memo: HashMap<ForkID, usize>,
}

impl ForkDepth {
    pub(crate) fn of(&mut self, elements: &[CourseElement], catalog: &ForkCatalog) -> usize {
        elements
            .iter()
            .map(|element| match element {
                CourseElement::Control(_) => 0,
                CourseElement::Fork(id) => 1 + self.of_fork(id, catalog),
                CourseElement::Loop(found) => {
                    1 + found.branches.iter().map(|branch| self.of(&branch.elements, catalog)).max().unwrap_or(0)
                }
            })
            .max()
            .unwrap_or(0)
    }

    pub(crate) fn of_fork(&mut self, id: &ForkID, catalog: &ForkCatalog) -> usize {
        if let Some(known) = self.memo.get(id) {
            return *known;
        }
        let depth = catalog
            .get(id)
            .map(|fork| fork.branches.iter().map(|branch| self.of(&branch.elements, catalog)).max().unwrap_or(0))
            .unwrap_or(0);
        self.memo.insert(id.clone(), depth);
        depth
    }
}
