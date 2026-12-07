mod support;

use omstr_edit::document_state::mask_list::{MaskRowHalf, MaskRowSelection};
use omstr_edit::document_state::pages::{PageRequest, SidebarPage};
use omstr_edit::document_state::sheets::CanvasMode;
use omstr_edit::mask_editing::MaskEditError;
use omstr_edit::paper_notices::paper_notices;
use omstr_edit::later_stage::Outcome;
use omstr_edit::map_menu::MapMenuCommand;
use omstr_edit::map_press::{MapWindowHit, PendingPress, PressInput, PrintAreaHit};
use omstr_edit::picking::Selection;
use omstr_edit::print_area_handles::{PrintAreaHandle, Side};
use omstr_edit::press_rules::{PressAction, PressTarget, SectionCardAction, SectionCardButton, SectionCardRefusal, Stage};
use omstr_edit::tool::Tool;
use omstr_model::course_mask::MaskSectionID;
use omstr_model::event::{ControlKind, CourseControlID};
use omstr_model::mask_sections::MaskSectionProblem;
use omstr_model::primitives::MapRect;
use omstr_model::sheet::WindowShape;
use support::{map_center, point, window_layout, with_sheet_context, with_window, App, HARNESS_TOLERANCE};

fn built() -> App {
    let mut app = App::new();
    app.build_course();
    app
}

fn placed(app: &App, index: usize) -> CourseControlID {
    app.course().course_controls()[index].id.clone()
}

fn with_mask_rows(app: &mut App) -> MaskRowSelection {
    app.model.enter(Stage::WhiteAndSpecial);
    app.model.click_mask_row(1, MaskRowHalf::Upper, false);
    let row = placed(app, 1);
    let rows = MaskRowSelection { anchor: row.clone(), first: row.clone(), last: row };
    assert_eq!(app.model.mask_rows(), Some(&rows));
    rows
}

fn with_mask_note(app: &mut App) -> String {
    app.model.enter(Stage::WhiteAndSpecial);
    let (one, two) = (placed(app, 1), placed(app, 2));
    app.model.add_mask_section_over_leg(&one, &two);
    app.model.add_mask_section_over_leg(&one, &two);
    let note = app.model.mask_note().map(|note| note.text.clone()).unwrap();
    assert!(note.ends_with("と重なります"), "{note}");
    note
}

#[test]
fn releasing_a_press_on_the_map_clears_the_mask_rows_and_the_mask_note() {
    let mut app = built();
    with_mask_rows(&mut app);
    app.click(200.0, 200.0);
    assert_eq!(app.model.mask_rows(), None);

    let mut app = built();
    with_mask_note(&mut app);
    app.click(200.0, 200.0);
    assert_eq!(app.model.mask_note(), None);
}

#[test]
fn changing_the_stage_clears_the_mask_rows_and_the_mask_note() {
    let mut app = built();
    with_mask_rows(&mut app);
    app.model.enter(Stage::Course);
    assert_eq!(app.model.mask_rows(), None);

    let mut app = built();
    with_mask_note(&mut app);
    app.model.enter(Stage::Output);
    assert_eq!(app.model.mask_note(), None);
}

#[test]
fn changing_the_course_clears_the_mask_rows_the_mask_note_and_the_selected_window() {
    let mut app = built();
    with_mask_rows(&mut app);
    app.model.add_course();
    assert_eq!(app.model.mask_rows(), None);

    let mut app = built();
    with_mask_note(&mut app);
    app.model.add_course();
    assert_eq!(app.model.mask_note(), None);

    let mut app = built();
    let first = app.course().id;
    let (sheet, window) = with_window(&mut app, WindowShape::Circle);
    app.model.enter(Stage::Output);
    app.model.select_window(Some(&window), Some(&sheet), SidebarPage::Sheets);
    assert_eq!(app.model.selected_window(), Some(&window));
    app.model.add_course();
    assert_ne!(app.course().id, first);
    assert_eq!(app.model.selected_window(), None);

    app.model.select_window(Some(&window), Some(&sheet), SidebarPage::Sheets);
    assert_eq!(app.course().id, first);
    assert_eq!(app.model.selected_window(), Some(&window));
    assert_eq!(app.model.open_sheet_id(), Some(&sheet));
}

#[test]
fn an_empty_press_in_the_output_stage_lets_go_of_the_selected_window() {
    let mut app = built();
    let (sheet, window) = with_window(&mut app, WindowShape::Circle);
    app.model.enter(Stage::Output);
    app.model.set_tool(Tool::Select);
    app.model.select_window(Some(&window), Some(&sheet), SidebarPage::Sheets);
    app.click(300.0, 300.0);
    assert_eq!(app.model.selected_window(), None);
    assert_eq!(app.model.open_sheet_id(), Some(&sheet));

    app.model.select_window(Some(&window), Some(&sheet), SidebarPage::Sheets);
    app.model.enter(Stage::WhiteAndSpecial);
    app.model.set_tool(Tool::Select);
    app.click(300.0, 300.0);
    app.model.enter(Stage::Output);
    app.model.set_tool(Tool::Select);
    assert_eq!(app.model.selected_window(), Some(&window));

    for action in [PressAction::CloseCard, PressAction::Deselect] {
        app.model.select_window(Some(&window), Some(&sheet), SidebarPage::Sheets);
        app.model.perform_click(action, &PendingPress::new(&PressInput::new(point(300.0, 300.0), HARNESS_TOLERANCE), PressTarget::Empty));
        assert_eq!(app.model.selected_window(), None, "{action:?}");
    }
}

#[test]
fn a_print_area_handle_reaches_two_and_a_half_times_the_pick_tolerance() {
    let mut app = built();
    app.model.enter(Stage::Output);
    app.model.set_tool(Tool::PrintArea);
    let area = MapRect::new(5.0, -90.0, 90.0, -5.0);
    let tolerance = 1.0;
    let at = |distance: f64| {
        let step = distance / 2f64.sqrt();
        point(5.0 - step, -90.0 - step)
    };
    let corner = Some(PrintAreaHit::Handle(PrintAreaHandle::new(Side::Low, Side::Low)));
    assert_eq!(app.model.print_area_hit(at(1.5), tolerance, Some(area)), corner);
    assert_eq!(app.model.print_area_hit(at(2.4), tolerance, Some(area)), corner);
    assert_eq!(app.model.print_area_hit(at(2.6), tolerance, Some(area)), None);
    assert_eq!(app.model.print_area_hit(point(5.0 - 0.9, -50.0), tolerance, Some(area)), Some(PrintAreaHit::Handle(PrintAreaHandle::new(Side::Low, Side::Middle))));
}

#[test]
fn a_map_window_handle_reaches_three_and_a_half_times_the_pick_tolerance() {
    let mut app = built();
    let (sheet, window) = with_window(&mut app, WindowShape::Rectangle);
    app.model.enter(Stage::Output);
    app.model.select_window(Some(&window), Some(&sheet), SidebarPage::Sheets);
    app.model.show_map_view();
    app.model.set_tool(Tool::Select);
    assert_eq!(app.model.canvas_mode(), CanvasMode::Map);
    let center = map_center(&app, &sheet, &window);
    let tolerance = 1.0;
    let hit = MapWindowHit::new(sheet.clone(), window.clone());
    assert_eq!(app.model.map_window_handle_hit(point(center.x + 3.4, center.y), tolerance), Some((hit.clone(), PressTarget::WindowCenter)));
    assert_eq!(app.model.map_window_handle_hit(point(center.x + 3.6, center.y), tolerance), None);

    let layout = window_layout(&app, &sheet, &window);
    let edges = omstr_edit::document_state::map_windows::edge_handles(&layout);
    assert_eq!(edges.iter().map(|(_, horizontal)| *horizontal).collect::<Vec<_>>(), vec![true, true, false, false]);
    for (handle, horizontal) in edges {
        let on_map = omstr_edit::document_state::map_windows::map_point(handle, &layout);
        let away = if horizontal { point(on_map.x, on_map.y + 3.4) } else { point(on_map.x + 3.4, on_map.y) };
        let edge = MapWindowHit { horizontal_edge: Some(horizontal), ..hit.clone() };
        assert_eq!(app.model.map_window_handle_hit(away, tolerance), Some((edge, PressTarget::WindowEdge)), "{horizontal}");
        let beyond = if horizontal { point(on_map.x, on_map.y + 3.6) } else { point(on_map.x + 3.6, on_map.y) };
        assert_eq!(app.model.map_window_handle_hit(beyond, tolerance), None, "{horizontal}");
    }

    app.model.set_tool(Tool::PrintArea);
    assert_eq!(app.model.map_window_handle_hit(center, tolerance), None);
}

#[test]
fn the_toggle_split_menu_item_puts_in_and_takes_out_a_split() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    let before = app.model.event().clone();
    let middle = placed(&app, 1);
    assert_eq!(app.model.run_menu(MapMenuCommand::ToggleSplit, &Selection::Control(middle.clone())), Outcome::Done);
    let split: Vec<CourseControlID> = app.course().course_controls().iter().filter(|control| control.split.is_some()).map(|control| control.id.clone()).collect();
    assert_eq!(split, vec![middle.clone()]);
    assert_eq!(app.model.undo_action_name(), Some("分け目を入れる"));
    let added = app.model.event().clone();
    app.model.run_menu(MapMenuCommand::ToggleSplit, &Selection::Control(middle.clone()));
    assert!(app.course().course_controls().iter().all(|control| control.split.is_none()));
    assert_eq!(app.model.undo_action_name(), Some("分け目をやめる"));
    app.model.undo();
    assert_eq!(app.model.event(), &added);
    app.model.undo();
    assert_eq!(app.model.event(), &before);
}

fn split_into_windows(app: &mut App) -> Vec<omstr_edit::document_state::splits::SplitPrintTarget> {
    app.model.set_tool(Tool::Select);
    let middle = placed(app, 1);
    app.model.run_menu(MapMenuCommand::ToggleSplit, &Selection::Control(middle));
    with_sheet_context(|context| app.model.arrange_unplaced_split_ranges(context));
    let ranges = app.course().split_ranges();
    assert_eq!(ranges.len(), 2);
    let targets = app.model.print_targets(&ranges[1]);
    assert_eq!(targets.len(), 1);
    targets
}

#[test]
fn opening_a_print_target_from_the_splits_page_moves_to_the_output_stage_on_paper_with_the_window_selected() {
    let mut app = built();
    let targets = split_into_windows(&mut app);
    assert_eq!(app.model.stage(), Stage::Output);
    assert_eq!(app.model.canvas_mode(), CanvasMode::Paper);
    app.model.set_tool(Tool::Window);
    app.model.close_sheet_page();
    app.model.enter(Stage::Course);
    app.model.set_tool(Tool::Add(ControlKind::Control));

    let request = app.model.open_print_target(&targets[0]);
    assert_eq!(request, Some(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(app.model.stage(), Stage::Output);
    assert_eq!(app.model.open_sheet_id(), Some(&targets[0].sheet));
    assert_eq!(app.model.selected_window(), Some(&targets[0].window));
    assert_eq!(app.model.canvas_mode(), CanvasMode::Paper);
    assert_eq!(app.model.tool(), &Tool::Window);
}

#[test]
fn showing_the_sheets_of_stage_four_from_the_splits_page_moves_to_the_output_stage_without_opening_a_sheet() {
    let mut app = built();
    split_into_windows(&mut app);
    app.model.close_sheet_page();
    app.model.set_tool(Tool::PrintArea);
    app.model.enter(Stage::Course);
    app.model.set_tool(Tool::Add(ControlKind::Control));

    let request = app.model.show_sheets_of_stage_four();
    assert_eq!(request, Some(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(app.model.stage(), Stage::Output);
    assert_eq!(app.model.open_sheet_id(), None);
    assert_eq!(app.model.selected_window(), None);
    assert_eq!(app.model.canvas_mode(), CanvasMode::Map);
    assert_eq!(app.model.tool(), &Tool::PrintArea);
}

#[test]
fn going_to_a_white_notice_selects_the_hand_edit_and_going_to_a_sheet_notice_opens_the_sheet_on_paper() {
    use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
    use omstr_model::course_mask::{MaskEdit, MaskEditID, MaskEditOperation, MaskShape};
    let mut app = built();
    let course = app.course().id;
    let edit = MaskEdit { id: MaskEditID::new("e"), operation: MaskEditOperation::AddWhite, shape: MaskShape::Circle { center: point(30.0, -30.0), radius: 5.0 }, is_enabled: true };
    app.model.add_mask_edit(edit, &course, None);
    app.model.enter(Stage::Course);
    let white = FindingDestination { stage: Stage::WhiteAndSpecial, course: Some(course.clone()), target: FindingTarget::MaskEdit(MaskEditID::new("e")), location: None };
    let arrival = app.model.go_to(&white);
    assert_eq!(app.model.stage(), Stage::WhiteAndSpecial);
    assert_eq!(app.model.selected_mask_edit(), Some(&MaskEditID::new("e")));
    assert_eq!(arrival.mask_edit, Some(MaskEditID::new("e")));
    assert_eq!(arrival.focus, Some(point(30.0, -30.0)));
    assert_eq!(arrival.page, None);

    let (sheet, window) = with_window(&mut app, WindowShape::Circle);
    app.model.close_sheet_page();
    app.model.enter(Stage::Course);
    let paper = FindingDestination { stage: Stage::Output, course: Some(course), target: FindingTarget::SheetWindow(sheet.clone(), Some(window.clone())), location: None };
    let arrival = app.model.go_to(&paper);
    assert_eq!(arrival.page, Some(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(app.model.stage(), Stage::Output);
    assert_eq!(app.model.open_sheet_id(), Some(&sheet));
    assert_eq!(app.model.selected_window(), Some(&window));
    assert_eq!(app.model.canvas_mode(), CanvasMode::Paper);
}

#[test]
fn escape_closes_the_card_first_then_the_mask_rows() {
    let mut app = built();
    let rows = with_mask_rows(&mut app);
    app.model.open_card_on(Selection::Control(placed(&app, 2)));
    assert_eq!(app.model.mask_rows(), Some(&rows));
    app.model.cancel_on_escape();
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.mask_rows(), Some(&rows));
    app.model.cancel_on_escape();
    assert_eq!(app.model.mask_rows(), None);
    assert_eq!(app.model.stage(), Stage::WhiteAndSpecial);
}


#[test]
fn the_white_list_sentences_read_as_the_swift_source() {
    let mut app = built();
    app.model.enter(Stage::WhiteAndSpecial);
    let ids: Vec<CourseControlID> = (0..4).map(|index| placed(&app, index)).collect();
    assert_eq!(ids.iter().map(|id| app.model.mask_row_name(id)).collect::<Vec<_>>(), vec!["スタート", "1", "2", "ゴール"]);
    assert_eq!(app.model.mask_guide_text(), "行をクリックして選び、⇧ を押して別の行をクリックすると、間も続けて選べます。選んだ範囲だけ地図を見せ、ほかを白にできます");
    app.model.add_mask_section_over_leg(&ids[1], &ids[2]);
    assert_eq!(app.model.mask_guide_text(), "区間の行を押すと、その区間の形と大きさがここに出ます");
    let section = app.course().mask.as_ref().unwrap().sections[0].clone();
    let course = app.course().clone();
    let sentences = [
        ((&ids[0], &ids[2]), "1→2 を スタート→2 に広げました"),
        ((&ids[1], &ids[1]), "1→2 を 1 に縮めました"),
        ((&ids[3], &ids[3]), "1→2 の始めと終わりを ゴール に移しました"),
        ((&ids[2], &ids[3]), "1→2 を 2→ゴール に移しました"),
    ];
    assert_eq!(sentences.len(), 4);
    for ((first, last), sentence) in sentences {
        assert_eq!(app.model.change_sentence(&section, first, last, &course), sentence);
    }
    let inside = SectionCardButton::Unavailable(SectionCardAction::Add, SectionCardRefusal::InsideSection);
    assert_eq!(app.model.section_card_refusal(&ids[1], &ids[2], inside).as_deref(), Some("1→2 の中にあります"));
    let off = SectionCardButton::Unavailable(SectionCardAction::Extend, SectionCardRefusal::OffMainLine);
    assert_eq!(app.model.section_card_refusal(&ids[1], &ids[2], off).as_deref(), Some("分岐と周回の中のレッグは区間の端にできません"));
    assert_eq!(app.model.section_card_refusal(&ids[1], &ids[2], SectionCardButton::AddSection), None);
    let reversed = MaskEditError::InvalidSection(MaskSectionProblem::Reversed { course: course.id.clone(), section: section.id.clone() });
    assert_eq!(app.model.mask_refusal(&reversed, None).as_deref(), Some("1→2 の終わりが始めより前にあります"));
    let outside = MaskEditError::InvalidSection(MaskSectionProblem::BoundaryNotOnCourse { course: course.id.clone(), section: section.id.clone() });
    assert_eq!(app.model.mask_refusal(&outside, None).as_deref(), Some("マスク区間 1 番目の始めか終わりが、コースのコントロールではありません"));
    assert_eq!(app.model.mask_refusal(&MaskEditError::NoSuchSection, None), None);
    app.model.add_mask_section_over_leg(&ids[1], &ids[2]);
    assert_eq!(app.model.mask_note().map(|note| note.text.as_str()), Some("1→2 が 1→2 と重なります"));
    assert_eq!(app.model.mask_trouble_notices(), Vec::<String>::new());
    let mut troubled = app.model.event().clone();
    let mut twin = section.clone();
    twin.id = MaskSectionID::new("twin");
    troubled.courses.iter_mut().find(|found| found.id == course.id).unwrap().mask.as_mut().unwrap().sections.push(twin);
    app.model.replace_without_undo(troubled);
    assert_eq!(app.model.mask_trouble_notices(), vec!["1→2 の区間が 2 つあるので、このコースは白を出せません。片方を消してください".to_string()]);
}

#[test]
fn the_paper_menu_and_the_arrange_title_read_as_the_swift_source() {
    let mut app = built();
    assert_eq!(app.model.arrange_splits_title(), "新しいシートに並べる");
    let split = placed(&app, 1);
    app.model.toggle_split(&split);
    let (sheet, window) = with_window(&mut app, WindowShape::Circle);
    assert!(app.course().split_ranges().len() > 1);
    assert_eq!(app.model.arrange_splits_title(), "残りを新しいシートに並べる");
    app.model.open_sheet_page(&sheet, CanvasMode::Paper);
    let center = window_layout(&app, &sheet, &window).paper_center();
    let items = with_sheet_context(|context| app.model.paper_menu(omstr_model::sheet::PaperPoint::new(center.x, center.y), 2.0, SidebarPage::Sheets, context)).unwrap();
    assert_eq!(
        items.iter().map(|item| (item.title.as_str(), item.is_enabled)).collect::<Vec<_>>(),
        vec![("窓を消す", true), ("北を上に", false), ("記号に合わせる", true), ("このコースの磁北線を描かない", true)]
    );
}

#[test]
fn a_course_that_does_not_fit_a3_adds_one_to_the_total_notices() {
    let mut app = built();
    let course = app.course().id.clone();
    let with_area = |app: &App, area: MapRect| {
        let mut event = app.model.event().clone();
        event.courses.iter_mut().find(|found| found.id == course).unwrap().print_area = Some(area);
        event
    };
    let narrow = with_area(&app, MapRect::new(0.0, -100.0, 150.0, 0.0));
    app.model.replace_without_undo(narrow);
    let quiet_papers = paper_notices(app.model.event());
    assert_eq!(quiet_papers, Vec::new());
    let quiet = app.model.total_notices(&[], &[], &[], &quiet_papers);
    let wide = with_area(&app, MapRect::new(0.0, -100.0, 4500.0, 0.0));
    app.model.replace_without_undo(wide);
    let papers = paper_notices(app.model.event());
    assert_eq!(papers.len(), 1);
    assert_eq!(app.model.total_notices(&[], &[], &[], &papers), quiet + 1);
}
