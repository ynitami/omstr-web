#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;
#[path = "support/iof_relay_sample.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod iof_relay_sample;

use golden_scenes::japanese_library;
use iof_relay_sample::counting_random;
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::control_description::{DescriptionDimensions, DescriptionInstruction, DescriptionPlacement};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use omstr_model::paper_frame::{FramePaper, FramePaperSize, PaperFrameSource};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::relay::RelayLeg;
use omstr_model::sheet::PaperOrientation;
use omstr_path::Point;
use omstr_pdf::course_map::{write_sheets, HiddenSceneCache, PrintedPage};
use omstr_pdf::description::{DescriptionRow, DescriptionSheet, DescriptionTableMetrics, PastedDescriptions};
use omstr_pdf::geometry::PageGeometry;
use omstr_pdf::sheets::course_sheet;

const AREA: MapRect = MapRect::new(-10.0, -40.0, 110.0, 20.0);
const A5_PORTRAIT: FramePaper = FramePaper { size: FramePaperSize::A5, orientation: PaperOrientation::Portrait };
const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;

fn placed(id: &str, tag: &str) -> CourseElement {
    CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}-{tag}")), ControlID::new(id)))
}

fn forked_relay_event() -> Event {
    let mut event = Event::new("Relay", 10000);
    let kinds = [("S1", ControlKind::Start), ("31", ControlKind::Control), ("32", ControlKind::Control), ("33", ControlKind::Control), ("F1", ControlKind::Finish)];
    event.controls = kinds
        .iter()
        .enumerate()
        .map(|(index, (id, kind))| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(20.0 * index as f64, -10.0 * (index % 2) as f64)))
        .collect();
    let branches = vec![Branch { id: BranchID::new("left"), elements: vec![placed("31", "left")] }, Branch { id: BranchID::new("right"), elements: vec![placed("32", "right")] }];
    event.set_fork(Fork { id: ForkID::new("fork"), branches }).expect("the fork");
    let mut course = Course::new(CourseID::new("R"), "R", 10000);
    course.kind = CourseKind::RelayLeg;
    course.elements = vec![placed("S1", "start"), CourseElement::Fork(ForkID::new("fork")), placed("33", "after"), placed("F1", "finish")];
    event.courses = vec![course];
    let relay = CompetitionClassID::new("relay");
    let legs = vec![RelayLeg { course_id: Some(CourseID::new("R")) }, RelayLeg { course_id: Some(CourseID::new("R")) }];
    event.classes = vec![CompetitionClass { id: relay.clone(), name: "Relay".to_owned(), course_id: None, relay_legs: Some(legs) }];
    event.add_teams(2, &relay, 1, &mut counting_random());
    event.assign_relay(&relay).expect("the relay");
    event
}

fn plain_event_with_print_area() -> Event {
    let mut event = forked_relay_event();
    event.courses[0].print_area = Some(AREA);
    event.courses[0].elements = event.shown_course(&event.courses[0]).elements;
    event
}

fn course_r(event: &Event) -> Course {
    event.course(&CourseID::new("R")).expect("course R").clone()
}

fn course_r_mut(event: &mut Event) -> &mut Course {
    event.courses.iter_mut().find(|course| course.id == CourseID::new("R")).expect("course R")
}

fn description_rows(event: &Event) -> Vec<DescriptionRow> {
    DescriptionSheet::make(event, &course_r(event), None).rows
}

fn control_rows(rows: &[DescriptionRow]) -> Vec<String> {
    rows.iter()
        .filter_map(|row| match row {
            DescriptionRow::Control { number, code, description } => Some(format!("{number} {code} {}", description.feature.as_deref().unwrap_or("-"))),
            _ => None,
        })
        .collect()
}

fn course_codes_of_kind(event: &Event, kind: ControlKind) -> Vec<String> {
    course_r(event).course_controls().into_iter().filter_map(|placed| event.control(&placed.control_id)).filter(|control| control.kind == kind).map(|control| control.code.clone()).collect()
}

fn printed_page(event: &Event) -> Option<PrintedPage> {
    let course = course_r(event);
    let geometry = PageGeometry::of(event, &course)?;
    let sheet = course_sheet(event, &course).expect("a course sheet");
    Some(PrintedPage::make(&sheet, event, geometry, &[], &HiddenSceneCache::new(&[]), &japanese_library()))
}

fn written_pdf(event: &Event) -> Vec<u8> {
    let course = course_r(event);
    write_sheets(&[course_sheet(event, &course).expect("a course sheet")], event, &[], &course.name, &japanese_library())
}

fn pdf_text_has_characters(pdf: &[u8], characters: &str) -> bool {
    let cmaps: Vec<String> = pdf_facts::decoded_streams(pdf).into_iter().filter(|stream| stream.contains("beginbfchar")).collect();
    characters.chars().all(|character| cmaps.iter().any(|cmap| cmap.contains(&format!("<{:04X}>", u32::from(character)))))
}

fn written_page_size(event: &Event) -> (f64, f64) {
    let pdf = written_pdf(event);
    assert_eq!(pdf_facts::page_count(&pdf), 1);
    let [left, bottom, right, top] = pdf_facts::media_boxes(&pdf)[0];
    ((right - left) * MILLIMETRES_PER_POINT, (top - bottom) * MILLIMETRES_PER_POINT)
}

fn assert_near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} {b}");
}

fn place_in_top_right(event: &mut Event, cell: f64) {
    let page = printed_page(event).expect("a printed page");
    let width = DescriptionSheet::make(event, &course_r(event), None).size(cell).0;
    let paper = Point::new(page.geometry.paper_size.0 - PastedDescriptions::MARGIN - width, page.geometry.paper_size.1 - PastedDescriptions::MARGIN);
    let canonical = page.geometry.canonical_to_paper().inverted().expect("an invertible page").apply(paper);
    course_r_mut(event).description_placement = Some(DescriptionPlacement { top_left: MapPoint::new(canonical.x, canonical.y), cell_size: cell });
}

#[test]
fn a_chosen_symbol_shows_in_the_control_row_of_the_description_sheet() {
    let mut event = plain_event_with_print_area();
    assert_eq!(control_rows(&description_rows(&event)).first().map(String::as_str), Some("1 31 -"));
    let control = event.controls.iter_mut().find(|control| control.code == "31").expect("control 31");
    control.description.feature = Some("1.8".to_owned());
    control.description.dimensions = Some(DescriptionDimensions::Text("2|3".to_owned()));
    control.description.location = Some("12.1NE".to_owned());
    let rows = description_rows(&event);
    assert_eq!(control_rows(&rows).first().map(String::as_str), Some("1 31 1.8"));
    let first_control = rows.iter().find(|row| matches!(row, DescriptionRow::Control { .. })).expect("a control row");
    assert_eq!(first_control.summary(), "1\t31\t- 1.8 - 2|3 12.1NE -");
}

#[test]
fn the_start_that_opens_the_course_shows_the_distance_row_above_it() {
    let mut event = plain_event_with_print_area();
    let distance = DescriptionInstruction { symbol: "14.1".to_owned(), length: Some(150.0) };
    let course = course_r_mut(&mut event);
    let CourseElement::Control(start) = &mut course.elements[0] else { panic!("the course opens with a control") };
    start.instruction_after = Some(distance);
    let rows = description_rows(&event);
    let start_row = rows.iter().position(|row| matches!(row, DescriptionRow::Start { .. })).expect("a start row");
    assert_eq!(rows[start_row - 1], DescriptionRow::Instruction { symbol: "14.1".to_owned(), length: Some(150.0) });
    assert_eq!(rows.iter().filter(|row| matches!(row, DescriptionRow::Instruction { .. })).count(), 1);
}

#[test]
fn the_table_follows_the_course_order() {
    let mut event = plain_event_with_print_area();
    let before = control_rows(&description_rows(&event));
    let codes = course_codes_of_kind(&event, ControlKind::Control);
    assert_eq!(before.len(), codes.len());
    assert_eq!(before.iter().map(|row| row.split(' ').nth(1).expect("a code").to_owned()).collect::<Vec<_>>(), codes);
    let course = course_r_mut(&mut event);
    let first_control = course
        .elements
        .iter_mut()
        .filter_map(|element| match element {
            CourseElement::Control(control) if control.control_id == ControlID::new("31") => Some(control),
            _ => None,
        })
        .next()
        .expect("control 31 on the course");
    first_control.instruction_after = Some(DescriptionInstruction { symbol: "15.2".to_owned(), length: Some(80.0) });
    assert!(description_rows(&event).contains(&DescriptionRow::Instruction { symbol: "15.2".to_owned(), length: Some(80.0) }));
    course_r_mut(&mut event).finish_instruction = Some(DescriptionInstruction { symbol: "16.1".to_owned(), length: Some(150.0) });
    assert_eq!(description_rows(&event).last(), Some(&DescriptionRow::Finish { symbol: "16.1".to_owned(), length: Some(150.0) }));
}

#[test]
fn placing_the_table_in_a_corner_puts_it_inside_the_margin_of_the_printed_page_and_the_pdf() {
    let mut event = plain_event_with_print_area();
    let unplaced = written_pdf(&event);
    assert!(printed_page(&event).expect("a printed page").descriptions.is_none());
    place_in_top_right(&mut event, DescriptionTableMetrics::DEFAULT_CELL_MILLIMETRES);
    let page = printed_page(&event).expect("a printed page");
    let pasted = page.descriptions.as_ref().expect("a pasted table");
    let frame = pasted.frame().expect("a table frame");
    assert_near(frame.max_x(), page.geometry.paper_size.0 - PastedDescriptions::MARGIN);
    assert_near(frame.max_y(), page.geometry.paper_size.1 - PastedDescriptions::MARGIN);
    assert_near(frame.width, 48.0);
    assert!(pasted.sheet.rows.iter().any(|row| matches!(row, DescriptionRow::Header { length, .. } if length.ends_with(" km"))));
    assert!(!pdf_text_has_characters(&unplaced, "km"));
    assert!(pdf_text_has_characters(&written_pdf(&event), "km"));
}

#[test]
fn the_printed_page_gives_the_table_page_of_the_course() {
    let mut event = plain_event_with_print_area();
    place_in_top_right(&mut event, 5.0);
    let course = course_r(&event);
    let page = printed_page(&event).expect("a printed page");
    assert_eq!(page.geometry, PageGeometry::of(&event, &course).expect("the page of the course"));
    let pasted = page.descriptions.expect("a pasted table");
    assert_eq!(pasted.sheet, DescriptionSheet::make(&event, &course, None));
    assert_eq!(pasted.cell, 5.0);
    let rows_per_piece: Vec<(usize, usize)> = pasted.pieces.iter().map(|piece| (piece.rows.start, piece.rows.end)).collect();
    assert_eq!(rows_per_piece, [(0, pasted.sheet.rows.len())]);
    assert_eq!(Some(&pasted), PastedDescriptions::make(&event, &course, &page.geometry).as_ref());
    let mut forked = forked_relay_event();
    forked.courses[0].print_area = Some(AREA);
    forked.courses[0].description_placement = course.description_placement;
    assert!(printed_page(&forked).expect("a printed page").descriptions.is_none());
}

#[test]
fn the_preview_page_is_the_paper_and_label_the_pdf_gets() {
    let event = plain_event_with_print_area();
    let course = course_r(&event);
    let page = printed_page(&event).expect("a printed page");
    let frame = event.course_paper_frame(&course).expect("a paper frame");
    assert_eq!(frame.source, PaperFrameSource::Unmatched);
    assert_eq!(frame.paper, A5_PORTRAIT);
    assert_eq!(page.geometry.paper_size, A5_PORTRAIT.millimetres());
    assert_eq!(page.geometry.print_area, frame.rect);
    assert_near(page.geometry.print_area.mid_x(), 50.0);
    assert_near(page.geometry.print_area.mid_y(), -10.0);
    assert_eq!(page.label.as_ref().map(|label| label.text.as_str()), Some("R: Relay"));
    let written = written_page_size(&event);
    assert!((written.0 - page.geometry.paper_size.0).abs() < 0.01 && (written.1 - page.geometry.paper_size.1).abs() < 0.01, "{written:?}");
}

#[test]
fn without_a_print_area_the_course_chooses_the_paper_and_without_controls_there_is_nothing_to_preview() {
    let mut event = plain_event_with_print_area();
    event.courses[0].print_area = None;
    let course = course_r(&event);
    let page = printed_page(&event).expect("a printed page");
    let frame = event.course_paper_frame(&course).expect("a paper frame");
    assert_eq!(frame.source, PaperFrameSource::First);
    assert!(frame.holds_course);
    assert_eq!(page.geometry.print_area, frame.rect);
    assert_eq!(page.geometry.paper_size, frame.paper.millimetres());
    assert!(event.print_page(&course).expect("an automatic print page").is_automatic);
    let written = written_page_size(&event);
    assert!((written.0 - page.geometry.paper_size.0).abs() < 0.01 && (written.1 - page.geometry.paper_size.1).abs() < 0.01, "{written:?}");
    event.courses[0].elements = Vec::new();
    assert!(printed_page(&event).is_none());
    assert!(event.print_page(&course_r(&event)).is_none());
}
