#[path = "support/fork_fixture.rs"]
mod fork_fixture;

use std::collections::{BTreeMap, HashSet};

use fork_fixture::counting_random;
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, Loop, LoopID};
use omstr_model::individual::{IndividualAssignmentProblem, IndividualProblem};
use omstr_model::primitives::MapPoint;
use omstr_model::project_archive::ProjectArchive;
use omstr_model::relay::RelayLeg;

fn individual() -> CompetitionClassID {
    CompetitionClassID::new("mass")
}

struct Placements(usize);

impl Placements {
    fn at(&mut self, code: &str) -> CourseControl {
        self.0 += 1;
        CourseControl::new(CourseControlID::new(format!("{code}@{}", self.0)), ControlID::new(code))
    }
}

fn mass_event(wings: usize, loops: usize, fork: bool) -> Event {
    let mut event = Event::new("Mass", 10000);
    let mut placements = Placements(0);
    let mut codes: Vec<String> = vec!["S1".into(), "F1".into()];
    let mut elements = vec![CourseElement::Control(placements.at("S1"))];
    for index in 0..loops {
        let centre = format!("C{index}");
        codes.push(centre.clone());
        let branches = (0..wings)
            .map(|wing| {
                let code = format!("{index}{wing}");
                codes.push(code.clone());
                Branch { id: BranchID::new(format!("l{index}-w{wing}")), elements: vec![CourseElement::Control(placements.at(&code))] }
            })
            .collect();
        elements.push(CourseElement::Loop(Loop { id: LoopID::new(format!("l{index}")), center: placements.at(&centre), branches }));
    }
    if fork {
        codes.extend(["X1".to_string(), "X2".to_string()]);
        event
            .set_fork(Fork {
                id: ForkID::new("x"),
                branches: vec![
                    Branch { id: BranchID::new("x1"), elements: vec![CourseElement::Control(placements.at("X1"))] },
                    Branch { id: BranchID::new("x2"), elements: vec![CourseElement::Control(placements.at("X2"))] },
                ],
            })
            .expect("a valid fork");
        elements.push(CourseElement::Fork(ForkID::new("x")));
    }
    elements.push(CourseElement::Control(placements.at("F1")));
    event.controls = codes
        .iter()
        .enumerate()
        .map(|(index, code)| {
            let kind = match code.as_str() {
                "S1" => ControlKind::Start,
                "F1" => ControlKind::Finish,
                _ => ControlKind::Control,
            };
            Control::new(ControlID::new(code.as_str()), code.as_str(), kind, MapPoint { x: index as f64 * 10.0, y: 0.0 })
        })
        .collect();
    let mut course = Course::new(CourseID::new("M"), "M", 10000);
    course.elements = elements;
    event.classes = vec![CompetitionClass { id: individual(), name: "M21E".into(), course_id: Some(course.id.clone()), relay_legs: None }];
    event.courses = vec![course];
    event
}

#[test]
fn competitors_are_numbered_and_named_by_number() {
    let mut event = mass_event(3, 1, false);
    let mut random = counting_random();
    event.add_competitors(3, &individual(), None, &mut random);
    event.add_competitors(2, &individual(), None, &mut random);
    let names: Vec<&str> = event.competitors_of(&individual()).iter().map(|found| found.name.as_str()).collect();
    assert_eq!(names, ["競技者 1", "競技者 2", "競技者 3", "競技者 4", "競技者 5"]);
    assert!(event.competitors.iter().all(|found| found.team_id.is_none() && found.leg.is_none()));
}

#[test]
fn numbers_past_the_largest_integer_are_not_handed_out() {
    let mut event = mass_event(3, 1, false);
    let mut random = counting_random();
    let near_the_top = i64::MAX - 1;
    assert_eq!(event.add_competitors(3, &individual(), Some(near_the_top), &mut random).len(), 2);
    assert_eq!(event.add_competitors(2, &individual(), None, &mut random), vec![]);
    let numbers: Vec<Option<i64>> = event.competitors_of(&individual()).iter().map(|found| found.number).collect();
    assert_eq!(numbers, [Some(near_the_top), Some(i64::MAX)]);
    assert_eq!(event.add_teams(3, &individual(), near_the_top, &mut random).len(), 2);
    let team_numbers: Vec<i64> = event.teams.iter().map(|team| team.number).collect();
    assert_eq!(team_numbers, [near_the_top, i64::MAX]);
}

#[test]
fn variations_are_handed_out_in_turn_so_counts_differ_by_at_most_one() {
    let mut event = mass_event(3, 2, false);
    let mut random = counting_random();
    let variations = event.variations(&event.courses[0]).expect("valid forks").variations;
    assert_eq!(variations.len(), 36);
    for count in [1, 5, 36, 40, 77] {
        event.remove_competitors(&individual());
        event.add_competitors(count, &individual(), None, &mut random);
        event.assign_individuals(&individual()).expect("an assignment");
        let counts: Vec<usize> = event.variation_counts(&individual()).into_iter().map(|(_, competitors)| competitors).collect();
        assert_eq!(counts.iter().sum::<usize>(), count);
        assert_eq!(counts.len(), count.min(variations.len()));
        let spread = counts.iter().max().unwrap_or(&0) - counts.iter().min().unwrap_or(&0);
        assert!(spread <= 1, "{count}");
        assert_eq!(event.check_individual_assignments(&individual()), vec![]);
    }
}

#[test]
fn neighbouring_competitors_run_different_variations() {
    let mut event = mass_event(3, 1, false);
    event.add_competitors(6, &individual(), None, &mut counting_random());
    event.assign_individuals(&individual()).expect("an assignment");
    let assigned: Vec<_> = event.competitor_assignments_of(&individual()).iter().map(|assignment| assignment.variation.clone()).collect();
    for pair in assigned.windows(2) {
        assert_ne!(pair[0], pair[1]);
    }
}

#[test]
fn every_competitor_of_a_loop_only_course_runs_the_same_legs() {
    let mut event = mass_event(3, 2, false);
    event.add_competitors(9, &individual(), None, &mut counting_random());
    event.assign_individuals(&individual()).expect("an assignment");
    let course = &event.courses[0];
    let leg_sets: HashSet<Vec<String>> = event
        .competitor_assignments_of(&individual())
        .iter()
        .map(|assignment| {
            let flat = event.flattened(course, &assignment.variation).expect("a flattened course");
            let controls: Vec<&str> = flat.course_controls().iter().map(|control| control.control_id.raw_value()).collect();
            let mut legs: Vec<String> = controls.windows(2).map(|pair| format!("{}>{}", pair[0], pair[1])).collect();
            legs.sort();
            legs
        })
        .collect();
    assert_eq!(leg_sets.len(), 1);
}

#[test]
fn assigning_again_replaces_only_this_class_and_is_stable() {
    let mut event = mass_event(3, 1, false);
    event.add_competitors(4, &individual(), None, &mut counting_random());
    event.assign_individuals(&individual()).expect("an assignment");
    let first = event.assignments.competitors.clone();
    event.assign_individuals(&individual()).expect("an assignment");
    assert_eq!(event.assignments.competitors, first);
}

#[test]
fn refusals_say_why() {
    let mut event = mass_event(3, 1, false);
    assert_eq!(event.build_competitor_assignments(&individual()).expect_err("a refusal").problems, vec![IndividualProblem::NoCompetitors]);
    event.classes[0].course_id = None;
    assert_eq!(event.individual_plan(&individual()).expect_err("a refusal").problems, vec![IndividualProblem::NoCourse]);
    event.classes[0].relay_legs = Some(vec![RelayLeg { course_id: Some(CourseID::new("M")) }]);
    assert_eq!(event.individual_plan(&individual()).expect_err("a refusal").problems, vec![IndividualProblem::NotAnIndividualClass]);
}

#[test]
fn a_fork_is_assigned_but_the_plan_names_it_so_it_can_be_warned() {
    let mut event = mass_event(3, 1, true);
    event.add_competitors(4, &individual(), None, &mut counting_random());
    let plan = event.individual_plan(&individual()).expect("a plan");
    assert_eq!(plan.forks, vec![ForkID::new("x")]);
    assert_eq!(plan.variations.len(), 12);
    event.assign_individuals(&individual()).expect("an assignment");
    assert_eq!(event.competitor_assignments_of(&individual()).len(), 4);
}

#[test]
fn stale_assignments_are_found_after_the_course_changes() {
    let mut event = mass_event(3, 1, false);
    let mut random = counting_random();
    event.add_competitors(3, &individual(), None, &mut random);
    event.assign_individuals(&individual()).expect("an assignment");
    if let CourseElement::Loop(found) = &mut event.courses[0].elements[1] {
        found.branches.pop();
    }
    let problems = event.check_individual_assignments(&individual());
    assert!(!problems.is_empty());
    assert!(problems.iter().all(|problem| matches!(problem, IndividualAssignmentProblem::UnknownVariation(_))));
    event.add_competitors(1, &individual(), None, &mut random);
    let last = event.competitors_of(&individual()).last().expect("a competitor").id.clone();
    assert!(event.check_individual_assignments(&individual()).contains(&IndividualAssignmentProblem::Missing(last)));
}

#[test]
fn competitor_assignments_survive_save_and_reopen() {
    let mut event = mass_event(3, 1, false);
    event.add_competitors(4, &individual(), None, &mut counting_random());
    event.assign_individuals(&individual()).expect("an assignment");
    let bytes = ProjectArchive::write(&event, &BTreeMap::new()).expect("a written archive");
    assert_eq!(ProjectArchive::read(&bytes).expect("a readable archive").event, event);
}
