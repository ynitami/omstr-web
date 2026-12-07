mod support;

use omstr_edit::sheet_editing::{add_sheet, add_window, layout_of, rotate_window, set_shape, NewWindow, SheetContext};
use omstr_edit::sheet_paper_press::{paper_target, DialSize, PaperPressTarget, SheetDial};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{PaperPoint, SheetID, SheetWindowID, WindowShape};
use omstr_model::sheet_title::{SheetTitle, TitleMeasures};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::Point;
use omstr_text::FontLibrary;
use support::ids;

fn course() -> CourseID {
    CourseID::new("a")
}

fn with_context<T>(body: impl FnOnce(&SheetContext) -> T) -> T {
    let library = FontLibrary::latin_only();
    let measures = TitleMeasures::BUNDLED;
    body(&SheetContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() })
}

fn event(degrees: f64) -> (Event, SheetID, SheetWindowID) {
    let mut event = Event::new("Press", 10000);
    let spots = [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("f", ControlKind::Finish, 6.0, -55.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut first = Course::new(course(), "押す", 10000);
    first.elements = spots.iter().map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(*id), ControlID::new(*id)))).collect();
    event.courses = vec![first];
    let sheet = add_sheet(&mut event, &mut ids);
    let window = with_context(|context| {
        add_window(&mut event, &sheet, NewWindow { course: Some(&course()), range: None, at: Some(PaperPoint::new(100.0, 110.0)) }, context, &mut ids)
    })
    .unwrap();
    rotate_window(&mut event, &window, &sheet, degrees).unwrap();
    (event, sheet, window)
}

fn dial() -> DialSize {
    DialSize { radius: 3.0, reach: 4.0 }
}

fn target(event: &Event, at: PaperPoint, sheet: &SheetID, selected: Option<&SheetWindowID>) -> PaperPressTarget {
    with_context(|context| paper_target(event, at, sheet, selected, dial(), context))
}

#[test]
fn the_north_dial_sits_beyond_the_outline_in_the_direction_of_map_north() {
    let (upright, sheet, window) = event(0.0);
    let (north, center, bounds) = with_context(|context| {
        let layout = layout_of(&upright, &window, &sheet, context).unwrap();
        (SheetDial::center(&layout, false, 3.0), layout.paper_center(), layout.outline().bounds())
    });
    assert!((north.x - center.x).abs() <= 0.001);
    assert!((north.y - (bounds.min_y() - SheetDial::GAP - 3.0)).abs() <= 0.001);
    let (turned, turned_sheet, turned_window) = event(90.0);
    let (east, center, bounds) = with_context(|context| {
        let layout = layout_of(&turned, &turned_window, &turned_sheet, context).unwrap();
        (SheetDial::center(&layout, false, 3.0), layout.paper_center(), layout.outline().bounds())
    });
    assert!((east.y - center.y).abs() <= 0.001);
    assert!((east.x - (bounds.max_x() + SheetDial::GAP + 3.0)).abs() <= 0.001);
}

#[test]
fn dragging_the_dial_turns_clockwise_and_snaps_to_the_step() {
    let center = Point::new(50.0, 50.0);
    assert_eq!(SheetDial::degrees(center, Point::new(50.0, 10.0), 1.0), 0.0);
    assert_eq!(SheetDial::degrees(center, Point::new(90.0, 50.0), 1.0), 90.0);
    assert_eq!(SheetDial::degrees(center, Point::new(10.0, 50.0), 1.0), 270.0);
    assert_eq!(SheetDial::degrees(center, Point::new(90.0, 40.0), 15.0), 75.0);
}

#[test]
fn the_dial_reads_straight_down_as_half_a_turn_and_rounds_halves_away_from_zero() {
    let center = Point::new(50.0, 50.0);
    assert_eq!(SheetDial::degrees(center, Point::new(50.0, 90.0), 1.0), 180.0);
    assert_eq!(SheetDial::degrees(center, Point::new(50.0, 90.0), 90.0), 180.0);
    assert_eq!(SheetDial::degrees(center, Point::new(90.0, 10.0), 90.0), 90.0);
    assert_eq!(SheetDial::degrees(center, Point::new(10.0, 10.0), 90.0), 270.0);
    assert_eq!(SheetDial::degrees(center, Point::new(90.0, 10.0 - 1e-6), 90.0), 0.0);
    assert_eq!(SheetDial::degrees(center, Point::new(10.0, 10.0 - 1e-6), 90.0), 0.0);
    assert_eq!(SheetDial::degrees(center, Point::new(10.0, 50.0 + 1e-9), 90.0), 270.0);
}

#[test]
fn a_rectangle_dial_reaches_by_the_nearer_side() {
    let (mut event, sheet, window) = event(0.0);
    with_context(|context| set_shape(&mut event, WindowShape::Rectangle, &window, &sheet, context)).unwrap();
    let (north, center, bounds) = with_context(|context| {
        let layout = layout_of(&event, &window, &sheet, context).unwrap();
        (SheetDial::center(&layout, false, 3.0), layout.paper_center(), layout.outline().bounds())
    });
    assert!((north.x - center.x).abs() <= 1e-9);
    assert!((north.y - (bounds.min_y() - 1.5 - 3.0)).abs() <= 1e-9);
    let diagonal = with_context(|context| {
        let layout = layout_of(&event, &window, &sheet, context).unwrap();
        SheetDial::center_at(&layout, false, 3.0, 45.0)
    });
    let reach = (bounds.width / 2.0).min(bounds.height / 2.0) / (45f64).to_radians().sin();
    let distance = reach + 1.5 + 3.0;
    assert!((diagonal.x - (center.x + distance * (45f64).to_radians().sin())).abs() <= 1e-9);
    assert!((diagonal.y - (center.y - distance * (45f64).to_radians().cos())).abs() <= 1e-9);
}

#[test]
fn the_dial_wins_over_the_window_only_when_the_window_is_selected() {
    let (event, sheet, window) = event(0.0);
    let (dial_center, center) = with_context(|context| {
        let layout = layout_of(&event, &window, &sheet, context).unwrap();
        (SheetDial::center(&layout, false, 3.0), layout.paper_center())
    });
    let on_dial = PaperPoint::new(dial_center.x, dial_center.y);
    assert_eq!(target(&event, on_dial, &sheet, Some(&window)), PaperPressTarget::NorthDial(window.clone()));
    assert_eq!(target(&event, on_dial, &sheet, None), PaperPressTarget::Paper);
    let inside = PaperPoint::new(center.x, center.y);
    assert_eq!(target(&event, inside, &sheet, None), PaperPressTarget::Window(window.clone()));
    let title = with_context(|context| SheetTitle::layout(&event, event.sheet(&sheet).unwrap(), context.library, context.measures).bounds);
    assert_eq!(target(&event, PaperPoint::new(title.mid_x(), title.mid_y()), &sheet, None), PaperPressTarget::Title);
    assert_eq!(target(&event, PaperPoint::new(5.0, 205.0), &sheet, None), PaperPressTarget::Paper);
}

#[test]
fn the_later_window_wins_where_windows_overlap() {
    let (mut event, sheet, first) = event(0.0);
    let second = with_context(|context| {
        add_window(&mut event, &sheet, NewWindow { course: Some(&course()), range: None, at: Some(PaperPoint::new(110.0, 110.0)) }, context, &mut ids)
    })
    .unwrap();
    assert_eq!(target(&event, PaperPoint::new(105.0, 110.0), &sheet, Some(&first)), PaperPressTarget::Window(second));
}

#[test]
fn the_title_counts_from_its_low_edges_but_not_its_high_edges_and_only_when_drawn() {
    let (mut event, sheet, _) = event(0.0);
    let title = with_context(|context| SheetTitle::layout(&event, event.sheet(&sheet).unwrap(), context.library, context.measures).bounds);
    assert_eq!(target(&event, PaperPoint::new(title.min_x(), title.min_y()), &sheet, None), PaperPressTarget::Title);
    assert_eq!(target(&event, PaperPoint::new(title.max_x(), title.mid_y()), &sheet, None), PaperPressTarget::Paper);
    assert_eq!(target(&event, PaperPoint::new(title.mid_x(), title.max_y()), &sheet, None), PaperPressTarget::Paper);
    event.sheets[0].draws_title = false;
    assert_eq!(target(&event, PaperPoint::new(title.mid_x(), title.mid_y()), &sheet, None), PaperPressTarget::Paper);
}

#[test]
fn the_dial_comes_before_the_title_and_the_badge_belongs_to_its_window() {
    let (mut event, sheet, window) = event(0.0);
    let (dial_center, badge) = with_context(|context| {
        let layout = layout_of(&event, &window, &sheet, context).unwrap();
        (SheetDial::center(&layout, false, 3.0), layout.badge_center(false))
    });
    event.sheets[0].title_position = Some(PaperPoint::new(dial_center.x - 1.0, dial_center.y - 1.0));
    let on_dial = PaperPoint::new(dial_center.x, dial_center.y);
    assert_eq!(target(&event, on_dial, &sheet, Some(&window)), PaperPressTarget::NorthDial(window.clone()));
    assert_eq!(target(&event, on_dial, &sheet, None), PaperPressTarget::Title);
    event.sheets[0].title_position = Some(PaperPoint::new(250.0, 10.0));
    assert_eq!(target(&event, PaperPoint::new(badge.x, badge.y), &sheet, None), PaperPressTarget::Window(window.clone()));
    event.sheets[0].draws_title = false;
    assert_eq!(target(&event, PaperPoint::new(badge.x, badge.y), &sheet, None), PaperPressTarget::Paper);
    assert_eq!(target(&event, on_dial, &SheetID::new("gone"), Some(&window)), PaperPressTarget::Paper);
}

#[test]
fn every_paper_press_target_is_named() {
    let window = SheetWindowID::new("w");
    let targets = [PaperPressTarget::NorthDial(window.clone()), PaperPressTarget::Title, PaperPressTarget::Window(window), PaperPressTarget::Paper];
    let names: Vec<&str> = targets
        .iter()
        .map(|target| match target {
            PaperPressTarget::NorthDial(_) => "northDial",
            PaperPressTarget::Title => "title",
            PaperPressTarget::Window(_) => "window",
            PaperPressTarget::Paper => "paper",
        })
        .collect();
    assert_eq!(names, vec!["northDial", "title", "window", "paper"]);
}
