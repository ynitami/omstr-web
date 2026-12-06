use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
use omstr_edit::press_rules::Stage;
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::course_mask::MaskEditID;
use omstr_model::event::{Course, CourseControlID, CourseID, Event};
use omstr_model::forking::ForkID;
use omstr_model::sheet::SheetID;

fn event() -> Event {
    let mut event = Event::new("Labels", 10000);
    event.courses = vec![Course::new(CourseID::new("A"), "Aコース", 10000), Course::new(CourseID::new("B"), "Bコース", 10000)];
    event
}

fn destination(target: FindingTarget, stage: Stage, course: Option<&str>) -> FindingDestination {
    FindingDestination { stage, course: course.map(CourseID::new), target, location: None }
}

fn targets() -> Vec<(&'static str, FindingTarget)> {
    let placed = CourseControlID::new("p");
    vec![
        ("control", FindingTarget::Control(placed.clone())),
        ("leg", FindingTarget::Leg { from: placed.clone(), to: placed }),
        ("fork", FindingTarget::Fork(ForkID::new("f"))),
        ("relayClass", FindingTarget::RelayClass(CompetitionClassID::new("r"))),
        ("maskEdit", FindingTarget::MaskEdit(MaskEditID::new("m"))),
        ("sheetWindow", FindingTarget::SheetWindow(SheetID::new("s"), None)),
        ("splitRanges", FindingTarget::SplitRanges(CourseID::new("A"))),
        ("printArea", FindingTarget::PrintArea(CourseID::new("A"))),
    ]
}

#[test]
fn every_target_reads_as_swift_wrote_it_in_the_current_course_in_another_course_and_with_no_course() {
    let event = event();
    let current = CourseID::new("A");
    let expected: [(&str, [&str; 3]); 8] = [
        ("control", ["段階 2 で直す →", "コース Bコース に替えて直す →", "段階 2 で直す →"]),
        ("leg", ["段階 2 で直す →", "コース Bコース に替えて直す →", "段階 2 で直す →"]),
        ("fork", ["段階 2 で見る →", "コース Bコース に替えて見る →", "段階 2 で見る →"]),
        ("relayClass", ["割り当てを見る →", "コース Bコース に替えて見る →", "割り当てを見る →"]),
        ("maskEdit", ["段階 2 で直す →", "コース Bコース に替えて直す →", "段階 2 で直す →"]),
        ("sheetWindow", ["紙で見る →", "紙で見る →", "紙で見る →"]),
        ("splitRanges", ["分割範囲を見る →", "分割範囲を見る →", "分割範囲を見る →"]),
        ("printArea", ["印刷範囲を見る →", "印刷範囲を見る →", "印刷範囲を見る →"]),
    ];
    for ((name, target), (expected_name, labels)) in targets().into_iter().zip(expected) {
        assert_eq!(name, expected_name);
        let same = destination(target.clone(), Stage::Course, Some("A")).label(&event, Some(&current));
        let other = destination(target.clone(), Stage::Course, Some("B")).label(&event, Some(&current));
        let none = destination(target, Stage::Course, None).label(&event, Some(&current));
        assert_eq!([same, other, none], labels.map(str::to_string), "{name}");
    }
}

#[test]
fn the_stage_number_and_an_unknown_course_name_come_into_the_label() {
    let event = event();
    let target = FindingTarget::Control(CourseControlID::new("p"));
    for (stage, number) in [(Stage::Map, 1), (Stage::Course, 2), (Stage::WhiteAndSpecial, 3), (Stage::Output, 4)] {
        let label = destination(target.clone(), stage, Some("A")).label(&event, Some(&CourseID::new("A")));
        assert_eq!(label, format!("段階 {number} で直す →"));
    }
    assert_eq!(destination(target.clone(), Stage::Course, Some("A")).label(&event, None), "コース Aコース に替えて直す →");
    assert_eq!(destination(target, Stage::Course, Some("gone")).label(&event, Some(&CourseID::new("A"))), "コース ? に替えて直す →");
}
