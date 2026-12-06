mod support;

use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::{CustomSymbolShape, MaskShapeKind, SpecialSymbols, Tool, MASK_EDIT_OPERATIONS};
use omstr_model::custom_objects::CustomSymbolID;
use omstr_model::event::{ControlKind, CourseElement, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::symbology::CourseSymbolID;
use support::{point, state, two_courses};

fn every_tool() -> Vec<Tool> {
    let mut tools = vec![
        Tool::Select,
        Tool::Register,
        Tool::GeoreferencePoint,
        Tool::Add(ControlKind::Control),
        Tool::Add(ControlKind::Start),
        Tool::Add(ControlKind::Finish),
        Tool::Add(ControlKind::MapExchange),
        Tool::Add(ControlKind::MapIssue),
        Tool::Curve,
        Tool::Gap,
        Tool::MarkedRoute,
        Tool::PrintArea,
        Tool::DescriptionTable,
    ];
    tools.extend(SpecialSymbols::ALL.into_iter().map(Tool::Special));
    for operation in MASK_EDIT_OPERATIONS {
        tools.extend(MaskShapeKind::ALL.into_iter().map(|shape| Tool::MaskEdit(operation, shape)));
    }
    tools.extend(CustomSymbolShape::ALL.into_iter().map(|shape| Tool::Custom(CustomSymbolID::new("c"), shape)));
    tools
}

#[test]
fn every_tool_belongs_to_the_stage_its_dock_lives_in() {
    for tool in every_tool() {
        let prefix = tool.stage().map_or("全段階の台の先頭".to_string(), |stage| format!("段階 {} の台", stage.raw_value()));
        assert!(tool.destination().starts_with(&prefix), "{tool:?} → {}", tool.destination());
    }
    assert!(Tool::Window.destination().starts_with("段階 4 の紙の見方の台"));
    assert_eq!(Tool::Window.stage(), Some(Stage::Output));
}

#[test]
fn choosing_a_tool_moves_to_its_stage_and_choosing_select_stays_put() {
    let mut model = state(two_courses());
    model.enter(Stage::Output);
    model.set_tool(Tool::Select);
    assert_eq!(model.stage(), Stage::Output);
    model.set_tool(Tool::Add(ControlKind::Control));
    assert_eq!(model.stage(), Stage::Course);
    assert_eq!(model.tool(), &Tool::Add(ControlKind::Control));
    model.set_tool(Tool::Special(CourseSymbolID::CrossingPoint));
    assert_eq!(model.stage(), Stage::WhiteAndSpecial);
    model.set_tool(Tool::PrintArea);
    assert_eq!(model.stage(), Stage::Output);
}

#[test]
fn entering_a_stage_brings_back_the_tool_last_used_there() {
    let mut model = state(two_courses());
    model.enter(Stage::Course);
    assert_eq!(model.tool(), &Tool::Select);
    model.set_tool(Tool::Add(ControlKind::Control));
    model.enter(Stage::WhiteAndSpecial);
    assert_eq!(model.tool(), &Tool::Select);
    model.set_tool(Tool::Special(CourseSymbolID::FirstAidPost));
    model.enter(Stage::Course);
    assert_eq!(model.tool(), &Tool::Add(ControlKind::Control));
    model.enter(Stage::WhiteAndSpecial);
    assert_eq!(model.tool(), &Tool::Special(CourseSymbolID::FirstAidPost));
    model.enter(Stage::Output);
    assert_eq!(model.tool(), &Tool::Select);
}

#[test]
fn changing_stage_closes_the_selection_and_drops_the_drawing_but_keeps_the_course() {
    let mut model = state(two_courses());
    model.enter(Stage::Course);
    model.set_course_id(Some(CourseID::new("course-b")));
    let second = model.course().unwrap().elements.iter().filter_map(CourseElement::control).nth(1).unwrap().id.clone();
    model.set_selection(Some(Selection::Control(second)));
    model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsBoundary));
    model.set_pending_points_for_test(vec![point(0.0, 0.0)]);
    model.enter(Stage::Course);
    assert_eq!(model.selection(), None);
    assert!(model.pending_points().is_empty());
    assert_eq!(model.course_id(), Some(&CourseID::new("course-b")));
}

#[test]
fn course_steps_run_through_all_controls_and_every_course() {
    let mut model = state(two_courses());
    let first = model.event().courses[0].id.clone();
    assert_eq!(model.course_id(), Some(&first));
    model.step_course(1);
    assert_eq!(model.course_id(), Some(&CourseID::new("course-b")));
    model.step_course(1);
    assert_eq!(model.course_id(), None);
    model.step_course(1);
    assert_eq!(model.course_id(), Some(&first));
    model.step_course(-1);
    assert_eq!(model.course_id(), None);
}

#[test]
fn opening_starts_on_the_map_stage_without_underlays_and_on_the_course_stage_with_them() {
    assert_eq!(state(Event::new("Empty", 10000)).stage(), Stage::Map);
    let mut event = two_courses();
    event.underlays = vec![Underlay::new(UnderlayID::new("u"), UnderlayKind::Image, "missing.png")];
    assert_eq!(state(event).stage(), Stage::Course);
}
