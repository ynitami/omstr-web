mod support;
#[path = "support/fork_fixture.rs"]
mod fork_fixture;

use std::collections::{BTreeSet, HashSet};

use fork_fixture::ForkFixture;
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::{ControlID, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, ForkingError, ForkingLimits, ForkingProblem, LoopID};
use omstr_model::relay::{ForkDivision, RelayProblem, RelayRotation, TeamLegAssignment};
use omstr_model::shape_rules::{Boundary, ForkNeighbours, ShapeRuleViolation};
use omstr_model::variations::{ForkChoice, LoopOrder, Variation};
use serde_json::{json, Value};

fn at(code: &str) -> Boundary {
    Boundary::Control(ControlID::new(code))
}

fn neighbours(predecessors: &[&str], successors: &[&str]) -> ForkNeighbours {
    ForkNeighbours::new(predecessors.iter().map(|code| at(code)).collect(), successors.iter().map(|code| at(code)).collect())
}

fn codes(controls: Vec<&omstr_model::event::CourseControl>) -> Vec<String> {
    controls.iter().map(|control| control.control_id.raw_value().to_string()).collect()
}

fn many_forks(f: &mut ForkFixture) -> Vec<CourseElement> {
    let mut elements = vec![f.c("S1")];
    for index in 0..10 {
        let first = f.cs(&format!("{}", 100 + 2 * index));
        let second = f.cs(&format!("{}", 101 + 2 * index));
        elements.push(CourseElement::Fork(f.fork(vec![first, second])));
        elements.push(f.c(&format!("{}", 200 + index)));
    }
    elements
}

#[test]
fn a_fork_that_would_contain_itself_directly_is_refused_when_built() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let before = f.event.clone();
    let result = f.event.set_fork(Fork { id: id.clone(), branches: vec![Branch { id: BranchID::new("b"), elements: vec![CourseElement::Fork(id.clone())] }] });
    assert_eq!(result, Err(ForkingError::ContainsItself(id)));
    assert_eq!(f.event, before);
}

#[test]
fn a_fork_that_would_contain_itself_through_another_fork_or_a_loop_is_refused_when_built() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let inner = f.fork(branches);
    let branches = vec![vec![f.c("33"), CourseElement::Fork(inner.clone()), f.c("34")], f.cs("35")];
    let outer = f.fork(branches);
    let branches = vec![vec![f.c("41"), CourseElement::Fork(outer), f.c("42")], f.cs("43")];
    let around = f.loop_of("40", branches);
    let result = f.event.set_fork(Fork { id: inner.clone(), branches: vec![Branch { id: BranchID::new("b"), elements: vec![around] }] });
    assert_eq!(result, Err(ForkingError::ContainsItself(inner)));
}

#[test]
fn a_fork_referring_to_an_undefined_fork_is_refused_when_built() {
    let mut f = ForkFixture::new();
    let result = f.event.set_fork(Fork {
        id: ForkID::new("a"),
        branches: vec![Branch { id: BranchID::new("b"), elements: vec![CourseElement::Fork(ForkID::new("missing"))] }],
    });
    assert_eq!(result, Err(ForkingError::UnknownFork(ForkID::new("missing"))));
}

#[test]
fn a_fork_still_in_use_cannot_be_removed() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(id.clone()), f.c("F1")];
    f.course("A", elements);
    assert_eq!(f.event.remove_fork(&id), Err(ForkingError::StillReferenced(id)));
}

#[test]
fn analysing_a_decoded_self_containing_event_reports_it_and_returns_at_once() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(id.clone()), f.c("F1")];
    f.course("A", elements);
    let class_id = f.relay("R", &[CourseID::new("A"), CourseID::new("A")], 2);
    let mut object = serde_json::to_value(&f.event).expect("an encodable event");
    object["forks"][0]["branches"][0]["elements"] =
        json!([{"control": {"id": "x", "controlID": "31", "circleGaps": []}}, {"fork": id.raw_value()}]);
    let cyclic: Event = serde_json::from_value(object).expect("a decodable event");
    let course = &cyclic.courses[0];

    assert_eq!(cyclic.forking_problems(), vec![ForkingProblem::InvalidForks(ForkingError::ContainsItself(id.clone()))]);
    assert!(cyclic.variations(course).is_err());
    assert_eq!(cyclic.course_path(course, &Variation::straight()), None);
    assert_eq!(cyclic.representative_variation(course), None);
    assert_eq!(cyclic.shape_violations(&[CourseID::new("A")]), vec![]);
    assert_eq!(&cyclic.shown_course(course), course);
    let refusal = cyclic.build_relay_assignments(&class_id).expect_err("a refusal");
    assert_eq!(refusal.problems, vec![RelayProblem::Model(ForkingProblem::InvalidForks(ForkingError::ContainsItself(id)))]);
    assert!(!cyclic.check_relay_fairness(&class_id, &[]).is_fair());
}

#[test]
fn enumeration_covers_every_branch_and_every_loop_order_with_purple_pen_style_names() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let looped = vec![f.cs("35"), f.cs("36")];
    let elements = vec![f.c("S1"), CourseElement::Fork(id), f.c("33"), f.loop_of("34", looped), f.c("F1")];
    let course_id = f.course_of_kind("Long", elements, CourseKind::Individual);
    let course = f.course_named(&course_id);
    let enumeration = f.event.variations(course).expect("valid forks");
    assert!(!enumeration.is_truncated);
    let names: Vec<String> = enumeration.variations.iter().map(|variation| f.event.variation_name(course, variation)).collect();
    assert_eq!(names, ["Long ACD", "Long ADC", "Long BCD", "Long BDC"]);
}

#[test]
fn a_flattened_variation_repeats_the_loop_centre_under_distinct_identifiers() {
    let mut f = ForkFixture::new();
    let looped = vec![f.cs("41 42"), f.cs("43")];
    let elements = vec![f.c("S1"), f.loop_of("40", looped), f.c("F1")];
    let course_id = f.course_of_kind("Butterfly", elements, CourseKind::Individual);
    let course = f.course_named(&course_id);
    let variation = f.event.representative_variation(course).expect("a variation");
    let flat = f.event.flattened(course, &variation).expect("a flattened course");
    assert_eq!(codes(flat.course_controls()), ["S1", "40", "41", "42", "40", "43", "40", "F1"]);
    assert_eq!(flat.course_controls().iter().map(|control| &control.id).collect::<HashSet<_>>().len(), 8);
    assert_eq!(flat.name, "Butterfly AB");
    let numbers = f.event.number_text(&flat);
    assert_eq!(numbers.get(&flat.course_controls()[1].id).map(String::as_str), Some("1/4/6"));
}

#[test]
fn the_same_fork_twice_in_an_individual_course_takes_the_same_branch_both_times() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(id.clone()), f.c("33"), CourseElement::Fork(id), f.c("F1")];
    let course_id = f.course_of_kind("Twice", elements, CourseKind::Individual);
    let course = f.course_named(&course_id);
    let enumeration = f.event.variations(course).expect("valid forks");
    assert_eq!(enumeration.variations.len(), 2);
    let flat = f.event.flattened(course, &enumeration.variations[1]).expect("a flattened course");
    assert_eq!(codes(flat.course_controls()), ["S1", "32", "33", "32", "F1"]);
}

#[test]
fn enumeration_stops_at_the_limit_and_says_so() {
    let mut f = ForkFixture::new();
    let mut elements = many_forks(&mut f);
    elements.push(f.c("F1"));
    let course_id = f.course_of_kind("Many", elements, CourseKind::Individual);
    let enumeration = f.event.variations(f.course_named(&course_id)).expect("valid forks");
    assert!(enumeration.is_truncated);
    assert_eq!(enumeration.variations.len(), ForkingLimits::VARIATIONS_PER_COURSE);
    assert_eq!(enumeration.variations.iter().collect::<HashSet<_>>().len(), ForkingLimits::VARIATIONS_PER_COURSE);
}

#[test]
fn a_variation_name_that_would_clash_with_a_course_name_gets_a_suffix() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(id), f.c("F1")];
    let course_id = f.course("A", elements);
    let elements = vec![f.c("S1"), f.c("F1")];
    f.course("A A", elements);
    let course = f.course_named(&course_id);
    let names: Vec<String> =
        f.event.variations(course).expect("valid forks").variations.iter().map(|variation| f.event.variation_name(course, variation)).collect();
    assert_eq!(names, ["A A-2", "A B"]);
}

#[test]
fn nesting_deeper_than_the_limit_is_a_model_problem() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let mut inner = f.fork(branches);
    for level in 1..5 {
        let branches =
            vec![vec![f.c(&format!("{}", 40 + level)), CourseElement::Fork(inner), f.c(&format!("{}", 50 + level))], f.cs(&format!("{}", 60 + level))];
        inner = f.fork(branches);
    }
    let elements = vec![f.c("S1"), CourseElement::Fork(inner), f.c("F1")];
    let course = f.course("Deep", elements);
    assert_eq!(f.event.forking_problems(), vec![ForkingProblem::TooDeep { course, depth: 5, limit: ForkingLimits::NESTING_DEPTH }]);
}

#[test]
fn a_fork_directly_followed_by_a_fork_has_an_ambiguous_successor() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let first = f.fork(branches);
    let branches = vec![f.cs("33"), f.cs("34")];
    let second = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(first.clone()), CourseElement::Fork(second.clone()), f.c("F1")];
    let course = f.course("A", elements);
    let mut violations = f.event.shape_violations(std::slice::from_ref(&course));
    violations.sort_by(|a, b| a.fork().raw_value().cmp(b.fork().raw_value()));
    assert_eq!(
        violations,
        vec![
            ShapeRuleViolation::AmbiguousNeighbours { course: course.clone(), fork: first, neighbours: neighbours(&["S1"], &["33", "34"]) },
            ShapeRuleViolation::AmbiguousNeighbours { course, fork: second, neighbours: neighbours(&["31", "32"], &["F1"]) },
        ]
    );
}

#[test]
fn when_adjacent_forks_share_the_end_control_only_the_first_fork_has_an_ambiguous_neighbour() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31 35"), f.cs("32 35")];
    let first = f.fork(branches);
    let branches = vec![f.cs("33"), f.cs("34")];
    let second = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(first.clone()), CourseElement::Fork(second), f.c("F1")];
    let course = f.course("A", elements);
    let violations = f.event.shape_violations(&[course]);
    assert_eq!(violations.iter().map(ShapeRuleViolation::fork).collect::<Vec<_>>(), vec![&first]);
    let Some(ShapeRuleViolation::AmbiguousNeighbours { neighbours, .. }) = violations.first() else { panic!("{violations:?}") };
    assert_eq!(neighbours.successors, BTreeSet::from([at("33"), at("34")]));
}

#[test]
fn an_empty_branch_passes_through_to_the_neighbours() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), vec![]];
    let skippable = f.fork(branches);
    let branches = vec![f.cs("33"), f.cs("34")];
    let after = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(skippable.clone()), f.c("32"), CourseElement::Fork(after.clone()), f.c("F1")];
    let course = f.course("A", elements);
    assert_eq!(f.event.shape_violations(&[course]), vec![]);
    let elements = vec![f.c("S1"), f.c("30"), CourseElement::Fork(skippable.clone()), CourseElement::Fork(after.clone()), f.c("F1")];
    let tight = f.course("B", elements);
    let forks: HashSet<ForkID> = f.event.shape_violations(&[tight]).iter().map(|violation| violation.fork().clone()).collect();
    assert_eq!(forks, HashSet::from([skippable, after]));
}

#[test]
fn a_shared_fork_with_different_neighbours_in_two_leg_courses_is_inconsistent() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let elements = vec![f.c("S1"), f.c("40"), CourseElement::Fork(id.clone()), f.c("50"), f.c("F1")];
    let one = f.course("One", elements);
    let elements = vec![f.c("S1"), f.c("41"), CourseElement::Fork(id.clone()), f.c("50"), f.c("F1")];
    let two = f.course("Two", elements);
    assert_eq!(f.event.shape_violations(std::slice::from_ref(&one)), vec![]);
    assert_eq!(
        f.event.shape_violations(&[one, two]),
        vec![ShapeRuleViolation::InconsistentNeighbours { fork: id, occurrences: vec![neighbours(&["40"], &["50"]), neighbours(&["41"], &["50"])] }]
    );
}

#[test]
fn the_same_fork_in_different_outer_branches_needs_the_same_neighbours() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let inner = f.fork(branches);
    let branches = vec![
        vec![f.c("40"), CourseElement::Fork(inner.clone()), f.c("50")],
        vec![f.c("41"), CourseElement::Fork(inner.clone()), f.c("50")],
    ];
    let outer = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(outer), f.c("F1")];
    let course = f.course("A", elements);
    assert_eq!(f.event.shape_violations(&[course]).iter().map(ShapeRuleViolation::fork).cloned().collect::<Vec<_>>(), vec![inner.clone()]);
    let branches = vec![
        vec![f.c("42"), f.c("40"), CourseElement::Fork(inner.clone()), f.c("50")],
        vec![f.c("43"), f.c("40"), CourseElement::Fork(inner), f.c("50")],
    ];
    let same = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(same), f.c("F1")];
    let good = f.course("B", elements);
    assert_eq!(f.event.shape_violations(&[good]), vec![]);
}

#[test]
fn a_fork_in_two_loop_branches_is_passed_twice_by_one_runner() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let looped = vec![
        vec![f.c("41"), CourseElement::Fork(id.clone()), f.c("42")],
        vec![f.c("41"), CourseElement::Fork(id.clone()), f.c("42")],
    ];
    let elements = vec![f.c("S1"), f.loop_of("40", looped), f.c("F1")];
    let course = f.course("A", elements);
    assert_eq!(f.event.shape_violations(std::slice::from_ref(&course)), vec![ShapeRuleViolation::RepeatedOnPath { course, fork: id, times: 2 }]);
}

#[test]
fn a_fork_at_the_start_counts_none_as_its_predecessor() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("S1 31"), f.cs("S1 32")];
    let id = f.fork(branches);
    let elements = vec![CourseElement::Fork(id), f.c("33"), f.c("F1")];
    let course = f.course("A", elements);
    assert_eq!(f.event.shape_violations(&[course]), vec![]);
}

#[test]
fn an_indivisible_fork_names_the_fork_its_runners_and_branches_and_blocks_the_forks_inside() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let inner = f.fork(branches);
    let branches = vec![vec![f.c("40"), CourseElement::Fork(inner.clone()), f.c("50")], f.cs("41"), f.cs("42")];
    let outer = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(outer.clone()), f.c("F1")];
    let course = f.course("A", elements);
    let class_id = f.relay("R", &[course.clone(), course], 3);
    let problems = f.event.build_relay_assignments(&class_id).expect_err("a refusal").problems;
    assert_eq!(
        problems,
        vec![
            RelayProblem::Indivisible(ForkDivision { fork: outer.clone(), runners: 2, branches: 3 }),
            RelayProblem::Undetermined { fork: inner, outer },
        ]
    );
    assert_eq!(
        problems.iter().map(|problem| problem.message(&f.event)).collect::<Vec<_>>(),
        ["分岐 A/B/C は 1 チームで 2 人が通り、枝が 3 本なので割り切れません", "分岐 D/E は、外側の分岐 A/B/C が割り切れないため決まらない"]
    );
}

fn nested_relay(teams: i64) -> (ForkFixture, CourseID, omstr_model::competition_class::CompetitionClassID) {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let inner = f.fork(branches);
    let branches = vec![vec![f.c("40"), CourseElement::Fork(inner), f.c("50")], f.cs("41")];
    let outer = f.fork(branches);
    let elements = vec![f.c("S1"), CourseElement::Fork(outer), f.c("60"), f.c("F1")];
    let course = f.course("A", elements);
    let class_id = f.relay("R", &[course.clone(), course.clone(), course.clone(), course.clone()], teams);
    (f, course, class_id)
}

#[test]
fn the_rotation_gives_each_branch_k_over_b_times_per_team_even_when_nested() {
    let (mut f, _, class_id) = nested_relay(6);
    f.event.assign_relay(&class_id).expect("an assignment");
    let report = f.event.check_relay_fairness(&class_id, &f.event.assignments.team_legs);
    assert!(report.is_fair(), "{:?}", report.problems);
    assert_eq!(f.event.relay_plan(&class_id).expect("a plan").period(), 2);
}

#[test]
fn shifting_the_variation_list_by_team_number_is_unfair_when_forks_are_nested() {
    let (f, course, class_id) = nested_relay(2);
    let listed = f.event.variations(f.course_named(&course)).expect("valid forks").variations;
    assert_eq!(listed.len(), 3);
    let shifted: Vec<TeamLegAssignment> = f
        .event
        .teams_of(&class_id)
        .iter()
        .enumerate()
        .flat_map(|(team_index, team)| {
            let listed = &listed;
            let course = &course;
            (0..4).map(move |leg| TeamLegAssignment {
                team: team.id.clone(),
                leg: leg as i64 + 1,
                course: course.clone(),
                variation: listed[(leg + team_index) % listed.len()].clone(),
            })
        })
        .collect();
    assert!(!f.event.check_relay_fairness(&class_id, &shifted).is_fair());
}

fn choices(pairs: &[(&ForkID, usize)]) -> Variation {
    Variation {
        choices: pairs
            .iter()
            .map(|(fork, branch)| ForkChoice { fork: (*fork).clone(), branch: BranchID::new(format!("{}-{branch}", fork.raw_value())) })
            .collect(),
        loop_orders: vec![],
    }
}

fn assignment(f: &ForkFixture, team: usize, leg: i64, course: &CourseID, variation: Variation) -> TeamLegAssignment {
    TeamLegAssignment { team: f.event.teams[team].id.clone(), leg, course: course.clone(), variation }
}

#[test]
fn known_unfair_assignments_are_judged_unfair() {
    let mut shared = ForkFixture::new();
    let branches = vec![shared.cs("31"), shared.cs("32")];
    let fork = shared.fork(branches);
    let elements = vec![shared.c("S1"), shared.c("40"), CourseElement::Fork(fork.clone()), shared.c("50"), shared.c("F1")];
    let one = shared.course("One", elements);
    let elements = vec![shared.c("S1"), shared.c("41"), CourseElement::Fork(fork), shared.c("50"), shared.c("F1")];
    let two = shared.course("Two", elements);
    let shared_class = shared.relay("R", &[one.clone(), two.clone()], 2);
    let catalog = shared.event.fork_catalog().expect("valid forks");
    let legs = [shared.course_named(&one), shared.course_named(&two)];
    let naive: Vec<TeamLegAssignment> = (0..2)
        .flat_map(|team_index| {
            RelayRotation::variations(&legs, &catalog, team_index)
                .into_iter()
                .enumerate()
                .map(|(leg, variation)| assignment(&shared, team_index, leg as i64 + 1, [&one, &two][leg], variation))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(!shared.event.check_relay_fairness(&shared_class, &naive).is_fair());

    let mut outer = ForkFixture::new();
    let branches = vec![outer.cs("31"), outer.cs("32")];
    let inner = outer.fork(branches);
    let branches = vec![
        vec![outer.c("40"), CourseElement::Fork(inner.clone()), outer.c("50")],
        vec![outer.c("41"), CourseElement::Fork(inner.clone()), outer.c("50")],
    ];
    let around = outer.fork(branches);
    let elements = vec![outer.c("S1"), CourseElement::Fork(around.clone()), outer.c("F1")];
    let course = outer.course("A", elements);
    let outer_class = outer.relay("R", &[course.clone(), course.clone()], 2);
    let biased_by_outer_branch = vec![
        assignment(&outer, 0, 1, &course, choices(&[(&around, 1), (&inner, 1)])),
        assignment(&outer, 0, 2, &course, choices(&[(&around, 2), (&inner, 2)])),
        assignment(&outer, 1, 1, &course, choices(&[(&around, 1), (&inner, 2)])),
        assignment(&outer, 1, 2, &course, choices(&[(&around, 2), (&inner, 1)])),
    ];
    assert!(!outer.event.check_relay_fairness(&outer_class, &biased_by_outer_branch).is_fair());

    let mut adjacent = ForkFixture::new();
    let branches = vec![adjacent.cs("31"), adjacent.cs("32")];
    let first = adjacent.fork(branches);
    let branches = vec![adjacent.cs("33"), adjacent.cs("34")];
    let second = adjacent.fork(branches);
    let elements = vec![adjacent.c("S1"), CourseElement::Fork(first.clone()), CourseElement::Fork(second.clone()), adjacent.c("F1")];
    let pair = adjacent.course("A", elements);
    let pair_class = adjacent.relay("R", &[pair.clone(), pair.clone()], 2);
    let biased_combinations = vec![
        assignment(&adjacent, 0, 1, &pair, choices(&[(&first, 1), (&second, 1)])),
        assignment(&adjacent, 0, 2, &pair, choices(&[(&first, 2), (&second, 2)])),
        assignment(&adjacent, 1, 1, &pair, choices(&[(&first, 1), (&second, 2)])),
        assignment(&adjacent, 1, 2, &pair, choices(&[(&first, 2), (&second, 1)])),
    ];
    assert!(!adjacent.event.check_relay_fairness(&pair_class, &biased_combinations).is_fair());
}

#[test]
fn the_fairness_checker_also_requires_every_team_to_run_the_leg_courses_in_the_class_order() {
    let mut f = ForkFixture::new();
    let elements = vec![f.c("S1"), f.c("31"), f.c("32"), f.c("F1")];
    let long = f.course("Long", elements);
    let elements = vec![f.c("S1"), f.c("33"), f.c("F1")];
    let short = f.course("Short", elements);
    let class_id = f.relay("R", &[long.clone(), short.clone()], 2);
    let swapped = vec![
        assignment(&f, 0, 1, &long, Variation::straight()),
        assignment(&f, 0, 2, &short, Variation::straight()),
        assignment(&f, 1, 1, &short, Variation::straight()),
        assignment(&f, 1, 2, &long, Variation::straight()),
    ];
    let report = f.event.check_relay_fairness(&class_id, &swapped);
    let teams = &f.event.teams;
    assert_eq!(
        report.problems,
        vec![
            omstr_model::relay::FairnessProblem::WrongCourse { team: teams[1].id.clone(), leg: 1 },
            omstr_model::relay::FairnessProblem::WrongCourse { team: teams[1].id.clone(), leg: 2 },
            omstr_model::relay::FairnessProblem::DifferentLegs { team: teams[1].id.clone(), reference: teams[0].id.clone() },
        ]
    );
}

#[test]
fn a_summary_lists_the_controls_numbers_legs_and_length_of_one_variation() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let id = f.fork(branches);
    let looped = vec![f.cs("35"), f.cs("36")];
    let elements = vec![f.c("S1"), CourseElement::Fork(id.clone()), f.c("33"), f.loop_of("34", looped), f.c("F1")];
    let course_id = f.course("A", elements);
    let variation = Variation {
        choices: vec![ForkChoice { fork: id, branch: BranchID::new("fork1-2") }],
        loop_orders: vec![LoopOrder { loop_id: LoopID::new("loop1"), branches: vec![BranchID::new("loop1-2"), BranchID::new("loop1-1")] }],
    };
    let summary = f.event.summary(f.course_named(&course_id), &variation).expect("a summary");
    assert_eq!(summary.name, "A BDC");
    assert_eq!(summary.control_codes, ["S1", "32", "33", "34", "36", "34", "35", "34", "F1"]);
    assert_eq!(
        summary.numbers,
        [None, Some("1"), Some("2"), Some("3/5/7"), Some("4"), None, Some("6"), None, None].map(|text| text.map(String::from))
    );
    assert_eq!(
        summary.legs.iter().map(|leg| format!("{}-{}", leg.from, leg.to)).collect::<Vec<_>>(),
        ["S1-32", "32-33", "33-34", "34-36", "36-34", "34-35", "35-34", "34-F1"]
    );
    let total: f64 = summary.legs.iter().map(|leg| leg.length.millimetres).sum();
    assert!((summary.length.millimetres - total).abs() <= 1e-9);
    assert_eq!(summary.length, f.event.length(&summary.course));
}

#[test]
fn over_the_limit_only_the_assigned_variations_are_output() {
    let mut f = ForkFixture::new();
    let mut elements = many_forks(&mut f);
    elements.push(f.c("F1"));
    let course = f.course("Many", elements);
    let class_id = f.relay("R", &[course.clone(), course.clone()], 3);
    f.event.assign_relay(&class_id).expect("an assignment");
    let output = f.event.output_variations(f.course_named(&course)).expect("valid forks");
    assert!(output.enumeration_was_truncated);
    assert_eq!(output.variations, f.event.assigned_variations(&course));
    assert_eq!(output.variations.len(), 2);
}

fn control_at(id: &str, control: &str) -> CourseElement {
    CourseElement::Control(CourseControl::new(CourseControlID::new(id), ControlID::new(control)))
}

#[test]
fn the_sample_fork_and_relay_assignments_are_reproduced() {
    let mut object = support::object(&support::sample_bytes("format-v11"));
    let original = support::event_of(&mut object).clone();
    let mut stripped = original.clone();
    stripped.insert("forks".to_string(), json!([]));
    let mut event: Event = serde_json::from_value(Value::Object(stripped)).expect("an event without forks");
    let fork = Fork {
        id: ForkID::new("fork-x"),
        branches: vec![
            Branch { id: BranchID::new("branch-x1"), elements: vec![control_at("cc-x1-32", "control-32")] },
            Branch { id: BranchID::new("branch-x2"), elements: vec![control_at("cc-x2-34", "control-34")] },
        ],
    };
    event.set_fork(fork).expect("the sample fork");
    let encoded = serde_json::to_value(&event).expect("an encodable event");
    assert_eq!(encoded["forks"], original["forks"]);

    event.assignments.team_legs.clear();
    event.assign_relay(&CompetitionClassID::new("class-relay")).expect("the sample relay");
    let encoded = serde_json::to_value(&event).expect("an encodable event");
    assert_eq!(encoded["assignments"]["teamLegs"], original["assignments"]["teamLegs"]);
}
