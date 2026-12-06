use std::collections::HashSet;

use omstr_model::event::{ControlID, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::project_format::ProjectFormat;
use omstr_model::variations::BranchLetters;
use omstr_model::forking::{loops, referenced_forks, Branch, BranchID, Fork, ForkID, ForkingError, ForkingProblem, Loop, LoopID};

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
    NoSuchLoop,
    NoSuchBranch,
    NotAControl,
    LastBranch,
    WouldContainItself(ForkID),
    NestedTooDeep,
}

impl ForkEditError {
    pub fn message(&self) -> &'static str {
        match self {
            ForkEditError::NoSuchContainer => "置き場所のコースか枝が見つかりません",
            ForkEditError::NoSuchElement => "その位置に要素がありません",
            ForkEditError::NoSuchFork => "分岐が見つかりません",
            ForkEditError::NoSuchLoop => "周回が見つかりません",
            ForkEditError::NoSuchBranch => "枝が見つかりません",
            ForkEditError::NotAControl => "周回の中心にできるのはコントロールだけです",
            ForkEditError::LastBranch => "最後の枝は消せません。分岐か周回ごと外してください",
            ForkEditError::WouldContainItself(_) => "分岐が自分自身を含むことになるので、この操作はできません",
            ForkEditError::NestedTooDeep => "分岐の入れ子が 100 段を超えるので、この操作はできません",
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
    Ok(())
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

fn refuse_too_deep(event: &Event) -> Result<(), EditError> {
    match event.fork_catalog() {
        Ok(catalog) if catalog.nesting_depth() > ProjectFormat::DEEPEST_FORK_NESTING => Err(ForkEditError::NestedTooDeep.into()),
        _ => Ok(()),
    }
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
    let mut candidate = event.clone();
    store_fork(&mut candidate, fork)?;
    update_elements(&mut candidate, &location.container, |elements| {
        let at = location.index.min(elements.len());
        elements.insert(at, CourseElement::Fork(id.clone()));
        Ok(())
    })?;
    refuse_too_deep(&candidate)?;
    *event = candidate;
    Ok(id)
}

pub fn insert_existing_fork(event: &mut Event, id: &ForkID, location: &ElementLocation) -> Result<(), EditError> {
    if event.fork(id).is_none() {
        return Err(ForkEditError::NoSuchFork.into());
    }
    if let Some(refusal) = fork_refusal(event, &location.container) {
        return Err(refusal.into());
    }
    let mut candidate = event.clone();
    update_elements(&mut candidate, &location.container, |elements| {
        let at = location.index.min(elements.len());
        elements.insert(at, CourseElement::Fork(id.clone()));
        Ok(())
    })?;
    refuse_too_deep(&candidate)?;
    *event = candidate;
    Ok(())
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

pub fn loop_of<'e>(event: &'e Event, id: &LoopID) -> Option<&'e Loop> {
    loops_everywhere(event).into_iter().find(|found| &found.id == id)
}

fn update_loop_in(elements: &mut [CourseElement], id: &LoopID, body: &mut dyn FnMut(&mut Loop) -> Result<(), EditError>) -> Result<bool, EditError> {
    for element in elements.iter_mut() {
        let CourseElement::Loop(found) = element else { continue };
        if &found.id == id {
            body(found)?;
            return Ok(true);
        }
        for branch in &mut found.branches {
            if update_loop_in(&mut branch.elements, id, body)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(crate) fn update_loop(event: &mut Event, id: &LoopID, mut body: impl FnMut(&mut Loop) -> Result<(), EditError>) -> Result<(), EditError> {
    for course in &mut event.courses {
        if update_loop_in(&mut course.elements, id, &mut body)? {
            return Ok(());
        }
    }
    for fork in event.forks().to_vec() {
        let mut edited = fork;
        for index in 0..edited.branches.len() {
            if update_loop_in(&mut edited.branches[index].elements, id, &mut body)? {
                return store_fork(event, edited);
            }
        }
    }
    Err(ForkEditError::NoSuchLoop.into())
}

pub(crate) fn update_fork(event: &mut Event, id: &ForkID, body: impl FnOnce(&mut Fork) -> Result<(), EditError>) -> Result<(), EditError> {
    let mut edited = event.fork(id).cloned().ok_or(ForkEditError::NoSuchFork)?;
    body(&mut edited)?;
    store_fork(event, edited)
}

pub fn add_branch(event: &mut Event, owner: &BranchOwner, random_bytes: &mut impl FnMut() -> [u8; 16]) -> Result<BranchID, EditError> {
    let added = Branch { id: new_id(random_bytes), elements: Vec::new() };
    let id = added.id.clone();
    match owner {
        BranchOwner::Fork(fork) => update_fork(event, fork, |fork| {
            fork.branches.push(added);
            Ok(())
        })?,
        BranchOwner::Loop(found) => update_loop(event, found, |found| {
            found.branches.push(added.clone());
            Ok(())
        })?,
    }
    Ok(id)
}

fn removing(branches: &mut Vec<Branch>, id: &BranchID) -> Result<(), EditError> {
    if branches.len() <= 1 {
        return Err(ForkEditError::LastBranch.into());
    }
    branches.retain(|branch| &branch.id != id);
    Ok(())
}

pub fn remove_branch(event: &mut Event, id: &BranchID) -> Result<(), EditError> {
    let owner = owner_of_branch(event, id).ok_or(ForkEditError::NoSuchBranch)?;
    match owner {
        BranchOwner::Fork(fork) => update_fork(event, &fork, |fork| removing(&mut fork.branches, id))?,
        BranchOwner::Loop(found) => update_loop(event, &found, |found| removing(&mut found.branches, id))?,
    }
    remove_unreferenced_forks(event);
    Ok(())
}

fn moving(branches: &mut Vec<Branch>, id: &BranchID, offset: i64) {
    let Some(from) = branches.iter().position(|branch| &branch.id == id) else { return };
    let last = branches.len() as i64 - 1;
    let to = (from as i64 + offset).clamp(0, last) as usize;
    let moved = branches.remove(from);
    branches.insert(to, moved);
}

pub fn move_branch(event: &mut Event, id: &BranchID, offset: i64) -> Result<(), EditError> {
    let owner = owner_of_branch(event, id).ok_or(ForkEditError::NoSuchBranch)?;
    match owner {
        BranchOwner::Fork(fork) => update_fork(event, &fork, |fork| {
            moving(&mut fork.branches, id, offset);
            Ok(())
        }),
        BranchOwner::Loop(found) => update_loop(event, &found, |found| {
            moving(&mut found.branches, id, offset);
            Ok(())
        }),
    }
}

pub fn unmake_loop(event: &mut Event, id: &LoopID) -> Result<(), EditError> {
    let mut users: Vec<ElementContainer> = event.courses.iter().map(|course| ElementContainer::Course(course.id.clone())).collect();
    users.extend(event.forks().iter().flat_map(|fork| fork.branches.iter().map(|branch| ElementContainer::Branch(branch.id.clone()))));
    users.extend(loops_everywhere(event).into_iter().flat_map(|found| found.branches.iter().map(|branch| ElementContainer::Branch(branch.id.clone()))));
    for container in users {
        let Some(index) = elements_in(event, &container).and_then(|elements| {
            elements.iter().position(|element| matches!(element, CourseElement::Loop(found) if &found.id == id))
        }) else {
            continue;
        };
        return update_elements(event, &container, |elements| {
            if let CourseElement::Loop(found) = &elements[index] {
                elements[index] = CourseElement::Control(found.center.clone());
            }
            Ok(())
        });
    }
    Err(ForkEditError::NoSuchLoop.into())
}

pub fn loop_label(event: &Event, id: &LoopID) -> String {
    let Some(found) = loop_of(event, id) else { return id.raw_value().to_string() };
    let letters = BranchLetters::new(event).letters;
    let centre = event.control(&found.center.control_id).map_or_else(|| found.center.control_id.raw_value().to_string(), |control| control.code.clone());
    let branches = found.branches.iter().filter_map(|branch| letters.get(&branch.id).cloned()).collect::<Vec<_>>().join("/");
    format!("中心 {centre}（{branches}）")
}

pub fn forking_problem_message(event: &Event, problem: &ForkingProblem) -> String {
    match problem {
        ForkingProblem::ForkWithoutBranches(id) => format!("分岐 {} に枝がありません", event.fork_label(id)),
        ForkingProblem::LoopWithoutBranches(id) => format!("周回 {} に枝がありません", loop_label(event, id)),
        ForkingProblem::EmptyLoopBranch(id) => format!("周回 {} に空の枝があります。枝にコントロールを入れてください", loop_label(event, id)),
        ForkingProblem::UnknownFork { fork, .. } => format!("コースが定義されていない分岐 {} を参照しています", fork.raw_value()),
        ForkingProblem::InvalidForks(_) | ForkingProblem::TooDeep { .. } => problem.message(),
    }
}

pub fn fork_edit_notices(event: &Event) -> Vec<String> {
    let relay_courses: Vec<CourseID> = event
        .classes
        .iter()
        .filter_map(|class| class.relay_legs.as_ref())
        .flat_map(|legs| legs.iter().filter_map(|leg| leg.course_id.clone()))
        .collect();
    let model = event.forking_problems().iter().map(|problem| forking_problem_message(event, problem)).collect::<Vec<_>>();
    let shape = event.shape_violations(&relay_courses).iter().map(|violation| violation.message(event)).collect::<Vec<_>>();
    let mut seen: HashSet<String> = HashSet::new();
    model.into_iter().chain(shape).filter(|message| seen.insert(message.clone())).collect()
}
