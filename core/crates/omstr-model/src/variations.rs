use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::event::{Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use crate::forking::{Branch, BranchID, Fork, ForkCatalog, ForkID, ForkingError, ForkingLimits, Loop, LoopID};
use crate::leg_geometry::CourseLength;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ForkChoice {
    pub fork: ForkID,
    pub branch: BranchID,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LoopOrder {
    #[serde(rename = "loop")]
    pub loop_id: LoopID,
    pub branches: Vec<BranchID>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Variation {
    pub choices: Vec<ForkChoice>,
    pub loop_orders: Vec<LoopOrder>,
}

impl Variation {
    pub fn straight() -> Variation {
        Variation::default()
    }

    pub fn branch_of(&self, fork: &ForkID) -> Option<&BranchID> {
        self.choices.iter().find(|choice| &choice.fork == fork).map(|choice| &choice.branch)
    }

    pub fn order_of(&self, loop_id: &LoopID) -> Option<&[BranchID]> {
        self.loop_orders.iter().find(|order| &order.loop_id == loop_id).map(|order| order.branches.as_slice())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PathEvent {
    Control(CourseControl),
    EnterFork { fork: ForkID, occurrence: Vec<usize> },
    LeaveFork { fork: ForkID, occurrence: Vec<usize> },
    EnterBranch(BranchID),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariationEnumeration {
    pub variations: Vec<Variation>,
    pub is_truncated: bool,
    pub limit: usize,
}

pub(crate) trait PathChoices {
    fn branch(&mut self, fork: &Fork) -> Option<BranchID>;
    fn order(&mut self, found: &Loop) -> Option<Vec<BranchID>>;
}

pub(crate) struct Choosing<B, O>(pub B, pub O);

impl<B: FnMut(&Fork) -> Option<BranchID>, O: FnMut(&Loop) -> Option<Vec<BranchID>>> PathChoices for Choosing<B, O> {
    fn branch(&mut self, fork: &Fork) -> Option<BranchID> {
        (self.0)(fork)
    }

    fn order(&mut self, found: &Loop) -> Option<Vec<BranchID>> {
        (self.1)(found)
    }
}

pub(crate) struct PathWalk<'a> {
    catalog: &'a ForkCatalog,
    pub(crate) events: Vec<PathEvent>,
    chosen: HashMap<ForkID, BranchID>,
    choice_list: Vec<ForkChoice>,
    orders: HashMap<LoopID, Vec<BranchID>>,
    order_list: Vec<LoopOrder>,
}

impl<'a> PathWalk<'a> {
    pub(crate) fn new(catalog: &'a ForkCatalog) -> Self {
        PathWalk {
            catalog,
            events: Vec::new(),
            chosen: HashMap::new(),
            choice_list: Vec::new(),
            orders: HashMap::new(),
            order_list: Vec::new(),
        }
    }

    pub(crate) fn variation(&self) -> Variation {
        Variation { choices: self.choice_list.clone(), loop_orders: self.order_list.clone() }
    }

    pub(crate) fn walk(&mut self, elements: &[CourseElement], position: &[usize], choices: &mut impl PathChoices) -> bool {
        for (index, element) in elements.iter().enumerate() {
            let mut here = position.to_vec();
            here.push(index);
            match element {
                CourseElement::Control(control) => self.events.push(PathEvent::Control(control.clone())),
                CourseElement::Fork(id) => {
                    let Some(fork) = self.catalog.get(id) else { return false };
                    let branch_id = match self.chosen.get(id) {
                        Some(known) => known.clone(),
                        None => {
                            let Some(picked) = choices.branch(fork).filter(|picked| fork.branch(picked).is_some()) else {
                                return false;
                            };
                            self.chosen.insert(id.clone(), picked.clone());
                            self.choice_list.push(ForkChoice { fork: id.clone(), branch: picked.clone() });
                            picked
                        }
                    };
                    let Some(branch_index) = fork.branches.iter().position(|branch| branch.id == branch_id) else {
                        return false;
                    };
                    self.events.push(PathEvent::EnterFork { fork: id.clone(), occurrence: here.clone() });
                    self.events.push(PathEvent::EnterBranch(branch_id));
                    let mut inside = here.clone();
                    inside.push(branch_index);
                    if !self.walk(&fork.branches[branch_index].elements, &inside, choices) {
                        return false;
                    }
                    self.events.push(PathEvent::LeaveFork { fork: id.clone(), occurrence: here });
                }
                CourseElement::Loop(found) => {
                    let order = match self.orders.get(&found.id) {
                        Some(known) => known.clone(),
                        None => {
                            let ids: Vec<BranchID> = found.branches.iter().map(|branch| branch.id.clone()).collect();
                            let Some(picked) = choices.order(found).filter(|picked| is_reordering(picked, &ids)) else {
                                return false;
                            };
                            self.orders.insert(found.id.clone(), picked.clone());
                            self.order_list.push(LoopOrder { loop_id: found.id.clone(), branches: picked.clone() });
                            picked
                        }
                    };
                    self.events.push(PathEvent::Control(found.center.clone()));
                    for id in &order {
                        let Some(branch_index) = found.branches.iter().position(|branch| &branch.id == id) else {
                            return false;
                        };
                        self.events.push(PathEvent::EnterBranch(id.clone()));
                        let mut inside = here.clone();
                        inside.push(branch_index);
                        if !self.walk(&found.branches[branch_index].elements, &inside, choices) {
                            return false;
                        }
                        self.events.push(PathEvent::Control(found.center.clone()));
                    }
                }
            }
        }
        true
    }
}

fn is_reordering(picked: &[BranchID], ids: &[BranchID]) -> bool {
    picked.len() == ids.len() && picked.iter().collect::<HashSet<_>>() == ids.iter().collect::<HashSet<_>>()
}

#[derive(Default)]
struct EnumerationState {
    chosen: HashMap<ForkID, BranchID>,
    choice_list: Vec<ForkChoice>,
    orders: HashMap<LoopID, Vec<BranchID>>,
    order_list: Vec<LoopOrder>,
}

struct VariationEnumerator<'a> {
    catalog: &'a ForkCatalog,
    limit: usize,
    found: Vec<Variation>,
    truncated: bool,
    viable_forks: HashMap<ForkID, bool>,
}

impl<'a> VariationEnumerator<'a> {
    fn new(catalog: &'a ForkCatalog, limit: usize) -> Self {
        VariationEnumerator { catalog, limit, found: Vec::new(), truncated: false, viable_forks: HashMap::new() }
    }

    fn run(&mut self, elements: &'a [CourseElement]) {
        if self.viable(elements) {
            self.expand(vec![elements], &mut EnumerationState::default());
        }
    }

    fn viable(&mut self, elements: &[CourseElement]) -> bool {
        elements.iter().all(|element| match element {
            CourseElement::Control(_) => true,
            CourseElement::Fork(id) => self.viable_fork(id),
            CourseElement::Loop(found) => found.branches.iter().all(|branch| {
                let used = found.branch(&branch.id).unwrap_or(branch);
                self.viable(&used.elements)
            }),
        })
    }

    fn viable_fork(&mut self, id: &ForkID) -> bool {
        if let Some(known) = self.viable_forks.get(id) {
            return *known;
        }
        let catalog = self.catalog;
        let viable = catalog.get(id).is_some_and(|fork| fork.branches.iter().any(|branch| self.viable(&branch.elements)));
        self.viable_forks.insert(id.clone(), viable);
        viable
    }

    fn emit(&mut self, state: &EnumerationState) -> bool {
        if self.found.len() == self.limit {
            self.truncated = true;
            return false;
        }
        self.found.push(Variation { choices: state.choice_list.clone(), loop_orders: state.order_list.clone() });
        true
    }

    fn expand(&mut self, mut pending: Vec<&'a [CourseElement]>, state: &mut EnumerationState) -> bool {
        loop {
            let Some(top) = pending.pop() else { return self.emit(state) };
            let Some((first, rest)) = top.split_first() else { continue };
            pending.push(rest);
            match first {
                CourseElement::Control(_) => continue,
                CourseElement::Fork(id) => {
                    let catalog = self.catalog;
                    let Some(fork) = catalog.get(id) else { return true };
                    if let Some(branch) = state.chosen.get(id).and_then(|known| fork.branch(known)) {
                        pending.push(&branch.elements);
                        continue;
                    }
                    return self.expand_fork(id, fork, pending, state);
                }
                CourseElement::Loop(found) => {
                    if let Some(order) = state.orders.get(&found.id) {
                        push_loop_body(&mut pending, found, order);
                        continue;
                    }
                    return self.expand_loop(found, pending, state);
                }
            }
        }
    }

    fn expand_fork(&mut self, id: &ForkID, fork: &'a Fork, pending: Vec<&'a [CourseElement]>, state: &mut EnumerationState) -> bool {
        for branch in &fork.branches {
            if !self.viable(&branch.elements) {
                continue;
            }
            let previous = state.chosen.insert(id.clone(), branch.id.clone());
            state.choice_list.push(ForkChoice { fork: id.clone(), branch: branch.id.clone() });
            let mut next = pending.clone();
            next.push(&branch.elements);
            let going = self.expand(next, state);
            state.choice_list.pop();
            match previous {
                Some(previous) => state.chosen.insert(id.clone(), previous),
                None => state.chosen.remove(id),
            };
            if !going {
                return false;
            }
        }
        true
    }

    fn expand_loop(&mut self, found: &'a Loop, pending: Vec<&'a [CourseElement]>, state: &mut EnumerationState) -> bool {
        let ids: Vec<BranchID> = found.branches.iter().map(|branch| branch.id.clone()).collect();
        let mut permutation = IndexPermutations::new(ids.len());
        while let Some(indices) = permutation.next_order() {
            let order: Vec<BranchID> = indices.iter().map(|index| ids[*index].clone()).collect();
            let mut next = pending.clone();
            push_loop_body(&mut next, found, &order);
            state.orders.insert(found.id.clone(), order.clone());
            state.order_list.push(LoopOrder { loop_id: found.id.clone(), branches: order });
            let going = self.expand(next, state);
            state.order_list.pop();
            state.orders.remove(&found.id);
            if !going {
                return false;
            }
        }
        true
    }
}

fn push_loop_body<'a>(pending: &mut Vec<&'a [CourseElement]>, found: &'a Loop, order: &[BranchID]) {
    for id in order.iter().rev() {
        if let Some(branch) = found.branch(id) {
            pending.push(&branch.elements);
        }
    }
}

struct IndexPermutations {
    current: Vec<usize>,
    started: bool,
    finished: bool,
}

impl IndexPermutations {
    fn new(count: usize) -> Self {
        IndexPermutations { current: (0..count).collect(), started: false, finished: false }
    }

    fn next_order(&mut self) -> Option<&[usize]> {
        if self.finished {
            return None;
        }
        if !self.started {
            self.started = true;
            return Some(&self.current);
        }
        let items = &mut self.current;
        let Some(pivot) = (1..items.len()).rev().find(|index| items[index - 1] < items[*index]).map(|index| index - 1) else {
            self.finished = true;
            return None;
        };
        let Some(successor) = (pivot + 1..items.len()).rev().find(|index| items[*index] > items[pivot]) else {
            self.finished = true;
            return None;
        };
        items.swap(pivot, successor);
        items[pivot + 1..].reverse();
        Some(&self.current)
    }
}

impl Event {
    pub fn variations(&self, course: &Course) -> Result<VariationEnumeration, ForkingError> {
        self.variations_limited(course, ForkingLimits::VARIATIONS_PER_COURSE)
    }

    pub fn variations_limited(&self, course: &Course, limit: usize) -> Result<VariationEnumeration, ForkingError> {
        let catalog = self.fork_catalog()?;
        let mut enumerator = VariationEnumerator::new(&catalog, limit);
        enumerator.run(&course.elements);
        Ok(VariationEnumeration { variations: enumerator.found, is_truncated: enumerator.truncated, limit })
    }

    pub fn course_path(&self, course: &Course, variation: &Variation) -> Option<Vec<PathEvent>> {
        let catalog = self.fork_catalog().ok()?;
        let mut walk = PathWalk::new(&catalog);
        let mut choices = Choosing(
            |fork: &Fork| variation.branch_of(&fork.id).cloned(),
            |found: &Loop| variation.order_of(&found.id).map(<[BranchID]>::to_vec),
        );
        walk.walk(&course.elements, &[], &mut choices).then_some(walk.events)
    }

    pub fn representative_variation(&self, course: &Course) -> Option<Variation> {
        let catalog = self.fork_catalog().ok()?;
        let mut walk = PathWalk::new(&catalog);
        let mut choices = Choosing(
            |fork: &Fork| fork.branches.first().map(|branch| branch.id.clone()),
            |found: &Loop| Some(found.branches.iter().map(|branch| branch.id.clone()).collect()),
        );
        walk.walk(&course.elements, &[], &mut choices).then(|| walk.variation())
    }

    pub fn variation_preferring(&self, course: &Course, preferred: &Variation) -> Option<Variation> {
        let catalog = self.fork_catalog().ok()?;
        let mut walk = PathWalk::new(&catalog);
        let mut choices = Choosing(
            |fork: &Fork| {
                preferred
                    .branch_of(&fork.id)
                    .and_then(|id| fork.branch(id))
                    .or_else(|| fork.branches.first())
                    .map(|branch: &Branch| branch.id.clone())
            },
            |found: &Loop| {
                let ids: Vec<BranchID> = found.branches.iter().map(|branch| branch.id.clone()).collect();
                match preferred.order_of(&found.id) {
                    Some(order) if order.len() == ids.len() && is_reordering(order, &ids) => Some(order.to_vec()),
                    _ => Some(ids),
                }
            },
        );
        walk.walk(&course.elements, &[], &mut choices).then(|| walk.variation())
    }

    pub fn variation_through(&self, course: &Course, branch: &BranchID) -> Option<Variation> {
        let enumeration = self.variations(course).ok()?;
        enumeration
            .variations
            .iter()
            .find(|variation| variation.choices.iter().any(|choice| &choice.branch == branch))
            .or_else(|| enumeration.variations.first())
            .cloned()
    }

    pub fn flattened(&self, course: &Course, variation: &Variation) -> Option<Course> {
        let events = self.course_path(course, variation)?;
        let mut seen: HashMap<CourseControlID, usize> = HashMap::new();
        let mut flat = course.clone();
        flat.name = self.variation_name(course, variation);
        flat.elements = events
            .into_iter()
            .filter_map(|event| {
                let PathEvent::Control(mut control) = event else { return None };
                let count = seen.entry(control.id.clone()).or_insert(0);
                *count += 1;
                if *count > 1 {
                    control.id = CourseControlID::new(format!("{}#{}", control.id.raw_value(), count));
                }
                Some(CourseElement::Control(control))
            })
            .collect();
        Some(flat)
    }

    pub fn shown_course(&self, course: &Course) -> Course {
        if !course.has_forking_elements() {
            return course.clone();
        }
        let Some(variation) = self.representative_variation(course) else { return course.clone() };
        let Some(mut flat) = self.flattened(course, &variation) else { return course.clone() };
        flat.name = course.name.clone();
        flat
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchLetters {
    pub letters: HashMap<BranchID, String>,
}

impl BranchLetters {
    pub fn new(event: &Event) -> Self {
        let mut forks: HashMap<&ForkID, &Fork> = HashMap::new();
        for fork in event.forks() {
            forks.entry(&fork.id).or_insert(fork);
        }
        let mut labelling = Labelling { forks, letters: HashMap::new(), visited_forks: HashSet::new() };
        for course in &event.courses {
            labelling.visit(&course.elements);
        }
        for fork in event.forks() {
            labelling.visit(&[CourseElement::Fork(fork.id.clone())]);
        }
        BranchLetters { letters: labelling.letters }
    }

    pub fn letter(index: usize) -> String {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        match ALPHABET.get(index) {
            Some(letter) => char::from(*letter).to_string(),
            None => format!("({})", index + 1),
        }
    }
}

struct Labelling<'a> {
    forks: HashMap<&'a ForkID, &'a Fork>,
    letters: HashMap<BranchID, String>,
    visited_forks: HashSet<ForkID>,
}

impl Labelling<'_> {
    fn label(&mut self, branches: &[Branch]) {
        for branch in branches {
            if !self.letters.contains_key(&branch.id) {
                let letter = BranchLetters::letter(self.letters.len());
                self.letters.insert(branch.id.clone(), letter);
            }
        }
    }

    fn visit(&mut self, elements: &[CourseElement]) {
        for element in elements {
            match element {
                CourseElement::Control(_) => continue,
                CourseElement::Fork(id) => {
                    let Some(fork) = self.forks.get(id).copied() else { continue };
                    if !self.visited_forks.insert(id.clone()) {
                        continue;
                    }
                    self.label(&fork.branches);
                    for branch in &fork.branches {
                        self.visit(&branch.elements);
                    }
                }
                CourseElement::Loop(found) => {
                    self.label(&found.branches);
                    for branch in &found.branches {
                        self.visit(&branch.elements);
                    }
                }
            }
        }
    }
}

impl Event {
    pub fn variation_code(&self, course: &Course, variation: &Variation) -> String {
        let letters = BranchLetters::new(self).letters;
        let mut seen: HashSet<BranchID> = HashSet::new();
        self.course_path(course, variation)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|event| match event {
                PathEvent::EnterBranch(id) if seen.insert(id.clone()) => letters.get(&id).cloned(),
                _ => None,
            })
            .collect()
    }

    pub fn variation_name(&self, course: &Course, variation: &Variation) -> String {
        let code = self.variation_code(course, variation);
        if code.is_empty() {
            return course.name.clone();
        }
        let taken: HashSet<String> = self.courses.iter().map(|course| course.name.nfc().collect()).collect();
        let is_taken = |name: &str| taken.contains(&name.nfc().collect::<String>());
        let base = format!("{} {}", course.name, code);
        if !is_taken(&base) {
            return base;
        }
        (2..).map(|suffix| format!("{base}-{suffix}")).find(|name| !is_taken(name)).unwrap_or(base)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VariationLeg {
    pub from: String,
    pub to: String,
    pub length: CourseLength,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VariationSummary {
    pub variation: Variation,
    pub name: String,
    pub code: String,
    pub course: Course,
    pub control_codes: Vec<String>,
    pub numbers: Vec<Option<String>>,
    pub legs: Vec<VariationLeg>,
    pub length: CourseLength,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputVariations {
    pub variations: Vec<Variation>,
    pub enumeration_was_truncated: bool,
}

impl Event {
    pub fn summary(&self, course: &Course, variation: &Variation) -> Option<VariationSummary> {
        let flat = self.flattened(course, variation)?;
        let number_text = self.number_text(&flat);
        let controls = flat.course_controls();
        let codes: Vec<String> = controls
            .iter()
            .map(|control| {
                self.control(&control.control_id).map_or_else(|| control.control_id.raw_value().to_string(), |found| found.code.clone())
            })
            .collect();
        let legs = codes
            .iter()
            .zip(codes.iter().skip(1))
            .zip(self.leg_lengths(&flat))
            .map(|((from, to), length)| VariationLeg { from: from.clone(), to: to.clone(), length })
            .collect();
        let numbers = controls.iter().map(|control| number_text.get(&control.id).cloned()).collect();
        Some(VariationSummary {
            variation: variation.clone(),
            name: flat.name.clone(),
            code: self.variation_code(course, variation),
            control_codes: codes,
            numbers,
            legs,
            length: self.length(&flat),
            course: flat,
        })
    }

    pub fn assigned_variations(&self, course: &CourseID) -> Vec<Variation> {
        let mut seen: HashSet<&Variation> = HashSet::new();
        let team_legs = self.assignments.team_legs.iter().filter(|assignment| &assignment.course == course).map(|assignment| &assignment.variation);
        let competitors =
            self.assignments.competitors.iter().filter(|assignment| &assignment.course == course).map(|assignment| &assignment.variation);
        team_legs.chain(competitors).filter(|variation| seen.insert(variation)).cloned().collect()
    }

    pub fn output_variations(&self, course: &Course) -> Result<OutputVariations, ForkingError> {
        let enumeration = self.variations(course)?;
        if !enumeration.is_truncated {
            return Ok(OutputVariations { variations: enumeration.variations, enumeration_was_truncated: false });
        }
        Ok(OutputVariations { variations: self.assigned_variations(&course.id), enumeration_was_truncated: true })
    }
}
