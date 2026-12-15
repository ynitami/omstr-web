use std::collections::HashSet;

use omstr_model::course_layout::{CourseLayout, LayoutShape};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, UnderlayID};
use omstr_model::primitives::MapPoint;
use omstr_model::symbol_hiding::UnderlaySymbolHiding;
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, MapSymbolShape, SymbolHidingInput, SymbolHidingPlan, SymbolHidingRules};
use omstr_model::symbology::CourseSymbolID;
use omstr_path::{Fill, Path, Point, Rect};

fn map() -> UnderlayID {
    UnderlayID::new("map")
}

fn symbols() -> Vec<MapSymbolEntry> {
    let mut work = MapSymbolEntry::new(999_000, "999.0", "Work", MapSymbolShape::Line);
    work.is_hidden_in_ocad = true;
    vec![
        MapSymbolEntry::new(401_000, "401.0", "Open land", MapSymbolShape::Area),
        MapSymbolEntry::new(505_000, "505.0", "Path", MapSymbolShape::Line),
        MapSymbolEntry::new(601_000, "601.0", "North line", MapSymbolShape::Line),
        work,
    ]
}

fn codes(list: &[&str]) -> HashSet<String> {
    list.iter().map(|code| code.to_string()).collect()
}

struct Row {
    name: &'static str,
    draws: bool,
    everywhere: &'static [&'static str],
    omits_north_lines: bool,
    draws_everything: bool,
    overview: bool,
    inside_circles: Option<&'static [&'static str]>,
}

const ROW: Row =
    Row { name: "", draws: true, everywhere: &[], omits_north_lines: false, draws_everything: false, overview: false, inside_circles: None };

fn plan(course: &Course, row: &Row) -> SymbolHidingPlan {
    SymbolHidingRules::plan(SymbolHidingInput {
        course,
        underlay: &map(),
        symbols: &symbols(),
        north_line_codes: &codes(&["601.0"]),
        draws_everything: row.draws_everything,
        is_overview: row.overview,
    })
}

#[test]
fn which_codes_stay_hidden_inside_the_circles() {
    let rows = [
        Row { name: "off keeps today's plan", draws: false, everywhere: &["401.0", "505.0"], ..ROW },
        Row { name: "on with hidden symbols shows all of them in the circles", everywhere: &["401.0", "505.0"], inside_circles: Some(&[]), ..ROW },
        Row { name: "on with nothing hidden makes no area", ..ROW },
        Row { name: "symbols hidden in OCAD are not chosen, so nothing to show", everywhere: &["999.0"], ..ROW },
        Row { name: "omitted north lines stay hidden in the circles", everywhere: &["401.0"], omits_north_lines: true, inside_circles: Some(&["601.0"]), ..ROW },
        Row { name: "omitting north lines alone is not a hidden choice", omits_north_lines: true, ..ROW },
        Row { name: "hiding only the north line symbol of a course that omits them", everywhere: &["601.0"], omits_north_lines: true, ..ROW },
        Row { name: "stage 1 and the draw-everything toggle", everywhere: &["401.0"], draws_everything: true, ..ROW },
        Row { name: "a forked overview still shows them", everywhere: &["401.0"], overview: true, inside_circles: Some(&[]), ..ROW },
    ];
    for row in &rows {
        let mut course = Course::new(CourseID::new("c"), "C", 10000);
        course.draws_whole_map_in_circles = row.draws;
        course.omits_north_lines = row.omits_north_lines;
        course.symbol_hiding = vec![UnderlaySymbolHiding {
            underlay: map(),
            hidden_everywhere: row.everywhere.iter().map(|code| code.to_string()).collect(),
            hidden_in_white: vec![],
        }];
        let planned = plan(&course, row);
        assert_eq!(planned.inside_circles, row.inside_circles.map(codes), "{}", row.name);
        let mut off = course.clone();
        off.draws_whole_map_in_circles = false;
        let today = plan(&off, row);
        let without_circles = SymbolHidingPlan { inside_circles: None, ..planned };
        assert_eq!(without_circles, today, "{}", row.name);
    }
}

fn event_with(kinds: &[(&str, ControlKind, f64, f64)], draws: bool) -> Event {
    let mut event = Event::new("Test", 10000);
    let mut course = Course::new(CourseID::new("course-a"), "A", 10000);
    for (index, (code, kind, x, y)) in kinds.iter().enumerate() {
        let control = Control::new(ControlID::new(format!("control-{code}")), *code, *kind, MapPoint::new(*x, *y));
        course.elements.push(CourseElement::Control(CourseControl::new(CourseControlID::new(format!("a-{index}")), control.id.clone())));
        event.controls.push(control);
    }
    course.draws_whole_map_in_circles = draws;
    event.courses = vec![course];
    event
}

fn start_control_finish(draws: bool) -> Event {
    event_with(&[("S1", ControlKind::Start, 0.0, 0.0), ("31", ControlKind::Control, 100.0, 0.0), ("F1", ControlKind::Finish, 100.0, 100.0)], draws)
}

fn layout(event: &Event) -> CourseLayout<'_> {
    event.layout(&event.courses[0]).expect("a layout")
}

fn inside(area: &Path, x: f64, y: f64) -> bool {
    area.contains(Point::new(x, y), Fill::WINDING)
}

#[test]
fn off_makes_no_area() {
    let event = start_control_finish(false);
    assert!(layout(&event).whole_map_area(None).is_none());
}

#[test]
fn the_area_is_the_inside_of_the_start_control_and_finish_up_to_the_line() {
    let event = start_control_finish(true);
    let area = layout(&event).whole_map_area(None).expect("an area");
    let line = 0.35 * 1.5;
    let rows = [
        ("start centre", (0.0, 0.0), true),
        ("control centre", (100.0, 0.0), true),
        ("finish centre", (100.0, 100.0), true),
        ("just inside the control line", (100.0 + 3.75 - line / 2.0 - 0.05, 0.0), true),
        ("on the control line", (100.0 + 3.75 - line / 4.0, 0.0), false),
        ("just inside the finish's outer line", (100.0, 100.0 + 4.5 - line / 2.0 - 0.05), true),
        ("on the finish's outer line", (100.0, 100.0 + 4.5 - line / 4.0), false),
        ("between the controls", (50.0, 0.0), false),
    ];
    for (name, (x, y), expected) in rows {
        assert_eq!(inside(&area, x, y), expected, "{name}");
    }
    let start_inside = 6.0 * 1.5 / 3.0_f64.sqrt() - line;
    let min_x = area.bounding_box().expect("a box").x;
    assert!((min_x - -start_inside / 2.0).abs() <= 0.05, "{min_x}");
}

#[test]
fn the_area_includes_the_inside_of_a_map_exchange_circle() {
    let event =
        event_with(&[("S1", ControlKind::Start, 0.0, 0.0), ("X", ControlKind::MapExchange, 100.0, 0.0), ("F1", ControlKind::Finish, 100.0, 100.0)], true);
    let layout = layout(&event);
    let area = layout.whole_map_area(None).expect("an area");
    let exchange = layout.items.iter().find(|item| item.symbol == CourseSymbolID::MapExchange).expect("the exchange");
    let LayoutShape::Stroke(stroke) = &exchange.shape else { panic!("the exchange is drawn as a line") };
    let radius = stroke.path.bounding_box().expect("a box").width / 2.0;
    assert!(inside(&area, 100.0, 0.0));
    assert!(inside(&area, 100.0, radius - stroke.width));
    assert!(!inside(&area, 100.0, radius + stroke.width));
}

#[test]
fn the_white_is_taken_out_of_the_area() {
    let mut white = Path::new();
    white.add_rect(Rect::new(90.0, -10.0, 20.0, 20.0));
    let event = start_control_finish(true);
    let area = layout(&event).whole_map_area(Some(&white)).expect("an area");
    assert!(!inside(&area, 100.0, 0.0));
    assert!(inside(&area, 0.0, 0.0));
    assert!(inside(&area, 100.0, 100.0));
}
