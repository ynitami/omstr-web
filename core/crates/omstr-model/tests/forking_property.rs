#[path = "support/relay_cases.rs"]
mod relay_cases;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use omstr_model::event::{ControlID, Course, CourseElement, Event};
use omstr_model::forking::{BranchID, ForkID, ForkingLimits, ForkingProblem};
use omstr_model::relay::{RelayProblem, RelayRotation, TeamLegAssignment};
use omstr_model::shape_rules::{Boundary, ForkNeighbours, ShapeRuleViolation};
use omstr_model::variations::{PathEvent, Variation};
use relay_cases::RelayCase;

fn cases() -> Vec<RelayCase> {
    relay_cases::relay_cases().cases
}

type BoundariesBeforeAndAfter = (BTreeSet<Boundary>, BTreeSet<Boundary>);

#[derive(Default)]
struct ShapeVerdict {
    rule1: BTreeSet<ForkID>,
    rule2: BTreeSet<ForkID>,
    rule3: BTreeSet<ForkID>,
    incomplete: bool,
}

impl ShapeVerdict {
    fn is_clean(&self) -> bool {
        self.rule1.is_empty() && self.rule2.is_empty() && self.rule3.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fraction {
    numerator: i64,
    denominator: i64,
}

impl Fraction {
    fn whole(value: i64) -> Fraction {
        Fraction { numerator: value, denominator: 1 }
    }

    fn reduced(numerator: i64, denominator: i64) -> Fraction {
        fn gcd(x: i64, y: i64) -> i64 {
            if y == 0 { x.abs() } else { gcd(y, x % y) }
        }
        let divisor = gcd(numerator, denominator).max(1);
        Fraction { numerator: numerator / divisor, denominator: denominator / divisor }
    }

    fn plus(self, other: Fraction) -> Fraction {
        Fraction::reduced(self.numerator * other.denominator + other.numerator * self.denominator, self.denominator * other.denominator)
    }
}

struct Oracle<'a> {
    event: &'a Event,
}

impl<'a> Oracle<'a> {
    fn branch_count(&self, id: &ForkID) -> usize {
        self.event.fork(id).expect("a known fork").branches.len()
    }

    fn shape(&self, courses: &[&Course]) -> ShapeVerdict {
        let mut verdict = ShapeVerdict::default();
        let mut occurrences: HashMap<ForkID, HashMap<String, BoundariesBeforeAndAfter>> = HashMap::new();
        let mut seen = HashSet::new();
        for course in courses.iter().filter(|course| seen.insert(course.id.clone())) {
            let enumeration = self.event.variations_limited(course, 20_000).expect("valid forks");
            verdict.incomplete |= enumeration.is_truncated;
            for variation in &enumeration.variations {
                let events = self.event.course_path(course, variation).expect("a path for an enumerated variation");
                let mut passes: HashMap<ForkID, usize> = HashMap::new();
                for (index, item) in events.iter().enumerate() {
                    let PathEvent::EnterFork { fork, occurrence } = item else { continue };
                    *passes.entry(fork.clone()).or_insert(0) += 1;
                    let before = events[..index].iter().rev().find_map(control_of);
                    let close = index
                        + events[index..]
                            .iter()
                            .position(|later| matches!(later, PathEvent::LeaveFork { fork: left, occurrence: at } if left == fork && at == occurrence))
                            .expect("a matching leave");
                    let after = events[close..].iter().find_map(control_of);
                    let entry = occurrences
                        .entry(fork.clone())
                        .or_default()
                        .entry(format!("{}/{:?}", course.id.raw_value(), occurrence))
                        .or_default();
                    entry.0.insert(boundary(before));
                    entry.1.insert(boundary(after));
                }
                verdict.rule3.extend(passes.into_iter().filter(|(_, count)| *count > 1).map(|(fork, _)| fork));
            }
        }
        for (fork, places) in occurrences {
            if places.values().any(|(before, after)| before.len() > 1 || after.len() > 1) {
                verdict.rule1.insert(fork.clone());
            }
            let distinct: HashSet<ForkNeighbours> =
                places.into_values().map(|(before, after)| ForkNeighbours::new(before, after)).collect();
            if distinct.len() > 1 {
                verdict.rule2.insert(fork);
            }
        }
        verdict
    }

    fn depth(&self, elements: &[CourseElement]) -> usize {
        elements
            .iter()
            .map(|element| match element {
                CourseElement::Control(_) => 0,
                CourseElement::Fork(id) => {
                    1 + self.event.fork(id).expect("a known fork").branches.iter().map(|branch| self.depth(&branch.elements)).max().unwrap_or(0)
                }
                CourseElement::Loop(found) => 1 + found.branches.iter().map(|branch| self.depth(&branch.elements)).max().unwrap_or(0),
            })
            .max()
            .unwrap_or(0)
    }

    fn runners(&self, courses: &[&Course]) -> HashMap<ForkID, Fraction> {
        let mut totals: HashMap<ForkID, Fraction> = HashMap::new();
        for course in courses {
            self.visit(&course.elements, Fraction::whole(1), &mut totals);
        }
        totals
    }

    fn visit(&self, elements: &[CourseElement], weight: Fraction, totals: &mut HashMap<ForkID, Fraction>) {
        for element in elements {
            match element {
                CourseElement::Control(_) => continue,
                CourseElement::Fork(id) => {
                    let total = totals.entry(id.clone()).or_insert(Fraction::whole(0));
                    *total = total.plus(weight);
                    let fork = self.event.fork(id).expect("a known fork");
                    let share = Fraction::reduced(weight.numerator, weight.denominator * fork.branches.len() as i64);
                    for branch in &fork.branches {
                        self.visit(&branch.elements, share, totals);
                    }
                }
                CourseElement::Loop(found) => {
                    for branch in &found.branches {
                        self.visit(&branch.elements, weight, totals);
                    }
                }
            }
        }
    }

    fn all_divisible(&self, courses: &[&Course]) -> bool {
        self.runners(courses)
            .iter()
            .all(|(id, runners)| runners.denominator == 1 && runners.numerator.checked_rem(self.branch_count(id) as i64) == Some(0))
    }

    fn period(&self, courses: &[&Course]) -> usize {
        let mut sizes: Vec<usize> =
            self.runners(courses).iter().filter(|(_, runners)| runners.numerator > 0).map(|(id, _)| self.branch_count(id)).collect();
        for course in courses {
            self.loop_sizes(&course.elements, &mut sizes);
        }
        fn gcd(x: usize, y: usize) -> usize {
            if y == 0 { x } else { gcd(y, x % y) }
        }
        sizes.into_iter().filter(|size| *size >= 2).fold(1, |period, size| period / gcd(period, size) * size)
    }

    fn loop_sizes(&self, elements: &[CourseElement], sizes: &mut Vec<usize>) {
        for element in elements {
            match element {
                CourseElement::Control(_) => continue,
                CourseElement::Fork(id) => {
                    for branch in &self.event.fork(id).expect("a known fork").branches {
                        self.loop_sizes(&branch.elements, sizes);
                    }
                }
                CourseElement::Loop(found) => {
                    sizes.push(found.branches.len());
                    for branch in &found.branches {
                        self.loop_sizes(&branch.elements, sizes);
                    }
                }
            }
        }
    }

    fn control_sequence(&self, course: &Course, variation: &Variation) -> Option<Vec<ControlID>> {
        let mut chosen: HashMap<ForkID, BranchID> = HashMap::new();
        let mut result = Vec::new();
        self.run(&course.elements, variation, &mut chosen, &mut result).then_some(result)
    }

    fn run(&self, elements: &[CourseElement], variation: &Variation, chosen: &mut HashMap<ForkID, BranchID>, result: &mut Vec<ControlID>) -> bool {
        for element in elements {
            match element {
                CourseElement::Control(control) => result.push(control.control_id.clone()),
                CourseElement::Fork(id) => {
                    let Some(branch_id) = chosen
                        .get(id)
                        .cloned()
                        .or_else(|| variation.choices.iter().find(|choice| &choice.fork == id).map(|choice| choice.branch.clone()))
                    else {
                        return false;
                    };
                    let Some(branch) = self.event.fork(id).and_then(|fork| fork.branches.iter().find(|branch| branch.id == branch_id)) else {
                        return false;
                    };
                    chosen.insert(id.clone(), branch_id);
                    if !self.run(&branch.elements, variation, chosen, result) {
                        return false;
                    }
                }
                CourseElement::Loop(found) => {
                    let Some(order) = variation.loop_orders.iter().find(|order| order.loop_id == found.id) else { return false };
                    result.push(found.center.control_id.clone());
                    for id in &order.branches {
                        let Some(branch) = found.branches.iter().find(|branch| &branch.id == id) else { return false };
                        if !self.run(&branch.elements, variation, chosen, result) {
                            return false;
                        }
                        result.push(found.center.control_id.clone());
                    }
                }
            }
        }
        true
    }

    fn leg_counts(&self, assignments: &[TeamLegAssignment]) -> HashMap<String, BTreeMap<String, usize>> {
        let mut counts: HashMap<String, BTreeMap<String, usize>> = HashMap::new();
        for assignment in assignments {
            let Some(course) = self.event.course(&assignment.course) else { continue };
            let Some(sequence) = self.control_sequence(course, &assignment.variation) else { continue };
            for pair in sequence.windows(2) {
                let key = format!("{}>{}", pair[0].raw_value(), pair[1].raw_value());
                *counts.entry(assignment.team.raw_value().to_string()).or_default().entry(key).or_insert(0) += 1;
            }
        }
        counts
    }

    fn path_count(&self, elements: &[CourseElement]) -> usize {
        elements.iter().fold(1usize, |product, element| match element {
            CourseElement::Control(_) => product,
            CourseElement::Fork(id) => product.saturating_mul(
                self.event.fork(id).expect("a known fork").branches.iter().map(|branch| self.path_count(&branch.elements)).sum(),
            ),
            CourseElement::Loop(found) => {
                let orders: usize = (1..=found.branches.len().max(1)).product();
                found
                    .branches
                    .iter()
                    .map(|branch| self.path_count(&branch.elements))
                    .fold(product.saturating_mul(orders), usize::saturating_mul)
            }
        })
    }
}

fn control_of(event: &PathEvent) -> Option<&ControlID> {
    match event {
        PathEvent::Control(control) => Some(&control.control_id),
        _ => None,
    }
}

fn boundary(control: Option<&ControlID>) -> Boundary {
    control.map_or(Boundary::None, |id| Boundary::Control(id.clone()))
}

fn relay_problem_kind(problem: &RelayProblem) -> &'static str {
    match problem {
        RelayProblem::NotARelayClass => "notARelayClass",
        RelayProblem::LegWithoutCourse { .. } => "legWithoutCourse",
        RelayProblem::UnknownCourse { .. } => "unknownCourse",
        RelayProblem::Model(_) => "model",
        RelayProblem::Shape(_) => "shape",
        RelayProblem::Indivisible(_) => "indivisible",
        RelayProblem::Undetermined { .. } => "undetermined",
        RelayProblem::NoTeams => "noTeams",
    }
}

fn forks_where(violations: &[ShapeRuleViolation], wanted: fn(&ShapeRuleViolation) -> bool) -> BTreeSet<ForkID> {
    violations.iter().filter(|violation| wanted(violation)).map(|violation| violation.fork().clone()).collect()
}

fn distinct_count<T: PartialEq>(items: Vec<T>) -> usize {
    let mut distinct: Vec<T> = Vec::new();
    for item in items {
        if !distinct.contains(&item) {
            distinct.push(item);
        }
    }
    distinct.len()
}

#[test]
fn the_generator_covers_the_shapes_the_rules_talk_about() {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    let all = cases();
    for case in &all {
        for name in &case.traits {
            *seen.entry(name.clone()).or_insert(0) += 1;
        }
        if case.big_course.is_some() {
            *seen.entry("over the enumeration limit".into()).or_insert(0) += 1;
        }
        match case.event.build_relay_assignments(&case.class_id) {
            Ok(_) => *outcomes.entry("built".into()).or_insert(0) += 1,
            Err(refusal) => {
                let kinds: BTreeSet<&str> = refusal.problems.iter().map(relay_problem_kind).collect();
                for kind in kinds {
                    *outcomes.entry(format!("refused: {kind}")).or_insert(0) += 1;
                }
            }
        }
    }
    println!("fork property cases: {}; traits {seen:?}; outcomes {outcomes:?}", all.len());
    for name in [
        "nested",
        "fork in loop",
        "loop in fork",
        "shared across leg courses",
        "shared within a course",
        "one course on several legs",
        "over the enumeration limit",
        "mutated: adjacent forks",
        "mutated: other neighbours",
        "mutated: twice on a path",
        "mutated: too deep",
        "mutated: fork in two loop branches",
    ] {
        assert!(seen.get(name).copied().unwrap_or(0) > 0, "{name}");
    }
    assert!(outcomes.get("built").copied().unwrap_or(0) > 50, "{outcomes:?}");
    assert!(outcomes.get("refused: indivisible").copied().unwrap_or(0) > 20, "{outcomes:?}");
    assert!(outcomes.get("refused: shape").copied().unwrap_or(0) > 20, "{outcomes:?}");
}

#[test]
fn the_tree_rules_agree_with_the_rules_read_off_every_enumerated_path() {
    let mut compared = 0;
    for case in cases() {
        let legs = case.leg_courses();
        let oracle = Oracle { event: &case.event }.shape(&legs);
        if oracle.incomplete {
            continue;
        }
        compared += 1;
        let leg_ids: Vec<_> = legs.iter().map(|course| course.id.clone()).collect();
        let tree = case.event.shape_violations(&leg_ids);
        let rule3 = forks_where(&tree, |violation| matches!(violation, ShapeRuleViolation::RepeatedOnPath { .. }));
        assert_eq!(rule3, oracle.rule3, "{}", case.context());
        if !rule3.is_empty() {
            continue;
        }
        assert_eq!(
            forks_where(&tree, |violation| matches!(violation, ShapeRuleViolation::AmbiguousNeighbours { .. })),
            oracle.rule1,
            "{}",
            case.context()
        );
        assert_eq!(
            forks_where(&tree, |violation| matches!(violation, ShapeRuleViolation::InconsistentNeighbours { .. })),
            oracle.rule2,
            "{}",
            case.context()
        );
    }
    assert!(compared > 300, "{compared}");
}

#[test]
fn enumeration_counts_every_path_up_to_the_limit() {
    for case in cases() {
        let event = &case.event;
        let oracle = Oracle { event };
        for course in &event.courses {
            let repeated = event
                .shape_violations(std::slice::from_ref(&course.id))
                .iter()
                .any(|violation| matches!(violation, ShapeRuleViolation::RepeatedOnPath { .. }));
            if repeated {
                continue;
            }
            let expected = oracle.path_count(&course.elements);
            let enumeration = event.variations(course).unwrap_or_else(|error| panic!("{}: {error:?}", case.context()));
            assert_eq!(enumeration.is_truncated, expected > ForkingLimits::VARIATIONS_PER_COURSE, "{}", case.context());
            assert_eq!(enumeration.variations.len(), expected.min(ForkingLimits::VARIATIONS_PER_COURSE), "{}", case.context());
            assert_eq!(distinct_count(enumeration.variations.iter().collect()), enumeration.variations.len(), "{}", case.context());
            let names: Vec<String> = enumeration.variations.iter().map(|variation| event.variation_name(course, variation)).collect();
            let unique: HashSet<&String> = names.iter().collect();
            assert_eq!(unique.len(), names.len(), "{}", case.context());
            assert!(
                event.courses.iter().filter(|other| other.id != course.id).all(|other| !unique.contains(&other.name)),
                "{}",
                case.context()
            );
        }
    }
}

#[test]
fn assignments_are_made_exactly_when_the_shape_depth_and_divisibility_allow_and_then_they_are_fair() {
    for case in cases() {
        let event = &case.event;
        let oracle = Oracle { event };
        let legs = case.leg_courses();
        let shape = oracle.shape(&legs);
        if shape.incomplete {
            continue;
        }
        let deepest = event.courses.iter().map(|course| oracle.depth(&course.elements)).max().unwrap_or(0);
        let divisible = oracle.all_divisible(&legs);
        let allowed = shape.is_clean() && deepest <= ForkingLimits::NESTING_DEPTH && divisible;
        match event.build_relay_assignments(&case.class_id) {
            Ok(built) => {
                assert!(allowed, "built although the oracle refuses\n{}", case.context());
                let report = event.check_relay_fairness(&case.class_id, &built);
                assert!(report.is_fair(), "{:?}\n{}", report.problems, case.context());
                let counts: BTreeSet<BTreeMap<String, usize>> = oracle.leg_counts(&built).into_values().collect();
                assert_eq!(counts.len(), 1, "{}", case.context());
            }
            Err(refusal) => {
                assert!(!allowed, "refused {:?}\n{}", refusal.problems, case.context());
                assert!(!refusal.problems.is_empty(), "{}", case.context());
                if deepest > ForkingLimits::NESTING_DEPTH {
                    assert!(
                        refusal.problems.iter().any(|problem| matches!(problem, RelayProblem::Model(ForkingProblem::TooDeep { .. }))),
                        "{}",
                        case.context()
                    );
                } else if !shape.is_clean() {
                    assert!(refusal.problems.iter().any(|problem| matches!(problem, RelayProblem::Shape(_))), "{}", case.context());
                } else {
                    assert!(!divisible, "{}", case.context());
                    assert!(refusal.problems.iter().any(|problem| matches!(problem, RelayProblem::Indivisible(_))), "{}", case.context());
                }
            }
        }
    }
}

#[test]
fn the_fairness_checker_agrees_with_a_naive_counter_even_on_trees_that_break_the_rules() {
    let mut unfair = 0;
    for case in cases().into_iter().filter(|case| case.event.forking_problems().is_empty()) {
        let event = &case.event;
        let naive = case.naive_rotation();
        let report = event.check_relay_fairness(&case.class_id, &naive);
        let reference = Oracle { event }.leg_counts(&naive);
        let per_team: BTreeSet<BTreeMap<String, usize>> = event
            .teams_of(&case.class_id)
            .iter()
            .map(|team| reference.get(team.id.raw_value()).cloned().unwrap_or_default())
            .collect();
        assert_eq!(report.is_fair(), per_team.len() <= 1, "{}", case.context());
        for (team, counts) in &report.leg_counts {
            let mut named: BTreeMap<String, usize> = BTreeMap::new();
            for (leg, count) in counts {
                *named.entry(format!("{}>{}", leg.from.raw_value(), leg.to.raw_value())).or_insert(0) += count;
            }
            assert_eq!(named, reference.get(team.raw_value()).cloned().unwrap_or_default(), "{}", case.context());
        }
        if !report.is_fair() {
            unfair += 1;
        }
    }
    assert!(unfair > 10, "{unfair}");
}

#[test]
fn teams_below_the_period_get_distinct_assignments_and_each_rank_to_branch_map_is_distinct() {
    let mut checked_pairs = 0;
    for case in cases() {
        let event = &case.event;
        let (Ok(plan), Ok(built)) = (event.relay_plan(&case.class_id), event.build_relay_assignments(&case.class_id)) else { continue };
        assert_eq!(plan.period(), Oracle { event }.period(&case.leg_courses()), "{}", case.context());
        let teams = event.teams_of(&case.class_id);
        let per_team: Vec<Vec<&Variation>> = teams
            .iter()
            .map(|team| {
                let mut legs: Vec<&TeamLegAssignment> = built.iter().filter(|assignment| assignment.team == team.id).collect();
                legs.sort_by_key(|assignment| assignment.leg);
                legs.into_iter().map(|assignment| &assignment.variation).collect()
            })
            .collect();
        let limit = plan.period().min(teams.len());
        for t in 0..limit {
            for u in (t + 1)..limit {
                assert_ne!(per_team[t], per_team[u], "teams {t} and {u}\n{}", case.context());
                checked_pairs += 1;
            }
        }
        for division in plan.divisions.iter().filter(|division| division.branches >= 2) {
            let maps: Vec<Vec<Option<usize>>> = (0..division.branches)
                .map(|phase| (0..division.runners).map(|rank| RelayRotation::branch_index(rank, phase, division.branches)).collect())
                .collect();
            assert_eq!(distinct_count(maps), division.branches, "{}", case.context());
        }
        for count in plan.loop_branch_counts.values().copied().filter(|count| *count >= 2) {
            let branches: Vec<BranchID> = (0..count).map(|index| BranchID::new(format!("b{index}"))).collect();
            let orders: Vec<Vec<BranchID>> = (0..count).map(|team_index| RelayRotation::loop_order(0, team_index, &branches)).collect();
            assert_eq!(distinct_count(orders), count, "{}", case.context());
        }
    }
    assert!(checked_pairs > 20, "{checked_pairs}");
}
