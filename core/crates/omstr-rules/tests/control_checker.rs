use omstr_model::control_description::ControlDescription;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_rules::{ControlChecker, FindingSubject, RuleFinding, RuleSet, Severity};

fn feature() -> ControlDescription {
    ControlDescription { feature: Some("1.3".to_string()), ..ControlDescription::default() }
}

fn event_with(codes: &[&str], description: ControlDescription) -> Event {
    let mut event = Event::new("Test", 10000);
    let mut controls = vec![Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint { x: 0.0, y: 0.0 })];
    for (index, code) in codes.iter().enumerate() {
        let mut control = Control::new(ControlID::new(format!("c{index}")), *code, ControlKind::Control, MapPoint { x: index as f64 * 10.0, y: 5.0 });
        control.description = description.clone();
        controls.push(control);
    }
    let mut course = Course::new(CourseID::new("A"), "A", 10000);
    course.elements = controls
        .iter()
        .map(|control| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("A-{}", control.id.raw_value())), control.id.clone())))
        .collect();
    event.controls = controls;
    event.courses = vec![course];
    event
}

fn checker(event: &Event) -> ControlChecker {
    ControlChecker::new(RuleSet::bundled(&event.rule_set).expect("the default rule set is bundled"))
}

fn run_with(codes: &[&str], description: ControlDescription) -> Vec<RuleFinding> {
    let event = event_with(codes, description);
    checker(&event).check(&event, &event.courses[0])
}

fn run(codes: &[&str]) -> Vec<RuleFinding> {
    run_with(codes, feature())
}

fn messages(findings: &[RuleFinding]) -> Vec<&str> {
    findings.iter().map(|finding| finding.message.as_str()).collect()
}

fn control_subject(id: &str) -> FindingSubject {
    FindingSubject::Control(CourseControlID::new(id))
}

#[test]
fn codes_from_31_up_that_read_the_same_upside_down_pass_without_findings() {
    assert_eq!(run(&["31", "45", "69", "88", "100"]), vec![]);
}

#[test]
fn a_code_below_31_is_a_warning() {
    let findings = run(&["30"]);
    assert_eq!(findings.iter().map(|finding| finding.severity).collect::<Vec<_>>(), vec![Severity::Warning]);
    assert_eq!(findings[0].rule_id, "control-code");
    assert_eq!(findings[0].subject, control_subject("A-c0"));
}

#[test]
fn a_missing_or_non_numeric_code_is_a_warning() {
    assert_eq!(messages(&run(&["", "A1"])), vec!["コードがありません", "コード A1 が番号ではありません"]);
}

#[test]
fn a_duplicate_code_is_a_warning_on_both_controls() {
    let findings = run(&["45", "45"]);
    assert_eq!(findings.iter().map(|finding| finding.subject.clone()).collect::<Vec<_>>(), vec![control_subject("A-c0"), control_subject("A-c1")]);
    assert!(findings.iter().all(|finding| finding.severity == Severity::Warning && finding.message.contains("ほかのコントロール")));
}

#[test]
fn a_code_that_reads_as_another_number_upside_down_is_a_notice() {
    let findings = run(&["161", "66", "61"]);
    assert_eq!(findings.iter().map(|finding| finding.severity).collect::<Vec<_>>(), vec![Severity::Notice; 3]);
    assert_eq!(
        messages(&findings),
        vec![
            "コード 161 は逆さまにすると 191 と読めます。フラッグの番号に下線を引きます",
            "コード 66 は逆さまにすると 99 と読めます。フラッグの番号に下線を引きます",
            "コード 61 は逆さまにすると 19 と読めます。フラッグの番号に下線を引きます",
        ]
    );
}

#[test]
fn a_control_without_a_description_is_a_warning_but_the_start_is_not_asked() {
    let findings = run_with(&["31"], ControlDescription::default());
    assert_eq!(findings.iter().map(|finding| finding.rule_id.as_str()).collect::<Vec<_>>(), vec!["missing-description"]);
    assert_eq!(findings[0].subject, control_subject("A-c0"));
    assert_eq!(findings[0].message, "定義が入っていません");
}

#[test]
fn a_description_without_a_feature_in_column_d_is_still_missing() {
    let findings = run_with(&["31"], ControlDescription { location: Some("11.1".to_string()), ..ControlDescription::default() });
    assert_eq!(messages(&findings), vec!["定義の D 欄（地物）が入っていません"]);
}

#[test]
fn a_control_visited_twice_is_reported_once() {
    let event = event_with(&["30"], feature());
    let mut course = event.courses[0].clone();
    course.elements.push(course.elements[1].clone());
    assert_eq!(checker(&event).check(&event, &course).len(), 1);
}
