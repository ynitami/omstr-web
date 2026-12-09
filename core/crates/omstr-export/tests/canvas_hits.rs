#[path = "canvas_support/mod.rs"]
mod canvas_support;

use canvas_support::{map_window_canvas, map_window_event, mid, point, split_canvas, Canvas};
use omstr_edit::document_state::sheets::CanvasMode;
use omstr_edit::map_press::PrintAreaHit;
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{PressTarget, Stage};
use omstr_edit::sheet_editing::rotate_window;
use omstr_edit::sheet_notices::{SheetNotice, SheetNoticeKind, SheetNoticeSubject};
use omstr_edit::tool::Tool;
use omstr_export::canvas_hits::{map_rect, print_frame};
use omstr_export::canvas_tags::BundledTagFont;
use omstr_export::notice_tag_placement::NoticeTagPlacement;
use omstr_export::paper_notice_tags::{notice_tag_text, paper_notice_tags};
use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseID, Event};
use omstr_model::primitives::MapRect;
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolID;

fn built_course(points_per_mm: f64) -> Canvas {
    let mut canvas = Canvas::new(Event::new("新しい大会", 10000), points_per_mm);
    canvas.build_course();
    canvas
}

#[test]
fn highlights_what_the_select_tool_can_pick_and_says_what_a_click_does() {
    let mut canvas = built_course(6.0);
    canvas.model.set_tool(Tool::Select);
    assert_eq!(canvas.hover(40.0, -20.0), Some(Selection::Control(canvas.course_control(1))));
    assert_eq!(canvas.hover(55.0, -17.5), Some(Selection::Leg { from: canvas.course_control(1), to: canvas.course_control(2) }));
    assert_eq!(canvas.hover(20.0, -70.0), None);
}

#[test]
fn leg_tools_also_pick_the_stages_controls_and_placing_tools_pick_nothing_of_other_stages() {
    let mut canvas = built_course(6.0);
    let control = Selection::Control(canvas.course_control(1));
    let leg = Selection::Leg { from: canvas.course_control(1), to: canvas.course_control(2) };
    for tool in [Tool::Curve, Tool::Gap, Tool::MarkedRoute] {
        canvas.model.set_tool(tool.clone());
        assert_eq!(canvas.model.tool(), &tool);
        assert_eq!(canvas.hover(40.0, -20.0), Some(control.clone()), "{tool:?}");
        assert_eq!(canvas.hover(55.0, -17.5), Some(leg.clone()), "{tool:?}");
    }
    canvas.model.add_course();
    canvas.model.set_tool(Tool::Add(ControlKind::Control));
    assert!(matches!(canvas.hover(40.0, -20.0), Some(Selection::PoolControl(_))));
    for tool in [Tool::PrintArea, Tool::Special(CourseSymbolID::FirstAidPost), Tool::GeoreferencePoint] {
        canvas.model.set_tool(tool.clone());
        assert_eq!(canvas.model.tool(), &tool);
        assert_eq!(canvas.hover(40.0, -20.0), None, "{tool:?}");
    }
}

const ENLARGED_FOR_TEN_THOUSAND: f64 = 1.5;
const CONTROL_RADIUS: f64 = 5.0 / 2.0 * ENLARGED_FOR_TEN_THOUSAND;
const CONTROL_LINE: f64 = 0.35 * ENLARGED_FOR_TEN_THOUSAND;

#[test]
fn a_press_reaches_a_control_within_four_points_of_its_circle_at_any_zoom() {
    for points_per_mm in [3.0, 12.0] {
        let mut canvas = built_course(points_per_mm);
        canvas.model.set_tool(Tool::Select);
        let edge = -20.0 - CONTROL_RADIUS - CONTROL_LINE / 2.0;
        let control = Some(Selection::Control(canvas.course_control(1)));
        assert_eq!(canvas.hover(40.0, edge - 3.9 / points_per_mm), control, "{points_per_mm}");
        assert_eq!(canvas.hover(40.0, edge - 4.1 / points_per_mm), None, "{points_per_mm}");
        assert_eq!(canvas.begin_press(point(40.0, edge - 3.9 / points_per_mm)).target, PressTarget::Control);
        assert_eq!(canvas.begin_press(point(40.0, edge - 4.1 / points_per_mm)).target, PressTarget::Empty);
    }
}

fn oversized_print_area_canvas() -> Canvas {
    let mut event = Event::new("Wide", 10000);
    event.controls = canvas_support::MAP_WINDOW_SPOTS
        .iter()
        .map(|(id, kind, x, y)| omstr_model::event::Control::new(ControlID::new(*id), *id, *kind, point(*x, *y)))
        .collect();
    let mut course = omstr_model::event::Course::new(CourseID::new("wide"), "Wide", 10000);
    course.elements = canvas_support::MAP_WINDOW_SPOTS
        .iter()
        .map(|(spot, ..)| omstr_model::event::CourseElement::Control(omstr_model::event::CourseControl::new(CourseControlID::new(format!("w-{spot}")), ControlID::new(*spot))))
        .collect();
    course.print_area = Some(MapRect::new(-300.0, -400.0, 300.0, 100.0));
    event.courses = vec![course];
    let mut canvas = Canvas::new(event, 3.0);
    canvas.model.set_course_id(Some(CourseID::new("wide")));
    canvas.model.enter(Stage::Output);
    canvas.model.set_tool(Tool::PrintArea);
    canvas
}

#[test]
fn the_print_area_answers_on_the_drawn_frame_and_not_on_the_edge_of_the_printed_part() {
    let canvas = oversized_print_area_canvas();
    let page = canvas.model.event().print_page(canvas.model.course().expect("a course")).expect("a page");
    let printed = page.printed_area.expect("a printed part");
    assert_eq!(print_frame(&canvas.model), Some(page.frame));
    assert_eq!(map_rect(&page.frame), MapRect::new(-300.0, -400.0, 300.0, 100.0));
    assert!(printed.min_x() > page.frame.min_x() + 10.0, "{printed:?} {:?}", page.frame);
    let on_frame = point(page.frame.min_x(), page.frame.mid_y());
    assert!(matches!(canvas.hits(on_frame).print_area, Some(PrintAreaHit::Handle(_))));
    assert_eq!(canvas.hits(on_frame).editable_print_area, Some(map_rect(&page.frame)));
    let on_printed_edge = point(printed.min_x(), printed.mid_y());
    assert_eq!(canvas.hits(on_printed_edge).print_area, Some(PrintAreaHit::Inside));
    assert_eq!(canvas.hits(point(page.frame.min_x() - 20.0, page.frame.mid_y())).print_area, None);
}

#[test]
fn hovering_a_split_tag_lights_its_control_and_a_window_tag_over_a_control_lights_nothing() {
    let mut split = split_canvas(4.0);
    let tag = split.split_tags(4.0).into_iter().next().expect("a split tag");
    let on_tag = mid(&tag.rect);
    assert_eq!(split.hover(on_tag.x, on_tag.y), Some(Selection::Control(CourseControlID::new("フリップ練習-a"))));
    let quiet = split.empty_input(on_tag);
    assert_eq!(split.model.hover_target(&quiet), None);

    let mut windows = map_window_canvas(1);
    let mark = windows.model.shown_map_windows().into_iter().next().expect("a window");
    canvas_support::with_sheet_context(|context| {
        windows.model.set_window_sizing(omstr_model::sheet_layout::WindowSizing::Manual, &mark.window, &mark.sheet, context)
    });
    let tag = windows.window_tags(3.0).into_iter().next().expect("a window tag");
    let middle = mid(&tag.rect);
    windows.model.perform("動かす", |event, _| omstr_edit::event_editing::move_control(event, &ControlID::new("42"), middle));
    assert_eq!(windows.begin_press(middle).target, PressTarget::WindowTag);
    assert_eq!(windows.hover(middle.x, middle.y), None);
    let quiet = windows.empty_input(middle);
    assert_eq!(windows.model.hover_target(&quiet), Some(Selection::Control(CourseControlID::new("a-42"))));
}

#[test]
fn hovering_leaves_the_document_the_selection_and_the_undo_history_as_they_were() {
    let mut canvas = built_course(6.0);
    canvas.model.set_tool(Tool::Select);
    canvas.click(70.0, -15.0);
    let event = canvas.model.event().clone();
    let selection = canvas.model.selection().cloned();
    let card = canvas.model.card().cloned();
    let undo = canvas.model.undo_count();
    let redo = canvas.model.redo_count();
    assert!(selection.is_some());
    for (x, y) in [(40.0, -20.0), (55.0, -17.5), (20.0, -70.0), (90.0, -60.0)] {
        canvas.hover(x, y);
    }
    assert_eq!(canvas.model.event(), &event);
    assert_eq!(canvas.model.selection().cloned(), selection);
    assert_eq!(canvas.model.card().cloned(), card);
    assert_eq!((canvas.model.undo_count(), canvas.model.redo_count()), (undo, redo));
}

fn notice(window: &omstr_model::sheet::SheetWindowID, sheet: &omstr_model::sheet::SheetID, kind: SheetNoticeKind) -> SheetNotice {
    SheetNotice { sheet: sheet.clone(), sheet_name: "練習".to_string(), subject: SheetNoticeSubject::Window { id: window.clone(), number: 1 }, kind, counterpart: None }
}

#[test]
fn a_notice_tag_steps_aside_from_the_dial_of_its_own_window_even_when_no_window_is_selected() {
    let (mut event, sheet) = map_window_event(1);
    let window = event.sheets[0].windows[0].id.clone();
    let other = event.sheets[0].windows[1].id.clone();
    omstr_edit::sheet_editing::delete_window(&mut event, &other, &sheet).expect("the window of course B goes");
    rotate_window(&mut event, &window, &sheet, 90.0).expect("the window turns");
    let mut canvas = Canvas::new(event, 0.5);
    canvas.model.set_course_id(Some(CourseID::new("a")));
    canvas.model.enter(Stage::Output);
    canvas.model.open_sheet_page(&sheet, CanvasMode::Paper);
    assert_eq!(canvas.model.selected_window(), None);
    let notices = [notice(&window, &sheet, SheetNoticeKind::PaperEdge), notice(&window, &sheet, SheetNoticeKind::Overlap), notice(&window, &sheet, SheetNoticeKind::PaperEdge)];
    let measure = BundledTagFont(&canvas.fonts);
    let tags = paper_notice_tags(&canvas.model, &notices, &canvas.fonts, &TitleMeasures::BUNDLED, &measure, 0.5).expect("glyphs");
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].text, "紙の縁・重なり");
    assert_eq!(tags[0].placement, NoticeTagPlacement::LeftTop);
    assert_eq!(notice_tag_text(&notices[..1]), "紙の縁");
}
