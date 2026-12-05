use std::collections::HashSet;

use omstr_model::event::{ControlKind, Course, CourseControlID, CourseElement, Event};
use omstr_model::forking::{BranchID, ForkID, LoopID};

use crate::course_structure::insertion_location;
use crate::fork_editing::{elements_in, location_of, ElementContainer, ElementLocation};
use crate::picking::Selection;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ElementKey {
    Control(CourseControlID),
    Fork(ForkID),
    Loop(LoopID),
}

impl ElementKey {
    pub fn of(element: &CourseElement) -> ElementKey {
        match element {
            CourseElement::Control(placed) => ElementKey::Control(placed.id.clone()),
            CourseElement::Fork(id) => ElementKey::Fork(id.clone()),
            CourseElement::Loop(found) => ElementKey::Loop(found.id.clone()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AnchorPosition {
    Start,
    After { key: ElementKey, occurrence: usize },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InsertionAnchor {
    pub container: ElementContainer,
    pub position: AnchorPosition,
}

impl InsertionAnchor {
    pub fn new(container: ElementContainer, position: AnchorPosition) -> InsertionAnchor {
        InsertionAnchor { container, position }
    }

    pub fn element(&self) -> Option<&ElementKey> {
        match &self.position {
            AnchorPosition::After { key, .. } => Some(key),
            AnchorPosition::Start => None,
        }
    }
}

pub fn end_location(event: &Event, course: &Course) -> ElementLocation {
    let container = ElementContainer::Course(course.id.clone());
    let ends_at_finish = matches!(
        course.elements.last(),
        Some(CourseElement::Control(last)) if event.control(&last.control_id).is_some_and(|control| control.kind == ControlKind::Finish)
    );
    if ends_at_finish {
        return ElementLocation::new(container, course.elements.len() - 1);
    }
    ElementLocation::new(container, course.elements.len())
}

pub fn location_of_anchor(event: &Event, anchor: Option<&InsertionAnchor>, course: &Course) -> ElementLocation {
    let Some(anchor) = anchor.filter(|anchor| is_in_tree(event, &anchor.container, course)) else { return end_location(event, course) };
    let Some(elements) = elements_in(event, &anchor.container) else { return end_location(event, course) };
    match &anchor.position {
        AnchorPosition::Start => ElementLocation::new(anchor.container.clone(), 0),
        AnchorPosition::After { key, occurrence } => {
            let matches: Vec<usize> = elements.iter().enumerate().filter(|(_, element)| &ElementKey::of(element) == key).map(|(index, _)| index).collect();
            let Some(found) = matches.get(*occurrence) else { return end_location(event, course) };
            let after = ElementLocation::new(anchor.container.clone(), found + 1);
            let end = end_location(event, course);
            if anchor.container == end.container && after.index > end.index {
                end
            } else {
                after
            }
        }
    }
}

pub fn anchor_before(event: &Event, location: &ElementLocation) -> Option<InsertionAnchor> {
    let elements = elements_in(event, &location.container)?;
    if location.index == 0 || location.index > elements.len() {
        return Some(InsertionAnchor::new(location.container.clone(), AnchorPosition::Start));
    }
    let key = ElementKey::of(&elements[location.index - 1]);
    let occurrence = elements[..location.index - 1].iter().filter(|element| ElementKey::of(element) == key).count();
    Some(InsertionAnchor::new(location.container.clone(), AnchorPosition::After { key, occurrence }))
}

pub fn anchor_after(event: &Event, selection: &Selection, course: &Course) -> Option<InsertionAnchor> {
    match selection {
        Selection::Control(_) | Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } => {
            anchor_before(event, &insertion_location(event, Some(selection), course))
        }
        Selection::PoolControl(_) | Selection::Special(_) => None,
    }
}

pub fn anchor_after_removing(event: &Event, course_control: &CourseControlID, course: &Course) -> Option<InsertionAnchor> {
    let found = location_of(event, course_control, &course.id)?;
    anchor_before(event, &found)
}

pub fn is_in_tree(event: &Event, container: &ElementContainer, course: &Course) -> bool {
    match container {
        ElementContainer::Course(id) => id == &course.id,
        ElementContainer::Branch(id) => branch_ids(event, &course.elements).contains(id),
    }
}

pub fn branch_ids(event: &Event, elements: &[CourseElement]) -> HashSet<BranchID> {
    let mut found = HashSet::new();
    let mut visited = HashSet::new();
    visit(event, elements, &mut found, &mut visited);
    found
}

fn visit(event: &Event, elements: &[CourseElement], found: &mut HashSet<BranchID>, visited: &mut HashSet<ForkID>) {
    for element in elements {
        match element {
            CourseElement::Control(_) => {}
            CourseElement::Loop(found_loop) => {
                for branch in &found_loop.branches {
                    found.insert(branch.id.clone());
                    visit(event, &branch.elements, found, visited);
                }
            }
            CourseElement::Fork(id) => {
                if !visited.insert(id.clone()) {
                    continue;
                }
                let Some(fork) = event.fork(id) else { continue };
                for branch in &fork.branches {
                    found.insert(branch.id.clone());
                    visit(event, &branch.elements, found, visited);
                }
            }
        }
    }
}
