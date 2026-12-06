mod support;

use omstr_edit::course_checks::CourseChecks;
use omstr_edit::finding_summary::{control_id_of, findings_of_every_course, Cancelled, FindingObject};
use omstr_edit::fork_editing::{insert_at, insert_fork, ElementContainer, ElementLocation};
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, RuleSetReference,
};
use omstr_model::control_description::ControlDescription;
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use omstr_model::primitives::MapPoint;
use omstr_path::Point;
use omstr_rules::{FeatureOrigin, FeaturePolyline, FeatureShape, MapFeature, RuleSetError};
use support::ids;

fn placed(code: &str) -> CourseElement {
    CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{code}-p")), ControlID::new(code)))
}

fn forked_individual_event(rule_set: RuleSetReference) -> (Event, Course) {
    let mut event = Event::new("Mass", 10000);
    event.rule_set = rule_set;
    let codes = [("S1", ControlKind::Start, 0.0), ("31", ControlKind::Control, 10.0), ("32", ControlKind::Control, 20.0), ("33", ControlKind::Control, 30.0), ("F1", ControlKind::Finish, 40.0)];
    event.controls = codes
        .iter()
        .map(|(code, kind, x)| Control::new(ControlID::new(*code), *code, *kind, MapPoint::new(*x, if *code == "31" { 10.0 } else { 0.0 })))
        .collect();
    event
        .set_fork(Fork {
            id: ForkID::new("x"),
            branches: vec![
                Branch { id: BranchID::new("x-1"), elements: vec![placed("31")] },
                Branch { id: BranchID::new("x-2"), elements: vec![placed("32")] },
            ],
        })
        .unwrap();
    let mut course = Course::new(CourseID::new("M"), "M", 10000);
    course.elements = vec![placed("S1"), CourseElement::Fork(ForkID::new("x")), placed("33"), placed("F1")];
    event.courses = vec![course.clone()];
    (event, course)
}

#[test]
fn the_individual_fork_warning_comes_only_from_version_two() {
    let (one, course) = forked_individual_event(RuleSetReference::course_checks_version_one());
    assert!(!CourseChecks::new(&one, vec![]).findings(&one, &course).iter().any(|found| found.rule_id == "individual-fork"));
    let (two, _) = forked_individual_event(RuleSetReference::current());
    assert!(CourseChecks::new(&two, vec![]).findings(&two, &course).iter().any(|found| found.rule_id == "individual-fork"));
}

#[test]
fn an_unbundled_rule_set_is_reported_instead_of_silently_checking_nothing() {
    let missing = RuleSetReference::new("omstr.course-checks", 99);
    let (event, course) = forked_individual_event(missing.clone());
    let checks = CourseChecks::new(&event, vec![]);
    assert!(checks.rule_set.is_none());
    assert_eq!(checks.rule_set_error, Some(RuleSetError::Missing(missing)));
    assert_eq!(checks.findings(&event, &course), vec![]);
}

fn two_course_event() -> Event {
    let mut event = Event::new("Test", 10000);
    let start = Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0));
    let mut shared = Control::new(ControlID::new("a"), "31", ControlKind::Control, MapPoint::new(100.0, 0.0));
    shared.description = ControlDescription::default();
    let mut own = Control::new(ControlID::new("b"), "32", ControlKind::Control, MapPoint::new(100.0, 80.0));
    own.description = ControlDescription { feature: Some("1.13".to_string()), ..ControlDescription::default() };
    event.controls = vec![start, shared, own];
    let course = |id: &str, controls: &[&str]| {
        let mut course = Course::new(CourseID::new(id), id, 10000);
        course.elements = controls.iter().enumerate().map(|(index, control)| {
            CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}-{index}")), ControlID::new(*control)))
        }).collect();
        course
    };
    event.courses = vec![course("A", &["s", "a", "b"]), course("B", &["s", "a"])];
    event
}

fn no_stop() -> impl FnMut() -> bool {
    || false
}

#[test]
fn a_cancelled_check_of_every_course_stops_instead_of_finishing() {
    let event = two_course_event();
    let checks = CourseChecks::new(&event, vec![]);
    assert_eq!(findings_of_every_course(&checks, &event, &mut || true), Err(Cancelled));
}

#[test]
fn the_stop_question_is_asked_before_each_course_and_stopping_before_the_second_skips_its_findings() {
    let event = two_course_event();
    let checks = CourseChecks::new(&event, vec![]);
    let mut asked = 0;
    let finished = findings_of_every_course(&checks, &event, &mut || {
        asked += 1;
        false
    });
    assert!(finished.is_ok());
    assert_eq!(asked, 2);
    let mut asked = 0;
    let stopped = findings_of_every_course(&checks, &event, &mut || {
        asked += 1;
        asked == 2
    });
    assert_eq!(stopped, Err(Cancelled));
    assert_eq!(asked, 2);
}

#[test]
fn an_empty_shared_description_counts_once_and_names_both_courses() {
    let event = two_course_event();
    let merged = findings_of_every_course(&CourseChecks::new(&event, vec![]), &event, &mut no_stop()).unwrap();
    let missing: Vec<_> = merged.iter().filter(|found| found.finding().rule_id == "missing-description").collect();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].object, FindingObject::Control(ControlID::new("a")));
    assert_eq!(missing[0].courses(), vec![CourseID::new("A"), CourseID::new("B")]);
}

#[test]
fn a_shared_leg_through_a_forbidden_area_counts_once() {
    let event = two_course_event();
    let ring = FeaturePolyline::new(vec![Point::new(40.0, -5.0), Point::new(50.0, -5.0), Point::new(50.0, 5.0), Point::new(40.0, 5.0), Point::new(40.0, -5.0)]);
    let feature = MapFeature { origin: FeatureOrigin::Underlay { isom: 520, symbol: "520.0".to_string() }, shape: FeatureShape::Area { rings: vec![ring] } };
    let checks = CourseChecks::new(&event, vec![feature.clone()]);
    let raw: Vec<_> = event.courses.iter().flat_map(|course| checks.findings(&event, course)).filter(|found| found.rule_id == "forbidden-crossing").collect();
    assert_eq!(raw.len(), 2);
    let merged: Vec<_> = findings_of_every_course(&checks, &event, &mut no_stop()).unwrap().into_iter().filter(|found| found.finding().rule_id == "forbidden-crossing").collect();
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].object, FindingObject::Leg { from: ControlID::new("s"), to: ControlID::new("a"), feature: feature.origin });
    assert_eq!(merged[0].courses().len(), 2);
}

#[test]
fn a_fork_copy_of_a_control_maps_back_to_the_control() {
    let mut event = two_course_event();
    let course_id = CourseID::new("A");
    let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course_id.clone()), 2), 2, &mut ids).unwrap();
    let branch = event.fork(&fork).unwrap().branches[0].id.clone();
    insert_at(&mut event, &ControlID::new("a"), &ElementLocation::new(ElementContainer::Branch(branch), 0), &mut ids).unwrap();
    let course = event.course(&course_id).unwrap().clone();
    let in_branch = event.fork(&fork).unwrap().branches[0].elements[0].control().unwrap().id.clone();
    let copy = CourseControlID::new(format!("{}#1", in_branch.raw_value()));
    assert_eq!(control_id_of(&event, &copy, &course), Some(ControlID::new("a")));
}
