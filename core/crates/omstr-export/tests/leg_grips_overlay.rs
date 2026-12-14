mod canvas_support;

use canvas_support::{counting_ids, point, Canvas};
use omstr_edit::leg_editing::{add_bend, move_bend};
use omstr_edit::leg_handles::{handles, toggle_smooth_bend, HandleEnd};
use omstr_edit::leg_plus::LegPlus;
use omstr_edit::pick_order::{MapPick, PickContext};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_export::canvas_overlay::{canvas_overlay, MovedGapEnd, OverlayInputs, OverlayItem, OverlayPart, Rgba, HIGHLIGHT, HOVER_HALO, WHITE};
use omstr_export::canvas_scene::custom_painting;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_path::Rect;

const POINTS_PER_MM: f64 = 4.0;
const BEND: (f64, f64) = (50.0, 30.0);

fn straight_course() -> Event {
    let mut event = Event::new("E", 10000);
    event.controls = [("s", ControlKind::Start, 0.0), ("1", ControlKind::Control, 100.0), ("f", ControlKind::Finish, 200.0)]
        .into_iter()
        .map(|(id, kind, x)| Control::new(ControlID::new(id), id, kind, point(x, 0.0)))
        .collect();
    let mut course = Course::new(CourseID::new("a"), "A", 10000);
    course.elements = ["s", "1", "f"].into_iter().map(|id| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("a-{id}")), ControlID::new(id)))).collect();
    event.courses = vec![course];
    event
}

fn canvas_of(event: Event) -> Canvas {
    let mut canvas = Canvas::new(event, POINTS_PER_MM);
    canvas.model.set_course_id(Some(CourseID::new("a")));
    canvas.model.enter(Stage::Course);
    canvas.model.set_tool(Tool::Select);
    canvas
}

fn smooth_bend_canvas() -> Canvas {
    let mut event = straight_course();
    let (s, one, course) = (ControlID::new("s"), ControlID::new("1"), CourseID::new("a"));
    let mut ids = counting_ids();
    add_bend(&mut event, &s, &one, &course, point(50.0, 0.0), &mut ids).unwrap();
    move_bend(&mut event, &s, &one, &course, 0, point(BEND.0, BEND.1), &mut ids).unwrap();
    toggle_smooth_bend(&mut event, &s, &one, &course, 0, &mut ids).unwrap();
    canvas_of(event)
}

fn handle_positions(canvas: &Canvas) -> Vec<(usize, HandleEnd, MapPoint)> {
    handles(canvas.model.event(), &ControlID::new("s"), &ControlID::new("1"), &CourseID::new("a")).into_iter().map(|handle| (handle.segment, handle.end, handle.position)).collect()
}

fn overlay(canvas: &Canvas, moved_gap_ends: &[MovedGapEnd], findings: &[MapPoint]) -> Vec<OverlayItem> {
    let custom = custom_painting(&canvas.model, &canvas.fonts);
    let inputs = OverlayInputs {
        points_per_mm: POINTS_PER_MM,
        viewport: Rect::new(-50.0, -100.0, 300.0, 200.0),
        hover: None,
        finding_markers: findings,
        moved_gap_ends,
        custom: &custom,
        fonts: &canvas.fonts,
        sheet_notices: &[],
    };
    canvas_overlay(&canvas.model, &inputs).expect("the overlay text has glyphs")
}

fn hovered_overlay(canvas: &mut Canvas, at: MapPoint) -> Vec<OverlayItem> {
    let hover = canvas.hover(at.x, at.y);
    let custom = custom_painting(&canvas.model, &canvas.fonts);
    let inputs = OverlayInputs {
        points_per_mm: POINTS_PER_MM,
        viewport: Rect::new(-50.0, -100.0, 300.0, 200.0),
        hover: hover.as_ref(),
        finding_markers: &[],
        moved_gap_ends: &[],
        custom: &custom,
        fonts: &canvas.fonts,
        sheet_notices: &[],
    };
    canvas_overlay(&canvas.model, &inputs).expect("the overlay text has glyphs")
}

fn of_kind<'i>(items: &'i [OverlayItem], kind: &str) -> Vec<&'i OverlayItem> {
    items.iter().filter(|item| item.kind == kind).collect()
}

fn screen_shape(item: &OverlayItem) -> (MapPoint, Rect) {
    match &item.parts[..] {
        [OverlayPart::Screen { anchor, path }] => (*anchor, path.bounding_box().expect("a drawn shape")),
        _ => panic!("{} is not one shape sized on the screen", item.kind),
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn assert_stroke(item: &OverlayItem, color: Rgba, width: f64, round: bool) {
    let stroke = item.stroke.as_ref().unwrap_or_else(|| panic!("{} has no stroke", item.kind));
    assert_eq!((stroke.color, stroke.width, stroke.round), (color, width, round), "{}", item.kind);
}

fn assert_ring(item: &OverlayItem, center: MapPoint, radius: f64) {
    let (anchor, bounds) = screen_shape(item);
    assert!(anchor.distance(&center) < 1e-9, "{} sits at {anchor:?}, not {center:?}", item.kind);
    assert!(close(bounds.width, radius * 2.0) && close(bounds.height, radius * 2.0), "{} is {bounds:?}, not radius {radius}", item.kind);
}

fn kinds_in_order(items: &[OverlayItem], wanted: &[&str]) -> Vec<&'static str> {
    let mut order: Vec<&'static str> = Vec::new();
    for item in items.iter().filter(|item| wanted.contains(&item.kind)) {
        let kind = if item.kind.starts_with("plus") { "plus" } else { item.kind };
        if order.last() != Some(&kind) {
            order.push(kind);
        }
    }
    order
}

#[test]
fn the_selected_leg_draws_its_handles_and_pluses_between_its_line_and_the_trace() {
    let mut canvas = smooth_bend_canvas();
    canvas.click(BEND.0, BEND.1);
    canvas.click(BEND.0, BEND.1);
    assert!(matches!(canvas.model.selection(), Some(Selection::Bend { index: 0, .. })), "{:?}", canvas.model.selection());
    let gap = MovedGapEnd { point: point(150.0, 0.0), angle: 0.0 };
    let items = overlay(&canvas, &[gap], &[point(120.0, 0.0)]);
    let swift_draw_order = ["bend", "selected", "handle-line", "handle", "selected", "insertion-anchor", "plus", "moved-gap", "finding"];
    let drawn = kinds_in_order(&items, &["bend", "selected", "handle-line", "handle", "insertion-anchor", "plus-underlay", "plus", "plus-ring", "moved-gap", "trace-dot", "finding"]);
    assert_eq!(drawn, swift_draw_order);
}

#[test]
fn handles_pluses_and_hover_rings_use_swifts_sizes_and_colors() {
    let mut canvas = smooth_bend_canvas();
    canvas.click(BEND.0, BEND.1);
    let positions = handle_positions(&canvas);
    assert_eq!(positions.len(), 2);
    let (segment, end, chosen) = positions[0];
    canvas.click(chosen.x, chosen.y);
    assert_eq!(canvas.model.selection(), Some(&Selection::Handle { from: CourseControlID::new("a-s"), to: CourseControlID::new("a-1"), segment, end }));

    let items = overlay(&canvas, &[], &[]);
    let first_ring = items.iter().position(|item| item.kind == "handle").expect("a handle ring");
    let last_line = items.iter().rposition(|item| item.kind == "handle-line").expect("a handle line");
    assert!(last_line < first_ring, "the direction lines go under the rings");
    for line in of_kind(&items, "handle-line") {
        assert_stroke(line, HIGHLIGHT, 1.0, false);
    }
    let rings = of_kind(&items, "handle");
    assert_eq!(rings.len(), 2);
    for ring in rings {
        let (anchor, _) = screen_shape(ring);
        let position = positions.iter().find(|(_, _, position)| position.distance(&anchor) < 1e-9).expect("a ring on a handle").2;
        assert_ring(ring, position, 3.5);
        assert_stroke(ring, HIGHLIGHT, 1.0, false);
        let fill = if position == chosen { HIGHLIGHT } else { WHITE };
        assert_eq!(ring.fill.map(|(color, _)| color), Some(fill));
    }
    for underlay in of_kind(&items, "plus-underlay") {
        assert_eq!(screen_shape(underlay).1.width, 8.0);
        assert_stroke(underlay, WHITE, 4.0, true);
    }
    let small = of_kind(&items, "plus");
    assert!(!small.is_empty());
    for plus in small {
        assert_eq!(screen_shape(plus).1.width, 8.0);
        assert_stroke(plus, HIGHLIGHT, 2.0, true);
    }

    let hovered = hovered_overlay(&mut canvas, positions[1].2);
    let ring = of_kind(&hovered, "hover");
    assert_eq!(ring.len(), 1);
    assert_ring(ring[0], positions[1].2, 7.0);
    assert_stroke(ring[0], HOVER_HALO, 3.0, false);

    canvas.click(BEND.0, BEND.1);
    let selected_bend = overlay(&canvas, &[], &[]);
    let bend_ring = of_kind(&selected_bend, "selected").into_iter().find(|item| matches!(item.parts[..], [OverlayPart::Screen { .. }])).expect("the selected bend ring");
    assert_ring(bend_ring, point(BEND.0, BEND.1), 6.0);
    let hovered_bend = hovered_overlay(&mut canvas, point(BEND.0, BEND.1));
    let ring = of_kind(&hovered_bend, "hover");
    assert_eq!(ring.len(), 1);
    assert_ring(ring[0], point(BEND.0, BEND.1), 6.0);
    assert_stroke(ring[0], HOVER_HALO, 3.0, false);
}

#[test]
fn a_plus_sits_mid_way_along_what_shows_outside_the_circles_widened_by_the_press_tolerance() {
    let mut event = straight_course();
    let (s, one, course) = (ControlID::new("s"), ControlID::new("1"), CourseID::new("a"));
    add_bend(&mut event, &s, &one, &course, point(30.0, 0.0), &mut counting_ids()).unwrap();
    let mut canvas = canvas_of(event);
    canvas.click(60.0, 0.0);
    assert!(matches!(canvas.model.selection(), Some(Selection::Leg { .. })), "{:?}", canvas.model.selection());

    let widened = 4.0 / POINTS_PER_MM;
    let circles = canvas.model.view().control_circles(0.0);
    let radius_of = |id: &str| circles.iter().find(|shown| shown.control == ControlID::new(id)).expect("a circle").circle.radius;
    let expected = [(radius_of("s") + widened + 30.0) / 2.0, (30.0 + 100.0 - radius_of("1") - widened) / 2.0];
    let items = overlay(&canvas, &[], &[]);
    let pluses: Vec<f64> = of_kind(&items, "plus").into_iter().map(|plus| screen_shape(plus).0.x).collect();
    assert_eq!(pluses.len(), 2);
    for (drawn, expected) in pluses.iter().zip(expected) {
        assert!(close(*drawn, expected), "a plus at x = {drawn}, expected {expected}");
    }
}

#[test]
fn only_the_lit_plus_is_drawn_large() {
    let mut event = straight_course();
    add_bend(&mut event, &ControlID::new("s"), &ControlID::new("1"), &CourseID::new("a"), point(30.0, 0.0), &mut counting_ids()).unwrap();
    let mut canvas = canvas_of(event);
    canvas.click(60.0, 0.0);
    let small = overlay(&canvas, &[], &[]);
    let pluses: Vec<MapPoint> = of_kind(&small, "plus").into_iter().map(|plus| screen_shape(plus).0).collect();
    assert_eq!((pluses.len(), of_kind(&small, "plus-ring").len()), (2, 0));

    let lit = hovered_overlay(&mut canvas, pluses[1]);
    let rings = of_kind(&lit, "plus-ring");
    assert_eq!(rings.len(), 1);
    assert_ring(rings[0], pluses[1], LegPlus::REACH_POINTS);
    assert_eq!(rings[0].fill.map(|(color, _)| color), Some(WHITE));
    assert_stroke(rings[0], HIGHLIGHT, 2.0, false);
    let crosses: Vec<(MapPoint, f64)> = of_kind(&lit, "plus").into_iter().map(|plus| (screen_shape(plus).0, screen_shape(plus).1.width)).collect();
    assert_eq!(crosses, vec![(pluses[0], 8.0), (pluses[1], LegPlus::REACH_POINTS)]);
    assert_eq!(of_kind(&lit, "plus-underlay").len(), 1);

    canvas.model.leave_hover();
    assert!(of_kind(&overlay(&canvas, &[], &[]), "plus-ring").is_empty());
}

#[test]
fn handles_come_before_bends_grips_before_pluses_and_pluses_before_the_leg_line() {
    let mut canvas = smooth_bend_canvas();
    canvas.click(BEND.0, BEND.1);
    let leg = canvas.model.selection().cloned().expect("the leg is selected");
    let handle = handle_positions(&canvas)[0];
    let view = canvas.model.view();
    let context = |tolerance: f64, pluses: Vec<LegPlus>| PickContext {
        map_per_point: 1.0 / POINTS_PER_MM,
        tolerance,
        selected: Some(leg.clone()),
        pluses,
        trace_end: None,
        controls_first: false,
    };
    let picked = |at: MapPoint, context: PickContext| view.pick_in_order(at, &context, |_| true);
    let handle_selection = Selection::Handle { from: CourseControlID::new("a-s"), to: CourseControlID::new("a-1"), segment: handle.0, end: handle.1 };

    let reach_of_both = handle.2.distance(&point(BEND.0, BEND.1)) + 1.0;
    assert!(matches!(picked(point(BEND.0, BEND.1), context(reach_of_both, Vec::new())), Some(MapPick::Picked(Selection::Handle { .. }))));
    assert_eq!(picked(handle.2, context(1.0, vec![LegPlus::new(0, handle.2)])), Some(MapPick::Picked(handle_selection)));
    let on_the_line = view.leg_path(&ControlID::new("1"), &ControlID::new("f")).expect("the second leg").point_at_distance(50.0);
    let plus = LegPlus::new(0, point(on_the_line.x, on_the_line.y));
    assert_eq!(picked(plus.position, context(1.0, vec![plus])), Some(MapPick::Plus(plus)));
}
