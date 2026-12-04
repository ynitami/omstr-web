#[path = "support/forking_event.rs"]
mod forking_event;

use std::collections::BTreeSet;

use forking_event::ForkingEvent;
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::{ControlID, CourseControl, CourseControlID, CourseElement, Event, RuleSetReference};
use omstr_model::forking::{Branch, BranchID, ForkID, Loop, LoopID};
use omstr_model::relay::{RelayLeg, TeamID};
use omstr_rules::{FindingSubject, ForkingChecker, RuleFinding, RuleSet, Severity};
use serde_json::json;

fn checker() -> ForkingChecker {
    ForkingChecker::new(&RuleSet::bundled(&RuleSetReference::current()).expect("bundled")).expect("version 2 has forking rows")
}

fn with_rule<'a>(findings: &'a [RuleFinding], rule: &str) -> Vec<&'a RuleFinding> {
    findings.iter().filter(|finding| finding.rule_id == rule).collect()
}

fn rule_ids(findings: &[RuleFinding]) -> Vec<&str> {
    findings.iter().map(|finding| finding.rule_id.as_str()).collect()
}

#[test]
fn both_versions_of_the_course_checks_are_bundled() {
    let one = RuleSet::bundled(&RuleSetReference::course_checks_version_one()).expect("bundled");
    let two = RuleSet::bundled(&RuleSetReference::current()).expect("bundled");
    assert_eq!(one.reference(), RuleSetReference::new("omstr.course-checks", 1));
    assert_eq!(two.reference(), RuleSetReference::new("omstr.course-checks", 2));
    assert!(one.forking.is_none());
    assert!(two.forking.is_some());
    assert_eq!(RuleSet::bundled_references(), vec![one.reference(), two.reference()]);
}

#[test]
fn version_two_keeps_every_row_of_version_one_and_adds_the_forking_rows() {
    let one = RuleSet::bundled(&RuleSetReference::course_checks_version_one()).expect("bundled");
    let mut two = RuleSet::bundled(&RuleSetReference::current()).expect("bundled");
    let forking = two.forking.clone().expect("version 2 has forking rows");
    assert_eq!(
        [&forking.relay_fairness.id, &forking.relay_leg_order.id, &forking.branch_length.id, &forking.common_finish.id, &forking.individual_fork.id],
        ["relay-fairness", "relay-leg-order", "fork-branch-length", "relay-common-finish", "individual-fork"]
    );
    assert!(forking.sources().iter().all(|source| source.url.starts_with("https://")));
    assert!(forking.relay_fairness.sources.iter().any(|source| source.clause.contains("JOA 13.6")));
    assert!(forking.individual_fork.sources.iter().any(|source| source.clause.contains("16.7")));
    two.id = one.id.clone();
    two.version = one.version;
    two.title = one.title.clone();
    two.checked = one.checked.clone();
    two.forking = None;
    assert_eq!(two, one);
}

#[test]
fn the_newest_bundled_version_is_offered_only_to_older_references_of_the_same_rule_set() {
    assert_eq!(RuleSet::newest_bundled(&RuleSetReference::course_checks_version_one()), Some(RuleSetReference::current()));
    assert_eq!(RuleSet::newest_bundled(&RuleSetReference::current()), None);
    assert_eq!(RuleSet::newest_bundled(&RuleSetReference::new("other", 1)), None);
}

#[test]
fn the_branch_length_threshold_needs_both_the_ratio_and_the_minimum_difference() {
    let row = RuleSet::bundled(&RuleSetReference::current()).expect("bundled").forking.expect("forking rows").branch_length;
    assert_eq!(row.difference_ratio, 0.05);
    assert_eq!(row.minimum_difference_metres, 50.0);
    assert!(!row.reports(2000.0, 2090.0));
    assert!(row.reports(2000.0, 2110.0));
    assert!(!row.reports(300.0, 340.0));
    assert!(row.reports(300.0, 360.0));
}

#[test]
fn version_one_has_no_forking_checker() {
    assert!(ForkingChecker::new(&RuleSet::bundled(&RuleSetReference::course_checks_version_one()).expect("bundled")).is_none());
}

#[test]
fn a_fairly_assigned_relay_has_no_findings() {
    let (mut f, course, relay) = ForkingEvent::balanced_relay(20.0);
    f.event.assign_relay(&relay).expect("a fair relay");
    assert_eq!(checker().check(&f.event, &course), vec![]);
}

#[test]
fn a_relay_with_teams_but_no_assignments_is_reported() {
    let (f, course, _) = ForkingEvent::balanced_relay(20.0);
    let findings = checker().check(&f.event, &course);
    assert_eq!(rule_ids(&findings), vec!["relay-fairness"]);
    assert_eq!(findings[0].subject, FindingSubject::RelayClass(CompetitionClassID::new("Relay")));
}

#[test]
fn an_indivisible_fork_is_a_fairness_warning_with_the_models_reason() {
    let mut f = ForkingEvent::new();
    let branches = vec![vec![f.c("31", 10.0, 10.0)], vec![f.c("32", 20.0, -10.0)], vec![f.c("34", 15.0, 0.0)]];
    let split = f.fork("x", branches);
    let elements = vec![f.c("S1", 0.0, 0.0), split, f.c("33", 30.0, 0.0), f.c("F1", 40.0, 0.0)];
    let course = f.course("Leg", elements);
    f.relay("Relay", &[&course, &course], 2);
    let all = checker().check(&f.event, &course);
    let findings = with_rule(&all, "relay-fairness");
    assert_eq!(findings[0].severity, Severity::Warning);
    assert!(findings.iter().any(|finding| finding.message.contains("割り切れません")), "{findings:?}");
}

#[test]
fn a_shape_violation_is_reported_as_fairness_and_the_model_still_refuses_to_assign() {
    let mut f = ForkingEvent::new();
    let branches = vec![vec![f.c("31", 10.0, 10.0)], vec![f.c("32", 20.0, -10.0)]];
    let split = f.fork("x", branches);
    let first_elements = vec![f.c("S1", 0.0, 0.0), split.clone(), f.c("33", 30.0, 0.0), f.c("F1", 40.0, 0.0)];
    let first = f.course("Leg1", first_elements);
    let second_elements = vec![f.c("S1", 0.0, 0.0), split, f.c("35", 35.0, 0.0), f.c("F1", 40.0, 0.0)];
    let second = f.course("Leg2", second_elements);
    let relay = f.relay("Relay", &[&first, &second], 2);
    let all = checker().check(&f.event, &first);
    let findings = with_rule(&all, "relay-fairness");
    assert!(findings.iter().any(|finding| finding.message.contains("直前・直後")), "{findings:?}");
    assert!(f.event.assign_relay(&relay).is_err());
}

#[test]
fn an_assignment_left_over_after_the_legs_changed_breaks_the_leg_order() {
    let (mut f, course, relay) = ForkingEvent::balanced_relay(20.0);
    f.event.assign_relay(&relay).expect("a fair relay");
    let elements = vec![f.c("S1", 0.0, 0.0), CourseElement::Fork(ForkID::new("x")), f.c("33", 30.0, 0.0), f.c("F1", 40.0, 0.0)];
    let other = f.course("Other", elements);
    let class = f.event.classes.iter_mut().find(|class| class.id == relay).expect("the relay class");
    class.relay_legs = Some(vec![RelayLeg { course_id: Some(course.id.clone()) }, RelayLeg { course_id: Some(other.id.clone()) }]);
    let findings = checker().check(&f.event, &course);
    assert_eq!(rule_ids(&findings).into_iter().collect::<BTreeSet<_>>(), BTreeSet::from(["relay-leg-order"]), "{findings:?}");
    assert!(findings.iter().all(|finding| finding.message.contains("第 2 走のコースがクラスの走順と違います")));
}

#[test]
fn a_team_running_one_branch_twice_is_a_fairness_warning() {
    let (mut f, course, relay) = ForkingEvent::balanced_relay(20.0);
    f.event.assign_relay(&relay).expect("a fair relay");
    let legs = &f.event.assignments.team_legs;
    let second = legs.iter().position(|leg| leg.team == TeamID::new("Relay-2") && leg.leg == 2).expect("leg 2");
    let first = legs.iter().find(|leg| leg.team == TeamID::new("Relay-2") && leg.leg == 1).expect("leg 1").variation.clone();
    f.event.assignments.team_legs[second].variation = first;
    let findings = checker().check(&f.event, &course);
    assert_eq!(rule_ids(&findings), vec!["relay-fairness"], "{findings:?}");
    assert!(findings[0].message.contains("区間の集まり"));
}

#[test]
fn branches_of_very_different_length_are_a_notice() {
    let (even, even_course, _) = ForkingEvent::balanced_relay(10.0);
    assert!(with_rule(&checker().check(&even.event, &even_course), "fork-branch-length").is_empty());
    let (uneven, course, _) = ForkingEvent::balanced_relay(90.0);
    let all = checker().check(&uneven.event, &course);
    let finding = with_rule(&all, "fork-branch-length")[0];
    assert_eq!(finding.severity, Severity::Notice);
    assert_eq!(finding.subject, FindingSubject::Fork(ForkID::new("x")));
    assert!(finding.message.contains("A 365 m"), "{}", finding.message);
}

#[test]
fn the_branch_length_runs_from_the_control_before_the_fork_to_the_control_after_it() {
    let (f, course, _) = ForkingEvent::balanced_relay(10.0);
    let lengths = f.event.branch_lengths(&ForkID::new("x"), &course).expect("branch lengths");
    let expected = (200.0f64.sqrt() + 500.0f64.sqrt()) * 10.0;
    assert_eq!(lengths.iter().map(|length| length.branch.clone()).collect::<Vec<_>>(), vec![BranchID::new("x-1"), BranchID::new("x-2")]);
    assert!((lengths[0].length.metres - expected).abs() <= 0.01);
    assert!((lengths[1].length.metres - expected).abs() <= 0.01);
}

#[test]
fn the_last_leg_must_end_with_controls_everyone_runs() {
    let mut f = ForkingEvent::new();
    let branches = vec![vec![f.c("31", 10.0, 10.0)], vec![f.c("32", 20.0, -10.0)]];
    let split = f.fork("x", branches);
    let first_elements = vec![f.c("S1", 0.0, 0.0), split.clone(), f.c("33", 30.0, 0.0), f.c("F1", 40.0, 0.0)];
    let first = f.course("Leg1", first_elements);
    let last_elements = vec![f.c("S1", 0.0, 0.0), f.c("33", 30.0, 0.0), split, f.c("F1", 40.0, 0.0)];
    let last = f.course("Leg2", last_elements);
    f.relay("Relay", &[&first, &last], 2);
    assert!(with_rule(&checker().check(&f.event, &first), "relay-common-finish").is_empty());
    let all = checker().check(&f.event, &last);
    let findings = with_rule(&all, "relay-common-finish");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Warning);
}

#[test]
fn a_fork_on_an_individual_course_is_a_warning_but_a_loop_is_not() {
    let mut f = ForkingEvent::new();
    let branches = vec![vec![f.c("31", 10.0, 10.0)], vec![f.c("32", 20.0, -10.0)]];
    let split = f.fork("x", branches);
    let forked_elements = vec![f.c("S1", 0.0, 0.0), split, f.c("33", 30.0, 0.0), f.c("F1", 40.0, 0.0)];
    let forked = f.course("Mass", forked_elements);
    let found = Loop {
        id: LoopID::new("l"),
        center: CourseControl::new(CourseControlID::new("33@loop"), ControlID::new("33")),
        branches: vec![
            Branch { id: BranchID::new("l-1"), elements: vec![f.c("31", 10.0, 10.0)] },
            Branch { id: BranchID::new("l-2"), elements: vec![f.c("32", 20.0, -10.0)] },
        ],
    };
    let looped_elements = vec![f.c("S1", 0.0, 0.0), CourseElement::Loop(found), f.c("F1", 40.0, 0.0)];
    let looped = f.course("Butterfly", looped_elements);
    let all = checker().check(&f.event, &forked);
    let findings = with_rule(&all, "individual-fork");
    assert_eq!(findings.iter().map(|finding| finding.subject.clone()).collect::<Vec<_>>(), vec![FindingSubject::Fork(ForkID::new("x"))]);
    assert_eq!(findings[0].severity, Severity::Warning);
    assert_eq!(checker().check(&f.event, &looped), vec![]);
}

#[test]
fn a_relay_whose_forks_cannot_be_catalogued_reports_the_models_reason() {
    let (f, course, _) = ForkingEvent::balanced_relay(20.0);
    let mut object = serde_json::to_value(&f.event).expect("an encodable event");
    object["forks"][0]["branches"][0]["elements"] = json!([{"control": {"id": "x", "controlID": "31", "circleGaps": []}}, {"fork": "x"}]);
    let cyclic: Event = serde_json::from_value(object).expect("a decodable event");
    assert!(cyclic.fork_catalog().is_err());
    let findings = checker().check(&cyclic, &course);
    let fairness = with_rule(&findings, "relay-fairness");
    assert_eq!(fairness[0].message, format!("リレー Relay: {}", cyclic.forking_problems()[0].message()));
    assert!(fairness.iter().any(|finding| finding.message.ends_with("チームはありますが、割り当てがまだ作られていません")));
    assert!(with_rule(&findings, "fork-branch-length").is_empty());
}
