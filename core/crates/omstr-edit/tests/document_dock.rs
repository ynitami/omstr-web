mod support;

use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_model::event::ControlKind;
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::CourseSymbolID;
use support::App;

fn count(app: &App, kind: ControlKind) -> usize {
    app.model.event().controls.iter().filter(|control| control.kind == kind).count()
}

#[test]
fn a_point_tool_goes_back_after_one_placement_unless_pinned() {
    let mut app = App::new();
    app.model.enter(Stage::Course);
    app.model.set_tool(Tool::Add(ControlKind::Start));
    assert_eq!(app.model.tool(), &Tool::Add(ControlKind::Start));
    app.click(10.0, -10.0);
    assert_eq!(app.model.tool(), &Tool::Select);
    assert_eq!(count(&app, ControlKind::Start), 1);
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.model.pin_tool(Tool::Add(ControlKind::Finish));
    assert_eq!(app.model.pinned_tool(), Some(&Tool::Add(ControlKind::Finish)));
    app.click(20.0, -10.0);
    app.click(30.0, -10.0);
    assert_eq!(app.model.tool(), &Tool::Add(ControlKind::Finish));
    assert_eq!(count(&app, ControlKind::Finish), 2);
    app.model.set_tool(Tool::Add(ControlKind::MapExchange));
    assert_eq!(app.model.pinned_tool(), None);
    app.click(40.0, -10.0);
    assert_eq!(app.model.tool(), &Tool::Add(ControlKind::Control));
    app.click(50.0, -10.0);
    assert_eq!(app.model.tool(), &Tool::Add(ControlKind::Control));
}

#[test]
fn a_point_tool_returns_to_select_when_the_tool_before_it_belongs_to_another_stage() {
    let mut app = App::new();
    app.model.enter(Stage::Output);
    app.model.set_tool(Tool::PrintArea);
    app.model.set_tool(Tool::Add(ControlKind::Start));
    assert_eq!(app.model.stage(), Stage::Course);
    assert_eq!(app.model.tool_before_one_shot(), Some(&Tool::Select));
}

#[test]
fn a_line_ends_on_its_last_point_and_an_area_closes_on_its_first() {
    let mut app = App::new();
    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsRoute));
    app.click(10.0, -10.0);
    assert!(app.model.is_drawing());
    app.click(20.0, -10.0);
    app.click(20.0, -10.0);
    assert!(!app.model.is_drawing());
    assert_eq!(app.model.event().special_symbols.len(), 1);
    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsArea));
    for (x, y) in [(10.0, -20.0), (20.0, -20.0), (20.0, -30.0)] {
        app.click(x, y);
    }
    assert_eq!(app.model.pending_points().len(), 3);
    app.click(10.0, -20.0);
    assert_eq!(app.model.event().special_symbols.len(), 2);
    assert_eq!(app.model.event().special_symbols.last().unwrap().points.len(), 3);
    app.click(10.0, -40.0);
    app.click(20.0, -40.0);
    app.model.cancel_drawing();
    assert!(!app.model.is_drawing());
    assert_eq!(app.model.event().special_symbols.len(), 2);
}

#[test]
fn the_dock_offers_finish_and_cancel_only_while_drawing() {
    let mut model = support::state(omstr_model::event::Event::new("E", 10000));
    model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsBoundary));
    assert!(!model.is_drawing());
    model.set_pending_points_for_test(vec![MapPoint::new(0.0, 0.0)]);
    assert!(model.is_drawing());
    model.set_tool(Tool::PrintArea);
    assert!(!model.is_drawing());
}
