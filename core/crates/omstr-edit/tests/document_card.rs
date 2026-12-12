mod support;

use omstr_edit::finish_conversion::FinishRefusal;
use omstr_edit::document_state::pages::{PageRequest, SidebarPage};
use omstr_edit::later_stage::Outcome;
use omstr_edit::leg_editing::set_marked_route;
use omstr_edit::map_press::{CardSubject, MapCard, PressInput};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{PressModifiers, PressTarget, SectionCardButton, Stage};
use omstr_edit::tool::Tool;
use omstr_model::course_mask::{CourseMask, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{ControlKind, CourseControlID, Event, MarkedSpan};
use support::{point, state, App};

fn fresh() -> App {
    App { model: state(Event::new("新しい大会", 10000)) }
}

fn build_course() -> App {
    let mut app = fresh();
    app.model.add_course();
    app.model.set_tool(Tool::Add(ControlKind::Start));
    app.click(10.0, -10.0);
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    app.click(70.0, -15.0);
    app.model.set_tool(Tool::Add(ControlKind::Finish));
    app.click(90.0, -60.0);
    assert_eq!(app.codes(), vec!["S1", "31", "32", "F1"]);
    app
}

fn placed(app: &App, code: &str) -> CourseControlID {
    let course = app.course();
    course.course_controls().iter().find(|placed| app.model.event().control(&placed.control_id).unwrap().code == code).unwrap().id.clone()
}

#[test]
fn three_controls_placed_in_a_row_line_up_in_order_before_the_finish() {
    let mut app = build_course();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(20.0, -50.0);
    app.click(30.0, -55.0);
    app.click(40.0, -60.0);
    assert_eq!(app.codes(), vec!["S1", "31", "32", "33", "34", "35", "F1"]);
    assert_eq!(app.model.insertion_target_title(), "35 の後");
}

#[test]
fn a_symbol_click_opens_the_card_then_an_empty_click_closes_it_and_the_next_places_after_that_control() {
    let mut app = build_course();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
    assert_eq!(app.model.selection(), Some(&Selection::Control(placed(&app, "31"))));
    assert_eq!(app.codes().len(), 4);
    app.click(20.0, -50.0);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.selection(), None);
    assert_eq!(app.codes().len(), 4);
    assert_eq!(app.model.insertion_target_title(), "31 の後");
    app.click(20.0, -50.0);
    assert_eq!(app.codes(), vec!["S1", "31", "33", "32", "F1"]);
}

#[test]
fn removing_the_anchor_control_from_its_card_moves_the_anchor_to_the_element_before_it() {
    let mut app = build_course();
    app.model.set_tool(Tool::Select);
    app.click(70.0, -15.0);
    assert_eq!(app.model.insertion_target_title(), "32 の後");
    app.model.remove_selection_from_course();
    assert_eq!(app.model.card(), None);
    assert_eq!(app.codes(), vec!["S1", "31", "F1"]);
    assert_eq!(app.model.insertion_target_title(), "31 の後");
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(20.0, -50.0);
    assert_eq!(app.codes(), vec!["S1", "31", "33", "F1"]);
}

#[test]
fn the_anchor_follows_its_element_through_earlier_edits_undo_and_redo() {
    let mut app = build_course();
    app.model.set_tool(Tool::Select);
    app.click(70.0, -15.0);
    app.model.cancel_on_escape();
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.insertion_target_title(), "32 の後");
    app.model.set_selection(Some(Selection::Control(placed(&app, "31"))));
    app.model.delete_key_pressed();
    assert_eq!(app.codes(), vec!["S1", "32", "F1"]);
    assert_eq!(app.model.insertion_target_title(), "32 の後");
    app.model.undo();
    assert_eq!(app.codes(), vec!["S1", "31", "32", "F1"]);
    assert_eq!(app.model.insertion_target_title(), "32 の後");
    app.model.redo();
    assert_eq!(app.model.insertion_target_title(), "32 の後");

    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(20.0, -50.0);
    assert_eq!(app.codes(), vec!["S1", "32", "33", "F1"]);
    assert_eq!(app.model.insertion_target_title(), "33 の後");
    app.model.undo();
    assert_eq!(app.codes(), vec!["S1", "32", "F1"]);
    app.click(20.0, -50.0);
    assert_eq!(app.codes(), vec!["S1", "32", "33", "F1"]);
}

#[test]
fn the_first_escape_closes_the_card_and_the_second_returns_the_anchor_to_the_end() {
    let mut app = build_course();
    app.model.set_tool(Tool::Select);
    app.click(40.0, -20.0);
    app.model.cancel_on_escape();
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.selection(), None);
    assert_eq!(app.model.insertion_target_title(), "31 の後");
    app.model.cancel_on_escape();
    assert!(app.model.is_inserting_at_end());
    assert_eq!(app.model.insertion_target_title(), "32 の後");
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.model.cancel_on_escape();
    assert_eq!(app.model.tool(), &Tool::Select);
}

#[test]
fn the_card_makes_the_last_control_the_finish_and_it_undoes_redoes_and_saves() {
    let mut app = build_course();
    app.model.set_tool(Tool::Select);
    app.click(90.0, -60.0);
    app.model.remove_selection_from_course();
    assert_eq!(app.codes(), vec!["S1", "31", "32"]);
    app.click(40.0, -20.0);
    assert_eq!(app.model.finish_refusal_of_selection(), Some(FinishRefusal::NotLast));
    app.model.cancel_on_escape();
    app.click(70.0, -15.0);
    assert_eq!(app.model.finish_refusal_of_selection(), None);
    app.model.make_selected_control_finish();
    let kind = |app: &App| app.model.event().control(&app.course().course_controls()[2].control_id).unwrap().kind;
    assert_eq!(kind(&app), ControlKind::Finish);
    app.model.undo();
    assert_eq!(kind(&app), ControlKind::Control);
    app.model.redo();
    assert_eq!(kind(&app), ControlKind::Finish);
}

#[test]
fn the_card_puts_a_pool_control_into_the_course_and_edits_the_previous_leg() {
    let mut app = build_course();
    let shared = app.course().course_controls()[1].control_id.clone();
    app.model.add_course();
    app.model.set_tool(Tool::Select);
    app.click(40.0, -20.0);
    assert_eq!(app.model.selection(), Some(&Selection::PoolControl(shared.clone())));
    app.model.add_pool_control_to_course(&shared);
    assert_eq!(app.course().course_controls().iter().map(|placed| placed.control_id.clone()).collect::<Vec<_>>(), vec![shared]);

    let first = app.model.event().courses[0].id.clone();
    app.model.set_course_id(Some(first.clone()));
    app.click(70.0, -15.0);
    let leg = app.model.previous_leg(&placed(&app, "32")).unwrap();
    app.model.edit_leg(&leg, "マークトルート", |event, a, b, course, random_bytes| set_marked_route(event, a, b, course, Some(MarkedSpan::WHOLE_LEG), random_bytes));
    let (a, b) = app.model.view().leg_controls(&leg.0, &leg.1).unwrap();
    assert!(app.model.event().leg(&a, &b, &first).unwrap().marked_route.is_some());
    app.model.undo();
    assert!(app.model.event().leg(&a, &b, &first).is_none_or(|leg| leg.marked_route.is_none()));
    app.model.redo();
    assert!(app.model.event().leg(&a, &b, &first).unwrap().marked_route.is_some());
}

#[test]
fn dragging_while_space_is_held_pans_the_map_instead_of_moving_the_control() {
    let mut app = build_course();
    app.model.set_tool(Tool::Select);
    let before = app.model.event().controls.clone();
    let input = app.input(point(40.0, -20.0)).modifiers(PressModifiers::SPACE);
    app.drag_with(input, point(45.0, -25.0));
    assert_eq!(app.model.event().controls, before);
    assert_eq!(app.model.undo_action_name(), Some("ゴールを置く"));
}

#[test]
fn another_stages_symbol_opens_a_small_card_that_moves_to_its_stage() {
    let mut app = build_course();
    app.model.enter(Stage::WhiteAndSpecial);
    app.model.set_tool(Tool::Select);
    app.click(40.0, -20.0);
    assert_eq!(app.model.card(), Some(&MapCard::OtherStage(Stage::Course, CardSubject::Selection(Selection::Control(placed(&app, "31"))))));
    assert_eq!(app.model.selection(), None);
}

#[test]
fn in_the_white_stage_a_leg_click_adds_a_section_and_then_offers_to_extend_it() {
    let mut app = build_course();
    app.model.enter(Stage::WhiteAndSpecial);
    app.model.set_tool(Tool::Select);
    app.click(55.0, -17.5);
    let (one, two) = (placed(&app, "31"), placed(&app, "32"));
    assert_eq!(app.model.card(), Some(&MapCard::Section { from: one.clone(), to: two.clone(), button: SectionCardButton::AddSection }));
    let before = app.model.event().clone();
    let opened = app.model.apply_section_card();
    assert_eq!(opened, Outcome::Opened(PageRequest::Open(SidebarPage::White)));
    let sections = app.course().mask.map(|mask| mask.sections).unwrap_or_default();
    assert_eq!(sections.iter().map(|section| (section.first.clone(), section.last.clone(), section.style)).collect::<Vec<_>>(), vec![(one.clone(), two.clone(), MaskStyle::Window)]);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.selection(), None);
    assert_eq!(app.model.undo_action_name(), Some("マスク区間を足す"));
    app.model.undo();
    assert_eq!(app.model.event(), &before);

    let id = MaskSectionID::new("w");
    let mut event = app.model.event().clone();
    let course = app.course().id;
    let mask = CourseMask { sections: vec![MaskSection::new(id.clone(), one.clone(), two.clone(), MaskStyle::Window)], ..CourseMask::default() };
    event.courses.iter_mut().find(|found| found.id == course).unwrap().mask = Some(mask);
    app.model.replace_without_undo(event);
    app.model.close_card();
    app.model.select_mask_section(Some(id.clone()));
    app.click(25.0, -15.0);
    assert_eq!(app.model.card(), Some(&MapCard::Section { from: placed(&app, "S1"), to: one, button: SectionCardButton::ExtendSection }));

    app.model.close_card();
    app.model.cancel_on_escape();
    assert_eq!(app.model.selected_mask_section(), None);
    app.model.select_mask_section(Some(id));
    app.model.enter(Stage::Course);
    assert_eq!(app.model.selected_mask_section(), None);
}

#[test]
fn placing_at_actual_size_keeps_off_the_control_circle_evenly_in_every_direction() {
    let tolerance = 4.0 * 25.4 / 72.0;
    let mut app = build_course();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    let centre = app.model.event().control(&app.course().course_controls()[1].control_id).unwrap().position;
    let mut reach = |dx: f64, dy: f64| {
        (0..=400)
            .map(|step| step as f64 * 0.025)
            .find(|step| {
                let at = point(centre.x + dx * step, centre.y + dy * step);
                app.model.begin_press(&PressInput::new(at, tolerance)).target == PressTarget::Empty
            })
            .unwrap_or(f64::INFINITY)
    };
    let across = reach(0.0, -1.0);
    let diagonal = reach(-(0.5f64.sqrt()), -(0.5f64.sqrt()));
    let radius = app.model.view().control_radius();
    assert!((across - (radius + tolerance)).abs() < 0.5, "{across} {radius}");
    assert!((diagonal - across).abs() < 0.1);
}
