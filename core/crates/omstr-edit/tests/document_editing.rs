mod support;

use omstr_edit::leg_editing::bends;
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_model::event::ControlKind;
use omstr_model::symbology::CourseSymbolID;
use support::{point, App};

#[test]
fn places_start_controls_and_finish_by_clicking_and_undoes_each_placement() {
    let mut app = App::new();
    app.build_course();
    let controls = app.controls();
    assert_eq!(controls.iter().map(|control| control.kind).collect::<Vec<_>>(), vec![ControlKind::Start, ControlKind::Control, ControlKind::Control, ControlKind::Finish]);
    assert_eq!(app.codes(), vec!["S1", "31", "32", "F1"]);
    assert!(controls[1].position.distance(&point(40.0, -20.0)) < 0.01);
    assert!(app.model.event().length(&app.course()).metres > 0.0);
    assert_eq!(app.model.undo_action_name(), Some("ゴールを置く"));
    app.model.undo();
    assert_eq!(app.controls().len(), 3);
    app.model.redo();
    assert_eq!(app.controls().len(), 4);
}

#[test]
fn shares_controls_between_courses_through_the_pool() {
    let mut app = App::new();
    app.build_course();
    let shared = app.controls()[1].id.clone();
    app.model.add_course();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    app.click(55.0, -45.0);
    assert_eq!(app.course().course_controls().first().map(|placed| placed.control_id.clone()), Some(shared));
    assert_eq!(app.model.event().controls.len(), 5);
    assert_eq!(app.model.event().courses.len(), 2);
}

#[test]
fn edits_legs_by_dragging_bending_curving_cutting_and_marking() {
    let mut app = App::new();
    app.build_course();
    app.model.set_tool(Tool::Select);
    app.drag(point(40.0, -20.0), point(45.0, -25.0));
    assert!(app.controls()[1].position.distance(&point(45.0, -25.0)) < 0.05);
    app.model.undo();
    assert!(app.controls()[1].position.distance(&point(40.0, -20.0)) < 0.05);

    let course = app.course().id;
    let (a, b) = (app.controls()[2].id.clone(), app.controls()[3].id.clone());
    let middle = point(80.0, -37.5);
    app.drag(middle, point(70.0, -45.0));
    assert!(bends(app.model.event(), &a, &b, &course).is_empty());
    app.click_at(middle);
    let pluses = app.pluses();
    assert_eq!(pluses.len(), 1);
    let plus = pluses[0].position;
    assert!(plus.distance(&middle) < 0.5);
    app.drag(plus, point(70.0, -45.0));
    let bent = bends(app.model.event(), &a, &b, &course);
    assert_eq!(bent.len(), 1);
    assert!(bent[0].distance(&point(70.0, -45.0)) < 0.05);

    let (c, d) = (app.controls()[0].id.clone(), app.controls()[1].id.clone());
    app.model.cancel_on_escape();
    assert_eq!(app.model.card(), None);
    app.model.set_tool(Tool::Curve);
    app.drag(point(25.0, -15.0), point(25.0, -8.0));
    let curved = app.model.event().leg(&c, &d, &course).unwrap();
    assert!(curved.shape.first().and_then(|segment| segment.control1).is_some());

    app.model.set_tool(Tool::Gap);
    app.click(55.0, -17.5);
    let gaps = app.model.event().leg(&d, &app.controls()[2].id, &course).unwrap().gaps.clone();
    assert_eq!(gaps.len(), 1);
    assert!((gaps[0].length - 1.0 * 15000.0 / 10000.0).abs() < 0.001);

    let straight = app.model.event().length(&app.course()).metres;
    app.model.set_tool(Tool::MarkedRoute);
    app.click(70.0, -30.0);
    assert!(app.model.event().leg(&a, &b, &course).unwrap().marked_route.is_some());
    assert!(app.model.event().length(&app.course()).metres > straight);
}

#[test]
fn places_a_map_exchange_between_the_selected_control_and_the_next() {
    let mut app = App::new();
    app.build_course();
    app.model.set_tool(Tool::Select);
    app.click(40.0, -20.0);
    app.model.set_tool(Tool::Add(ControlKind::MapExchange));
    app.click(20.0, -40.0);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.controls().len(), 4);
    app.click(20.0, -40.0);
    assert_eq!(
        app.controls().iter().map(|control| control.kind).collect::<Vec<_>>(),
        vec![ControlKind::Start, ControlKind::Control, ControlKind::MapExchange, ControlKind::Control, ControlKind::Finish]
    );
    assert_eq!(app.controls()[2].code, "M1");
    app.model.undo();
    assert_eq!(app.controls().iter().map(|control| control.kind).collect::<Vec<_>>(), vec![ControlKind::Start, ControlKind::Control, ControlKind::Control, ControlKind::Finish]);
}

#[test]
fn moves_control_numbers_and_deletes_with_the_keyboard() {
    let mut app = App::new();
    app.build_course();
    let id = app.course().course_controls()[1].id.clone();
    let centre = app.model.view().number_center(&id).unwrap();
    app.model.set_tool(Tool::Select);
    app.drag(centre, centre + point(0.0, 6.0));
    assert!(app.course().course_controls()[1].number_offset.is_some());
    assert!(app.model.view().number_center(&id).unwrap().distance(&(centre + point(0.0, 6.0))) < 0.05);

    app.click(70.0, -15.0);
    assert_eq!(app.model.selection(), Some(&Selection::Control(app.course().course_controls()[2].id.clone())));
    app.model.delete_key_pressed();
    assert_eq!(app.controls().len(), 3);
    assert_eq!(app.model.view().pool_controls().len(), 1);
}

#[test]
fn places_special_symbols_and_sets_print_scale_climb_and_area() {
    let mut app = App::new();
    app.build_course();
    app.model.set_tool(Tool::Special(CourseSymbolID::FirstAidPost));
    app.click(20.0, -60.0);
    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsRoute));
    app.click(10.0, -50.0);
    app.click(30.0, -55.0);
    app.click(50.0, -50.0);
    app.click_with(app.input(point(50.0, -50.0)).clicks(2));
    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsArea));
    app.click(60.0, -60.0);
    app.click(70.0, -60.0);
    app.click(70.0, -70.0);
    app.model.return_key();
    let symbols: Vec<_> = app.model.event().special_symbols.iter().map(|special| (special.symbol, special.points.len())).collect();
    assert_eq!(symbols, vec![(CourseSymbolID::FirstAidPost, 1), (CourseSymbolID::OutOfBoundsRoute, 3), (CourseSymbolID::OutOfBoundsArea, 3)]);
    assert_eq!(app.model.stage(), Stage::WhiteAndSpecial);

    app.model.set_tool(Tool::PrintArea);
    app.drag(point(5.0, -90.0), point(90.0, -5.0));
    let area = app.course().print_area.unwrap();
    assert!((area.min_x - 5.0).abs() < 0.05);
    assert!((area.max_y + 5.0).abs() < 0.05);
}
