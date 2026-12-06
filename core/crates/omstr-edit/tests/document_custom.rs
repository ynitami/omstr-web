mod support;

use omstr_edit::custom_editing::CustomLayersReading;
use omstr_edit::document_state::custom::DEFAULT_CUSTOM_TEXT;
use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::map_press::{LaterStageHits, PageMessage};
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::{CustomSymbolShape, Tool};
use omstr_model::custom_objects::{CustomGeometry, CustomObjectID, CustomSymbolKind, LayerTier, LineDash};
use omstr_model::event::{ControlKind, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::MapPoint;
use support::{ids, point, App};

fn opened() -> App {
    let mut event = Event::new("Custom UI", 10000);
    let mut random_bytes = ids;
    let a = add_course(&mut event, "A", 10000, &mut random_bytes);
    add_course(&mut event, "B", 15000, &mut random_bytes);
    let control = add_control(&mut event, ControlKind::Control, point(90.0, -50.0), Some("31"), &mut random_bytes);
    insert_into(&mut event, &control, &a, None, &mut random_bytes).unwrap();
    let mut app = App::with(event);
    app.model.set_course_id(Some(a));
    app.model.enter(Stage::WhiteAndSpecial);
    app
}

fn path_of(app: &App, id: &CustomObjectID) -> Vec<MapPoint> {
    match &app.model.event().custom.object(id).unwrap().geometry {
        CustomGeometry::Path { points, .. } => points.clone(),
        CustomGeometry::Point(_) => panic!("not a path"),
    }
}

fn on_object(app: &App, at: MapPoint, id: &CustomObjectID) -> omstr_edit::map_press::PressInput {
    app.input(at).hits(LaterStageHits { custom_object: Some(id.clone()), ..LaterStageHits::default() })
}

#[test]
fn symbols_are_placed_moved_reshaped_and_deleted_on_the_map_with_undo() {
    let mut app = opened();
    let line = app.model.add_custom_symbol(CustomSymbolShape::Line).unwrap();
    let text = app.model.add_custom_symbol(CustomSymbolShape::Text).unwrap();
    assert_eq!(app.model.event().custom.colors.len(), 1);

    app.model.set_tool(Tool::Custom(line.clone(), CustomSymbolShape::Line));
    app.click(20.0, -30.0);
    app.click(40.0, -30.0);
    app.click_with(app.input(point(40.0, -30.0)).clicks(2));
    let placed = app.model.event().custom.objects.first().unwrap().clone();
    assert_eq!(placed.geometry, CustomGeometry::Path { points: vec![point(20.0, -30.0), point(40.0, -30.0)], closed: false });
    assert_eq!(app.model.selected_custom_object(), Some(&placed.id));
    assert!(app.model.pending_points().is_empty());

    app.model.set_custom_text_draft("給水所");
    app.model.set_tool(Tool::Custom(text, CustomSymbolShape::Text));
    app.click(30.0, -10.0);
    assert_eq!(app.model.event().custom.objects.last().unwrap().text.as_ref().unwrap().string, "給水所");

    app.model.set_tool(Tool::Select);
    app.model.set_selected_custom_object(Some(placed.id.clone()));
    app.drag_with(on_object(&app, point(30.0, -30.0), &placed.id), point(30.0, -36.0));
    let moved = app.model.event().custom.object(&placed.id).unwrap().clone();
    let points = path_of(&app, &placed.id);
    assert!((points[0].y - -36.0).abs() < 0.2);
    assert!((points[1].x - 40.0).abs() < 0.2);
    assert_eq!(app.model.undo_action_name(), Some("オブジェクトを動かす"));

    app.drag(points[1], point(50.0, -20.0));
    let reshaped = path_of(&app, &placed.id);
    assert!((reshaped[1].x - 50.0).abs() < 0.2);
    assert_eq!(reshaped[0], points[0]);
    assert_eq!(app.model.undo_action_name(), Some("オブジェクトの頂点を動かす"));

    app.model.undo();
    assert_eq!(app.model.event().custom.object(&placed.id).unwrap().geometry, moved.geometry);
    app.model.undo();
    assert_eq!(app.model.event().custom.object(&placed.id).unwrap().geometry, placed.geometry);
    app.model.redo();
    app.model.redo();
    assert!((path_of(&app, &placed.id)[1].x - 50.0).abs() < 0.2);

    app.model.set_selected_custom_object(Some(placed.id.clone()));
    app.model.delete_key_pressed();
    assert!(app.model.event().custom.object(&placed.id).is_none());
    assert_eq!(app.model.selected_custom_object(), None);
    app.model.undo();
    assert!(app.model.event().custom.object(&placed.id).is_some());

    app.model.remove_custom_symbol(&line);
    assert_eq!(
        app.model.message(),
        Some(&PageMessage::Failure("「記号を消す」はできませんでした: この記号を使うオブジェクトが地図にあります。先にオブジェクトを消してください".to_string()))
    );
}

#[test]
fn the_custom_page_shows_the_text_to_place_only_with_the_text_tool_then_the_selected_object_and_the_replaced_font() {
    let mut app = opened();
    let text = app.model.add_custom_symbol(CustomSymbolShape::Text).unwrap();
    app.model.update_custom_symbol(&text, |symbol| {
        if let CustomSymbolKind::Text { font_name, .. } = &mut symbol.kind {
            *font_name = "OmstrMissingFont".to_string();
        }
    });
    app.model.set_tool(Tool::Custom(text, CustomSymbolShape::Text));
    app.model.set_custom_text_draft("給水所");
    app.click(30.0, -10.0);
    let placed = app.model.event().custom.objects.last().unwrap();
    assert_eq!(app.model.selected_custom_object(), Some(&placed.id));
    assert_eq!(placed.text.as_ref().unwrap().string, "給水所");
}

#[test]
fn placing_a_point_ends_the_one_shot_tool_and_an_empty_draft_places_the_default_text() {
    let mut app = opened();
    let text = app.model.add_custom_symbol(CustomSymbolShape::Text).unwrap();
    let dot = app.model.add_custom_symbol(CustomSymbolShape::Point).unwrap();
    app.model.set_tool(Tool::Custom(text, CustomSymbolShape::Text));
    app.click(30.0, -10.0);
    assert_eq!(DEFAULT_CUSTOM_TEXT, "文字");
    assert_eq!(app.model.event().custom.objects[0].text.as_ref().unwrap().string, "文字");
    assert_eq!(app.model.tool(), &Tool::Select);
    assert_eq!(app.model.undo_action_name(), Some("文字の記号 1を置く"));

    app.model.set_tool(Tool::Custom(dot, CustomSymbolShape::Point));
    app.click(35.0, -12.0);
    assert_eq!(app.model.event().custom.objects[1].geometry, CustomGeometry::Point(point(35.0, -12.0)));
    assert_eq!(app.model.tool(), &Tool::Select);
}

#[test]
fn a_line_or_area_keeps_its_tool_and_needs_its_minimum_points() {
    let mut app = opened();
    let area = app.model.add_custom_symbol(CustomSymbolShape::Area).unwrap();
    app.model.set_tool(Tool::Custom(area.clone(), CustomSymbolShape::Area));
    app.click(0.0, 0.0);
    app.click_with(app.input(point(10.0, 0.0)).clicks(2));
    assert!(app.model.event().custom.objects.is_empty());
    assert_eq!(app.model.pending_points(), &[point(0.0, 0.0), point(10.0, 0.0)]);
    app.click(10.0, -10.0);
    app.model.return_key();
    assert_eq!(
        app.model.event().custom.objects[0].geometry,
        CustomGeometry::Path { points: vec![point(0.0, 0.0), point(10.0, 0.0), point(10.0, -10.0)], closed: true }
    );
    assert!(app.model.pending_points().is_empty());
    assert_eq!(app.model.tool(), &Tool::Custom(area, CustomSymbolShape::Area));
}

#[test]
fn a_vertex_is_grabbed_within_one_and_a_half_tolerances_of_the_selected_path() {
    let mut app = opened();
    let line = app.model.add_custom_symbol(CustomSymbolShape::Line).unwrap();
    app.model.place_custom_object(&line, &[point(0.0, 0.0), point(10.0, 0.0)]);
    assert_eq!(app.model.custom_object_vertex(point(10.0, 1.4), 1.0), Some(1));
    assert_eq!(app.model.custom_object_vertex(point(10.0, 1.6), 1.0), None);
    app.model.set_selected_custom_object(None);
    assert_eq!(app.model.custom_object_vertex(point(10.0, 0.0), 1.0), None);
    let dot = app.model.add_custom_symbol(CustomSymbolShape::Point).unwrap();
    app.model.place_custom_object(&dot, &[point(10.0, 0.0)]);
    assert_eq!(app.model.custom_object_vertex(point(10.0, 0.0), 1.0), None);
}

#[test]
fn new_symbols_share_the_first_colour_and_removing_the_chosen_symbol_returns_to_select() {
    let mut app = opened();
    let red = app.model.add_custom_color(LayerTier::Top).unwrap();
    let line = app.model.add_custom_symbol(CustomSymbolShape::Line).unwrap();
    let symbol = app.model.event().custom.symbol(&line).unwrap().clone();
    assert_eq!(symbol.name, "線の記号 1");
    assert_eq!(symbol.kind, CustomSymbolKind::Line { color: red, width: 0.35, dash: LineDash::Solid });
    assert_eq!(app.model.event().custom.colors[0].name, "色 1");
    app.model.set_tool(Tool::Custom(line.clone(), CustomSymbolShape::Line));
    app.model.remove_custom_symbol(&line);
    assert!(app.model.event().custom.symbol(&line).is_none());
    assert_eq!(app.model.tool(), &Tool::Select);
}

#[test]
fn the_below_underlay_notice_adds_the_paper_white_only_for_pdf_or_image_underlays() {
    let mut app = opened();
    let base = "下絵より下の色は、下絵の塗りに隠れます。見えるのは、白（不透明度 100 %）の中と、下絵が何も描いていない所だけです";
    assert_eq!(app.model.below_underlay_notice(), base);
    let mut event = app.model.event().clone();
    event.underlays.push(Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "map.ocd"));
    app.model.replace_without_undo(event.clone());
    assert_eq!(app.model.below_underlay_notice(), base);
    event.underlays.push(Underlay::new(UnderlayID::new("scan"), UnderlayKind::Pdf, "scan.pdf"));
    app.model.replace_without_undo(event);
    assert_eq!(app.model.below_underlay_notice(), format!("{base}。PDF・画像の下絵は紙の白も塗るので、白の外ではほとんど見えません"));
}
