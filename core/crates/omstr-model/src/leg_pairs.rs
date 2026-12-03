use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::event::{ControlID, CourseElement};
use crate::forking::{ForkCatalog, ForkID, ForkingError};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LegPair {
    pub from: ControlID,
    pub to: ControlID,
}

impl LegPair {
    pub fn new(from: ControlID, to: ControlID) -> Self {
        LegPair { from, to }
    }
}

pub fn main_line_pairs(elements: &[CourseElement]) -> Vec<LegPair> {
    let controls: Vec<&ControlID> = elements.iter().filter_map(CourseElement::control).map(|control| &control.control_id).collect();
    controls.windows(2).map(|pair| LegPair::new(pair[0].clone(), pair[1].clone())).collect()
}

pub fn leg_pairs(elements: &[CourseElement], catalog: &ForkCatalog) -> Result<Vec<LegPair>, ForkingError> {
    let mut walk = LegPairWalk::new(catalog);
    walk.walk(elements, Vec::new())?;
    Ok(walk.pairs)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tail {
    Entering,
    Control(ControlID),
}

struct ForkOutline {
    exits: Vec<Tail>,
    entries: Vec<ControlID>,
}

struct LegPairWalk<'a> {
    catalog: &'a ForkCatalog,
    pairs: Vec<LegPair>,
    seen: HashSet<LegPair>,
    walked: HashSet<ForkID>,
    outlines: HashMap<ForkID, Rc<ForkOutline>>,
}

impl<'a> LegPairWalk<'a> {
    fn new(catalog: &'a ForkCatalog) -> Self {
        LegPairWalk { catalog, pairs: Vec::new(), seen: HashSet::new(), walked: HashSet::new(), outlines: HashMap::new() }
    }

    fn walk(&mut self, elements: &[CourseElement], entering: Vec<ControlID>) -> Result<Vec<ControlID>, ForkingError> {
        let catalog = self.catalog;
        let mut tails = entering;
        for element in elements {
            match element {
                CourseElement::Control(control) => tails = self.arrive(&control.control_id, &tails),
                CourseElement::Fork(id) => {
                    let fork = catalog.get(id).ok_or_else(|| ForkingError::UnknownFork(id.clone()))?;
                    if fork.branches.is_empty() {
                        continue;
                    }
                    if let Some(exits) = self.exits_adding_nothing_new(id, &tails)? {
                        tails = exits;
                        continue;
                    }
                    let mut exits: Vec<ControlID> = Vec::new();
                    for branch in &fork.branches {
                        for exit in self.walk(&branch.elements, tails.clone())? {
                            push_new(&mut exits, exit);
                        }
                    }
                    self.walked.insert(id.clone());
                    tails = exits;
                }
                CourseElement::Loop(found) => {
                    let center = &found.center.control_id;
                    tails = self.arrive(center, &tails);
                    for branch in &found.branches {
                        let exits = self.walk(&branch.elements, vec![center.clone()])?;
                        self.arrive(center, &exits);
                    }
                }
            }
        }
        Ok(tails)
    }

    fn arrive(&mut self, control: &ControlID, tails: &[ControlID]) -> Vec<ControlID> {
        for tail in tails {
            let pair = LegPair::new(tail.clone(), control.clone());
            if self.seen.insert(pair.clone()) {
                self.pairs.push(pair);
            }
        }
        vec![control.clone()]
    }

    fn exits_adding_nothing_new(&mut self, id: &ForkID, tails: &[ControlID]) -> Result<Option<Vec<ControlID>>, ForkingError> {
        if !self.walked.contains(id) {
            return Ok(None);
        }
        let outline = self.outline(id)?;
        let all_seen = tails
            .iter()
            .all(|tail| outline.entries.iter().all(|entry| self.seen.contains(&LegPair::new(tail.clone(), entry.clone()))));
        Ok(all_seen.then(|| fill(&outline.exits, tails, ControlID::clone)))
    }

    fn outline(&mut self, id: &ForkID) -> Result<Rc<ForkOutline>, ForkingError> {
        if let Some(found) = self.outlines.get(id) {
            return Ok(found.clone());
        }
        let catalog = self.catalog;
        let fork = catalog.get(id).ok_or_else(|| ForkingError::UnknownFork(id.clone()))?;
        let mut exits: Vec<Tail> = Vec::new();
        let mut entries: Vec<ControlID> = Vec::new();
        for branch in &fork.branches {
            for exit in self.trace(&branch.elements, vec![Tail::Entering], &mut entries)? {
                push_new(&mut exits, exit);
            }
        }
        let outline = Rc::new(ForkOutline { exits, entries });
        self.outlines.insert(id.clone(), outline.clone());
        Ok(outline)
    }

    fn trace(&mut self, elements: &[CourseElement], entering: Vec<Tail>, entries: &mut Vec<ControlID>) -> Result<Vec<Tail>, ForkingError> {
        let catalog = self.catalog;
        let mut tails = entering;
        for element in elements {
            let arrived = match element {
                CourseElement::Control(control) => &control.control_id,
                CourseElement::Loop(found) => &found.center.control_id,
                CourseElement::Fork(id) => {
                    let fork = catalog.get(id).ok_or_else(|| ForkingError::UnknownFork(id.clone()))?;
                    if fork.branches.is_empty() {
                        continue;
                    }
                    let inner = self.outline(id)?;
                    if tails.contains(&Tail::Entering) {
                        for entry in &inner.entries {
                            push_new(entries, entry.clone());
                        }
                    }
                    tails = fill(&inner.exits, &tails, |control| Tail::Control(control.clone()));
                    continue;
                }
            };
            if tails.contains(&Tail::Entering) {
                push_new(entries, arrived.clone());
            }
            tails = vec![Tail::Control(arrived.clone())];
        }
        Ok(tails)
    }
}

fn fill<T: Clone + PartialEq>(exits: &[Tail], entering: &[T], control: impl Fn(&ControlID) -> T) -> Vec<T> {
    let mut result: Vec<T> = Vec::new();
    for exit in exits {
        match exit {
            Tail::Entering => {
                for tail in entering {
                    push_new(&mut result, tail.clone());
                }
            }
            Tail::Control(id) => push_new(&mut result, control(id)),
        }
    }
    result
}

fn push_new<T: PartialEq>(items: &mut Vec<T>, item: T) {
    if !items.contains(&item) {
        items.push(item);
    }
}
