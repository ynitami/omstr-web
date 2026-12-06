use std::collections::{HashMap, HashSet};

use omstr_model::event::{Course, CourseControlID, CourseElement, Event};
use omstr_model::forking::{Branch, BranchID, ForkID, LoopID};
use omstr_model::leg_geometry::CourseLength;
use omstr_model::variations::BranchLetters;

use crate::fork_editing::{loop_label, BranchOwner, ElementContainer, ElementLocation};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ForkTreeChip {
    pub id: CourseControlID,
    pub code: String,
    pub location: ElementLocation,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ForkTreeCommand {
    AddBranch(BranchOwner),
    RemoveElement(ElementLocation),
    UnmakeLoop(LoopID),
    MoveBranch(BranchID, i64),
    RemoveBranch(BranchID),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ForkTreeItem {
    pub title: String,
    pub command: ForkTreeCommand,
    pub is_enabled: bool,
    pub is_destructive: bool,
}

impl ForkTreeItem {
    pub fn new(title: &str, command: ForkTreeCommand) -> ForkTreeItem {
        ForkTreeItem { title: title.to_string(), command, is_enabled: true, is_destructive: false }
    }

    fn enabled(mut self, is_enabled: bool) -> ForkTreeItem {
        self.is_enabled = is_enabled;
        self
    }

    fn destructive(mut self) -> ForkTreeItem {
        self.is_destructive = true;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForkTreeBranch {
    pub id: BranchID,
    pub letter: String,
    pub nodes: Vec<ForkTreeNode>,
    pub length: Option<CourseLength>,
    pub menu: Vec<ForkTreeItem>,
}

impl ForkTreeBranch {
    pub fn title(&self) -> String {
        format!("枝 {}", self.letter)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForkTreeBox {
    pub owner: BranchOwner,
    pub title: String,
    pub location: ElementLocation,
    pub repeated: bool,
    pub branches: Vec<ForkTreeBranch>,
    pub menu: Vec<ForkTreeItem>,
}

impl ForkTreeBox {
    pub fn add_branch(&self) -> ForkTreeItem {
        ForkTreeItem::new("＋枝", ForkTreeCommand::AddBranch(self.owner.clone()))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ForkTreeNode {
    Controls(Vec<ForkTreeChip>),
    Box(ForkTreeBox),
}

impl ForkTreeNode {
    pub fn chips(&self) -> &[ForkTreeChip] {
        match self {
            ForkTreeNode::Controls(chips) => chips,
            ForkTreeNode::Box(_) => &[],
        }
    }

    pub fn as_box(&self) -> Option<&ForkTreeBox> {
        match self {
            ForkTreeNode::Box(found) => Some(found),
            ForkTreeNode::Controls(_) => None,
        }
    }
}

struct Builder<'e> {
    event: &'e Event,
    course: &'e Course,
    letters: HashMap<BranchID, String>,
    expanded: HashSet<ForkID>,
}

impl Builder<'_> {
    fn branches(&self, list: &[Branch], lengths: &HashMap<BranchID, CourseLength>) -> Vec<ForkTreeBranch> {
        let mut built = Vec::new();
        for (index, branch) in list.iter().enumerate() {
            let menu = vec![
                ForkTreeItem::new("↑ 上へ", ForkTreeCommand::MoveBranch(branch.id.clone(), -1)).enabled(index > 0),
                ForkTreeItem::new("↓ 下へ", ForkTreeCommand::MoveBranch(branch.id.clone(), 1)).enabled(index + 1 < list.len()),
                ForkTreeItem::new("枝を消す", ForkTreeCommand::RemoveBranch(branch.id.clone())).enabled(list.len() > 1).destructive(),
            ];
            built.push(ForkTreeBranch {
                id: branch.id.clone(),
                letter: self.letters.get(&branch.id).cloned().unwrap_or_else(|| "?".to_string()),
                nodes: Vec::new(),
                length: lengths.get(&branch.id).cloned(),
                menu,
            });
        }
        built
    }
}

fn fill_nodes(builder: &mut Builder, elements: &[CourseElement], container: ElementContainer) -> Vec<ForkTreeNode> {
    let mut result: Vec<ForkTreeNode> = Vec::new();
    let mut run: Vec<ForkTreeChip> = Vec::new();
    for (index, element) in elements.iter().enumerate() {
        let location = ElementLocation::new(container.clone(), index);
        match element {
            CourseElement::Control(placed) => {
                let code = builder.event.control(&placed.control_id).map_or_else(|| "?".to_string(), |control| control.code.clone());
                run.push(ForkTreeChip { id: placed.id.clone(), code, location });
            }
            CourseElement::Fork(id) => {
                flush(&mut result, &mut run);
                let repeated = !builder.expanded.insert(id.clone());
                let mut lengths: HashMap<BranchID, CourseLength> = HashMap::new();
                for found in builder.event.branch_lengths(id, builder.course).unwrap_or_default() {
                    lengths.entry(found.branch).or_insert(found.length);
                }
                let source: Vec<Branch> = if repeated { Vec::new() } else { builder.event.fork(id).map(|fork| fork.branches.clone()).unwrap_or_default() };
                let mut branches = builder.branches(&source, &lengths);
                for (shown, branch) in branches.iter_mut().zip(&source) {
                    shown.nodes = fill_nodes(builder, &branch.elements, ElementContainer::Branch(branch.id.clone()));
                }
                let label = builder.event.fork_label(id);
                let title = if repeated { format!("分岐 {label}（上と同じ分岐）") } else { format!("分岐 {label}") };
                result.push(ForkTreeNode::Box(ForkTreeBox {
                    owner: BranchOwner::Fork(id.clone()),
                    title,
                    location: location.clone(),
                    repeated,
                    branches,
                    menu: vec![ForkTreeItem::new("この分岐を外す", ForkTreeCommand::RemoveElement(location)).destructive()],
                }));
            }
            CourseElement::Loop(found) => {
                flush(&mut result, &mut run);
                let mut branches = builder.branches(&found.branches, &HashMap::new());
                for (shown, branch) in branches.iter_mut().zip(&found.branches) {
                    shown.nodes = fill_nodes(builder, &branch.elements, ElementContainer::Branch(branch.id.clone()));
                }
                result.push(ForkTreeNode::Box(ForkTreeBox {
                    owner: BranchOwner::Loop(found.id.clone()),
                    title: format!("周回 {}", loop_label(builder.event, &found.id)),
                    location,
                    repeated: false,
                    branches,
                    menu: vec![ForkTreeItem::new("周回をやめる", ForkTreeCommand::UnmakeLoop(found.id.clone()))],
                }));
            }
        }
    }
    flush(&mut result, &mut run);
    result
}

fn flush(result: &mut Vec<ForkTreeNode>, run: &mut Vec<ForkTreeChip>) {
    if !run.is_empty() {
        result.push(ForkTreeNode::Controls(std::mem::take(run)));
    }
}

pub fn fork_tree(event: &Event, course: &Course) -> Vec<ForkTreeNode> {
    let mut builder = Builder { event, course, letters: BranchLetters::new(event).letters, expanded: HashSet::new() };
    fill_nodes(&mut builder, &course.elements, ElementContainer::Course(course.id.clone()))
}
