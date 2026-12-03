use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt;

use unicode_normalization::UnicodeNormalization;

use crate::competition_class::CompetitionClassID;
use crate::event::{CourseID, Event};
use crate::forking::{ForkID, ForkingProblem};
use crate::relay::{Competitor, CompetitorAssignment, CompetitorID};
use crate::variations::Variation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndividualProblem {
    NotAnIndividualClass,
    NoCourse,
    UnknownCourse,
    Model(ForkingProblem),
    NoCompetitors,
}

impl IndividualProblem {
    pub fn message(&self) -> String {
        match self {
            IndividualProblem::NotAnIndividualClass => "リレーのクラスです。競技者ではなくチームで割り当てます".to_string(),
            IndividualProblem::NoCourse => "クラスにコースが決まっていません".to_string(),
            IndividualProblem::UnknownCourse => "クラスのコースがありません".to_string(),
            IndividualProblem::Model(problem) => problem.message(),
            IndividualProblem::NoCompetitors => "競技者がいません".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndividualRefusal {
    pub problems: Vec<IndividualProblem>,
}

impl fmt::Display for IndividualRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.problems)
    }
}

impl std::error::Error for IndividualRefusal {}

impl IndividualRefusal {
    fn of(problem: IndividualProblem) -> IndividualRefusal {
        IndividualRefusal { problems: vec![problem] }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndividualPlan {
    pub class_id: CompetitionClassID,
    pub course: CourseID,
    pub variations: Vec<Variation>,
    pub enumeration_was_truncated: bool,
    pub forks: Vec<ForkID>,
}

impl IndividualPlan {
    pub fn variation_for_competitor_at(&self, index: usize) -> Option<&Variation> {
        if self.variations.is_empty() {
            return None;
        }
        self.variations.get(index % self.variations.len())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndividualAssignmentProblem {
    Missing(CompetitorID),
    Duplicate(CompetitorID),
    WrongCourse(CompetitorID),
    UnknownVariation(CompetitorID),
}

impl IndividualAssignmentProblem {
    pub fn message(&self, event: &Event) -> String {
        let name = |id: &CompetitorID| event.competitor(id).map_or_else(|| id.raw_value().to_string(), |found| found.name.clone());
        match self {
            IndividualAssignmentProblem::Missing(id) => format!("{} の割り当てがありません", name(id)),
            IndividualAssignmentProblem::Duplicate(id) => format!("{} が二重に割り当てられています", name(id)),
            IndividualAssignmentProblem::WrongCourse(id) => format!("{} のコースがクラスのコースと違います", name(id)),
            IndividualAssignmentProblem::UnknownVariation(id) => format!("{} の組み合わせがコースの分岐とかみ合いません", name(id)),
        }
    }
}

fn competitor_order(a: &Competitor, b: &Competitor) -> Ordering {
    a.number
        .unwrap_or(i64::MAX)
        .cmp(&b.number.unwrap_or(i64::MAX))
        .then_with(|| a.name.nfc().cmp(b.name.nfc()))
}

impl Event {
    pub fn competitor(&self, id: &CompetitorID) -> Option<&Competitor> {
        self.competitors.iter().find(|found| &found.id == id)
    }

    pub fn competitors_of(&self, class_id: &CompetitionClassID) -> Vec<&Competitor> {
        let mut members: Vec<&Competitor> = self.competitors.iter().filter(|found| &found.class_id == class_id).collect();
        members.sort_by(|a, b| competitor_order(a, b));
        members
    }

    pub fn competitor_assignments_of(&self, class_id: &CompetitionClassID) -> Vec<&CompetitorAssignment> {
        let mut order: HashMap<&CompetitorID, usize> = HashMap::new();
        for (index, member) in self.competitors_of(class_id).into_iter().enumerate() {
            order.entry(&member.id).or_insert(index);
        }
        let mut found: Vec<&CompetitorAssignment> =
            self.assignments.competitors.iter().filter(|assignment| order.contains_key(&assignment.competitor)).collect();
        found.sort_by_key(|assignment| order[&assignment.competitor]);
        found
    }

    pub fn add_competitors(
        &mut self,
        count: usize,
        class_id: &CompetitionClassID,
        first_number: Option<i64>,
        random_bytes: &mut impl FnMut() -> [u8; 16],
    ) -> Vec<CompetitorID> {
        let start = first_number
            .or_else(|| self.competitors_of(class_id).iter().filter_map(|found| found.number).max().unwrap_or(0).checked_add(1));
        (0..count)
            .map_while(|offset| Some(start?.checked_add(i64::try_from(offset).ok()?)?))
            .map(|number| {
                let competitor = Competitor {
                    id: CompetitorID::from_random_bytes(random_bytes()),
                    number: Some(number),
                    name: format!("競技者 {number}"),
                    class_id: class_id.clone(),
                    team_id: None,
                    leg: None,
                };
                let id = competitor.id.clone();
                self.competitors.push(competitor);
                id
            })
            .collect()
    }

    pub fn remove_competitors(&mut self, class_id: &CompetitionClassID) {
        let members: HashSet<CompetitorID> = self.competitors_of(class_id).into_iter().map(|found| found.id.clone()).collect();
        self.competitors.retain(|found| !members.contains(&found.id));
        self.assignments.competitors.retain(|assignment| !members.contains(&assignment.competitor));
    }

    pub fn individual_plan(&self, class_id: &CompetitionClassID) -> Result<IndividualPlan, IndividualRefusal> {
        let class = match self.competition_class(class_id) {
            Some(found) if !found.is_relay() => found,
            _ => return Err(IndividualRefusal::of(IndividualProblem::NotAnIndividualClass)),
        };
        let Some(course_id) = &class.course_id else { return Err(IndividualRefusal::of(IndividualProblem::NoCourse)) };
        let Some(course) = self.course(course_id) else { return Err(IndividualRefusal::of(IndividualProblem::UnknownCourse)) };
        let model = self.forking_problems();
        if !model.is_empty() {
            return Err(IndividualRefusal { problems: model.into_iter().map(IndividualProblem::Model).collect() });
        }
        let enumeration = self
            .variations(course)
            .map_err(|error| IndividualRefusal::of(IndividualProblem::Model(ForkingProblem::InvalidForks(error))))?;
        Ok(IndividualPlan {
            class_id: class_id.clone(),
            course: course_id.clone(),
            variations: enumeration.variations,
            enumeration_was_truncated: enumeration.is_truncated,
            forks: self.forks_in_tree(course),
        })
    }

    pub fn build_competitor_assignments(&self, class_id: &CompetitionClassID) -> Result<Vec<CompetitorAssignment>, IndividualRefusal> {
        let plan = self.individual_plan(class_id)?;
        let members = self.competitors_of(class_id);
        if members.is_empty() {
            return Err(IndividualRefusal::of(IndividualProblem::NoCompetitors));
        }
        Ok(members
            .iter()
            .enumerate()
            .filter_map(|(index, member)| {
                plan.variation_for_competitor_at(index).map(|variation| CompetitorAssignment {
                    competitor: member.id.clone(),
                    course: plan.course.clone(),
                    variation: variation.clone(),
                })
            })
            .collect())
    }

    pub fn assign_individuals(&mut self, class_id: &CompetitionClassID) -> Result<(), IndividualRefusal> {
        let built = self.build_competitor_assignments(class_id)?;
        let members: HashSet<CompetitorID> = self.competitors_of(class_id).into_iter().map(|found| found.id.clone()).collect();
        self.assignments.competitors.retain(|assignment| !members.contains(&assignment.competitor));
        self.assignments.competitors.extend(built);
        Ok(())
    }

    pub fn check_individual_assignments(&self, class_id: &CompetitionClassID) -> Vec<IndividualAssignmentProblem> {
        let expected = self.competition_class(class_id).and_then(|found| found.course_id.as_ref());
        let mut problems = Vec::new();
        for member in self.competitors_of(class_id) {
            let mine: Vec<&CompetitorAssignment> =
                self.assignments.competitors.iter().filter(|assignment| assignment.competitor == member.id).collect();
            let Some(assignment) = mine.first() else {
                problems.push(IndividualAssignmentProblem::Missing(member.id.clone()));
                continue;
            };
            if mine.len() > 1 {
                problems.push(IndividualAssignmentProblem::Duplicate(member.id.clone()));
            }
            let course = self.course(&assignment.course).filter(|_| Some(&assignment.course) == expected);
            let Some(course) = course else {
                problems.push(IndividualAssignmentProblem::WrongCourse(member.id.clone()));
                continue;
            };
            if self.flattened(course, &assignment.variation).is_none()
                || self.canonical(&assignment.variation, course).as_ref() != Some(&assignment.variation)
            {
                problems.push(IndividualAssignmentProblem::UnknownVariation(member.id.clone()));
            }
        }
        problems
    }

    pub fn variation_counts(&self, class_id: &CompetitionClassID) -> Vec<(Variation, usize)> {
        let mut counted: Vec<(Variation, usize)> = Vec::new();
        let mut positions: HashMap<&Variation, usize> = HashMap::new();
        for assignment in self.competitor_assignments_of(class_id) {
            match positions.get(&assignment.variation) {
                Some(position) => counted[*position].1 += 1,
                None => {
                    positions.insert(&assignment.variation, counted.len());
                    counted.push((assignment.variation.clone(), 1));
                }
            }
        }
        counted
    }
}
