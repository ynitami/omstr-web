#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/iof_relay_sample.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod iof_relay_sample;

use std::collections::BTreeSet;

use golden_scenes::japanese_library;
use iof_relay_sample::{counting_random, iof_sample_event};
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{Branch, BranchID, Loop, LoopID};
use omstr_model::primitives::MapPoint;
use omstr_pdf::export::assignment_pdf;
use omstr_pdf::sheets::{assignment_sheets, variation_sheets, ExportPaths};

fn mass() -> CompetitionClassID {
    CompetitionClassID::new("mass")
}

fn placed(id: &str, tag: &str) -> CourseElement {
    CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}@{tag}")), ControlID::new(id)))
}

fn wing(id: &str, control: &str) -> Branch {
    Branch { id: BranchID::new(id), elements: vec![placed(control, id)] }
}

fn mass_start() -> Event {
    let mut event = iof_sample_event();
    for (index, code) in ["33", "34", "35", "36"].iter().enumerate() {
        let position = MapPoint::new(120.0 + 20.0 * index as f64, -40.0 - 15.0 * (index % 3) as f64);
        event.controls.push(Control::new(ControlID::new(*code), *code, ControlKind::Control, position));
    }
    let center = CourseControl::new(CourseControlID::new("c32@center"), ControlID::new("c32"));
    let wings = Loop { id: LoopID::new("wings"), center, branches: vec![wing("w1", "33"), wing("w2", "34"), wing("w3", "35")] };
    let mut course = Course::new(CourseID::new("Mass"), "Mass", 10000);
    course.elements = vec![placed("s1", "start"), CourseElement::Loop(wings), placed("36", "after"), placed("f1", "finish")];
    event.courses.push(course);
    event.classes.push(CompetitionClass { id: mass(), name: "M21E".to_owned(), course_id: Some(CourseID::new("Mass")), relay_legs: None });
    event.add_competitors(7, &mass(), Some(101), &mut counting_random());
    event.assign_individuals(&mass()).expect("an assignment");
    event
}

#[test]
fn each_competitor_is_listed_with_the_map_file_of_their_variation() {
    let event = mass_start();
    let course = event.course(&CourseID::new("Mass")).expect("the course").clone();
    let assignments = event.competitor_assignments_of(&mass());
    assert_eq!(assignments.len(), 7);
    let first = assignments[0];
    let person = event.competitor(&first.competitor).expect("the competitor");
    assert_eq!((person.number, person.name.as_str()), (Some(101), "競技者 101"));
    let variation_titles: Vec<String> = variation_sheets(&event, &course).expect("variations").sheets.into_iter().map(|sheet| sheet.title).collect();
    let used: BTreeSet<String> = assignments.iter().map(|assignment| event.variation_name(&course, &assignment.variation)).collect();
    assert!(used.iter().all(|name| variation_titles.contains(name)), "{used:?} {variation_titles:?}");
    let sheets = assignment_sheets(&event, &mass()).expect("assignment sheets");
    assert!(sheets.notices.is_empty(), "{:?}", sheets.notices);
    assert_eq!(sheets.sheets.iter().map(|sheet| sheet.title.clone()).collect::<BTreeSet<_>>(), used);
    let first_name = event.variation_name(&course, &first.variation);
    let first_sheet = sheets.sheets.iter().find(|sheet| sheet.title == first_name).expect("the sheet of the first competitor");
    assert_eq!(ExportPaths::variation(first_sheet), format!("variations/{first_name}.pdf"));
    let written = assignment_pdf(&event, &mass(), &[], &japanese_library()).expect("the assignment PDF");
    assert_eq!(written.name, "M21E.pdf");
    assert_eq!(written.pages, used.len());
}
