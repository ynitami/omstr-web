use omstr_edit::document_state::DocumentState;
use omstr_edit::tool::Tool;
use omstr_model::event::{ControlKind, Event};
use omstr_model::symbology::CourseSymbolID;
use omstr_wasm::{canvas_cursor, canvas_status, counting_ids, CanvasCursor};

fn fresh_state() -> DocumentState {
    DocumentState::new(Event::new("Status", 10000), counting_ids())
}

#[test]
fn names_the_current_mode_on_the_canvas() {
    let mut state = fresh_state();
    assert_eq!(canvas_status(&state, None)[0], "モード: 選ぶ");
    state.set_tool(Tool::Add(ControlKind::Start));
    assert_eq!(canvas_status(&state, None)[0], "モード: スタートを置く");
    assert!(canvas_status(&state, None)[1].contains("Esc で「選ぶ」に戻ります"));
    state.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsArea));
    assert_eq!(canvas_status(&state, None)[0], "モード: 立入禁止区域を置く");
    assert!(canvas_status(&state, None)[1].contains("Return で確定"));
    state.set_tool(Tool::PrintArea);
    assert_eq!(canvas_status(&state, None)[0], "モード: 印刷範囲を動かす");
    state.set_tool(Tool::Gap);
    assert_eq!(canvas_status(&state, None)[0], "モード: 線を切る");
}

#[test]
fn points_with_a_crosshair_only_while_a_click_places_something() {
    let mut state = fresh_state();
    assert_eq!(canvas_cursor(&state, None), CanvasCursor::Default);
    for tool in [Tool::Add(ControlKind::Control), Tool::Special(CourseSymbolID::FirstAidPost), Tool::PrintArea, Tool::GeoreferencePoint] {
        state.set_tool(tool.clone());
        assert_eq!(canvas_cursor(&state, None), CanvasCursor::Crosshair, "{tool:?}");
    }
    for tool in [Tool::Curve, Tool::Gap, Tool::MarkedRoute] {
        state.set_tool(tool.clone());
        assert_eq!(canvas_cursor(&state, None), CanvasCursor::Default, "{tool:?}");
    }
}
