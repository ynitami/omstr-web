mod support;

use omstr_edit::event_editing::delete_course;
use omstr_edit::fork_editing::{insert_fork, ElementContainer, ElementLocation};
use omstr_edit::sheet_editing::{
    add_sheet, add_window, delete_sheet, delete_window, empty_window_center, free_position, layout_of, minimum_manual_size, move_map_center,
    move_title, move_window, move_window_in_order, rename_sheet, resize_window, rotate_window, set_course, set_draws_cut_lines, set_draws_title,
    set_shape, set_sizing, sheets_with_windows, NewWindow, SheetContext, SheetEditError, WindowChange, FREE_POSITION_STEP,
};
use omstr_edit::sheet_notices::{sheet_notices, SheetNotice, SheetNoticeCounterpart, SheetNoticeKind, SheetNoticeSubject};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::{EntityID, MapPoint, MapRect};
use omstr_model::sheet::{ManualWindowFrame, PaperPoint, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetGeometry, SheetSize, WindowOutline, WindowSizing};
use omstr_model::sheet_title::{SheetTitle, TitleMeasures};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{Point, Rect};
use omstr_text::FontLibrary;
use support::ids;

fn course() -> CourseID {
    CourseID::new("course-sheet")
}

fn other() -> CourseID {
    CourseID::new("course-other")
}

fn empty() -> CourseID {
    CourseID::new("course-empty")
}

fn rect(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> MapRect {
    MapRect { min_x, min_y, max_x, max_y }
}

fn event() -> Event {
    let mut event = Event::new("Sheet", 10000);
    let spots = [
        ("s", ControlKind::Start, 10.0, -12.0),
        ("41", ControlKind::Control, 31.0, -9.0),
        ("42", ControlKind::Control, 47.0, -26.0),
        ("43", ControlKind::Control, 38.0, -47.0),
        ("f", ControlKind::Finish, 6.0, -55.0),
    ];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut first = Course::new(course(), "回す", 10000);
    first.elements = spots
        .iter()
        .map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("a-{id}")), ControlID::new(*id))))
        .collect();
    first.print_area = Some(rect(0.0, -70.0, 70.0, 0.0));
    let mut second = Course::new(other(), "短い", 10000);
    second.elements =
        ["s", "42", "f"].iter().map(|id| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("b-{id}")), ControlID::new(*id)))).collect();
    let mut third = Course::new(empty(), "空", 10000);
    third.print_area = Some(rect(100.0, -40.0, 140.0, 0.0));
    event.courses = vec![first, second, third];
    event
}

struct Sheet {
    event: Event,
    sheet: SheetID,
    library: FontLibrary,
}

impl Sheet {
    fn new() -> Sheet {
        let mut event = event();
        let sheet = add_sheet(&mut event, &mut ids);
        Sheet { event, sheet, library: FontLibrary::latin_only() }
    }

    fn run<T>(&mut self, body: impl FnOnce(&mut Event, &SheetID, &SheetContext) -> T) -> T {
        let measures = TitleMeasures::BUNDLED;
        let context = SheetContext { library: &self.library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() };
        body(&mut self.event, &self.sheet, &context)
    }

    fn add(&mut self, course: Option<&CourseID>, at: Option<PaperPoint>) -> Result<SheetWindowID, SheetEditError> {
        self.run(|event, sheet, context| add_window(event, sheet, NewWindow { course, range: None, at }, context, &mut ids))
    }

    fn add_course(&mut self, course: CourseID, at: Option<PaperPoint>) -> SheetWindowID {
        self.add(Some(&course), at).unwrap()
    }

    fn layout(&mut self, window: &SheetWindowID) -> LayoutFacts {
        self.run(|event, sheet, context| {
            let layout = layout_of(event, window, sheet, context).unwrap();
            LayoutFacts {
                sizing: layout.sizing(),
                map_center: layout.map_center,
                size: layout.size,
                symbols_fit: layout.symbols_fit,
                enclosure_offset: layout.enclosure_offset,
                paper_center: layout.paper_center(),
                outline: layout.outline(),
                draws_course: layout.draws_course,
                minimum: minimum_manual_size(&layout),
            }
        })
    }

    fn notices(&mut self) -> Vec<SheetNotice> {
        self.run(|event, _, context| sheet_notices(event, None, context))
    }

    fn kinds(&mut self) -> Vec<SheetNoticeKind> {
        self.notices().iter().map(|notice| notice.kind).collect()
    }

    fn window(&self, id: &SheetWindowID) -> SheetWindow {
        self.event.sheet(&self.sheet).unwrap().window(id).unwrap().clone()
    }

    fn windows(&self) -> Vec<SheetWindowID> {
        self.event.sheet(&self.sheet).unwrap().windows.iter().map(|window| window.id.clone()).collect()
    }

    fn first_window(&self) -> SheetWindowID {
        self.event.sheets[0].windows[0].id.clone()
    }
}

struct LayoutFacts {
    sizing: WindowSizing,
    map_center: MapPoint,
    size: SheetSize,
    symbols_fit: bool,
    enclosure_offset: Point,
    paper_center: Point,
    outline: WindowOutline,
    draws_course: bool,
    minimum: SheetSize,
}

fn close(a: f64, b: f64, accuracy: f64) -> bool {
    (a - b).abs() <= accuracy
}

#[test]
fn new_sheets_take_the_first_free_default_name_on_a_landscape_a4_with_title_and_no_cut_lines() {
    let mut event = event();
    let first = add_sheet(&mut event, &mut ids);
    let second = add_sheet(&mut event, &mut ids);
    assert_eq!(event.sheets.iter().map(|sheet| sheet.name.as_str()).collect::<Vec<_>>(), vec!["シート 1", "シート 2"]);
    assert_eq!(event.sheet(&first).unwrap().paper, SheetPaper::A4_LANDSCAPE);
    assert!(event.sheet(&first).unwrap().draws_title);
    assert!(!event.sheet(&first).unwrap().draws_cut_lines);
    delete_sheet(&mut event, &first).unwrap();
    add_sheet(&mut event, &mut ids);
    assert_eq!(event.sheets.iter().map(|sheet| sheet.name.as_str()).collect::<Vec<_>>(), vec!["シート 2", "シート 1"]);
    assert_eq!(delete_sheet(&mut event, &first), Err(SheetEditError::UnknownSheet));
    assert!(event.sheet(&second).is_some());
}

#[test]
fn renaming_refuses_empty_names_and_names_that_make_the_same_file() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    let other_sheet = add_sheet(&mut s.event, &mut ids);
    rename_sheet(&mut s.event, &other_sheet, "Practice").unwrap();
    assert_eq!(rename_sheet(&mut s.event, &sheet, "  "), Err(SheetEditError::EmptyName));
    assert_eq!(rename_sheet(&mut s.event, &sheet, "practice"), Err(SheetEditError::DuplicateName("Practice".to_string())));
    rename_sheet(&mut s.event, &other_sheet, "練習/A").unwrap();
    assert_eq!(rename_sheet(&mut s.event, &sheet, "練習-a"), Err(SheetEditError::DuplicateName("練習/A".to_string())));
    rename_sheet(&mut s.event, &other_sheet, "practice").unwrap();
    assert_eq!(s.event.sheet(&other_sheet).unwrap().name, "practice");
    rename_sheet(&mut s.event, &sheet, " 本番 ").unwrap();
    assert_eq!(s.event.sheet(&sheet).unwrap().name, "本番");
}

#[test]
fn renaming_trims_newlines_and_zero_width_spaces_and_compares_names_under_canonical_equivalence() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    rename_sheet(&mut s.event, &sheet, "\u{200B}\n本番\u{3000}\r\n").unwrap();
    assert_eq!(s.event.sheet(&sheet).unwrap().name, "本番");
    assert_eq!(rename_sheet(&mut s.event, &sheet, "\u{200B}\n"), Err(SheetEditError::EmptyName));
    let other_sheet = add_sheet(&mut s.event, &mut ids);
    rename_sheet(&mut s.event, &other_sheet, "Caf\u{E9}").unwrap();
    assert_eq!(rename_sheet(&mut s.event, &sheet, "Cafe\u{301}"), Err(SheetEditError::DuplicateName("Caf\u{E9}".to_string())));
    rename_sheet(&mut s.event, &sheet, "Cafe").unwrap();
    assert_eq!(s.event.sheet(&sheet).unwrap().name, "Cafe");
}

#[test]
fn adding_a_window_needs_a_chosen_course_without_forks() {
    let mut s = Sheet::new();
    assert_eq!(s.add(None, None), Err(SheetEditError::NoCourseChosen));
    assert_eq!(s.add(Some(&CourseID::new("gone")), None), Err(SheetEditError::UnknownCourse));
    insert_fork(&mut s.event, &ElementLocation::new(ElementContainer::Course(other()), 1), 2, &mut ids).unwrap();
    assert_eq!(s.add(Some(&other()), None), Err(SheetEditError::ForkedCourse("短い".to_string())));
    let window = s.add_course(course(), None);
    assert_eq!(s.run(|event, sheet, context| set_course(event, &other(), &window, sheet, context)), Err(SheetEditError::ForkedCourse("短い".to_string())));
    assert_eq!(s.windows().len(), 1);
}

#[test]
fn a_new_window_fits_the_symbols_as_an_unturned_circle_in_the_first_free_place() {
    let mut s = Sheet::new();
    let first = s.add_course(course(), None);
    let second = s.add_course(course(), None);
    let saved = s.window(&first);
    assert_eq!(saved.shape, WindowShape::Circle);
    assert_eq!(saved.rotation_degrees, 0.0);
    assert_eq!(saved.manual_frame, None);
    assert_eq!(s.notices(), vec![]);
    let (a, b) = (s.layout(&first), s.layout(&second));
    assert!(a.paper_center.y < b.paper_center.y + 1.0);
    assert!(!a.outline.overlaps(&b.outline));
    assert!(a.paper_center.x < 297.0 / 2.0);
}

#[test]
fn a_window_for_a_course_without_controls_starts_as_a_sixty_millimetre_hand_set_circle_on_the_print_area() {
    let mut s = Sheet::new();
    let window = s.add_course(empty(), Some(PaperPoint::new(100.0, 100.0)));
    let saved = s.window(&window);
    assert_eq!(saved.manual_frame, Some(ManualWindowFrame { map_center: MapPoint::new(120.0, -20.0), width: 60.0, height: 60.0 }));
    assert_eq!(saved.paper_center, PaperPoint::new(100.0, 100.0));
    assert_eq!(s.run(|event, sheet, context| set_sizing(event, WindowSizing::Fitted, &window, sheet, context)), Err(SheetEditError::NoEnclosedSymbols));
}

#[test]
fn turning_keeps_the_angle_between_zero_and_three_hundred_sixty() {
    let mut s = Sheet::new();
    let window = s.add_course(course(), None);
    let sheet = s.sheet.clone();
    rotate_window(&mut s.event, &window, &sheet, -90.0).unwrap();
    assert_eq!(s.window(&window).rotation_degrees, 270.0);
    rotate_window(&mut s.event, &window, &sheet, 360.0).unwrap();
    assert!(s.window(&window).rotation_degrees.is_sign_positive());
    assert_eq!(s.window(&window).rotation_degrees, 0.0);
}

#[test]
fn hand_set_sizing_starts_from_the_fitted_frame_and_cannot_shrink_below_it() {
    let mut s = Sheet::new();
    let window = s.add_course(course(), None);
    s.run(|event, sheet, context| set_shape(event, WindowShape::Rectangle, &window, sheet, context)).unwrap();
    s.run(|event, sheet, _| rotate_window(event, &window, sheet, 30.0)).unwrap();
    let fitted = s.layout(&window);
    s.run(|event, sheet, context| set_sizing(event, WindowSizing::Manual, &window, sheet, context)).unwrap();
    let manual = s.layout(&window);
    assert_eq!(manual.sizing, WindowSizing::Manual);
    assert!(close(manual.map_center.x, fitted.map_center.x, 1e-9));
    assert!(close(manual.map_center.y, fitted.map_center.y, 1e-9));
    assert!(close(manual.size.width, fitted.size.width, 1e-9));
    assert!(close(manual.size.height, fitted.size.height, 1e-9));

    s.run(|event, sheet, context| resize_window(event, &window, sheet, SheetSize::new(10.0, 10.0), context)).unwrap();
    let shrunk = s.layout(&window);
    assert!(close(shrunk.size.width, fitted.size.width, 1e-6));
    assert!(close(shrunk.size.height, fitted.size.height, 1e-6));
    assert!(shrunk.symbols_fit);

    let wider = SheetSize::new(fitted.size.width + 20.0, fitted.size.height + 10.0);
    s.run(|event, sheet, context| resize_window(event, &window, sheet, wider, context)).unwrap();
    s.run(|event, sheet, context| move_map_center(event, &window, sheet, MapPoint::new(500.0, 500.0), context)).unwrap();
    let moved = s.layout(&window);
    assert!(moved.symbols_fit);
    assert!(close(moved.enclosure_offset.x.abs(), 10.0, 1e-6));
    assert!(close(moved.enclosure_offset.y.abs(), 5.0, 1e-6));

    s.run(|event, sheet, context| resize_window(event, &window, sheet, SheetSize::new(1.0, 1.0), context)).unwrap();
    let held = s.layout(&window);
    assert!(close(held.size.width, fitted.size.width + 20.0, 1e-6));
    assert!(close(held.size.height, fitted.size.height + 10.0, 1e-6));
}

#[test]
fn a_hand_set_circle_keeps_its_height_and_its_symbols_inside() {
    let mut s = Sheet::new();
    let window = s.add_course(course(), None);
    s.run(|event, sheet, context| set_sizing(event, WindowSizing::Manual, &window, sheet, context)).unwrap();
    let fitted = s.layout(&window);
    s.run(|event, sheet, context| resize_window(event, &window, sheet, SheetSize::new(fitted.size.width + 16.0, 5.0), context)).unwrap();
    let frame = s.window(&window).manual_frame.unwrap();
    assert_eq!(frame.height, frame.width);
    s.run(|event, sheet, context| move_map_center(event, &window, sheet, MapPoint::new(-400.0, 300.0), context)).unwrap();
    let moved = s.layout(&window);
    assert!(moved.symbols_fit);
    assert!(close(moved.enclosure_offset.x.hypot(moved.enclosure_offset.y), 8.0, 1e-6));
}

#[test]
fn resizing_and_moving_the_map_centre_of_a_fitted_window_change_nothing() {
    let mut s = Sheet::new();
    let window = s.add_course(course(), None);
    let before = s.event.clone();
    s.run(|event, sheet, context| resize_window(event, &window, sheet, SheetSize::new(200.0, 200.0), context)).unwrap();
    s.run(|event, sheet, context| move_map_center(event, &window, sheet, MapPoint::new(500.0, 500.0), context)).unwrap();
    assert_eq!(s.event, before);
    let minimum = s.layout(&window).minimum;
    let fitted = s.layout(&window).size;
    assert!(close(minimum.width, fitted.width, 1e-9));
    assert_eq!(minimum.width, minimum.height);
}

#[test]
fn changing_shape_or_course_goes_back_to_fitting_the_symbols() {
    let mut s = Sheet::new();
    let window = s.add_course(course(), None);
    s.run(|event, sheet, context| set_sizing(event, WindowSizing::Manual, &window, sheet, context)).unwrap();
    assert_eq!(s.run(|event, sheet, context| set_shape(event, WindowShape::Rectangle, &window, sheet, context)), Ok(WindowChange { reverted_to_fitted: true }));
    assert_eq!(s.window(&window).manual_frame, None);
    assert_eq!(s.run(|event, sheet, context| set_shape(event, WindowShape::Rectangle, &window, sheet, context)), Ok(WindowChange { reverted_to_fitted: false }));
    s.run(|event, sheet, context| set_sizing(event, WindowSizing::Manual, &window, sheet, context)).unwrap();
    assert_eq!(s.run(|event, sheet, context| set_course(event, &other(), &window, sheet, context)), Ok(WindowChange { reverted_to_fitted: true }));
    assert_eq!(s.window(&window).course, other());
    assert_eq!(s.window(&window).manual_frame, None);
    assert_eq!(s.run(|event, sheet, context| set_course(event, &empty(), &window, sheet, context)), Ok(WindowChange { reverted_to_fitted: false }));
    assert_eq!(s.window(&window).manual_frame.map(|frame| frame.width), Some(60.0));
}

#[test]
fn windows_can_be_reordered() {
    let mut s = Sheet::new();
    let a = s.add_course(course(), Some(PaperPoint::new(60.0, 60.0)));
    let b = s.add_course(other(), Some(PaperPoint::new(160.0, 60.0)));
    let c = s.add_course(empty(), Some(PaperPoint::new(160.0, 160.0)));
    let sheet = s.sheet.clone();
    move_window_in_order(&mut s.event, &sheet, 2, 0).unwrap();
    assert_eq!(s.windows(), vec![c.clone(), a.clone(), b.clone()]);
    move_window_in_order(&mut s.event, &sheet, 0, 9).unwrap();
    assert_eq!(s.windows(), vec![a.clone(), b.clone(), c.clone()]);
    move_window_in_order(&mut s.event, &sheet, 2, -4).unwrap();
    assert_eq!(s.windows(), vec![c.clone(), a.clone(), b.clone()]);
    assert_eq!(move_window_in_order(&mut s.event, &sheet, 3, 0), Err(SheetEditError::UnknownWindow));
    delete_window(&mut s.event, &b, &sheet).unwrap();
    assert_eq!(s.windows(), vec![c, a]);
    assert_eq!(delete_window(&mut s.event, &b, &sheet), Err(SheetEditError::UnknownWindow));
}

#[test]
fn deleting_a_course_removes_its_windows_from_every_sheet_but_keeps_the_sheets() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    let other_sheet = add_sheet(&mut s.event, &mut ids);
    s.add_course(course(), None);
    let kept = s.add_course(other(), None);
    s.sheet = other_sheet.clone();
    s.add_course(course(), None);
    assert_eq!(sheets_with_windows(&s.event, &course()).iter().map(|found| found.id.clone()).collect::<Vec<_>>(), vec![sheet.clone(), other_sheet.clone()]);
    assert_eq!(delete_course(&mut s.event, &course()), 2);
    assert_eq!(s.event.sheet(&sheet).unwrap().windows.iter().map(|window| window.id.clone()).collect::<Vec<_>>(), vec![kept]);
    assert_eq!(s.event.sheet(&other_sheet).unwrap().windows, vec![]);
    assert_eq!(s.event.sheets.len(), 2);
}

fn hand_set_rectangle(at: PaperPoint) -> SheetWindow {
    let mut window = SheetWindow::new(EntityID::from_random_bytes(ids()), course(), WindowShape::Rectangle, at);
    window.manual_frame = Some(ManualWindowFrame { map_center: MapPoint::new(28.0, -33.0), width: 100.0, height: 80.0 });
    window
}

#[test]
fn windows_too_close_to_the_paper_edge_are_noticed_but_exactly_five_millimetres_is_not() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    set_draws_title(&mut s.event, false, &sheet).unwrap();
    s.event.sheets[0].windows = vec![hand_set_rectangle(PaperPoint::new(55.0, 45.0))];
    assert_eq!(s.kinds(), vec![]);
    let window = s.first_window();
    move_window(&mut s.event, &window, &sheet, PaperPoint::new(54.9, 45.0)).unwrap();
    assert_eq!(s.kinds(), vec![SheetNoticeKind::PaperEdge]);
    move_window(&mut s.event, &window, &sheet, PaperPoint::new(297.0 - 55.0, 210.0 - 45.0)).unwrap();
    assert_eq!(s.kinds(), vec![]);
    set_draws_cut_lines(&mut s.event, true, &sheet).unwrap();
    assert_eq!(s.kinds(), vec![SheetNoticeKind::PaperEdge]);
}

#[test]
fn the_title_and_the_window_badge_count_for_the_edge_and_for_overlaps() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    s.event.sheets[0].windows = vec![hand_set_rectangle(PaperPoint::new(60.0, 50.0))];
    assert_eq!(s.kinds(), vec![SheetNoticeKind::PaperEdge]);
    let window = s.first_window();
    move_window(&mut s.event, &window, &sheet, PaperPoint::new(70.0, 60.0)).unwrap();
    assert_eq!(s.kinds(), vec![]);
    move_title(&mut s.event, &sheet, PaperPoint::new(80.0, 60.0)).unwrap();
    let found = s.notices();
    assert_eq!(found.iter().map(|notice| notice.kind).collect::<Vec<_>>(), vec![SheetNoticeKind::Overlap]);
    assert_eq!(found[0].counterpart, Some(SheetNoticeCounterpart::Title));
    move_title(&mut s.event, &sheet, PaperPoint::new(290.0, 60.0)).unwrap();
    assert_eq!(s.notices().iter().map(|notice| notice.subject.clone()).collect::<Vec<_>>(), vec![SheetNoticeSubject::Title]);
}

#[test]
fn overlapping_windows_name_the_earlier_window() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    set_draws_title(&mut s.event, false, &sheet).unwrap();
    let first = s.add_course(course(), Some(PaperPoint::new(60.0, 60.0)));
    let second = s.add_course(course(), Some(PaperPoint::new(200.0, 60.0)));
    assert_eq!(s.kinds(), vec![]);
    let radius = s.layout(&first).size.width / 2.0;
    move_window(&mut s.event, &second, &sheet, PaperPoint::new(60.0 + 2.0 * radius + 1.0, 60.0)).unwrap();
    assert_eq!(s.kinds(), vec![]);
    set_draws_cut_lines(&mut s.event, true, &sheet).unwrap();
    let found = s.notices();
    assert_eq!(found.iter().map(|notice| notice.kind).collect::<Vec<_>>(), vec![SheetNoticeKind::Overlap]);
    assert_eq!(found[0].subject, SheetNoticeSubject::Window { id: second, number: 2 });
    assert_eq!(found[0].counterpart, Some(SheetNoticeCounterpart::Window { number: 1 }));
    assert_eq!(found[0].message(), "シート「シート 1」 窓 2が窓 1 と重なっています");
}

#[test]
fn a_window_reaching_past_the_reference_map_is_noticed() {
    let mut s = Sheet::new();
    let mut underlay = Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "map.ocd");
    underlay.extent = Some(rect(-100.0, -150.0, 150.0, 100.0));
    s.event.underlays = vec![underlay];
    s.event.reference_underlay_id = Some(UnderlayID::new("map"));
    let window = s.add_course(course(), None);
    assert_eq!(s.kinds(), vec![]);
    s.run(|event, sheet, context| set_sizing(event, WindowSizing::Manual, &window, sheet, context)).unwrap();
    s.run(|event, sheet, context| resize_window(event, &window, sheet, SheetSize::new(300.0, 300.0), context)).unwrap();
    let outside: Vec<SheetNotice> = s.notices().into_iter().filter(|notice| notice.kind == SheetNoticeKind::OutsideMap).collect();
    assert_eq!(outside.len(), 1);
    assert_eq!(outside[0].message(), "シート「シート 1」 窓 1が地図の外にはみ出しています（はみ出した所は白く刷られます）");
}

#[test]
fn turning_a_hand_set_window_or_forking_its_course_later_is_noticed_without_changing_the_window() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    set_draws_title(&mut s.event, false, &sheet).unwrap();
    let window = s.add_course(course(), Some(PaperPoint::new(120.0, 100.0)));
    s.run(|event, sheet, context| set_shape(event, WindowShape::Rectangle, &window, sheet, context)).unwrap();
    s.run(|event, sheet, context| set_sizing(event, WindowSizing::Manual, &window, sheet, context)).unwrap();
    let before = s.window(&window).manual_frame;
    rotate_window(&mut s.event, &window, &sheet, 45.0).unwrap();
    assert_eq!(s.kinds(), vec![SheetNoticeKind::SymbolsDoNotFit]);
    assert_eq!(s.window(&window).manual_frame, before);
    rotate_window(&mut s.event, &window, &sheet, 0.0).unwrap();
    assert_eq!(s.kinds(), vec![]);
    insert_fork(&mut s.event, &ElementLocation::new(ElementContainer::Course(course()), 2), 2, &mut ids).unwrap();
    assert_eq!(s.kinds(), vec![SheetNoticeKind::Forked]);
    assert!(!s.layout(&window).draws_course);
    assert_eq!(
        SheetNoticeKind::ALL.iter().map(|kind| kind.tag()).collect::<Vec<_>>(),
        vec!["地図の外", "紙の縁", "重なり", "記号が入らない", "分岐あり", "磁北線あり"]
    );
}

#[test]
fn an_empty_window_sits_in_the_middle_of_the_printed_area() {
    let mut event = Event::new("Empty", 10000);
    let mut map = Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "map.ocd");
    map.extent = Some(rect(0.0, -200.0, 300.0, 0.0));
    event.underlays = vec![map];
    event.reference_underlay_id = Some(UnderlayID::new("map"));
    event.courses = vec![Course::new(CourseID::new("E"), "E", 10000)];
    assert_eq!(empty_window_center(&event, &event.courses[0]), Point::new(150.0, -100.0));
    event.courses[0].print_area = Some(rect(10.0, 20.0, 50.0, 40.0));
    assert_eq!(empty_window_center(&event, &event.courses[0]), Point::new(30.0, 30.0));
}

#[test]
fn an_empty_window_without_a_print_area_or_a_map_sits_at_the_origin() {
    let event = event();
    let mut bare = event.courses[2].clone();
    bare.print_area = None;
    assert_eq!(empty_window_center(&event, &bare), Point::new(0.0, 0.0));
}

#[test]
fn touching_outlines_do_not_overlap_and_crossing_ones_do() {
    let circle = |x: f64, r: f64| WindowOutline::Circle { center: Point::new(x, 0.0), radius: r };
    assert!(!circle(0.0, 10.0).overlaps(&circle(20.0, 10.0)));
    assert!(circle(0.0, 10.0).overlaps(&circle(19.999, 10.0)));
    let square = |x: f64| WindowOutline::Rectangle(Rect::new(x, 0.0, 10.0, 10.0));
    assert!(!square(0.0).overlaps(&square(10.0)));
    assert!(square(0.0).overlaps(&square(9.999)));
    assert!(!circle(-10.0, 10.0).overlaps(&square(0.0)));
    assert!(circle(-9.999, 10.0).overlaps(&square(0.0)));
    assert!(!square(0.0).overlaps_rect(Rect::new(0.0, 10.0, 10.0, 10.0)));
    assert!(square(0.0).overlaps_rect(Rect::new(0.0, 9.0, 10.0, 10.0)));
    assert!(square(0.0).is_inside(Rect::new(0.0, 0.0, 10.0, 10.0)));
    assert!(!square(0.0).is_inside(Rect::new(0.001, 0.0, 10.0, 10.0)));
    assert!(circle(0.0, 10.0).contains(Point::new(10.0, 0.0)));
    assert!(!circle(0.0, 10.0).contains(Point::new(10.001, 0.0)));
    assert_eq!(square(0.0).distance(Point::new(13.0, 14.0)), 5.0);
    assert_eq!(square(0.0).distance(Point::new(2.0, 5.0)), 2.0);
    assert_eq!(SheetGeometry::new(SheetPaper::A4_LANDSCAPE).clearance_rect(), Rect::new(5.0, 5.0, 287.0, 200.0));
}

fn free_on(s: &mut Sheet, window: &SheetWindow) -> PaperPoint {
    let sheet = s.event.sheet(&s.sheet).unwrap().clone();
    s.run(|event, _, context| free_position(event, window, &sheet, context))
}

#[test]
fn the_first_free_place_on_an_empty_sheet_without_a_title_touches_the_clearance_corner() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    set_draws_title(&mut s.event, false, &sheet).unwrap();
    let window = s.add_course(empty(), Some(PaperPoint::new(0.0, 0.0)));
    let placed = s.window(&window);
    let mut alone = s.event.sheet(&sheet).unwrap().clone();
    alone.windows.clear();
    let position = s.run(|event, _, context| free_position(event, &placed, &alone, context));
    assert_eq!(position, PaperPoint::new(35.0, 35.0));
}

#[test]
fn a_second_window_steps_right_by_two_millimetres_until_it_no_longer_overlaps() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    set_draws_title(&mut s.event, false, &sheet).unwrap();
    let first = s.add_course(empty(), Some(PaperPoint::new(35.0, 35.0)));
    let placed = s.window(&first);
    assert_eq!(FREE_POSITION_STEP, 2.0);
    let position = free_on(&mut s, &placed);
    assert_eq!(position, PaperPoint::new(95.0, 35.0));
    move_window(&mut s.event, &first, &sheet, PaperPoint::new(36.0, 35.0)).unwrap();
    let placed = s.window(&first);
    assert_eq!(free_on(&mut s, &placed), PaperPoint::new(97.0, 35.0));
}

#[test]
fn a_window_that_fits_nowhere_goes_to_the_middle_of_the_paper() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    set_draws_title(&mut s.event, false, &sheet).unwrap();
    let window = s.add_course(empty(), Some(PaperPoint::new(0.0, 0.0)));
    s.run(|event, sheet, context| resize_window(event, &window, sheet, SheetSize::new(250.0, 250.0), context)).unwrap();
    let placed = s.window(&window);
    let mut alone = s.event.sheet(&sheet).unwrap().clone();
    alone.windows.clear();
    let position = s.run(|event, _, context| free_position(event, &placed, &alone, context));
    assert_eq!(position, PaperPoint::new(297.0 / 2.0, 210.0 / 2.0));
}

#[test]
fn the_title_and_the_badge_keep_a_new_window_away() {
    let mut s = Sheet::new();
    let window = s.add_course(empty(), None);
    let placed = s.window(&window);
    let layout_bounds = s.run(|event, sheet, context| {
        let found = event.sheet(sheet).unwrap().clone();
        let title = SheetTitle::layout(event, &found, context.library, context.measures).bounds;
        let layout = layout_of(event, &window, sheet, context).unwrap();
        (title, layout.occupied_outlines(found.draws_title, found.draws_cut_lines))
    });
    let (title, occupied) = layout_bounds;
    assert_eq!(occupied.len(), 2);
    assert!(occupied.iter().all(|outline| !outline.overlaps_rect(title)));
    assert!(occupied.iter().all(|outline| outline.is_inside(SheetGeometry::new(SheetPaper::A4_LANDSCAPE).clearance_rect())));
    assert!(placed.manual_frame.is_some());
}

#[test]
fn a_sheet_with_cut_lines_places_by_the_cut_line_outline() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    set_draws_title(&mut s.event, false, &sheet).unwrap();
    set_draws_cut_lines(&mut s.event, true, &sheet).unwrap();
    let window = s.add_course(empty(), None);
    assert_eq!(s.window(&window).paper_center, PaperPoint::new(37.5, 37.5));
}

#[test]
fn every_sheet_edit_error_has_its_swift_message() {
    let errors = [
        SheetEditError::UnknownSheet,
        SheetEditError::UnknownWindow,
        SheetEditError::UnknownCourse,
        SheetEditError::NoCourseChosen,
        SheetEditError::ForkedCourse("A".to_string()),
        SheetEditError::EmptyName,
        SheetEditError::DuplicateName("B".to_string()),
        SheetEditError::NoEnclosedSymbols,
    ];
    let messages: Vec<String> = errors
        .iter()
        .map(|error| match error {
            SheetEditError::UnknownSheet
            | SheetEditError::UnknownWindow
            | SheetEditError::UnknownCourse
            | SheetEditError::NoCourseChosen
            | SheetEditError::ForkedCourse(_)
            | SheetEditError::EmptyName
            | SheetEditError::DuplicateName(_)
            | SheetEditError::NoEnclosedSymbols => error.message(),
        })
        .collect();
    assert_eq!(
        messages,
        vec![
            "シートが見つかりません",
            "窓が見つかりません",
            "コースが見つかりません",
            "画面の上のコースの欄でコースを選んでください",
            "分岐のあるコース「A」は窓に入れられません",
            "シートの名前を入れてください",
            "「B」と同じ名前のファイルになるシートがあります",
            "コースの記号がありません",
        ]
    );
}

#[test]
fn edits_name_a_missing_sheet_or_window() {
    let mut s = Sheet::new();
    let window = s.add_course(course(), None);
    let gone = SheetID::new("gone");
    let gone_window = SheetWindowID::new("gone");
    let sheet = s.sheet.clone();
    assert_eq!(move_window(&mut s.event, &window, &gone, PaperPoint::new(0.0, 0.0)), Err(SheetEditError::UnknownSheet));
    assert_eq!(move_window(&mut s.event, &gone_window, &sheet, PaperPoint::new(0.0, 0.0)), Err(SheetEditError::UnknownWindow));
    assert_eq!(rename_sheet(&mut s.event, &gone, "x"), Err(SheetEditError::UnknownSheet));
    assert_eq!(move_title(&mut s.event, &gone, PaperPoint::new(0.0, 0.0)), Err(SheetEditError::UnknownSheet));
}

#[test]
fn an_empty_window_of_a_course_without_a_print_area_centres_on_its_finish_circles_not_on_the_map() {
    let mut event = event();
    let mut map = Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "map.ocd");
    map.extent = Some(rect(200.0, -400.0, 600.0, -200.0));
    event.underlays = vec![map];
    event.reference_underlay_id = Some(UnderlayID::new("map"));
    event.courses[0].print_area = None;
    event.courses[0].elements = vec![CourseElement::Control(CourseControl::new(CourseControlID::new("a-f"), ControlID::new("f")))];
    let center = empty_window_center(&event, &event.courses[0]);
    assert!((center.x - 6.0).abs() < 1e-9 && (center.y + 55.0).abs() < 1e-9, "{center:?}");
    assert_eq!(event.reference_map_extent().map(|extent| (extent.mid_x(), extent.mid_y())), Some((400.0, -300.0)));
}

#[test]
fn a_title_on_the_clearance_corner_pushes_the_first_free_place_off_it() {
    let mut s = Sheet::new();
    let sheet = s.sheet.clone();
    let window = s.add_course(empty(), Some(PaperPoint::new(0.0, 0.0)));
    move_title(&mut s.event, &sheet, PaperPoint::new(20.0, 20.0)).unwrap();
    let overlaps_title_at = |s: &mut Sheet, position: PaperPoint| {
        move_window(&mut s.event, &window, &sheet, position).unwrap();
        s.run(|event, sheet, context| {
            let found = event.sheet(sheet).unwrap().clone();
            let title = SheetTitle::layout(event, &found, context.library, context.measures).bounds;
            layout_of(event, &window, sheet, context).unwrap().occupied_outlines(found.draws_title, found.draws_cut_lines).iter().any(|outline| outline.overlaps_rect(title))
        })
    };
    assert!(overlaps_title_at(&mut s, PaperPoint::new(35.0, 35.0)));
    let placed = s.window(&window);
    let mut alone = s.event.sheet(&sheet).unwrap().clone();
    alone.windows.clear();
    let position = s.run(|event, _, context| free_position(event, &placed, &alone, context));
    assert_ne!(position, PaperPoint::new(35.0, 35.0));
    assert!(!overlaps_title_at(&mut s, position), "{position:?}");
}
