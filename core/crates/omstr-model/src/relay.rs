use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::competition_class::CompetitionClassID;
use crate::event::{ControlID, Course, CourseElement, CourseID, Event};
use crate::forking::{Fork, ForkCatalog, ForkID, ForkingProblem, Loop, LoopID};
use crate::primitives::EntityID;
use crate::shape_rules::ShapeRuleViolation;
use crate::variations::{PathChoices, PathWalk, Variation};

pub enum TeamTag {}
pub enum CompetitorTag {}

pub type TeamID = EntityID<TeamTag>;
pub type CompetitorID = EntityID<CompetitorTag>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelayLeg {
    #[serde(rename = "courseID", skip_serializing_if = "Option::is_none", default)]
    pub course_id: Option<CourseID>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: TeamID,
    pub number: i64,
    pub name: String,
    #[serde(rename = "classID")]
    pub class_id: CompetitionClassID,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Competitor {
    pub id: CompetitorID,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub number: Option<i64>,
    pub name: String,
    #[serde(rename = "classID")]
    pub class_id: CompetitionClassID,
    #[serde(rename = "teamID", skip_serializing_if = "Option::is_none", default)]
    pub team_id: Option<TeamID>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub leg: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TeamLegAssignment {
    pub team: TeamID,
    pub leg: i64,
    pub course: CourseID,
    pub variation: Variation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompetitorAssignment {
    pub competitor: CompetitorID,
    pub course: CourseID,
    pub variation: Variation,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assignments {
    pub team_legs: Vec<TeamLegAssignment>,
    pub competitors: Vec<CompetitorAssignment>,
}

impl Event {
    pub fn team(&self, id: &TeamID) -> Option<&Team> {
        self.teams.iter().find(|team| &team.id == id)
    }

    pub fn teams_of(&self, class_id: &CompetitionClassID) -> Vec<&Team> {
        let mut teams: Vec<&Team> = self.teams.iter().filter(|team| &team.class_id == class_id).collect();
        teams.sort_by_key(|team| team.number);
        teams
    }

    pub fn team_leg_assignments_of(&self, class_id: &CompetitionClassID) -> Vec<&TeamLegAssignment> {
        let members: HashSet<&TeamID> = self.teams_of(class_id).into_iter().map(|team| &team.id).collect();
        let mut assignments: Vec<&TeamLegAssignment> =
            self.assignments.team_legs.iter().filter(|assignment| members.contains(&assignment.team)).collect();
        assignments.sort_by_key(|assignment| (self.team(&assignment.team).map_or(0, |team| team.number), assignment.leg));
        assignments
    }
}

impl Event {
    pub fn add_teams(
        &mut self,
        count: usize,
        class_id: &CompetitionClassID,
        first_number: i64,
        random_bytes: &mut impl FnMut() -> [u8; 16],
    ) -> Vec<TeamID> {
        (0..count)
            .map_while(|offset| i64::try_from(offset).ok().and_then(|offset| first_number.checked_add(offset)))
            .map(|number| {
                let team = Team {
                    id: TeamID::from_random_bytes(random_bytes()),
                    number,
                    name: format!("チーム {number}"),
                    class_id: class_id.clone(),
                };
                let id = team.id.clone();
                self.teams.push(team);
                id
            })
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkDivision {
    pub fork: ForkID,
    pub runners: usize,
    pub branches: usize,
}

impl ForkDivision {
    pub fn is_divisible(&self) -> bool {
        self.branches != 0 && self.runners.is_multiple_of(self.branches)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelayProblem {
    NotARelayClass,
    LegWithoutCourse { leg: i64 },
    UnknownCourse { leg: i64 },
    Model(ForkingProblem),
    Shape(ShapeRuleViolation),
    Indivisible(ForkDivision),
    Undetermined { fork: ForkID, outer: ForkID },
    NoTeams,
}

impl RelayProblem {
    pub fn message(&self, event: &Event) -> String {
        match self {
            RelayProblem::NotARelayClass => "このクラスには走順ごとのコースがありません".to_string(),
            RelayProblem::LegWithoutCourse { leg } => format!("第 {leg} 走のコースが決まっていません"),
            RelayProblem::UnknownCourse { leg } => format!("第 {leg} 走のコースがありません"),
            RelayProblem::Model(problem) => problem.message(),
            RelayProblem::Shape(violation) => violation.message(event),
            RelayProblem::Indivisible(division) => format!(
                "分岐 {} は 1 チームで {} 人が通り、枝が {} 本なので割り切れません",
                event.fork_label(&division.fork),
                division.runners,
                division.branches
            ),
            RelayProblem::Undetermined { fork, outer } => format!(
                "分岐 {} は、外側の分岐 {} が割り切れないため決まらない",
                event.fork_label(fork),
                event.fork_label(outer)
            ),
            RelayProblem::NoTeams => "チームがありません".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayRefusal {
    pub problems: Vec<RelayProblem>,
}

impl fmt::Display for RelayRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.problems)
    }
}

impl std::error::Error for RelayRefusal {}

impl RelayRefusal {
    fn of(problems: Vec<RelayProblem>) -> RelayRefusal {
        RelayRefusal { problems }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayPlan {
    pub class_id: CompetitionClassID,
    pub leg_courses: Vec<CourseID>,
    pub divisions: Vec<ForkDivision>,
    pub loop_branch_counts: BTreeMap<LoopID, usize>,
}

impl RelayPlan {
    pub fn period(&self) -> usize {
        self.divisions
            .iter()
            .map(|division| division.branches)
            .chain(self.loop_branch_counts.values().copied())
            .filter(|size| *size >= 2)
            .fold(1, least_common_multiple)
    }
}

fn least_common_multiple(a: usize, b: usize) -> usize {
    fn greatest_common_divisor(x: usize, y: usize) -> usize {
        if y == 0 {
            x
        } else {
            greatest_common_divisor(y, x % y)
        }
    }
    (a / greatest_common_divisor(a, b)).saturating_mul(b)
}

impl Event {
    pub fn relay_leg_courses(&self, class_id: &CompetitionClassID) -> Result<Vec<&Course>, RelayRefusal> {
        let legs = match self.competition_class(class_id).and_then(|found| found.relay_legs.as_ref()) {
            Some(legs) if !legs.is_empty() => legs,
            _ => return Err(RelayRefusal::of(vec![RelayProblem::NotARelayClass])),
        };
        let mut problems = Vec::new();
        let mut found = Vec::new();
        for (index, leg) in legs.iter().enumerate() {
            let number = index as i64 + 1;
            let Some(id) = &leg.course_id else {
                problems.push(RelayProblem::LegWithoutCourse { leg: number });
                continue;
            };
            let Some(course) = self.course(id) else {
                problems.push(RelayProblem::UnknownCourse { leg: number });
                continue;
            };
            found.push(course);
        }
        if !problems.is_empty() {
            return Err(RelayRefusal::of(problems));
        }
        Ok(found)
    }

    pub fn relay_plan(&self, class_id: &CompetitionClassID) -> Result<RelayPlan, RelayRefusal> {
        let leg_courses = self.relay_leg_courses(class_id)?;
        let model = self.forking_problems();
        if !model.is_empty() {
            return Err(RelayRefusal::of(model.into_iter().map(RelayProblem::Model).collect()));
        }
        let leg_ids: Vec<CourseID> = leg_courses.iter().map(|course| course.id.clone()).collect();
        let shape = self.shape_violations(&leg_ids);
        if !shape.is_empty() {
            return Err(RelayRefusal::of(shape.into_iter().map(RelayProblem::Shape).collect()));
        }
        let catalog = self
            .fork_catalog()
            .map_err(|error| RelayRefusal::of(vec![RelayProblem::Model(ForkingProblem::InvalidForks(error))]))?;

        let mut tally = RunnerTally::default();
        for course in &leg_courses {
            tally.contribute(&course.elements, 1);
        }

        let mut divisions = Vec::new();
        let mut problems = Vec::new();
        let mut blocked_by: HashMap<ForkID, ForkID> = HashMap::new();
        for id in catalog.outer_first() {
            if let Some(outer) = blocked_by.get(id).cloned() {
                problems.push(RelayProblem::Undetermined { fork: id.clone(), outer: outer.clone() });
                for inner in catalog.contained(id) {
                    blocked_by.entry(inner).or_insert_with(|| outer.clone());
                }
                continue;
            }
            let Some(runners) = tally.runners.get(id).copied().filter(|runners| *runners > 0) else { continue };
            let Some(fork) = catalog.get(id) else { continue };
            let division = ForkDivision { fork: id.clone(), runners, branches: fork.branches.len() };
            if !division.is_divisible() {
                problems.push(RelayProblem::Indivisible(division));
                for inner in catalog.contained(id) {
                    blocked_by.entry(inner).or_insert_with(|| id.clone());
                }
                continue;
            }
            let share = runners / division.branches;
            divisions.push(division);
            for branch in &fork.branches {
                tally.contribute(&branch.elements, share);
            }
        }
        if !problems.is_empty() {
            return Err(RelayRefusal::of(problems));
        }
        Ok(RelayPlan { class_id: class_id.clone(), leg_courses: leg_ids, divisions, loop_branch_counts: tally.loops })
    }

    pub fn build_relay_assignments(&self, class_id: &CompetitionClassID) -> Result<Vec<TeamLegAssignment>, RelayRefusal> {
        let plan = self.relay_plan(class_id)?;
        let members = self.teams_of(class_id);
        if members.is_empty() {
            return Err(RelayRefusal::of(vec![RelayProblem::NoTeams]));
        }
        let catalog = self
            .fork_catalog()
            .map_err(|error| RelayRefusal::of(vec![RelayProblem::Model(ForkingProblem::InvalidForks(error))]))?;
        let leg_courses: Vec<&Course> = plan.leg_courses.iter().filter_map(|id| self.course(id)).collect();
        Ok(members
            .iter()
            .enumerate()
            .flat_map(|(index, team)| {
                RelayRotation::variations(&leg_courses, &catalog, index).into_iter().zip(&leg_courses).enumerate().map(
                    |(leg, (variation, course))| TeamLegAssignment {
                        team: team.id.clone(),
                        leg: leg as i64 + 1,
                        course: course.id.clone(),
                        variation,
                    },
                )
            })
            .collect())
    }

    pub fn assign_relay(&mut self, class_id: &CompetitionClassID) -> Result<(), RelayRefusal> {
        let built = self.build_relay_assignments(class_id)?;
        let members: HashSet<TeamID> = self.teams_of(class_id).into_iter().map(|team| team.id.clone()).collect();
        self.assignments.team_legs.retain(|assignment| !members.contains(&assignment.team));
        self.assignments.team_legs.extend(built);
        Ok(())
    }
}

#[derive(Default)]
struct RunnerTally {
    runners: HashMap<ForkID, usize>,
    loops: BTreeMap<LoopID, usize>,
}

impl RunnerTally {
    fn contribute(&mut self, elements: &[CourseElement], count: usize) {
        for element in elements {
            match element {
                CourseElement::Control(_) => continue,
                CourseElement::Fork(id) => *self.runners.entry(id.clone()).or_insert(0) += count,
                CourseElement::Loop(found) => {
                    self.loops.insert(found.id.clone(), found.branches.len());
                    for branch in &found.branches {
                        self.contribute(&branch.elements, count);
                    }
                }
            }
        }
    }
}

pub enum RelayRotation {}

impl RelayRotation {
    pub fn branch_index(rank: usize, team_index: usize, branches: usize) -> Option<usize> {
        (branches != 0).then(|| (rank + team_index) % branches)
    }

    pub fn loop_order<T: Clone>(rank: usize, team_index: usize, branches: &[T]) -> Vec<T> {
        if branches.is_empty() {
            return Vec::new();
        }
        let start = (rank + team_index) % branches.len();
        branches[start..].iter().chain(&branches[..start]).cloned().collect()
    }

    pub fn variations(leg_courses: &[&Course], catalog: &ForkCatalog, team_index: usize) -> Vec<Variation> {
        let mut ranks = RotationRanks { team_index, forks: HashMap::new(), loops: HashMap::new() };
        leg_courses
            .iter()
            .map(|course| {
                let mut walk = PathWalk::new(catalog);
                walk.walk(&course.elements, &[], &mut ranks);
                walk.variation()
            })
            .collect()
    }
}

struct RotationRanks {
    team_index: usize,
    forks: HashMap<ForkID, usize>,
    loops: HashMap<LoopID, usize>,
}

impl PathChoices for RotationRanks {
    fn branch(&mut self, fork: &Fork) -> Option<crate::forking::BranchID> {
        let rank = self.forks.entry(fork.id.clone()).or_insert(0);
        let current = *rank;
        *rank += 1;
        let index = RelayRotation::branch_index(current, self.team_index, fork.branches.len())?;
        Some(fork.branches[index].id.clone())
    }

    fn order(&mut self, found: &Loop) -> Option<Vec<crate::forking::BranchID>> {
        let rank = self.loops.entry(found.id.clone()).or_insert(0);
        let current = *rank;
        *rank += 1;
        let ids: Vec<_> = found.branches.iter().map(|branch| branch.id.clone()).collect();
        Some(RelayRotation::loop_order(current, self.team_index, &ids))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DirectedLeg {
    pub from: ControlID,
    pub to: ControlID,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FairnessProblem {
    MissingLeg { team: TeamID, leg: i64 },
    DuplicateLeg { team: TeamID, leg: i64 },
    WrongCourse { team: TeamID, leg: i64 },
    UnknownVariation { team: TeamID, leg: i64 },
    DifferentLegs { team: TeamID, reference: TeamID },
}

impl FairnessProblem {
    pub fn message(&self, event: &Event) -> String {
        let name = |id: &TeamID| event.team(id).map_or_else(|| id.raw_value().to_string(), |team| team.name.clone());
        match self {
            FairnessProblem::MissingLeg { team, leg } => format!("{} の第 {leg} 走の割り当てがありません", name(team)),
            FairnessProblem::DuplicateLeg { team, leg } => format!("{} の第 {leg} 走が二重に割り当てられています", name(team)),
            FairnessProblem::WrongCourse { team, leg } => format!("{} の第 {leg} 走のコースがクラスの走順と違います", name(team)),
            FairnessProblem::UnknownVariation { team, leg } => {
                format!("{} の第 {leg} 走の組み合わせがコースの分岐とかみ合いません", name(team))
            }
            FairnessProblem::DifferentLegs { team, reference } => {
                format!("{} の区間の集まりが {} と違います", name(team), name(reference))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FairnessReport {
    pub problems: Vec<FairnessProblem>,
    pub leg_counts: BTreeMap<TeamID, BTreeMap<DirectedLeg, usize>>,
}

impl FairnessReport {
    pub fn is_fair(&self) -> bool {
        self.problems.is_empty()
    }
}

impl Event {
    pub fn check_relay_fairness(&self, class_id: &CompetitionClassID, given: &[TeamLegAssignment]) -> FairnessReport {
        let legs = self.competition_class(class_id).and_then(|found| found.relay_legs.clone()).unwrap_or_default();
        let mut problems = Vec::new();
        let mut counts: BTreeMap<TeamID, BTreeMap<DirectedLeg, usize>> = BTreeMap::new();
        let members = self.teams_of(class_id);
        for team in &members {
            let mut tally: BTreeMap<DirectedLeg, usize> = BTreeMap::new();
            let mine: Vec<&TeamLegAssignment> = given.iter().filter(|assignment| assignment.team == team.id).collect();
            for (index, expected) in legs.iter().enumerate() {
                let leg = index as i64 + 1;
                let matching: Vec<&&TeamLegAssignment> = mine.iter().filter(|assignment| assignment.leg == leg).collect();
                let Some(assignment) = matching.first() else {
                    problems.push(FairnessProblem::MissingLeg { team: team.id.clone(), leg });
                    continue;
                };
                if matching.len() > 1 {
                    problems.push(FairnessProblem::DuplicateLeg { team: team.id.clone(), leg });
                }
                let course = self.course(&assignment.course).filter(|_| Some(&assignment.course) == expected.course_id.as_ref());
                let Some(course) = course else {
                    problems.push(FairnessProblem::WrongCourse { team: team.id.clone(), leg });
                    continue;
                };
                let flat = self
                    .flattened(course, &assignment.variation)
                    .filter(|_| self.canonical(&assignment.variation, course).as_ref() == Some(&assignment.variation));
                let Some(flat) = flat else {
                    problems.push(FairnessProblem::UnknownVariation { team: team.id.clone(), leg });
                    continue;
                };
                let sequence: Vec<&ControlID> = flat.course_controls().iter().map(|control| &control.control_id).collect();
                for (from, to) in sequence.iter().zip(sequence.iter().skip(1)) {
                    *tally.entry(DirectedLeg { from: (*from).clone(), to: (*to).clone() }).or_insert(0) += 1;
                }
            }
            for extra in mine.iter().filter(|extra| extra.leg < 1 || extra.leg > legs.len() as i64) {
                problems.push(FairnessProblem::WrongCourse { team: team.id.clone(), leg: extra.leg });
            }
            counts.insert(team.id.clone(), tally);
        }
        if let Some(reference) = members.first() {
            if let Some(expected) = counts.get(&reference.id) {
                for team in members.iter().skip(1) {
                    if counts.get(&team.id) != Some(expected) {
                        problems.push(FairnessProblem::DifferentLegs { team: team.id.clone(), reference: reference.id.clone() });
                    }
                }
            }
        }
        FairnessReport { problems, leg_counts: counts }
    }

    pub fn canonical(&self, variation: &Variation, course: &Course) -> Option<Variation> {
        let catalog = self.fork_catalog().ok()?;
        let mut walk = PathWalk::new(&catalog);
        let mut choices = crate::variations::Choosing(
            |fork: &Fork| variation.branch_of(&fork.id).cloned(),
            |found: &Loop| variation.order_of(&found.id).map(<[_]>::to_vec),
        );
        walk.walk(&course.elements, &[], &mut choices).then(|| walk.variation())
    }
}
