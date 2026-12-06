use std::collections::{HashMap, HashSet};

use omstr_model::event::{Course, CourseControlID, CourseElement, Event};
use omstr_model::forking::{Branch, BranchID, ForkID, LoopID};
use omstr_model::primitives::MapPoint;
use omstr_model::variations::BranchLetters;

use crate::picking::CourseView;
use crate::fork_editing::{location_of, loop_label, BranchOwner, ElementContainer, ElementLocation};
use crate::picking::Selection;

pub fn insertion_location(event: &Event, selection: Option<&Selection>, course: &Course) -> ElementLocation {
    let end = ElementLocation::new(ElementContainer::Course(course.id.clone()), course.elements.len());
    match selection {
        Some(Selection::Control(id)) | Some(Selection::Number(id)) => location_of(event, id, &course.id)
            .map_or(end, |found| ElementLocation::new(found.container, found.index + 1)),
        Some(Selection::Leg { to, .. }) | Some(Selection::Bend { to, .. }) | Some(Selection::Handle { to, .. }) => {
            location_of(event, to, &course.id).unwrap_or(end)
        }
        Some(Selection::PoolControl(_)) | Some(Selection::Special(_)) | None => end,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum StructureKind {
    Control { id: CourseControlID, code: String },
    Fork { id: ForkID, label: String, repeated: bool },
    Loop { id: LoopID, centre: CourseControlID, label: String },
    Branch { id: BranchID, letter: String, owner: BranchOwner, controls: usize },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StructureRow {
    pub kind: StructureKind,
    pub depth: usize,
    pub location: Option<ElementLocation>,
}

impl StructureRow {
    pub fn title(&self) -> String {
        match &self.kind {
            StructureKind::Control { code, .. } => code.clone(),
            StructureKind::Fork { label, repeated, .. } => {
                if *repeated {
                    format!("分岐 {label}（上と同じ分岐）")
                } else {
                    format!("分岐 {label}")
                }
            }
            StructureKind::Loop { label, .. } => format!("周回 {label}"),
            StructureKind::Branch { letter, controls, .. } => format!("枝 {letter}（{controls} 個）"),
        }
    }
}

struct RowCollector<'e> {
    event: &'e Event,
    letters: HashMap<BranchID, String>,
    rows: Vec<StructureRow>,
    expanded: HashSet<ForkID>,
}

impl RowCollector<'_> {
    fn branch_rows(&mut self, branches: &[Branch], owner: BranchOwner, depth: usize) {
        for branch in branches {
            let controls = branch.elements.iter().filter(|element| element.control().is_some()).count();
            let letter = self.letters.get(&branch.id).cloned().unwrap_or_else(|| "?".to_string());
            self.rows.push(StructureRow {
                kind: StructureKind::Branch { id: branch.id.clone(), letter, owner: owner.clone(), controls },
                depth,
                location: None,
            });
            self.visit(&branch.elements, ElementContainer::Branch(branch.id.clone()), depth + 1);
        }
    }

    fn visit(&mut self, elements: &[CourseElement], container: ElementContainer, depth: usize) {
        for (index, element) in elements.iter().enumerate() {
            let location = Some(ElementLocation::new(container.clone(), index));
            match element {
                CourseElement::Control(placed) => {
                    let code = self.event.control(&placed.control_id).map_or_else(|| "?".to_string(), |control| control.code.clone());
                    self.rows.push(StructureRow { kind: StructureKind::Control { id: placed.id.clone(), code }, depth, location });
                }
                CourseElement::Fork(id) => {
                    let repeated = !self.expanded.insert(id.clone());
                    let label = self.event.fork_label(id);
                    self.rows.push(StructureRow { kind: StructureKind::Fork { id: id.clone(), label, repeated }, depth, location });
                    if let (false, Some(fork)) = (repeated, self.event.fork(id)) {
                        self.branch_rows(&fork.branches, BranchOwner::Fork(id.clone()), depth + 1);
                    }
                }
                CourseElement::Loop(found) => {
                    let label = loop_label(self.event, &found.id);
                    self.rows.push(StructureRow {
                        kind: StructureKind::Loop { id: found.id.clone(), centre: found.center.id.clone(), label },
                        depth,
                        location,
                    });
                    self.branch_rows(&found.branches, BranchOwner::Loop(found.id.clone()), depth + 1);
                }
            }
        }
    }
}

pub fn structure_rows(event: &Event, course: &Course) -> Vec<StructureRow> {
    let mut collector = RowCollector { event, letters: BranchLetters::new(event).letters, rows: Vec::new(), expanded: HashSet::new() };
    collector.visit(&course.elements, ElementContainer::Course(course.id.clone()), 0);
    collector.rows
}

#[derive(Clone, Debug, PartialEq)]
pub struct BranchMarker {
    pub branch: BranchID,
    pub letter: String,
    pub position: MapPoint,
}

fn course_control_position(event: &Event, id: &CourseControlID, course: &Course) -> Option<MapPoint> {
    let placed = event.course_controls_in_tree(course).into_iter().find(|found| &found.id == id)?;
    event.control(&placed.control_id).map(|control| control.position)
}

pub fn branch_markers(event: &Event, course: &Course) -> Vec<BranchMarker> {
    let letters = BranchLetters::new(event).letters;
    let rows = structure_rows(event, course);
    rows.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let StructureKind::Branch { id, letter, .. } = &row.kind else { return None };
            letters.get(id)?;
            let position = rows[index + 1..]
                .iter()
                .take_while(|inner| inner.depth > row.depth)
                .find_map(|inner| match &inner.kind {
                    StructureKind::Control { id, .. } => course_control_position(event, id, course),
                    StructureKind::Loop { centre, .. } => course_control_position(event, centre, course),
                    _ => None,
                })?;
            Some(BranchMarker { branch: id.clone(), letter: letter.clone(), position })
        })
        .collect()
}

impl CourseView<'_> {
    pub fn branch_markers(&self) -> Vec<BranchMarker> {
        match (&self.course, self.shows_overview) {
            (Some(course), true) => branch_markers(self.event, course),
            _ => Vec::new(),
        }
    }
}
