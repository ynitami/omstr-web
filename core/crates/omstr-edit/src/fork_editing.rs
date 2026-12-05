use std::collections::HashSet;

use omstr_model::event::{ControlID, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{loops, referenced_forks, Branch, BranchID, Fork, ForkID, ForkingError, Loop, LoopID};

use crate::event_editing::{new_id, EditError};
use crate::mask_editing::keep_mask_sections_on_course;
use crate::split_editing::{fork_refusal, keep_splits};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ElementContainer {
    Course(CourseID),
    Branch(BranchID),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ElementLocation {
    pub container: ElementContainer,
    pub index: usize,
}

impl ElementLocation {
    pub fn new(container: ElementContainer, index: usize) -> Self {
        ElementLocation { container, index }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BranchOwner {
    Fork(ForkID),
    Loop(LoopID),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ForkEditError {
    NoSuchContainer,
    NoSuchElement,
    NoSuchFork,
    NoSuchBranch,
    NotAControl,
    WouldContainItself(ForkID),
}

impl ForkEditError {
    pub fn message(&self) -> &'static str {
        match self {
            ForkEditError::NoSuchContainer => "置き場所のコースか枝が見つかりません",
            ForkEditError::NoSuchElement => "その位置に要素がありません",
            ForkEditError::NoSuchFork => "分岐が見つかりません",
            ForkEditError::NoSuchBranch => "枝が見つかりません",
            ForkEditError::NotAControl => "周回の中心にできるのはコントロールだけです",
            ForkEditError::WouldContainItself(_) => "分岐が自分自身を含むことになるので、この操作はできません",
        }
    }
}

pub(crate) fn visit_id(course_control: &CourseControlID) -> CourseControlID {
    let raw = course_control.raw_value();
    CourseControlID::new(raw.split('#').next().unwrap_or(raw))
}

pub fn elements_in<'e>(event: &'e Event, container: &ElementContainer) -> Option<&'e [CourseElement]> {
    match container {
        ElementContainer::Course(id) => event.course(id).map(|course| course.elements.as_slice()),
        ElementContainer::Branch(id) => branch(event, id).map(|branch| branch.elements.as_slice()),
    }
}

fn loops_everywhere(event: &Event) -> Vec<&Loop> {
    event
        .courses
        .iter()
        .flat_map(|course| loops(&course.elements))
        .chain(event.forks().iter().flat_map(|fork| fork.branches.iter().flat_map(|branch| loops(&branch.elements))))
        .collect()
}

pub fn branch<'e>(event: &'e Event, id: &BranchID) -> Option<&'e Branch> {
    if let Some(found) = event.forks().iter().find_map(|fork| fork.branch(id)) {
        return Some(found);
    }
    loops_everywhere(event).into_iter().find_map(|found| found.branch(id))
}

pub fn owner_of_branch(event: &Event, id: &BranchID) -> Option<BranchOwner> {
    if let Some(fork) = event.forks().iter().find(|fork| fork.branch(id).is_some()) {
        return Some(BranchOwner::Fork(fork.id.clone()));
    }
    loops_everywhere(event).into_iter().find(|found| found.branch(id).is_some()).map(|found| BranchOwner::Loop(found.id.clone()))
}

pub(crate) fn update_elements(
    event: &mut Event,
    container: &ElementContainer,
    body: impl FnOnce(&mut Vec<CourseElement>) -> Result<(), EditError>,
) -> Result<(), EditError> {
    match container {
        ElementContainer::Course(id) => {
            let index = event.courses.iter().position(|course| &course.id == id).ok_or(ForkEditError::NoSuchContainer)?;
            let previous = event.courses[index].elements.clone();
            body(&mut event.courses[index].elements)?;
            keep_mask_sections_on_course(&mut event.courses[index], &previous);
            keep_splits(event, index, &previous);
        }
        ElementContainer::Branch(id) => {
            let mut body = Some(body);
            update_branch(event, id, &mut |branch| body.take().map_or(Ok(()), |body| body(&mut branch.elements)))?;
        }
    }
    check_fork_cycles(event)
}

fn update_branch_in(
    elements: &mut [CourseElement],
    id: &BranchID,
    body: &mut dyn FnMut(&mut Branch) -> Result<(), EditError>,
) -> Result<bool, EditError> {
    for element in elements.iter_mut() {
        let CourseElement::Loop(found) = element else { continue };
        for branch in &mut found.branches {
            if &branch.id == id {
                body(branch)?;
                return Ok(true);
            }
            if update_branch_in(&mut branch.elements, id, body)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn update_branch(event: &mut Event, id: &BranchID, body: &mut dyn FnMut(&mut Branch) -> Result<(), EditError>) -> Result<(), EditError> {
    for fork in event.forks().to_vec() {
        let mut edited = fork;
        for index in 0..edited.branches.len() {
            if &edited.branches[index].id == id {
                body(&mut edited.branches[index])?;
                return store_fork(event, edited);
            }
            if update_branch_in(&mut edited.branches[index].elements, id, body)? {
                return store_fork(event, edited);
            }
        }
    }
    for course in &mut event.courses {
        if update_branch_in(&mut course.elements, id, body)? {
            return Ok(());
        }
    }
    Err(ForkEditError::NoSuchBranch.into())
}

fn forking_error(error: ForkingError) -> EditError {
    match error {
        ForkingError::ContainsItself(id) => ForkEditError::WouldContainItself(id).into(),
        ForkingError::UnknownFork(_) | ForkingError::StillReferenced(_) => EditError::Forking(error),
    }
}

pub(crate) fn store_fork(event: &mut Event, fork: Fork) -> Result<(), EditError> {
    event.set_fork(fork).map_err(forking_error)
}

fn check_fork_cycles(event: &Event) -> Result<(), EditError> {
    event.fork_catalog().map(|_| ()).map_err(forking_error)
}

pub fn location_of(event: &Event, course_control: &CourseControlID, course_id: &CourseID) -> Option<ElementLocation> {
    let course = event.course(course_id)?;
    let target = visit_id(course_control);
    let mut visited: HashSet<ForkID> = HashSet::new();
    search(event, &course.elements, ElementContainer::Course(course.id.clone()), &target, &mut visited)
}

fn search(
    event: &Event,
    elements: &[CourseElement],
    container: ElementContainer,
    target: &CourseControlID,
    visited: &mut HashSet<ForkID>,
) -> Option<ElementLocation> {
    for (index, element) in elements.iter().enumerate() {
        match element {
            CourseElement::Control(control) => {
                if &control.id == target {
                    return Some(ElementLocation::new(container, index));
                }
            }
            CourseElement::Loop(found) => {
                if &found.center.id == target {
                    return Some(ElementLocation::new(container, index));
                }
                for branch in &found.branches {
                    if let Some(location) = search(event, &branch.elements, ElementContainer::Branch(branch.id.clone()), target, visited) {
                        return Some(location);
                    }
                }
            }
            CourseElement::Fork(id) => {
                if !visited.insert(id.clone()) {
                    continue;
                }
                let Some(fork) = event.fork(id) else { continue };
                for branch in &fork.branches {
                    if let Some(location) = search(event, &branch.elements, ElementContainer::Branch(branch.id.clone()), target, visited) {
                        return Some(location);
                    }
                }
            }
        }
    }
    None
}

pub fn insert_at(
    event: &mut Event,
    control: &ControlID,
    location: &ElementLocation,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<CourseControlID, EditError> {
    if event.control(control).is_none() {
        return Err(EditError::NoSuchControl);
    }
    let placed = CourseControl::new(new_id(random_bytes), control.clone());
    let id = placed.id.clone();
    update_elements(event, &location.container, |elements| {
        let at = location.index.min(elements.len());
        elements.insert(at, CourseElement::Control(placed));
        Ok(())
    })?;
    Ok(id)
}

pub fn insert_fork(
    event: &mut Event,
    location: &ElementLocation,
    branches: usize,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<ForkID, EditError> {
    if let Some(refusal) = fork_refusal(event, &location.container) {
        return Err(refusal.into());
    }
    let fork = Fork {
        id: new_id(random_bytes),
        branches: (0..branches.max(1)).map(|_| Branch { id: new_id(random_bytes), elements: Vec::new() }).collect(),
    };
    let id = fork.id.clone();
    store_fork(event, fork)?;
    update_elements(event, &location.container, |elements| {
        let at = location.index.min(elements.len());
        elements.insert(at, CourseElement::Fork(id.clone()));
        Ok(())
    })?;
    Ok(id)
}

pub fn insert_existing_fork(event: &mut Event, id: &ForkID, location: &ElementLocation) -> Result<(), EditError> {
    if event.fork(id).is_none() {
        return Err(ForkEditError::NoSuchFork.into());
    }
    if let Some(refusal) = fork_refusal(event, &location.container) {
        return Err(refusal.into());
    }
    update_elements(event, &location.container, |elements| {
        let at = location.index.min(elements.len());
        elements.insert(at, CourseElement::Fork(id.clone()));
        Ok(())
    })
}

pub fn make_loop(
    event: &mut Event,
    location: &ElementLocation,
    wings: usize,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<LoopID, EditError> {
    if let Some(refusal) = fork_refusal(event, &location.container) {
        return Err(refusal.into());
    }
    let id: LoopID = new_id(random_bytes);
    let branches: Vec<Branch> = (0..wings.max(1)).map(|_| Branch { id: new_id(random_bytes), elements: Vec::new() }).collect();
    let loop_id = id.clone();
    update_elements(event, &location.container, |elements| {
        let element = elements.get_mut(location.index).ok_or(ForkEditError::NoSuchElement)?;
        let CourseElement::Control(center) = element else { return Err(ForkEditError::NotAControl.into()) };
        *element = CourseElement::Loop(Loop { id: loop_id, center: center.clone(), branches });
        Ok(())
    })?;
    Ok(id)
}

pub fn remove_element(event: &mut Event, location: &ElementLocation) -> Result<(), EditError> {
    update_elements(event, &location.container, |elements| {
        if location.index >= elements.len() {
            return Err(ForkEditError::NoSuchElement.into());
        }
        elements.remove(location.index);
        Ok(())
    })?;
    remove_unreferenced_forks(event);
    Ok(())
}

fn remove_unreferenced_forks(event: &mut Event) {
    loop {
        let used: HashSet<ForkID> = event
            .courses
            .iter()
            .flat_map(|course| referenced_forks(&course.elements))
            .chain(event.forks().iter().flat_map(|fork| fork.branches.iter().flat_map(|branch| referenced_forks(&branch.elements))))
            .collect();
        let unused: Vec<ForkID> = event.forks().iter().filter(|fork| !used.contains(&fork.id)).map(|fork| fork.id.clone()).collect();
        let before = event.forks().len();
        for id in unused {
            let _ = event.remove_fork(&id);
        }
        if event.forks().len() >= before {
            return;
        }
    }
}
