use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;

use crate::event::{ControlID, CourseElement, CourseID, Event};
use crate::forking::{ForkCatalog, ForkID};
use crate::variations::BranchLetters;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Boundary {
    None,
    Control(ControlID),
}

impl fmt::Display for Boundary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Boundary::None => f.write_str("なし"),
            Boundary::Control(id) => f.write_str(id.raw_value()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ForkNeighbours {
    pub predecessors: BTreeSet<Boundary>,
    pub successors: BTreeSet<Boundary>,
}

impl ForkNeighbours {
    pub fn new(predecessors: BTreeSet<Boundary>, successors: BTreeSet<Boundary>) -> Self {
        ForkNeighbours { predecessors, successors }
    }

    pub fn is_unique(&self) -> bool {
        self.predecessors.len() == 1 && self.successors.len() == 1
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShapeRuleViolation {
    AmbiguousNeighbours { course: CourseID, fork: ForkID, neighbours: ForkNeighbours },
    InconsistentNeighbours { fork: ForkID, occurrences: Vec<ForkNeighbours> },
    RepeatedOnPath { course: CourseID, fork: ForkID, times: usize },
}

impl ShapeRuleViolation {
    pub fn fork(&self) -> &ForkID {
        match self {
            ShapeRuleViolation::AmbiguousNeighbours { fork, .. }
            | ShapeRuleViolation::InconsistentNeighbours { fork, .. }
            | ShapeRuleViolation::RepeatedOnPath { fork, .. } => fork,
        }
    }

    pub fn message(&self, event: &Event) -> String {
        let names = |boundaries: &BTreeSet<Boundary>| {
            boundaries
                .iter()
                .map(|boundary| match boundary {
                    Boundary::None => "なし".to_string(),
                    Boundary::Control(id) => event.control(id).map_or_else(|| id.raw_value().to_string(), |control| control.code.clone()),
                })
                .collect::<Vec<_>>()
                .join("・")
        };
        let course_name = |id: &CourseID| event.course(id).map_or_else(|| id.raw_value().to_string(), |course| course.name.clone());
        match self {
            ShapeRuleViolation::AmbiguousNeighbours { course, fork, neighbours } => format!(
                "コース {} の分岐 {} は、直前（{}）か直後（{}）のコントロールが一つに決まりません",
                course_name(course),
                event.fork_label(fork),
                names(&neighbours.predecessors),
                names(&neighbours.successors)
            ),
            ShapeRuleViolation::InconsistentNeighbours { fork, occurrences } => {
                let listed = occurrences
                    .iter()
                    .map(|found| format!("直前 {}／直後 {}", names(&found.predecessors), names(&found.successors)))
                    .collect::<Vec<_>>()
                    .join("、");
                format!("分岐 {} は現れる場所によって直前・直後のコントロールが違います（{}）", event.fork_label(fork), listed)
            }
            ShapeRuleViolation::RepeatedOnPath { course, fork, times } => format!(
                "コース {} では、一人の走者が分岐 {} を {} 回通ります",
                course_name(course),
                event.fork_label(fork),
                times
            ),
        }
    }
}

impl Event {
    pub fn fork_label(&self, id: &ForkID) -> String {
        let Some(fork) = self.fork(id) else { return id.raw_value().to_string() };
        let letters = BranchLetters::new(self).letters;
        let label = fork.branches.iter().filter_map(|branch| letters.get(&branch.id).cloned()).collect::<Vec<_>>().join("/");
        if label.is_empty() {
            id.raw_value().to_string()
        } else {
            label
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ends {
    first: BTreeSet<Boundary>,
    last: BTreeSet<Boundary>,
    nullable: bool,
}

impl Ends {
    fn empty() -> Ends {
        Ends { first: BTreeSet::new(), last: BTreeSet::new(), nullable: true }
    }

    fn at(boundary: Boundary) -> Ends {
        Ends { first: BTreeSet::from([boundary.clone()]), last: BTreeSet::from([boundary]), nullable: false }
    }

    fn then(self, next: Ends) -> Ends {
        Ends {
            first: if self.nullable { self.first.union(&next.first).cloned().collect() } else { self.first },
            last: if next.nullable { self.last.union(&next.last).cloned().collect() } else { next.last },
            nullable: self.nullable && next.nullable,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct ContextKey {
    fork: ForkID,
    neighbours: ForkNeighbours,
}

struct ShapeAnalyzer<'a> {
    catalog: &'a ForkCatalog,
    fork_ends: HashMap<ForkID, Ends>,
    visited: HashSet<ContextKey>,
    occurrences: HashMap<ForkID, Vec<(CourseID, ForkNeighbours)>>,
    repeat_counts: HashMap<ForkID, HashMap<ForkID, usize>>,
}

impl<'a> ShapeAnalyzer<'a> {
    fn new(catalog: &'a ForkCatalog) -> Self {
        ShapeAnalyzer {
            catalog,
            fork_ends: HashMap::new(),
            visited: HashSet::new(),
            occurrences: HashMap::new(),
            repeat_counts: HashMap::new(),
        }
    }

    fn ends_of_element(&mut self, element: &CourseElement) -> Ends {
        match element {
            CourseElement::Control(control) => Ends::at(Boundary::Control(control.control_id.clone())),
            CourseElement::Loop(found) => Ends::at(Boundary::Control(found.center.control_id.clone())),
            CourseElement::Fork(id) => {
                if let Some(known) = self.fork_ends.get(id) {
                    return known.clone();
                }
                let catalog = self.catalog;
                let branches = catalog.get(id).map(|fork| fork.branches.as_slice()).unwrap_or_default();
                let mut result = Ends { first: BTreeSet::new(), last: BTreeSet::new(), nullable: branches.is_empty() };
                for branch in branches {
                    let inner = self.ends_of(&branch.elements);
                    result.first.extend(inner.first);
                    result.last.extend(inner.last);
                    result.nullable = result.nullable || inner.nullable;
                }
                self.fork_ends.insert(id.clone(), result.clone());
                result
            }
        }
    }

    fn ends_of(&mut self, elements: &[CourseElement]) -> Ends {
        elements.iter().fold(Ends::empty(), |partial, element| {
            let next = self.ends_of_element(element);
            partial.then(next)
        })
    }

    fn walk(&mut self, elements: &[CourseElement], course: &CourseID, before: &BTreeSet<Boundary>, after: &BTreeSet<Boundary>) {
        let each: Vec<Ends> = elements.iter().map(|element| self.ends_of_element(element)).collect();
        let mut predecessors = vec![BTreeSet::new(); elements.len()];
        let mut running = before.clone();
        for index in 0..elements.len() {
            predecessors[index] = running.clone();
            running = if each[index].nullable { running.union(&each[index].last).cloned().collect() } else { each[index].last.clone() };
        }
        let mut successors = vec![BTreeSet::new(); elements.len()];
        running = after.clone();
        for index in (0..elements.len()).rev() {
            successors[index] = running.clone();
            running = if each[index].nullable { running.union(&each[index].first).cloned().collect() } else { each[index].first.clone() };
        }
        for (index, element) in elements.iter().enumerate() {
            match element {
                CourseElement::Control(_) => continue,
                CourseElement::Loop(found) => {
                    let center = BTreeSet::from([Boundary::Control(found.center.control_id.clone())]);
                    for branch in &found.branches {
                        self.walk(&branch.elements, course, &center, &center);
                    }
                }
                CourseElement::Fork(id) => {
                    let neighbours = ForkNeighbours::new(predecessors[index].clone(), successors[index].clone());
                    if !self.visited.insert(ContextKey { fork: id.clone(), neighbours: neighbours.clone() }) {
                        continue;
                    }
                    self.occurrences.entry(id.clone()).or_default().push((course.clone(), neighbours.clone()));
                    let catalog = self.catalog;
                    for branch in catalog.get(id).map(|fork| fork.branches.as_slice()).unwrap_or_default() {
                        self.walk(&branch.elements, course, &neighbours.predecessors, &neighbours.successors);
                    }
                }
            }
        }
    }

    fn max_counts(&mut self, elements: &[CourseElement]) -> HashMap<ForkID, usize> {
        let mut total: HashMap<ForkID, usize> = HashMap::new();
        for element in elements {
            let counts = match element {
                CourseElement::Control(_) => continue,
                CourseElement::Loop(found) => {
                    let mut sum: HashMap<ForkID, usize> = HashMap::new();
                    for branch in &found.branches {
                        for (fork, count) in self.max_counts(&branch.elements) {
                            *sum.entry(fork).or_insert(0) += count;
                        }
                    }
                    sum
                }
                CourseElement::Fork(id) => match self.repeat_counts.get(id) {
                    Some(known) => known.clone(),
                    None => {
                        let mut widest: HashMap<ForkID, usize> = HashMap::new();
                        let catalog = self.catalog;
                        for branch in catalog.get(id).map(|fork| fork.branches.as_slice()).unwrap_or_default() {
                            for (fork, count) in self.max_counts(&branch.elements) {
                                let entry = widest.entry(fork).or_insert(count);
                                *entry = (*entry).max(count);
                            }
                        }
                        *widest.entry(id.clone()).or_insert(0) += 1;
                        self.repeat_counts.insert(id.clone(), widest.clone());
                        widest
                    }
                },
            };
            for (fork, count) in counts {
                *total.entry(fork).or_insert(0) += count;
            }
        }
        total
    }
}

impl Event {
    pub fn shape_violations(&self, course_ids: &[CourseID]) -> Vec<ShapeRuleViolation> {
        let Ok(catalog) = self.fork_catalog() else { return Vec::new() };
        let mut analyzer = ShapeAnalyzer::new(&catalog);
        let mut violations = Vec::new();
        let mut seen_courses: HashSet<&CourseID> = HashSet::new();
        let leg_courses: Vec<_> =
            course_ids.iter().filter(|id| seen_courses.insert(id)).filter_map(|id| self.course(id)).collect();
        for course in &leg_courses {
            let mut counts: Vec<(ForkID, usize)> = analyzer.max_counts(&course.elements).into_iter().collect();
            counts.sort_by(|a, b| a.0.cmp(&b.0));
            for (fork, times) in counts.into_iter().filter(|(_, times)| *times > 1) {
                violations.push(ShapeRuleViolation::RepeatedOnPath { course: course.id.clone(), fork, times });
            }
        }
        let edge = BTreeSet::from([Boundary::None]);
        for course in &leg_courses {
            analyzer.walk(&course.elements, &course.id, &edge, &edge);
        }
        for fork in catalog.outer_first() {
            let Some(found) = analyzer.occurrences.get(fork) else { continue };
            if let Some((course, neighbours)) = found.iter().find(|(_, neighbours)| !neighbours.is_unique()) {
                violations.push(ShapeRuleViolation::AmbiguousNeighbours {
                    course: course.clone(),
                    fork: fork.clone(),
                    neighbours: neighbours.clone(),
                });
            }
            let mut distinct: Vec<ForkNeighbours> = Vec::new();
            for (_, neighbours) in found {
                if !distinct.contains(neighbours) {
                    distinct.push(neighbours.clone());
                }
            }
            if distinct.len() > 1 {
                violations.push(ShapeRuleViolation::InconsistentNeighbours { fork: fork.clone(), occurrences: distinct });
            }
        }
        violations
    }
}
