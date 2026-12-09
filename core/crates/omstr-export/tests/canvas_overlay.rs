mod canvas_support;

use canvas_support::{counting_ids, japanese_fonts, point, Canvas};
use omstr_edit::document_state::mask_list::MaskRowHalf;
use omstr_edit::document_state::DocumentState;
use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::fork_editing::{insert_at, insert_fork, ElementContainer, ElementLocation};
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_export::canvas_overlay::{canvas_overlay, dots_along, FillRule, OverlayInputs, OverlayItem, OverlayPart, OUTSIDE_PRINT_AREA};
use omstr_export::canvas_scene::custom_painting;
use omstr_model::course_mask::CourseMask;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_path::{Point, Rect};
use omstr_text::FontLibrary;

const ISOM_CIRCLE_DIAMETER_MM: f64 = 5.0;
const ENLARGEMENT_AT_1_TO_10000: f64 = 1.5;
const CIRCLE_RADIUS_MM: f64 = ISOM_CIRCLE_DIAMETER_MM * ENLARGEMENT_AT_1_TO_10000 / 2.0;

fn overlay_of(state: &DocumentState, fonts: &FontLibrary, points_per_mm: f64, viewport: Rect) -> Vec<OverlayItem> {
    let custom = custom_painting(state, fonts);
    let inputs = OverlayInputs { points_per_mm, viewport, hover: None, finding_markers: &[], moved_gap_ends: &[], custom: &custom, fonts, sheet_notices: &[] };
    canvas_overlay(state, &inputs).expect("the overlay text has glyphs")
}

fn kinds<'i>(items: &'i [OverlayItem], kind: &str) -> Vec<&'i OverlayItem> {
    items.iter().filter(|item| item.kind == kind).collect()
}

fn screen_bounds(part: &OverlayPart) -> (MapPoint, Rect) {
    match part {
        OverlayPart::Screen { anchor, path } => (*anchor, path.bounding_box().expect("a drawn shape")),
        OverlayPart::Map(_) => panic!("a shape sized on the screen"),
    }
}

fn map_bounds(part: &OverlayPart) -> Rect {
    match part {
        OverlayPart::Map(path) => path.bounding_box().expect("a drawn shape"),
        OverlayPart::Screen { .. } => panic!("a shape on the map"),
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn forked_state() -> DocumentState {
    let mut next = 0u128;
    let mut ids = move || {
        next += 1;
        next.to_be_bytes()
    };
    let mut event = Event::new("E", 10000);
    let course = add_course(&mut event, "リレー 1 走", 10000, &mut ids);
    let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
    let one = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
    let left = add_control(&mut event, ControlKind::Control, point(150.0, 50.0), None, &mut ids);
    let right = add_control(&mut event, ControlKind::Control, point(150.0, -60.0), None, &mut ids);
    let two = add_control(&mut event, ControlKind::Control, point(200.0, 0.0), None, &mut ids);
    let finish = add_control(&mut event, ControlKind::Finish, point(300.0, 0.0), None, &mut ids);
    for control in [&start, &one, &finish] {
        insert_into(&mut event, control, &course, None, &mut ids).unwrap();
    }
    let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course.clone()), 2), 2, &mut ids).unwrap();
    let branches: Vec<_> = event.fork(&fork).unwrap().branches.iter().map(|branch| branch.id.clone()).collect();
    insert_at(&mut event, &left, &ElementLocation::new(ElementContainer::Branch(branches[0].clone()), 0), &mut ids).unwrap();
    insert_at(&mut event, &right, &ElementLocation::new(ElementContainer::Branch(branches[1].clone()), 0), &mut ids).unwrap();
    insert_at(&mut event, &two, &ElementLocation::new(ElementContainer::Course(course.clone()), 3), &mut ids).unwrap();
    let mut state = DocumentState::new(event, counting_ids());
    state.set_course_id(Some(course));
    state.enter(Stage::Course);
    state
}

#[test]
fn the_other_branch_title_sits_three_points_right_of_its_circle_and_three_tenths_of_a_radius_up() {
    let state = forked_state();
    let fonts = japanese_fonts();
    let items = overlay_of(&state, &fonts, 6.0, Rect::new(-100.0, -200.0, 500.0, 400.0));
    let titles = kinds(&items, "other-branch-title");
    assert_eq!(titles.len(), 1);
    let (anchor, title_box) = screen_bounds(&titles[0].parts[0]);
    let radius = CIRCLE_RADIUS_MM * 6.0;
    assert_eq!(anchor, point(150.0, -60.0));
    assert!(close(title_box.min_x(), radius + 3.0), "{title_box:?}");
    assert!(close(title_box.min_y(), radius * 0.3), "{title_box:?}");
    let text = kinds(&items, "other-branch-title-text");
    let (_, glyphs) = screen_bounds(&text[0].parts[0]);
    assert!(glyphs.min_x() >= title_box.min_x() + 3.0 - 1.0 && glyphs.max_x() <= title_box.max_x(), "{glyphs:?} {title_box:?}");
    let circles = kinds(&items, "other-branch-circle");
    assert_eq!(circles.len(), 1);
    let (_, circle) = screen_bounds(&circles[0].parts[0]);
    assert!(close(circle.width, radius * 2.0), "{circle:?}");
    let legs = kinds(&items, "other-branch-legs");
    assert_eq!(legs[0].parts.len(), 2);
    assert_eq!(legs[0].clip_out.len(), 1 + 5);
}

fn oversized_print_area_state() -> DocumentState {
    let mut canvas = Canvas::new(Event::new("Wide", 10000), 3.0);
    let mut event = canvas.model.event().clone();
    event.controls = vec![Control::new(ControlID::new("a"), "31", ControlKind::Control, point(0.0, -150.0))];
    let mut course = Course::new(CourseID::new("wide"), "Wide", 10000);
    course.elements = vec![CourseElement::Control(CourseControl::new(CourseControlID::new("w-a"), ControlID::new("a")))];
    course.print_area = Some(MapRect::new(-300.0, -400.0, 300.0, 100.0));
    event.courses = vec![course];
    canvas.model = DocumentState::new(event, counting_ids());
    canvas.model.set_course_id(Some(CourseID::new("wide")));
    canvas.model
}

#[test]
fn the_shade_leaves_the_printed_part_open_and_the_frame_goes_round_the_whole_print_area() {
    let mut state = oversized_print_area_state();
    state.enter(Stage::Output);
    let fonts = japanese_fonts();
    let viewport = Rect::new(-500.0, -600.0, 1000.0, 1000.0);
    let items = overlay_of(&state, &fonts, 3.0, viewport);
    let shade = kinds(&items, "print-shade");
    assert_eq!(shade.len(), 1);
    assert_eq!(shade[0].fill, Some((OUTSIDE_PRINT_AREA, FillRule::EvenOdd)));
    assert_eq!(map_bounds(&shade[0].parts[0]), viewport);
    assert_eq!(map_bounds(&shade[0].parts[1]), Rect::new(-210.0, -298.5, 420.0, 297.0));
    let frame = kinds(&items, "print-frame");
    assert_eq!(map_bounds(&frame[0].parts[0]), Rect::new(-300.0, -400.0, 600.0, 500.0));
    let stroke = frame[0].stroke.as_ref().expect("a dashed frame");
    assert_eq!((stroke.width, stroke.dash.clone()), (1.5, vec![6.0, 4.0]));
    let title = kinds(&items, "print-title");
    let (anchor, title_box) = screen_bounds(&title[0].parts[0]);
    assert_eq!(anchor, point(-300.0, 100.0));
    assert_eq!((title_box.min_x(), title_box.min_y()), (0.0, 0.0));
}

#[test]
fn the_print_shade_shows_in_every_stage_with_a_print_area_and_not_for_a_course_without_one() {
    let fonts = japanese_fonts();
    let viewport = Rect::new(-500.0, -600.0, 1000.0, 1000.0);
    for stage in Stage::ALL {
        let mut state = oversized_print_area_state();
        state.enter(stage);
        let items = overlay_of(&state, &fonts, 3.0, viewport);
        assert_eq!(kinds(&items, "print-shade").len(), 1, "{stage:?}");
        assert_eq!(kinds(&items, "print-frame").len(), 1, "{stage:?}");
        assert_eq!(kinds(&items, "print-title").len(), 1, "{stage:?}");
    }
    let mut empty = Event::new("Empty", 10000);
    empty.courses = vec![Course::new(CourseID::new("empty"), "Empty", 10000)];
    let mut state = DocumentState::new(empty, counting_ids());
    state.set_course_id(Some(CourseID::new("empty")));
    for stage in Stage::ALL {
        state.enter(stage);
        let items = overlay_of(&state, &fonts, 3.0, viewport);
        assert!(kinds(&items, "print-shade").is_empty(), "{stage:?}");
        assert!(kinds(&items, "print-frame").is_empty(), "{stage:?}");
    }
}

#[test]
fn the_rings_of_the_chosen_mask_rows_are_seven_points_outside_the_circle() {
    let mut event = Event::new("Stage three", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), ControlKind::Control, point(*x, *y)))
        .collect();
    let mut course = Course::new(CourseID::new("plain"), "Plain", 10000);
    course.elements = (0..4).map(|index| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("cc{index}")), ControlID::new(format!("c{index}"))))).collect();
    course.mask = Some(CourseMask::default());
    event.courses = vec![course];
    let mut state = DocumentState::new(event, counting_ids());
    state.set_course_id(Some(CourseID::new("plain")));
    state.enter(Stage::WhiteAndSpecial);
    state.set_tool(Tool::Select);
    state.click_mask_row(1, MaskRowHalf::Upper, false);
    state.click_mask_row(2, MaskRowHalf::Upper, true);
    let fonts = japanese_fonts();
    let items = overlay_of(&state, &fonts, 4.0, Rect::new(-100.0, -100.0, 300.0, 200.0));
    let rings = kinds(&items, "mask-row");
    assert_eq!(rings.len(), 2);
    let radius = CIRCLE_RADIUS_MM * 4.0 + 7.0;
    for (ring, centre) in rings.iter().zip([point(30.0, -30.0), point(50.0, -30.0)]) {
        let (anchor, bounds) = screen_bounds(&ring.parts[0]);
        assert_eq!(anchor, centre);
        assert!(close(bounds.width, radius * 2.0) && close(bounds.min_x(), -radius), "{bounds:?}");
        let stroke = ring.stroke.as_ref().expect("a dashed ring");
        assert_eq!((stroke.width, stroke.dash.clone()), (2.0, vec![5.0, 3.0]));
    }
}

#[test]
fn trace_dots_are_five_points_apart_and_carry_the_rest_round_a_corner() {
    let dots = dots_along(&[point(10.0, 20.0), point(16.0, 20.0), point(16.0, 24.0)], 2.0);
    let expected = [Point::new(0.0, 0.0), Point::new(5.0, 0.0), Point::new(10.0, 0.0), Point::new(12.0, 3.0), Point::new(12.0, 8.0)];
    assert_eq!(dots.len(), expected.len());
    for ((anchor, dot), want) in dots.iter().zip(expected) {
        assert_eq!(*anchor, point(10.0, 20.0));
        assert!(close(dot.x, want.x) && close(dot.y, want.y), "{dot:?} {want:?}");
    }
    assert!(dots_along(&[], 2.0).is_empty());
}
