mod support;

use omstr_edit::fork_editing::loop_of;
use omstr_edit::relay_specification::{RelaySpecification, RelaySpecificationError};
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{BranchID, ForkID, ForkingError, LoopID};
use omstr_model::primitives::{MapPoint, MapRect};
use support::ids;

fn base() -> Event {
    let mut event = Event::new("Base", 10000);
    let mut codes: Vec<(String, ControlKind)> = vec![("S1".into(), ControlKind::Start), ("F1".into(), ControlKind::Finish)];
    codes.extend((31..=40).map(|code| (code.to_string(), ControlKind::Control)));
    event.controls = codes
        .iter()
        .enumerate()
        .map(|(index, item)| {
            Control::new(ControlID::new(format!("id-{}", item.0)), item.0.clone(), item.1, MapPoint::new(index as f64 * 10.0, (index % 3) as f64 * -7.0))
        })
        .collect();
    let mut template = Course::new(CourseID::new("template"), "Template", 7500);
    template.print_area = Some(MapRect::new(0.0, -100.0, 200.0, 0.0));
    event.courses = vec![template.clone()];
    event.classes = vec![CompetitionClass { id: CompetitionClassID::new("m21"), name: "M21".into(), course_id: Some(template.id), relay_legs: None }];
    event
}

const TEXT: &str = "# a comment\nprint-like Template\nfork K = 33 | 34   # two branches\nfork F = 35 @K 36 | 37\nloop L at 38 = 39 | 40\ncourse A = S1 31 @F 32 %L F1\ncourse B = S1 31 @F 32 F1\nrelay R legs A A B B teams 4\n";

fn build(text: &str) -> Result<Event, RelaySpecificationError> {
    RelaySpecification::parse(text)?.build(&base(), &mut ids)
}

#[test]
fn a_specification_builds_forks_loops_leg_courses_and_teams_from_the_project_controls() {
    let event = build(TEXT).unwrap();
    assert_eq!(event.courses.iter().map(|course| course.name.as_str()).collect::<Vec<_>>(), vec!["A", "B"]);
    assert_eq!(event.courses.iter().map(|course| course.print_scale).collect::<Vec<_>>(), vec![7500, 7500]);
    assert_eq!(event.courses[0].print_area, base().courses[0].print_area);
    assert_eq!(event.courses.iter().map(|course| course.kind).collect::<Vec<_>>(), vec![CourseKind::RelayLeg, CourseKind::RelayLeg]);
    assert_eq!(event.classes.iter().map(|class| class.name.as_str()).collect::<Vec<_>>(), vec!["R"]);
    let legs: Vec<Option<CourseID>> = event.classes[0].relay_legs.as_ref().unwrap().iter().map(|leg| leg.course_id.clone()).collect();
    assert_eq!(legs, ["A", "A", "B", "B"].map(|name| Some(CourseID::new(name))).to_vec());
    assert_eq!(event.teams.iter().map(|team| team.number).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    assert_eq!(event.forks().iter().map(|fork| fork.id.clone()).collect::<Vec<_>>(), vec![ForkID::new("K"), ForkID::new("F")]);
    assert_eq!(event.fork(&ForkID::new("F")).unwrap().branches[0].elements.len(), 3);
    let CourseElement::Loop(found) = &event.courses[0].elements[4] else { panic!("expected a loop") };
    assert_eq!(found.center.control_id, ControlID::new("id-38"));
    assert_eq!(found.branches.iter().map(|branch| branch.id.clone()).collect::<Vec<_>>(), vec![BranchID::new("L-1"), BranchID::new("L-2")]);
    let mut placed: Vec<CourseControlID> = event.courses.iter().flat_map(|course| course.course_controls().into_iter().map(|control| control.id.clone())).collect();
    for fork in event.forks() {
        for branch in &fork.branches {
            placed.extend(branch.elements.iter().filter_map(|element| element.control().map(|control| control.id.clone())));
        }
    }
    let unique: std::collections::HashSet<_> = placed.iter().cloned().collect();
    assert_eq!(unique.len(), placed.len());
    assert_eq!(event.variations(&event.courses[0]).unwrap().variations.len(), 3 * 2);
    assert!(event.relay_plan(&event.classes[0].id).is_ok());
}

#[test]
fn mistakes_are_reported_with_their_line() {
    let cases: Vec<(&str, usize, String)> = vec![
        ("course A = S1 99 F1", 1, "no control with code 99 in the project".into()),
        ("fork K = 31 | 32\ncourse A = S1 @X F1", 2, "no fork named X".into()),
        ("course A = S1 %L F1", 1, "no loop named L".into()),
        ("print-like Nothing", 1, "no course named Nothing in the project".into()),
        ("course A = S1 F1\nrelay R legs A Z teams 2", 2, "no course named Z in this specification".into()),
        ("\n\nshuffle A", 3, "unknown statement shuffle".into()),
        ("relay R legs teams 2", 1, "expected: relay NAME legs COURSE ... teams COUNT".into()),
        ("fork K = 31 @K | 32\ncourse A = S1 @K F1", 1, ForkingError::ContainsItself(ForkID::new("K")).message()),
    ];
    for (text, line, message) in cases {
        assert_eq!(build(text).unwrap_err(), RelaySpecificationError { line, message }, "{text}");
    }
}

#[test]
fn a_mass_start_line_builds_an_individual_course_and_numbered_competitors() {
    let event = build("loop L at 38 = 39 | 40\nindividual-course M = S1 31 %L 32 F1\nmass M21E course M competitors 5\n").unwrap();
    assert_eq!(event.courses.iter().map(|course| course.kind).collect::<Vec<_>>(), vec![CourseKind::Individual]);
    assert_eq!(event.classes.iter().map(|class| class.name.as_str()).collect::<Vec<_>>(), vec!["M21E"]);
    assert_eq!(event.classes[0].course_id, Some(CourseID::new("M")));
    assert!(!event.classes[0].is_relay());
    let names: Vec<String> = event.competitors_of(&event.classes[0].id).iter().map(|found| found.name.clone()).collect();
    assert_eq!(names, (1..=5).map(|number| format!("競技者 {number}")).collect::<Vec<_>>());
    assert_eq!(event.individual_plan(&event.classes[0].id).unwrap().variations.len(), 2);
}

#[test]
fn mass_start_mistakes_are_reported_with_their_line() {
    let cases: Vec<(&str, usize, &str)> = vec![
        ("mass M course", 1, "expected: mass NAME course COURSE competitors COUNT"),
        ("individual-course M = S1 F1\nmass M21 course X competitors 3", 2, "no course named X in this specification"),
        ("individual-course M S1 F1", 1, "expected: individual-course NAME ... = ..."),
    ];
    for (text, line, message) in cases {
        assert_eq!(build(text).unwrap_err(), RelaySpecificationError { line, message: message.to_string() }, "{text}");
    }
}

#[test]
fn a_crlf_line_ending_counts_as_two_lines_so_the_reported_line_number_doubles() {
    let error = build("fork K = 31 | 32\r\ncourse A = S1 99 F1").unwrap_err();
    assert_eq!(error, RelaySpecificationError { line: 3, message: "no control with code 99 in the project".to_string() });
}

#[test]
fn a_tab_does_not_separate_words_but_a_full_width_space_around_a_comment_is_trimmed() {
    let error = build("course\tA = S1 F1").unwrap_err();
    assert_eq!(error, RelaySpecificationError { line: 1, message: "unknown statement course\tA".to_string() });
    let event = build("\u{3000}course A = S1 F1\u{3000}# note").unwrap();
    assert_eq!(event.courses.len(), 1);
    assert_eq!(build("\u{3000}\t# only a comment").unwrap().courses.len(), 0);
}

#[test]
fn control_codes_and_names_match_under_canonical_equivalence() {
    let mut event = base();
    event.controls.push(Control::new(ControlID::new("accent"), "\u{00E9}1", ControlKind::Control, MapPoint::new(0.0, 0.0)));
    let text = "course A = S1 e\u{0301}1 F1\nrelay R legs A teams 1\nprint-like Template\n";
    let built = RelaySpecification::parse(text).unwrap().build(&event, &mut ids).unwrap();
    assert_eq!(built.courses[0].course_controls()[1].control_id, ControlID::new("accent"));
    let decomposed_course = "course \u{00E9}Course = S1 F1\nrelay R legs e\u{0301}Course teams 1\n";
    assert!(RelaySpecification::parse(decomposed_course).unwrap().build(&event, &mut ids).is_ok());
}

#[test]
fn ids_come_from_the_names_exactly_as_swift_builds_them() {
    let event = build(TEXT).unwrap();
    let found = loop_of(&event, &LoopID::new("L")).unwrap();
    assert_eq!(found.id, LoopID::new("L"));
    assert_eq!(event.fork(&ForkID::new("K")).unwrap().branches.iter().map(|branch| branch.id.raw_value().to_string()).collect::<Vec<_>>(), vec!["K-1", "K-2"]);
    assert_eq!(event.fork(&ForkID::new("F")).unwrap().branches.iter().map(|branch| branch.id.raw_value().to_string()).collect::<Vec<_>>(), vec!["F-1", "F-2"]);
    assert_eq!(event.classes[0].id, CompetitionClassID::new("R"));
    assert_eq!(event.courses.iter().map(|course| course.id.raw_value().to_string()).collect::<Vec<_>>(), vec!["A", "B"]);
    let top_level: Vec<String> = event.courses[0].course_controls().iter().map(|control| control.id.raw_value().to_string()).collect();
    assert_eq!(top_level, vec!["A-6", "A-7", "A-8", "A-12"]);
    let CourseElement::Loop(looped) = &event.courses[0].elements[4] else { panic!("expected a loop") };
    assert_eq!(looped.center.id, CourseControlID::new("A-11"));
    let in_loop: Vec<String> = looped.branches.iter().flat_map(|branch| branch.elements.iter().filter_map(|element| element.control().map(|control| control.id.raw_value().to_string()))).collect();
    assert_eq!(in_loop, vec!["A-9", "A-10"]);
    let in_fork: Vec<Vec<String>> = event
        .fork(&ForkID::new("F"))
        .unwrap()
        .branches
        .iter()
        .map(|branch| branch.elements.iter().filter_map(|element| element.control().map(|control| control.id.raw_value().to_string())).collect())
        .collect();
    assert_eq!(in_fork, vec![vec!["F-3".to_string(), "F-4".to_string()], vec!["F-5".to_string()]]);
}

fn chain_of_loops(levels: usize) -> String {
    let mut text = String::new();
    for level in 1..=levels {
        if level < levels {
            text.push_str(&format!("loop L{level} at {} = %L{} | 40\n", 30 + level, level + 1));
        } else {
            text.push_str(&format!("loop L{level} at {} = 39 | 40\n", 30 + level));
        }
    }
    text.push_str("course A = S1 %L1 F1\n");
    text
}

#[test]
fn loops_nest_five_deep_and_the_sixth_level_is_refused_with_its_line() {
    let five = build(&chain_of_loops(5)).unwrap();
    let mut depth = 0;
    let mut elements = five.courses[0].elements.clone();
    while let Some(CourseElement::Loop(found)) = elements.iter().find(|element| matches!(element, CourseElement::Loop(_))).cloned() {
        depth += 1;
        elements = found.branches[0].elements.clone();
    }
    assert_eq!(depth, 5);
    assert_eq!(build(&chain_of_loops(6)).unwrap_err(), RelaySpecificationError { line: 6, message: "loops nest too deeply".to_string() });
    assert_eq!(build(&chain_of_loops(7)).unwrap_err(), RelaySpecificationError { line: 6, message: "loops nest too deeply".to_string() });
}
