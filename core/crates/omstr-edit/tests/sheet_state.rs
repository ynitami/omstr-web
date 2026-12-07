mod support;

use omstr_edit::document_state::finding_rows::FindingLists;
use omstr_edit::document_state::pages::{PageArrival, PageRequest, SidebarPage};
use omstr_edit::document_state::sheets::{shown_sheet_notices, CanvasMode, ToolMemoryKey};
use omstr_edit::document_state::DocumentState;
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_editing::{add_sheet, add_window, rename_sheet, NewWindow};
use omstr_edit::sheet_notices::sheet_notices;
use omstr_edit::tool::Tool;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{PaperPoint, PrintSheet};
use support::{ids, state, with_sheet_context};

fn a() -> CourseID {
    CourseID::new("a")
}

fn b() -> CourseID {
    CourseID::new("b")
}

fn event() -> Event {
    let mut event = Event::new("Sheets", 10000);
    let spots = [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("42", ControlKind::Control, 47.0, -26.0), ("f", ControlKind::Finish, 6.0, -55.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    event.courses = [(a(), "回す A"), (b(), "回す B")]
        .into_iter()
        .map(|(id, name)| {
            let mut course = Course::new(id.clone(), name, 10000);
            course.elements = spots
                .iter()
                .map(|(spot, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{}-{spot}", id.raw_value())), ControlID::new(*spot))))
                .collect();
            course.print_area = Some(MapRect::new(0.0, -70.0, 70.0, 0.0));
            course
        })
        .collect();
    event
}

fn model(sheets: usize) -> DocumentState {
    let mut event = event();
    with_sheet_context(|context| {
        for number in 0..sheets {
            let sheet = add_sheet(&mut event, &mut ids);
            rename_sheet(&mut event, &sheet, &format!("シート {}", number + 1)).unwrap();
            add_window(&mut event, &sheet, NewWindow { course: Some(&a()), range: None, at: Some(PaperPoint::new(60.0, 60.0)) }, context, &mut ids).unwrap();
            add_window(&mut event, &sheet, NewWindow { course: Some(&b()), range: None, at: Some(PaperPoint::new(200.0, 60.0)) }, context, &mut ids).unwrap();
        }
    });
    let mut model = state(event);
    model.set_course_id(Some(a()));
    model.change_stage(Stage::Output, SidebarPage::Controls, PageArrival::new(SidebarPage::PrintArea));
    model
}

fn sheet(model: &DocumentState, index: usize) -> PrintSheet {
    model.event().sheets[index].clone()
}

fn leave_output(model: &mut DocumentState, leaving: SidebarPage) {
    model.change_stage(Stage::Course, leaving, PageArrival::new(SidebarPage::Controls));
}

fn return_to_output(model: &mut DocumentState) {
    model.change_stage(Stage::Output, SidebarPage::Controls, PageArrival::new(SidebarPage::Sheets));
}

#[test]
fn the_sheets_page_shows_the_sheets_even_without_a_course() {
    let mut model = model(1);
    model.set_course_id(None);
    model.page_did_change(SidebarPage::Sheets);
    assert_eq!(model.stage(), Stage::Output);
    assert_eq!(model.event().sheets.len(), 1);
    assert!(model.can_show_paper());
    assert!(!model.is_paper());
}

#[test]
fn a_row_opens_the_sheet_on_paper_and_leaving_the_page_closes_it_and_drops_the_window() {
    let mut model = model(2);
    let second = sheet(&model, 1);
    assert_eq!(model.open_sheet_page(&second.id, CanvasMode::Paper), Some(PageRequest::Open(SidebarPage::Sheets)));
    assert!(model.is_on_sheet_page(SidebarPage::Sheets));
    assert!(model.is_paper());
    model.select_window(Some(&second.windows[0].id), None, SidebarPage::Sheets);
    model.page_did_change(SidebarPage::PrintArea);
    assert!(!model.is_paper());
    assert_eq!(model.selected_window(), None);
    assert_eq!(model.open_sheet(), None);
    model.show_paper_view();
    assert_eq!(model.open_sheet_id(), Some(&second.id));
    assert!(model.is_paper());
}

#[test]
fn paper_opens_the_first_sheet_when_none_was_opened_and_is_refused_without_sheets() {
    let mut empty = model(0);
    assert!(!empty.can_show_paper());
    assert_eq!(empty.show_paper_view(), None);
    assert!(!empty.is_paper());
    let mut model = model(2);
    model.show_paper_view();
    assert_eq!(model.open_sheet_id(), Some(&model.event().sheets[0].id.clone()));
}

#[test]
fn map_keeps_the_page_and_the_selected_window() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    model.open_sheet_page(&sheet.id, CanvasMode::Paper);
    model.select_window(Some(&sheet.windows[1].id), None, SidebarPage::Sheets);
    model.show_map_view();
    assert!(!model.is_paper());
    assert!(model.is_on_sheet_page(SidebarPage::Sheets));
    assert_eq!(model.selected_window(), Some(&sheet.windows[1].id));
}

#[test]
fn selecting_a_window_switches_the_course_and_changing_the_course_drops_the_window() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    assert_eq!(model.select_window(Some(&sheet.windows[1].id), Some(&sheet.id), SidebarPage::PrintArea), Some(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(model.course_id(), Some(&b()));
    assert_eq!(model.selected_window(), Some(&sheet.windows[1].id));
    assert!(model.is_on_sheet_page(SidebarPage::Sheets));
    assert!(!model.is_paper());
    model.set_course_id(Some(a()));
    assert_eq!(model.selected_window(), None);
    assert!(model.is_on_sheet_page(SidebarPage::Sheets));
}

#[test]
fn changing_the_selected_windows_course_moves_the_top_course_along_and_undo_brings_it_back() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    model.open_sheet_page(&sheet.id, CanvasMode::Paper);
    model.select_window(Some(&sheet.windows[0].id), None, SidebarPage::Sheets);
    with_sheet_context(|context| model.set_window_course(&b(), &sheet.windows[0].id, &sheet.id, context));
    assert_eq!(model.course_id(), Some(&b()));
    assert_eq!(model.selected_window(), Some(&sheet.windows[0].id));
    assert_eq!(model.undo_action_name(), Some("窓のコースを変える"));
    assert_eq!(model.undo_on(SidebarPage::Sheets), Some(None));
    assert_eq!(model.course_id(), Some(&a()));
    assert_eq!(model.selected_window(), Some(&sheet.windows[0].id));
}

#[test]
fn returning_to_output_brings_back_the_sheet_view_and_window_unless_the_course_changed() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    model.open_sheet_page(&sheet.id, CanvasMode::Paper);
    model.select_window(Some(&sheet.windows[0].id), None, SidebarPage::Sheets);
    leave_output(&mut model, SidebarPage::Sheets);
    assert!(!model.is_paper());
    return_to_output(&mut model);
    assert!(model.is_paper());
    assert_eq!(model.selected_window(), Some(&sheet.windows[0].id));
    leave_output(&mut model, SidebarPage::Sheets);
    model.set_course_id(Some(b()));
    return_to_output(&mut model);
    assert!(model.is_paper());
    assert_eq!(model.open_sheet_id(), Some(&sheet.id));
    assert_eq!(model.selected_window(), None);
    assert_eq!(model.course_id(), Some(&b()));
}

#[test]
fn deleting_the_open_sheet_closes_it_and_undo_reopens_it_on_paper() {
    let mut model = model(2);
    let sheet = sheet(&model, 1);
    model.open_sheet_page(&sheet.id, CanvasMode::Paper);
    model.delete_sheet(&sheet.id);
    assert!(!model.is_on_sheet_page(SidebarPage::Sheets));
    assert!(!model.is_paper());
    assert_eq!(model.undo_action_name(), Some("シートを消す"));
    assert_eq!(model.undo_on(SidebarPage::Sheets), Some(Some(PageRequest::Open(SidebarPage::Sheets))));
    assert_eq!(model.open_sheet_id(), Some(&sheet.id));
    assert!(model.is_on_sheet_page(SidebarPage::Sheets));
    assert!(model.is_paper());
    model.redo_on(SidebarPage::Sheets);
    assert!(!model.is_on_sheet_page(SidebarPage::Sheets));
    assert!(!model.is_paper());
}

#[test]
fn undoing_add_sheet_closes_the_sheet_it_opened() {
    let mut model = model(0);
    assert_eq!(model.add_sheet(), Some(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(model.event().sheets.iter().map(|sheet| sheet.name.clone()).collect::<Vec<_>>(), vec!["シート 1".to_string()]);
    assert!(model.is_paper());
    model.undo_on(SidebarPage::Sheets);
    assert!(!model.is_on_sheet_page(SidebarPage::Sheets));
    assert!(!model.is_paper());
}

#[test]
fn undoing_a_delete_outside_output_stays_in_the_stage_and_opens_the_sheet_on_return() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    model.delete_sheet(&sheet.id);
    leave_output(&mut model, SidebarPage::PrintArea);
    assert_eq!(model.undo_on(SidebarPage::Controls), Some(Some(PageRequest::RememberLast(Stage::Output, SidebarPage::Sheets))));
    assert_eq!(model.stage(), Stage::Course);
    return_to_output(&mut model);
    assert_eq!(model.open_sheet_id(), Some(&sheet.id));
    assert!(model.is_paper());
}

#[test]
fn adding_a_window_needs_a_plain_course_and_selects_the_new_window() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    model.open_sheet_page(&sheet.id, CanvasMode::Paper);
    model.set_course_id(None);
    assert_eq!(model.add_window_refusal(), Some("画面の上のコースの欄でコースを選んでください".to_string()));
    let refused = with_sheet_context(|context| model.add_window(&sheet.id, None, SidebarPage::Sheets, context));
    assert_eq!(refused, (None, None));
    model.set_course_id(Some(b()));
    assert_eq!(model.add_window_title(), "＋ 窓（回す B）");
    let (added, _) = with_sheet_context(|context| model.add_window(&sheet.id, None, SidebarPage::Sheets, context));
    let window = added.unwrap();
    assert_eq!(model.selected_window(), Some(&window));
    assert_eq!(model.open_sheet().map(|sheet| sheet.windows.len()), Some(3));
}

#[test]
fn the_tool_is_remembered_per_view_and_falls_back_to_select_where_its_dock_lacks_it() {
    let mut model = model(1);
    model.set_tool(Tool::PrintArea);
    model.show_paper_view();
    assert_eq!(model.tool(), &Tool::Select);
    assert!(model.tool_fits(&Tool::Window));
    assert!(!model.tool_fits(&Tool::PrintArea));
    model.show_map_view();
    assert_eq!(model.tool(), &Tool::PrintArea);
    leave_output(&mut model, SidebarPage::Sheets);
    return_to_output(&mut model);
    assert!(!model.is_paper());
    assert_eq!(model.tool(), &Tool::PrintArea);
    model.show_paper_view();
    leave_output(&mut model, SidebarPage::Sheets);
    return_to_output(&mut model);
    assert!(model.is_paper());
    assert_eq!(model.tool(), &Tool::Select);
    assert_eq!(model.remembered_tool(ToolMemoryKey { stage: Stage::Output, mode: CanvasMode::Map }), Some(&Tool::PrintArea));
}

#[test]
fn rows_and_the_course_windows_line_name_the_paper_windows_and_this_course() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    assert_eq!(model.sheet_row_summary(&sheet), "A4 横・窓 2・このコース");
    assert_eq!(model.course_windows_line().as_deref(), Some("このコースの窓: 「シート 1」の窓 1（0°）"));
    model.set_course_id(None);
    assert_eq!(model.sheet_row_summary(&sheet), "A4 横・窓 2");
    assert_eq!(model.course_windows_line(), None);
}

#[test]
fn sheet_notices_are_counted_in_the_top_bar_and_listed_before_warnings_and_lead_to_paper() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    model.move_window(&sheet.windows[1].id, &sheet.id, PaperPoint::new(70.0, 60.0));
    let every_sheet = with_sheet_context(|context| sheet_notices(model.event(), None, context));
    let shown = shown_sheet_notices(model.event(), &every_sheet);
    let notices = model.sheet_notices_of(&sheet.id, &shown);
    assert!(!notices.is_empty());
    assert_eq!(model.notice_count_of(&sheet.id, &shown), notices.len());
    let lists = FindingLists { every_course: &[], mask_notices: &[], sheet_notices: &shown, split_notices: &[], paper_notices: &[] };
    let rows = model.finding_rows(&lists);
    let title = model.findings_button_title(&lists);
    assert!(title.ends_with(&format!("・注意 {}", rows.iter().filter(|row| row.is_notice).count())), "{title}");
    let row = rows.iter().find(|row| row.is_notice).unwrap().clone();
    assert_eq!(row.heading(), "注意・シート「シート 1」");
    assert_eq!(row.destination.label(model.event(), model.course_id()), "紙で見る →");
    let first_window = notices[0].window().cloned();
    leave_output(&mut model, SidebarPage::PrintArea);
    let arrival = model.go_to(&row.destination);
    assert_eq!(arrival.page, Some(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(model.stage(), Stage::Output);
    assert!(model.is_paper());
    assert_eq!(model.open_sheet_id(), Some(&sheet.id));
    assert_eq!(model.selected_window(), first_window.as_ref());
}

#[test]
fn without_notices_the_top_bar_shows_only_warnings() {
    let model = model(1);
    let every_sheet = with_sheet_context(|context| sheet_notices(model.event(), None, context));
    let shown = shown_sheet_notices(model.event(), &every_sheet);
    assert_eq!(shown, Vec::new());
    let lists = FindingLists { every_course: &[], mask_notices: &[], sheet_notices: &shown, split_notices: &[], paper_notices: &[] };
    assert_eq!(model.findings_button_title(&lists), format!("検査 警告 {}", model.total_warnings(&[])));
}

#[test]
fn findings_keep_the_sheet_on_paper_with_its_window_and_neither_stage_nor_tool() {
    let mut model = model(1);
    let sheet = sheet(&model, 0);
    model.open_sheet_page(&sheet.id, CanvasMode::Paper);
    model.select_window(Some(&sheet.windows[1].id), None, SidebarPage::Sheets);
    let tool = model.tool().clone();
    model.page_did_change(SidebarPage::Findings);
    assert_eq!(model.stage(), Stage::Output);
    assert_eq!(model.tool(), &tool);
    model.page_did_change(SidebarPage::Sheets);
    assert!(model.is_paper());
    assert_eq!(model.open_sheet_id(), Some(&sheet.id));
    assert_eq!(model.selected_window(), Some(&sheet.windows[1].id));
}

#[test]
fn leaving_findings_for_another_stage_puts_the_canvas_back_on_the_map() {
    let mut model = model(1);
    let id = sheet(&model, 0).id;
    model.open_sheet_page(&id, CanvasMode::Paper);
    model.page_did_change(SidebarPage::Findings);
    model.change_stage(Stage::WhiteAndSpecial, SidebarPage::Findings, PageArrival::new(SidebarPage::White));
    assert_eq!(model.stage(), Stage::WhiteAndSpecial);
    assert_eq!(model.canvas_mode(), CanvasMode::Map);
    assert_eq!(model.open_sheet(), None);
    model.change_stage(Stage::Output, SidebarPage::White, PageArrival::new(SidebarPage::Sheets));
    assert!(model.is_paper());
}
