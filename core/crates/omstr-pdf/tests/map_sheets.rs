#[path = "support/iof_relay_sample.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod iof_relay_sample;
#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;

use std::collections::HashSet;

use iof_relay_sample::IofRelaySample;
use omstr_model::course_layout::{CourseLayout, LayoutOwner};
use omstr_model::event::{ControlID, CourseID};
use omstr_model::forking::{BranchID, ForkID, ForkingLimits};
use omstr_model::primitives::MapRect;
use omstr_model::relay::Assignments;
use omstr_model::variations::{ForkChoice, Variation};
use omstr_pdf::course_map::write_sheets;
use omstr_pdf::geometry::PageGeometry;
use omstr_pdf::sheets::{course_sheet, file_name, team_leg_index, team_leg_pages, variation_sheets, MapSheetNotice};
use omstr_text::FontLibrary;

fn sample() -> IofRelaySample {
    let mut sample = IofRelaySample::forked();
    for course in &mut sample.event.courses {
        course.print_area = Some(MapRect { min_x: 0.0, min_y: -297.0, max_x: 297.0, max_y: 0.0 });
    }
    sample
}

fn drawn_controls(layout: &CourseLayout) -> HashSet<ControlID> {
    let controls = layout.course.course_controls();
    layout
        .items
        .iter()
        .filter_map(|item| match &item.owner {
            LayoutOwner::Control(id) => controls.iter().find(|control| &control.id == id).map(|control| control.control_id.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn team_leg_pages_go_leg_by_leg_and_draw_only_the_assigned_variation() {
    let sample = sample();
    let event = &sample.event;
    let result = team_leg_pages(event, &sample.relay_id).expect("pages");
    assert_eq!(result.notices, vec![]);
    let legs: Vec<i64> = result.pages.iter().map(|page| page.leg).collect();
    assert_eq!(legs, [vec![1; 6], vec![2; 6], vec![3; 6]].concat());
    let numbers: Vec<i64> = result.pages.iter().take(6).map(|page| page.team.number).collect();
    assert_eq!(numbers, vec![1, 2, 3, 4, 5, 6]);
    for page in &result.pages {
        let saved = event.assignments.team_legs.iter().find(|saved| saved.team == page.team.id && saved.leg == page.leg).expect("an assignment");
        let course = event.course(&saved.course).expect("a course");
        let name = event.variation_name(course, &saved.variation);
        assert_eq!(page.sheet.label.as_deref(), Some(format!("Relay チーム {}・{} 走: {name}", page.team.number, page.leg).as_str()));
        let flattened = event.flattened(course, &saved.variation).expect("a flattened course");
        let codes = |controls: Vec<&omstr_model::event::CourseControl>| controls.iter().map(|control| control.control_id.clone()).collect::<Vec<_>>();
        assert_eq!(codes(page.sheet.layout.course.course_controls()), codes(flattened.course_controls()));
        let chosen = saved.variation.branch_of(&ForkID::new("fork-x"));
        let unchosen: HashSet<ControlID> =
            [("x1", "33"), ("x2", "34"), ("x3", "35")].iter().filter(|(branch, _)| Some(&BranchID::new(*branch)) != chosen).map(|(_, control)| ControlID::new(*control)).collect();
        assert!(drawn_controls(&page.sheet.layout).is_disjoint(&unchosen), "{:?}", page.sheet.label);
        assert!(!page.sheet.layout.numbers.is_empty());
    }
}

#[test]
fn a_forked_course_sheet_is_an_overview_of_every_branch_without_numbers() {
    let sample = sample();
    let ra = sample.event.course(&CourseID::new("RA")).expect("RA");
    let sheet = course_sheet(&sample.event, ra).expect("a sheet");
    assert_eq!(sheet.title, "RA（全体図）");
    assert_eq!(sheet.label.as_deref(), Some("RA（全体図）: Relay"));
    assert!(sheet.layout.numbers.is_empty());
    assert!(!sheet.layout.items.iter().any(|item| matches!(item.owner, LayoutOwner::Number(_))));
    let positions: HashSet<ControlID> = sheet
        .layout
        .items
        .iter()
        .filter(|item| matches!(item.owner, LayoutOwner::Control(_)))
        .filter_map(|item| {
            let bounds = item.bounding_box()?;
            let (x, y) = (bounds.mid_x(), bounds.mid_y());
            sample.event.controls.iter().find(|control| (control.position.x - x).hypot(control.position.y - y) < 0.5).map(|control| control.id.clone())
        })
        .collect();
    assert!(["33", "34", "35", "38", "39"].iter().all(|code| positions.contains(&ControlID::new(*code))));
    let boxes: Vec<String> = sheet
        .layout
        .items
        .iter()
        .map(|item| {
            let bounds = item.bounding_box().expect("a box");
            format!("{:?}-{:?}-{}-{}-{}-{}", item.symbol, item.layer, (bounds.x * 1000.0) as i64, (bounds.y * 1000.0) as i64, (bounds.max_x() * 1000.0) as i64, (bounds.max_y() * 1000.0) as i64)
        })
        .collect();
    assert_eq!(boxes.iter().collect::<HashSet<_>>().len(), boxes.len());
    let plain = course_sheet(&sample.event, sample.event.course(&CourseID::new("A")).expect("A")).expect("a sheet");
    assert_eq!(plain.label.as_deref(), Some("A: M21, W21"));
    assert!(!plain.layout.numbers.is_empty());
}

#[test]
fn every_variation_gets_a_sheet_named_after_it() {
    let sample = sample();
    let ra = sample.event.course(&CourseID::new("RA")).expect("RA");
    let result = variation_sheets(&sample.event, ra).expect("sheets");
    let names: Vec<String> = sample.event.variations(ra).expect("variations").variations.iter().map(|variation| sample.event.variation_name(ra, variation)).collect();
    assert_eq!(result.sheets.iter().map(|sheet| sheet.title.clone()).collect::<Vec<_>>(), names);
    assert_eq!(result.sheets[0].label.as_deref(), Some(format!("{}: Relay", names[0]).as_str()));
    assert!(variation_sheets(&sample.event, sample.event.course(&CourseID::new("A")).expect("A")).expect("sheets").sheets.is_empty());
}

#[test]
fn missing_and_stale_assignments_are_reported() {
    let mut sample = sample();
    let first = sample.event.teams_of(&sample.relay_id)[0].id.clone();
    let index = sample.event.assignments.team_legs.iter().position(|saved| saved.team == first && saved.leg == 2).expect("leg 2");
    sample.event.assignments.team_legs[index].variation = Variation { choices: vec![ForkChoice { fork: ForkID::new("fork-x"), branch: BranchID::new("gone") }], loop_orders: vec![] };
    let stale = team_leg_pages(&sample.event, &sample.relay_id).expect("pages");
    assert_eq!(stale.notices, vec![MapSheetNotice::StaleAssignment { class_name: "Relay".to_string(), team: 1, leg: 2 }]);
    assert_eq!(stale.pages.len(), 17);
    sample.event.assignments = Assignments::default();
    assert_eq!(team_leg_pages(&sample.event, &sample.relay_id).expect("pages").notices, vec![MapSheetNotice::NoTeamAssignments { class_name: "Relay".to_string() }]);
}

#[test]
fn over_the_limit_only_assigned_variations_get_sheets() {
    let mut sample = IofRelaySample::over_the_limit();
    let big = sample.event.course(&CourseID::new("Big")).expect("Big").clone();
    let limit = ForkingLimits::VARIATIONS_PER_COURSE;
    assert_eq!(variation_sheets(&sample.event, &big).expect("sheets").notices, vec![MapSheetNotice::NoAssignedVariations { course: "Big".to_string(), limit }]);
    let relay = sample.relay_id.clone();
    sample.event.assign_relay(&relay).expect("assigned");
    let result = variation_sheets(&sample.event, &big).expect("sheets");
    assert_eq!(result.notices, vec![MapSheetNotice::OnlyAssignedVariations { course: "Big".to_string(), written: 7, limit }]);
    assert_eq!(result.sheets.len(), 7);
}

#[test]
fn all_team_leg_sheets_go_into_one_pdf_with_an_index_of_its_pages() {
    let sample = sample();
    let result = team_leg_pages(&sample.event, &sample.relay_id).expect("pages");
    let sheets: Vec<_> = result.pages.iter().map(|page| page.sheet.clone()).collect();
    let pdf = write_sheets(&sheets, &sample.event, &[], "Relay", &FontLibrary::latin_only());
    assert_eq!(pdf_facts::page_count(&pdf), 18);
    let index = team_leg_index(&result.pages);
    let lines: Vec<&str> = index.split('\n').filter(|line| !line.is_empty()).collect();
    assert_eq!(lines[0], "page\tteam\tteam name\tleg\tvariation\tlength m\tcontrols");
    assert_eq!(lines.len(), 19);
    let row: Vec<&str> = lines[1].split('\t').collect();
    assert_eq!(row[..5], ["1", "1", "チーム 1", "1", result.pages[0].summary.name.as_str()]);
    assert!(row[6].starts_with("S1 1:31 "));
}

#[test]
fn variation_and_team_leg_pages_use_the_paper_and_area_of_their_course() {
    let mut sample = IofRelaySample::forked();
    for course in &mut sample.event.courses {
        course.print_area = None;
    }
    let event = &sample.event;
    let legs = team_leg_pages(event, &sample.relay_id).expect("pages").pages;
    assert!(!legs.is_empty());
    for page in &legs {
        let course = event.course(&page.sheet.layout.course.id).expect("the course");
        assert!(course.has_forking_elements());
        assert_eq!(PageGeometry::of(event, &page.sheet.layout.course), PageGeometry::of(event, course));
    }
    let ra = event.course(&CourseID::new("RA")).expect("RA");
    let overview = PageGeometry::of(event, ra).expect("a page");
    let variations = variation_sheets(event, ra).expect("sheets").sheets;
    assert!(variations.len() > 1);
    for sheet in &variations {
        assert_eq!(PageGeometry::of(event, &sheet.layout.course).expect("a page").print_area, overview.print_area);
    }
    let pdf = write_sheets(&variations, event, &[], "RA", &FontLibrary::latin_only());
    let (width, height) = overview.media_box_points();
    for media_box in pdf_facts::media_boxes(&pdf) {
        assert!((media_box[2] - width).abs() < 0.001 && (media_box[3] - height).abs() < 0.001, "{media_box:?}");
    }
}

#[test]
fn file_names_replace_separators() {
    assert_eq!(file_name("M/W 21: A"), "M-W 21- A");
}
