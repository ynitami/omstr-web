mod support;

use std::collections::{HashMap, HashSet};

use omstr_edit::document_state::finding_rows::FindingLists;
use omstr_edit::document_state::map_windows::{DescriptionCorner, DescriptionPage};
use omstr_edit::document_state::pages::{PageArrival, SidebarPage};
use omstr_edit::document_state::sheets::{shown_sheet_notices, CanvasMode};
use omstr_edit::document_state::DocumentState;
use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
use omstr_edit::mask_notices::{mask_notices, MaskNoticeKind};
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_editing::{add_sheet, add_window, NewWindow};
use omstr_edit::sheet_notices::{sheet_notices, SheetNoticeKind};
use omstr_model::course_mask::{CourseMask, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, UnderlayID};
use omstr_model::north_line_omission::UnderlayNorthLineSymbols;
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::SheetSize;
use omstr_path::AffineTransform;
use support::{ids, state, with_sheet_context};

fn escape_model() -> DocumentState {
    let course_id = CourseID::new("a");
    let mut event = Event::new("Esc", 10000);
    let spots = [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("f", ControlKind::Finish, 6.0, -55.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut course = Course::new(course_id.clone(), "A", 10000);
    course.elements = spots.iter().map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("a-{id}")), ControlID::new(*id)))).collect();
    event.courses = vec![course];
    let sheet = add_sheet(&mut event, &mut ids);
    with_sheet_context(|context| add_window(&mut event, &sheet, NewWindow { course: Some(&course_id), range: None, at: Some(PaperPoint::new(70.0, 100.0)) }, context, &mut ids)).unwrap();
    let window = event.sheets[0].windows[0].id.clone();
    let mut model = state(event);
    model.set_course_id(Some(course_id));
    model.change_stage(Stage::Output, SidebarPage::Controls, PageArrival::new(SidebarPage::PrintArea));
    model.open_sheet_page(&sheet, CanvasMode::Paper);
    model.select_window(Some(&window), None, SidebarPage::Sheets);
    model
}

#[test]
fn escape_closes_the_rows_a_selection_opened_but_keeps_the_pressed_sheet_row() {
    let mut model = escape_model();
    let sheet = model.open_sheet_id().cloned().unwrap();
    assert!(model.selected_window().is_some());
    model.escape_from_canvas(SidebarPage::Sheets);
    assert_eq!(model.selected_window(), None);
    for _ in 0..4 {
        model.escape_from_canvas(SidebarPage::Sheets);
    }
    assert_eq!(model.open_sheet_id(), Some(&sheet));
}

fn masked_event() -> Event {
    let course_id = CourseID::new("masked");
    let mut event = Event::new("Mask", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0), (90.0, -30.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), ControlKind::Control, MapPoint::new(*x, *y)))
        .collect();
    let mut course = Course::new(course_id, "Masked", 10000);
    course.elements = (0..5).map(|index| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("cc{index}")), ControlID::new(format!("c{index}"))))).collect();
    course.print_area = Some(MapRect::new(0.0, -60.0, 100.0, 0.0));
    let edit = |id: &str, operation, shape| MaskEdit { id: MaskEditID::new(id), operation, shape, is_enabled: true };
    course.mask = Some(CourseMask {
        sections: vec![
            MaskSection::new(MaskSectionID::new("w"), CourseControlID::new("cc0"), CourseControlID::new("cc1"), MaskStyle::Window),
            MaskSection::new(MaskSectionID::new("k"), CourseControlID::new("cc3"), CourseControlID::new("cc4"), MaskStyle::Corridor),
        ],
        edits: vec![
            edit("grow", MaskEditOperation::AddToWhiteRange, MaskShape::Rectangle(MapRect::new(80.0, -60.0, 100.0, -50.0))),
            edit("shrink", MaskEditOperation::RemoveFromWhiteRange, MaskShape::Circle { center: MapPoint::new(20.0, -10.0), radius: 4.0 }),
            edit("white", MaskEditOperation::AddWhite, MaskShape::Polygon(vec![MapPoint::new(40.0, -55.0), MapPoint::new(60.0, -55.0), MapPoint::new(50.0, -45.0)])),
            edit("clear", MaskEditOperation::RemoveWhite, MaskShape::Circle { center: MapPoint::new(80.0, -5.0), radius: 3.0 }),
        ],
        ..CourseMask::default()
    });
    event.courses = vec![course];
    event
}

#[test]
fn the_model_lists_notices_for_add_white_edits_over_the_sections() {
    let course_id = CourseID::new("masked");
    let mut model = state(masked_event());
    model.set_course_id(Some(course_id.clone()));
    assert!(mask_notices(model.event()).is_empty());
    let over = MaskEdit { id: MaskEditID::new("over"), operation: MaskEditOperation::AddWhite, shape: MaskShape::Circle { center: MapPoint::new(30.0, -30.0), radius: 10.0 }, is_enabled: true };
    model.add_mask_edit(over, &course_id, None);
    let kinds: Vec<MaskNoticeKind> = mask_notices(model.event()).into_iter().map(|notice| notice.kind).collect();
    assert_eq!(kinds, vec![MaskNoticeKind::WhitensSectionControl, MaskNoticeKind::WhitensSectionRoute, MaskNoticeKind::WhitensKeptClearArea]);
    model.undo();
    assert!(mask_notices(model.event()).is_empty());
}

fn plain_event_with_print_area() -> Event {
    let course_id = CourseID::new("plain");
    let mut event = Event::new("Plain", 10000);
    let spots = [("s", ControlKind::Start, 20.0, -20.0), ("31", ControlKind::Control, 60.0, -30.0), ("f", ControlKind::Finish, 100.0, -60.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut course = Course::new(course_id, "Plain", 10000);
    course.elements = spots.iter().map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("p-{id}")), ControlID::new(*id)))).collect();
    course.print_area = Some(MapRect::new(0.0, -100.0, 140.0, 0.0));
    event.courses = vec![course];
    event
}

fn plain_model() -> DocumentState {
    let mut model = state(plain_event_with_print_area());
    model.set_course_id(Some(CourseID::new("plain")));
    model.change_stage(Stage::Output, SidebarPage::Controls, PageArrival::new(SidebarPage::Sheets));
    model
}

#[test]
fn the_sheet_plus_adds_an_open_sheet_and_only_the_open_row_shows_its_settings() {
    let mut model = plain_model();
    model.add_sheet();
    model.add_sheet();
    let sheets = model.event().sheets.clone();
    assert_eq!(sheets.len(), 2);
    assert_eq!(model.open_sheet_id(), Some(&sheets[1].id));
    model.open_sheet_page(&sheets[0].id, CanvasMode::Paper);
    assert_eq!(model.open_sheet_id(), Some(&sheets[0].id));
    let actions = model.sheet_actions(&sheets[0]);
    assert_eq!(actions.iter().map(|action| action.title).collect::<Vec<_>>(), vec!["シートを消す"]);
    assert!(actions[0].is_destructive);
    model.run_sheet_row_action(actions[0].kind, &sheets[0], None);
    assert_eq!(model.event().sheets.iter().map(|sheet| sheet.id.clone()).collect::<Vec<_>>(), vec![sheets[1].id.clone()]);
}

#[test]
fn the_window_menu_moves_and_removes_with_the_ends_disabled_and_the_selected_window_is_a_form() {
    let mut model = plain_model();
    model.add_sheet();
    let sheet_id = model.open_sheet_id().cloned().unwrap();
    let (first, second) = with_sheet_context(|context| {
        let first = model.add_window(&sheet_id, None, SidebarPage::Sheets, context).0.unwrap();
        let second = model.add_window(&sheet_id, None, SidebarPage::Sheets, context).0.unwrap();
        (first, second)
    });
    let sheet = model.event().sheet(&sheet_id).unwrap().clone();
    let first_actions = model.window_actions(0, &sheet);
    assert_eq!(first_actions.iter().map(|action| action.title).collect::<Vec<_>>(), vec!["上へ", "下へ", "窓を消す"]);
    assert_eq!(first_actions.iter().map(|action| action.is_enabled).collect::<Vec<_>>(), vec![false, true, true]);
    assert_eq!(model.window_actions(1, &sheet).iter().map(|action| action.is_enabled).collect::<Vec<_>>(), vec![true, false, true]);
    model.run_sheet_row_action(first_actions[1].kind, &sheet, Some(0));
    assert_eq!(model.event().sheet(&sheet_id).unwrap().windows.iter().map(|window| window.id.clone()).collect::<Vec<_>>(), vec![second.clone(), first.clone()]);
    let moved = model.event().sheet(&sheet_id).unwrap().clone();
    let last = model.window_actions(0, &moved).last().unwrap().kind;
    model.run_sheet_row_action(last, &moved, Some(0));
    assert_eq!(model.event().sheet(&sheet_id).unwrap().windows.iter().map(|window| window.id.clone()).collect::<Vec<_>>(), vec![first]);
}

#[test]
fn placing_the_table_in_a_corner_puts_it_inside_the_margin_of_the_printed_page() {
    let mut model = plain_model();
    let canonical_to_paper = AffineTransform { a: 1.5, b: 0.0, c: 0.0, d: 1.5, tx: 40.0, ty: 160.0 };
    let page = DescriptionPage { paper_size: SheetSize::new(297.0, 210.0), canonical_to_paper, table_size: SheetSize::new(48.0, 54.0) };
    model.place_description_table(Some(DescriptionCorner::TopRight), 6.0, Some(&page));
    let placement = model.course().and_then(|course| course.description_placement).unwrap();
    assert_eq!(placement.cell_size, 6.0);
    let on_paper = canonical_to_paper.apply(omstr_path::Point::new(placement.top_left.x, placement.top_left.y));
    assert!((on_paper.x + 48.0 - (297.0 - 5.0)).abs() < 1e-6, "{on_paper:?}");
    assert!((on_paper.y - (210.0 - 5.0)).abs() < 1e-6, "{on_paper:?}");
    model.place_description_table(None, 6.0, None);
    assert_eq!(model.course().and_then(|course| course.description_placement), None);
}

#[test]
fn a_white_notice_goes_to_stage_3_and_selects_the_hand_edit() {
    let mut model = state(shared_control_event());
    model.set_course_id(Some(CourseID::new("B")));
    model.change_stage(Stage::Output, SidebarPage::Controls, PageArrival::new(SidebarPage::PrintArea));
    let edit = MaskEditID::new("e");
    model.go_to(&FindingDestination { stage: Stage::WhiteAndSpecial, course: Some(CourseID::new("A")), target: FindingTarget::MaskEdit(edit.clone()), location: None });
    assert_eq!(model.stage(), Stage::WhiteAndSpecial);
    assert_eq!(model.course_id(), Some(&CourseID::new("A")));
    assert_eq!(model.selected_mask_edit(), Some(&edit));
}

fn shared_control_event() -> Event {
    let mut event = Event::new("Jynkänvuori のコース設定", 10000);
    let start = Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0));
    let shared = Control::new(ControlID::new("a"), "31", ControlKind::Control, MapPoint::new(40.0, 0.0));
    let own = Control::new(ControlID::new("b"), "32", ControlKind::Control, MapPoint::new(40.0, -30.0));
    let finish = Control::new(ControlID::new("f"), "F1", ControlKind::Finish, MapPoint::new(80.0, 0.0));
    event.controls = vec![start.clone(), shared.clone(), own.clone(), finish.clone()];
    event.courses = ["A", "B"]
        .into_iter()
        .map(|name| {
            let mut course = Course::new(CourseID::new(name), name, 10000);
            let route = if name == "A" { vec![&start, &shared, &own, &finish] } else { vec![&start, &shared, &finish] };
            course.elements = route.into_iter().map(|control| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{name}-{}", control.code)), control.id.clone()))).collect();
            course
        })
        .collect();
    event
}

fn north_line_event(rotations: &[f64]) -> Event {
    let mut event = plain_event_with_print_area();
    let course = CourseID::new("plain");
    let mut sheet = PrintSheet::new(SheetID::new("sheet"), "回す練習");
    sheet.draws_title = false;
    sheet.windows = rotations
        .iter()
        .enumerate()
        .map(|(index, degrees)| {
            let mut window = SheetWindow::new(SheetWindowID::new(format!("w{}", index + 1)), course.clone(), WindowShape::Circle, PaperPoint::new(60.0 + index as f64 * 100.0, 100.0));
            window.rotation_degrees = *degrees;
            window
        })
        .collect();
    event.sheets = vec![sheet];
    event
}

#[test]
fn the_notice_leaves_every_list_at_once_and_comes_back_after_the_check() {
    let mut model = state(north_line_event(&[0.0, 135.0]));
    let course = CourseID::new("plain");
    model.set_course_id(Some(course.clone()));
    let map = UnderlayID::new("map");
    let codes: HashSet<String> = ["601.0".to_string()].into_iter().collect();
    let symbols = UnderlayNorthLineSymbols { codes: HashMap::from([(map.clone(), codes.clone())]), used_codes: HashMap::from([(map, codes)]) };
    let sheet = SheetID::new("sheet");
    let lists_of = |model: &DocumentState| {
        let every_sheet = with_sheet_context(|context| sheet_notices(model.event(), Some(&symbols), context));
        shown_sheet_notices(model.event(), &every_sheet)
    };
    let counts = |model: &DocumentState| {
        let shown = lists_of(model);
        let north = model.sheet_notices_of(&sheet, &shown).into_iter().filter(|notice| notice.kind == SheetNoticeKind::NorthLines).count();
        let total = model.total_notices(&[], &shown, &[], &[]);
        let lists = FindingLists { every_course: &[], mask_notices: &[], sheet_notices: &shown, split_notices: &[], paper_notices: &[] };
        let findings = model.finding_rows(&lists).into_iter().filter(|row| row.courses == "磁北線あり").count();
        (north, total, findings)
    };
    let (north, total, findings) = counts(&model);
    assert_eq!((north, findings), (1, 1));
    model.set_omits_north_lines(true, &course);
    assert_eq!(counts(&model), (0, total - 1, 0));
    model.undo();
    assert_eq!(counts(&model), (1, total, 1));
}
