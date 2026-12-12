use omstr_export::class_label::{
    class_names, edge_spots, emptiest_corner, label_text, label_text_for, least_inked_edge_spot, make_measured, measure, stride_to, team_leg_text, InkGrid, LabelPage, LabelSize,
    CLASS_LABEL_FACE, CLASS_LABEL_FONT_NAME, CLASS_LABEL_MARGIN,
};
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::relay::RelayLeg;
use omstr_path::{AffineTransform, Point, Rect};
use omstr_text::{BundledFace, FontLibrary};

const AREA: Rect = Rect { x: 0.0, y: 0.0, width: 200.0, height: 100.0 };
const SIZE: LabelSize = LabelSize { width: 40.0, height: 6.0 };

fn grid(inked: impl Fn(usize, usize) -> bool) -> InkGrid {
    let (width, height) = (AREA.width as usize, AREA.height as usize);
    let ink: Vec<f64> = (0..height).flat_map(|row| (0..width).map(move |column| (row, column))).map(|(row, column)| if inked(column, row) { 1.0 } else { 0.0 }).collect();
    InkGrid::new(width, height, 1.0, &ink)
}

fn class(name: &str, course: Option<&str>, relay: Option<Vec<&str>>) -> CompetitionClass {
    CompetitionClass {
        id: CompetitionClassID::new(name),
        name: name.to_owned(),
        course_id: course.map(CourseID::new),
        relay_legs: relay.map(|legs| legs.into_iter().map(|leg| RelayLeg { course_id: Some(CourseID::new(leg)) }).collect()),
    }
}

fn event_with_course_a() -> Event {
    let mut event = Event::new("Test", 10000);
    event.courses = vec![Course::new(CourseID::new("A"), "A", 10000)];
    event
}

#[test]
fn an_empty_map_puts_the_label_in_the_top_left_corner_inside_the_margin() {
    assert_eq!(emptiest_corner(SIZE, AREA, &[]), Rect::new(5.0, 89.0, 40.0, 6.0));
}

#[test]
fn the_label_moves_to_the_corner_with_the_least_course_overprint() {
    let top_left = Rect::new(0.0, 80.0, 60.0, 20.0);
    let top_right = Rect::new(150.0, 90.0, 50.0, 10.0);
    let rect = emptiest_corner(SIZE, AREA, &[top_left, top_right]);
    assert_eq!((rect.x, rect.y), (5.0, 5.0));
}

#[test]
fn the_ink_grid_sums_the_ink_under_a_rectangle() {
    let ink = grid(|x, y| x < 10 && y < 10);
    assert_eq!(ink.ink(Some(Rect::new(0.0, 0.0, 10.0, 10.0))), 100.0);
    assert_eq!(ink.ink(Some(Rect::new(5.0, 5.0, 10.0, 10.0))), 25.0);
    assert_eq!(ink.ink(Some(Rect::new(50.0, 50.0, 10.0, 10.0))), 0.0);
    assert_eq!(ink.ink(Some(Rect::new(-20.0, -20.0, 300.0, 300.0))), 100.0);
    assert_eq!(ink.ink(None), f64::INFINITY);
}

#[test]
fn on_a_blank_page_the_label_stays_in_the_top_left_corner() {
    let blank = grid(|_, _| false);
    assert_eq!(least_inked_edge_spot(SIZE, AREA, |spot| blank.ink(Some(spot))), Rect::new(5.0, 89.0, 40.0, 6.0));
}

#[test]
fn a_frame_across_the_top_and_bottom_pushes_the_label_along_the_side_to_blank_paper() {
    let frame = grid(|x, y| !(20..80).contains(&y) || (x < 30 && y < 50));
    let rect = least_inked_edge_spot(SIZE, AREA, |spot| frame.ink(Some(spot)));
    assert_eq!(frame.ink(Some(rect)), 0.0);
    assert_eq!(rect.min_x(), 5.0);
    assert!(rect.min_y() >= 50.0);
}

#[test]
fn every_edge_spot_touches_the_inner_margin_and_stays_inside() {
    let inner = Rect::new(CLASS_LABEL_MARGIN, CLASS_LABEL_MARGIN, AREA.width - 2.0 * CLASS_LABEL_MARGIN, AREA.height - 2.0 * CLASS_LABEL_MARGIN);
    let spots = edge_spots(SIZE, AREA, 1.0);
    let origins: Vec<Point> = spots.iter().take(4).map(|spot| Point::new(spot.x, spot.y)).collect();
    assert_eq!(origins, vec![Point::new(5.0, 89.0), Point::new(155.0, 89.0), Point::new(5.0, 5.0), Point::new(155.0, 5.0)]);
    assert!(spots.iter().all(|spot| inner.contains_rect(spot)));
    assert!(spots.iter().all(|spot| spot.min_x() == inner.min_x() || spot.max_x() == inner.max_x() || spot.min_y() == inner.min_y() || spot.max_y() == inner.max_y()));
}

#[test]
fn edge_spots_run_along_the_top_then_down_the_left_then_down_the_right_then_along_the_bottom() {
    let spots = edge_spots(LabelSize { width: 4.0, height: 2.0 }, Rect::new(0.0, 0.0, 17.0, 15.0), 1.0);
    let origins: Vec<(f64, f64)> = spots.iter().map(|spot| (spot.x, spot.y)).collect();
    let mut expected = vec![(5.0, 8.0), (8.0, 8.0), (5.0, 5.0), (8.0, 5.0)];
    expected.extend([(6.0, 8.0), (7.0, 8.0)]);
    expected.extend([(5.0, 7.0), (5.0, 6.0)]);
    expected.extend([(8.0, 7.0), (8.0, 6.0)]);
    expected.extend([(6.0, 5.0), (7.0, 5.0)]);
    assert_eq!(origins, expected);
}

#[test]
fn a_stride_takes_each_value_from_the_start_plus_a_multiple_of_the_step() {
    let expected: Vec<f64> = (0..10).map(|index| (index as f64).mul_add(0.1, 0.1)).collect();
    assert_eq!(stride_to(0.1, 1.05, 0.1), expected);
    let mut added = vec![0.1];
    for _ in 1..10 {
        added.push(added[added.len() - 1] + 0.1);
    }
    assert_ne!(added, expected, "adding the step over and over drifts from start plus a multiple");
    assert_eq!(stride_to(3.0, 1.0, -1.0), vec![3.0, 2.0]);
    assert!(stride_to(1.0, 1.0, 1.0).is_empty());
}

#[test]
fn of_equally_covered_corners_the_first_is_chosen() {
    let middle = Rect::new(0.0, 0.0, 200.0, 100.0);
    assert_eq!(emptiest_corner(SIZE, AREA, &[middle]), Rect::new(5.0, 89.0, 40.0, 6.0));
    let all_but_bottom_right = [Rect::new(0.0, 50.0, 200.0, 50.0), Rect::new(0.0, 0.0, 100.0, 50.0)];
    assert_eq!(emptiest_corner(SIZE, AREA, &all_but_bottom_right), Rect::new(155.0, 5.0, 40.0, 6.0));
}

#[test]
fn a_spot_within_half_a_unit_of_the_least_ink_wins_by_coming_first() {
    let spot = least_inked_edge_spot(SIZE, AREA, |spot| if spot.x == 5.0 && spot.y == 89.0 { 0.5 } else { 0.0 });
    assert_eq!(spot, Rect::new(5.0, 89.0, 40.0, 6.0));
    let spot = least_inked_edge_spot(SIZE, AREA, |spot| if spot.x == 5.0 && spot.y == 89.0 { 0.51 } else { 0.0 });
    assert_eq!(spot, Rect::new(155.0, 89.0, 40.0, 6.0));
}

#[test]
fn the_ink_grid_clips_a_rectangle_to_the_grid_and_finds_no_ink_in_an_unbounded_one() {
    let ink = grid(|x, y| x >= 190 && y >= 90);
    assert_eq!(ink.ink(Some(Rect::new(195.0, 95.0, 50.0, 50.0))), 25.0);
    assert_eq!(ink.ink(Some(Rect::new(0.0, 0.0, f64::INFINITY, 10.0))), f64::INFINITY);
}

#[test]
fn a_course_without_classes_gets_no_label() {
    let event = event_with_course_a();
    assert_eq!(label_text(&event, &event.courses[0]), None);
}

#[test]
fn the_classes_of_the_course_are_printed_on_its_pdf_text() {
    let mut event = event_with_course_a();
    event.classes = vec![class("M21A", Some("A"), None), class("W21A", Some("A"), None), class("M35", None, None)];
    let text = label_text(&event, &event.courses[0]).expect("a label");
    assert!(text.contains("A: M21A, W21A"), "{text}");
    assert!(!text.contains("M35"));
}

#[test]
fn a_class_that_runs_the_course_on_a_relay_leg_is_named_on_the_label() {
    let mut event = event_with_course_a();
    event.classes = vec![class("M21", Some("A"), None), class("Relay", None, Some(vec!["B", "A"])), class("Other relay", None, Some(vec!["B"]))];
    assert_eq!(class_names(&event, &CourseID::new("A")), vec!["M21".to_owned(), "Relay".to_owned()]);
    assert_eq!(label_text_for("A", &[]), None);
}

#[test]
fn a_course_named_in_another_normal_form_still_finds_its_classes() {
    let mut event = Event::new("Test", 10000);
    event.courses = vec![Course::new(CourseID::new("Cafe\u{301}"), "Café", 10000)];
    event.classes = vec![class("M21", Some("Caf\u{e9}"), None), class("W21", None, Some(vec!["Cafe\u{301}"]))];
    assert_eq!(class_names(&event, &CourseID::new("Cafe\u{301}")), vec!["M21".to_owned(), "W21".to_owned()]);
}

#[test]
fn the_team_leg_label_names_the_team_and_leg_in_japanese() {
    assert_eq!(team_leg_text("Relay", 2, 3, "ABC"), "Relay チーム 2・3 走: ABC");
}

#[test]
fn the_label_is_set_in_arimo_bold_standing_for_helvetica_bold() {
    assert_eq!(CLASS_LABEL_FONT_NAME, "Helvetica-Bold");
    assert_eq!(CLASS_LABEL_FACE, BundledFace::LatinBold);
    let fonts = FontLibrary::shared_latin();
    let size = measure("A: M21", fonts);
    let metrics = fonts.metrics(BundledFace::LatinBold, 5.0).expect("Arimo Bold");
    assert_eq!(size.height, metrics.ascent + metrics.descent);
    assert_eq!(size.width, fonts.layout_line("A: M21", BundledFace::LatinBold, 5.0).width);
    assert!(size.width > 0.0);
}

#[test]
fn without_a_background_the_label_takes_the_emptiest_corner_of_the_printed_part_of_the_paper() {
    let page = LabelPage { paper_size: LabelSize { width: 210.0, height: 297.0 }, print_area: Rect::new(-100.0, -100.0, 200.0, 100.0), canonical_to_paper: AffineTransform::translation(105.0, 248.5) };
    let label = make_measured("A: M21", LabelSize { width: 20.0, height: 4.0 }, &[], &page, None, None);
    assert_eq!(label.size, LabelSize { width: 22.0, height: 6.0 });
    assert_eq!(label.origin, Point::new(10.0, 148.5 + 100.0 - 5.0 - 6.0));
    let off_paper = LabelPage { print_area: Rect::new(1000.0, 1000.0, 10.0, 10.0), ..page };
    assert_eq!(make_measured("A", LabelSize { width: 20.0, height: 4.0 }, &[], &off_paper, None, None).origin, Point::new(5.0, 297.0 - 5.0 - 6.0));
}
