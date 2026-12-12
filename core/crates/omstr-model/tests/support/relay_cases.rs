#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::collections::BTreeSet;
use std::path::PathBuf;

use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::forking::{ForkingError, ForkingProblem};
use omstr_model::project_format::ProjectFormat;
use omstr_model::relay::{FairnessProblem, FairnessReport, RelayProblem, RelayRotation, TeamLegAssignment};
use omstr_model::shape_rules::{Boundary, ForkNeighbours, ShapeRuleViolation};
use serde_json::{json, Map, Value};

pub struct RelayCase {
    pub seed: u64,
    pub event: Event,
    pub class_id: CompetitionClassID,
    pub big_course: Option<CourseID>,
    pub traits: BTreeSet<String>,
    pub round_trips: bool,
    pub golden: Value,
}

pub struct RelayCases {
    pub limit: usize,
    pub cases: Vec<RelayCase>,
}

pub fn relay_cases_path() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/forking/relay-cases.json")
}

pub fn relay_cases() -> RelayCases {
    let path = relay_cases_path();
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let file: Value = serde_json::from_slice(&bytes).expect("valid JSON");
    let limit = file["limit"].as_u64().expect("a limit") as usize;
    let cases = file["cases"]
        .as_array()
        .expect("an array of cases")
        .iter()
        .map(|golden| {
            let seed = golden["seed"].as_u64().expect("a seed");
            let event_bytes = serde_json::to_vec(&golden["event"]).expect("serializable JSON");
            let event = ProjectFormat::decode(&event_bytes).unwrap_or_else(|error| panic!("seed {seed}: {error:?}"));
            RelayCase {
                seed,
                event,
                class_id: CompetitionClassID::new(golden["classID"].as_str().expect("a class id")),
                big_course: golden["bigCourse"].as_str().map(CourseID::new),
                traits: golden["traits"].as_array().expect("traits").iter().map(|trait_name| trait_name.as_str().expect("a trait").to_string()).collect(),
                round_trips: golden["roundTrips"].as_bool().expect("roundTrips"),
                golden: golden.clone(),
            }
        })
        .collect();
    RelayCases { limit, cases }
}

impl RelayCase {
    pub fn leg_courses(&self) -> Vec<&Course> {
        self.event
            .competition_class(&self.class_id)
            .and_then(|found| found.relay_legs.as_ref())
            .map(|legs| legs.iter().filter_map(|leg| leg.course_id.as_ref().and_then(|id| self.event.course(id))).collect())
            .unwrap_or_default()
    }

    pub fn naive_rotation(&self) -> Vec<TeamLegAssignment> {
        let catalog = self.event.fork_catalog().expect("valid forks");
        let legs = self.leg_courses();
        self.event
            .teams_of(&self.class_id)
            .iter()
            .enumerate()
            .flat_map(|(index, team)| {
                RelayRotation::variations(&legs, &catalog, index)
                    .into_iter()
                    .enumerate()
                    .map(|(leg, variation)| TeamLegAssignment { team: team.id.clone(), leg: leg as i64 + 1, course: legs[leg].id.clone(), variation })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    pub fn context(&self) -> String {
        format!("seed {}", self.seed)
    }
}

pub fn course_records(event: &Event) -> Value {
    Value::Array(event.courses.iter().map(|course| course_record(event, course)).collect())
}

fn course_record(event: &Event, course: &Course) -> Value {
    match event.variations(course) {
        Ok(enumeration) => json!({
            "course": course.id.raw_value(),
            "count": enumeration.variations.len(),
            "isTruncated": enumeration.is_truncated,
            "codes": enumeration.variations.iter().map(|variation| event.variation_code(course, variation)).collect::<Vec<_>>(),
        }),
        Err(error) => json!({"course": course.id.raw_value(), "error": forking_error(&error)}),
    }
}

pub fn outcomes(case: &RelayCase) -> Map<String, Value> {
    let event = &case.event;
    let leg_ids: Vec<CourseID> = case.leg_courses().iter().map(|course| course.id.clone()).collect();
    let mut fields = Map::new();
    fields.insert("forkingProblems".into(), event.forking_problems().iter().map(forking_problem).collect());
    fields.insert("shapeViolations".into(), event.shape_violations(&leg_ids).iter().map(|violation| shape_violation(violation, event)).collect());
    let plan = match event.relay_plan(&case.class_id) {
        Ok(plan) => json!({"plan": {
            "legCourses": plan.leg_courses.iter().map(|id| id.raw_value()).collect::<Vec<_>>(),
            "divisions": plan.divisions.iter().map(|division| json!({"fork": division.fork.raw_value(), "runners": division.runners, "branches": division.branches})).collect::<Vec<_>>(),
            "loopBranchCounts": plan.loop_branch_counts.iter().map(|(id, count)| json!({"loop": id.raw_value(), "count": count})).collect::<Vec<_>>(),
            "period": plan.period(),
        }}),
        Err(refusal) => json!({"refused": refusal.problems.iter().map(|problem| relay_problem(problem, event)).collect::<Vec<_>>()}),
    };
    fields.insert("relayPlan".into(), plan);
    match event.build_relay_assignments(&case.class_id) {
        Ok(built) => {
            fields.insert("assignments".into(), json!({"built": serde_json::to_value(&built).expect("encodable assignments")}));
            fields.insert("fairness".into(), fairness(&event.check_relay_fairness(&case.class_id, &built), event));
        }
        Err(refusal) => {
            fields.insert("assignments".into(), json!({"refused": refusal.problems.iter().map(|problem| relay_problem(problem, event)).collect::<Vec<_>>()}));
            fields.insert("fairness".into(), Value::Null);
        }
    }
    let naive = if event.forking_problems().is_empty() {
        fairness(&event.check_relay_fairness(&case.class_id, &case.naive_rotation()), event)
    } else {
        Value::Null
    };
    fields.insert("naiveFairness".into(), naive);
    fields
}

fn forking_error(error: &ForkingError) -> Value {
    let (kind, fork) = match error {
        ForkingError::UnknownFork(id) => ("unknownFork", id),
        ForkingError::ContainsItself(id) => ("containsItself", id),
        ForkingError::StillReferenced(id) => ("stillReferenced", id),
    };
    json!({"kind": kind, "fork": fork.raw_value(), "message": error.message()})
}

fn forking_problem(problem: &ForkingProblem) -> Value {
    let mut fields = match problem {
        ForkingProblem::InvalidForks(error) => json!({"kind": "invalidForks", "error": forking_error(error)}),
        ForkingProblem::UnknownFork { course, fork } => json!({"kind": "unknownFork", "course": course.raw_value(), "fork": fork.raw_value()}),
        ForkingProblem::TooDeep { course, depth, limit } => json!({"kind": "tooDeep", "course": course.raw_value(), "depth": depth, "limit": limit}),
        ForkingProblem::ForkWithoutBranches(fork) => json!({"kind": "forkWithoutBranches", "fork": fork.raw_value()}),
        ForkingProblem::LoopWithoutBranches(id) => json!({"kind": "loopWithoutBranches", "loop": id.raw_value()}),
        ForkingProblem::EmptyLoopBranch(id) => json!({"kind": "emptyLoopBranch", "loop": id.raw_value()}),
    };
    fields["message"] = json!(problem.message());
    fields
}

fn boundary(found: &Boundary) -> Value {
    match found {
        Boundary::None => Value::Null,
        Boundary::Control(id) => json!(id.raw_value()),
    }
}

fn neighbours(found: &ForkNeighbours) -> Value {
    json!({
        "predecessors": found.predecessors.iter().map(boundary).collect::<Vec<_>>(),
        "successors": found.successors.iter().map(boundary).collect::<Vec<_>>(),
    })
}

fn shape_violation(violation: &ShapeRuleViolation, event: &Event) -> Value {
    let mut fields = match violation {
        ShapeRuleViolation::AmbiguousNeighbours { course, fork, neighbours: found } => {
            json!({"kind": "ambiguousNeighbours", "course": course.raw_value(), "fork": fork.raw_value(), "neighbours": neighbours(found)})
        }
        ShapeRuleViolation::InconsistentNeighbours { fork, occurrences } => json!({
            "kind": "inconsistentNeighbours",
            "fork": fork.raw_value(),
            "occurrences": occurrences.iter().map(neighbours).collect::<Vec<_>>(),
        }),
        ShapeRuleViolation::RepeatedOnPath { course, fork, times } => {
            json!({"kind": "repeatedOnPath", "course": course.raw_value(), "fork": fork.raw_value(), "times": times})
        }
    };
    fields["message"] = json!(violation.message(event));
    fields
}

fn relay_problem(problem: &RelayProblem, event: &Event) -> Value {
    let mut fields = match problem {
        RelayProblem::NotARelayClass => json!({"kind": "notARelayClass"}),
        RelayProblem::LegWithoutCourse { leg } => json!({"kind": "legWithoutCourse", "leg": leg}),
        RelayProblem::UnknownCourse { leg } => json!({"kind": "unknownCourse", "leg": leg}),
        RelayProblem::Model(inner) => json!({"kind": "model", "problem": forking_problem(inner)}),
        RelayProblem::Shape(violation) => json!({"kind": "shape", "violation": shape_violation(violation, event)}),
        RelayProblem::Indivisible(found) => {
            json!({"kind": "indivisible", "fork": found.fork.raw_value(), "runners": found.runners, "branches": found.branches})
        }
        RelayProblem::Undetermined { fork, outer } => json!({"kind": "undetermined", "fork": fork.raw_value(), "outer": outer.raw_value()}),
        RelayProblem::NoTeams => json!({"kind": "noTeams"}),
    };
    fields["message"] = json!(problem.message(event));
    fields
}

fn fairness_problem(problem: &FairnessProblem, event: &Event) -> Value {
    let mut fields = match problem {
        FairnessProblem::MissingLeg { team, leg } => json!({"kind": "missingLeg", "team": team.raw_value(), "leg": leg}),
        FairnessProblem::DuplicateLeg { team, leg } => json!({"kind": "duplicateLeg", "team": team.raw_value(), "leg": leg}),
        FairnessProblem::WrongCourse { team, leg } => json!({"kind": "wrongCourse", "team": team.raw_value(), "leg": leg}),
        FairnessProblem::UnknownVariation { team, leg } => json!({"kind": "unknownVariation", "team": team.raw_value(), "leg": leg}),
        FairnessProblem::DifferentLegs { team, reference } => {
            json!({"kind": "differentLegs", "team": team.raw_value(), "reference": reference.raw_value()})
        }
    };
    fields["message"] = json!(problem.message(event));
    fields
}

fn fairness(report: &FairnessReport, event: &Event) -> Value {
    json!({
        "problems": report.problems.iter().map(|problem| fairness_problem(problem, event)).collect::<Vec<_>>(),
        "legCounts": report.leg_counts.iter().map(|(team, legs)| json!({
            "team": team.raw_value(),
            "legs": legs.iter().map(|(leg, count)| json!({"from": leg.from.raw_value(), "to": leg.to.raw_value(), "count": count})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}
