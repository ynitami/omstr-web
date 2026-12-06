mod support;

use omstr_edit::document_state::escape::EscapeStep;
use omstr_edit::document_state::trace::TRACE_NEEDS_NEXT_CIRCLE;
use omstr_edit::fork_editing::ElementContainer;
use omstr_edit::insertion_anchor::{AnchorPosition, InsertionAnchor};
use omstr_edit::map_press::{Gesture, MapCard};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{PressRefusal, Stage};
use omstr_edit::tool::{CustomSymbolShape, SpecialSymbols, Tool};
use omstr_model::course_mask::MaskSectionID;
use omstr_model::custom_objects::{CustomGeometry, CustomObjectID};
use omstr_model::event::CourseControlID;
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::DescriptionColumn;
use support::{point, App};

const START: MapPoint = MapPoint { x: 10.0, y: -10.0 };
const FIRST: MapPoint = MapPoint { x: 40.0, y: -20.0 };

fn built() -> App {
    let mut app = App::new();
    app.build_course();
    app.model.set_tool(Tool::Select);
    app
}

fn placed(app: &App, index: usize) -> CourseControlID {
    app.course().course_controls()[index].id.clone()
}

fn bowed(from: MapPoint, to: MapPoint, steps: usize) -> Vec<MapPoint> {
    (0..=steps)
        .map(|step| {
            let t = step as f64 / steps as f64;
            let bow = 6.0 * (t * std::f64::consts::PI).sin();
            point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t + bow)
        })
        .collect()
}

fn traced() -> App {
    let mut app = built();
    app.model.set_tool(Tool::Curve);
    app.drag_through(&bowed(START, FIRST, 40), true);
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    app
}

fn custom_object(app: &mut App) -> CustomObjectID {
    let dot = app.model.add_custom_symbol(CustomSymbolShape::Point).unwrap();
    app.model.place_custom_object(&dot, &[point(60.0, -40.0)]);
    app.model.selected_custom_object().unwrap().clone()
}

#[derive(Clone, Debug, PartialEq)]
struct Held {
    tracing: bool,
    kept_trace: bool,
    press_note: Option<String>,
    description_field: Option<DescriptionColumn>,
    card: Option<MapCard>,
    traced: bool,
    selection: Option<Selection>,
    custom_object: Option<CustomObjectID>,
    mask_section: Option<MaskSectionID>,
    inserting_at_end: bool,
    tool: Tool,
}

fn held(app: &App) -> Held {
    let model = &app.model;
    Held {
        tracing: model.tracing().is_some(),
        kept_trace: model.kept_trace().is_some(),
        press_note: model.press_note().map(str::to_string),
        description_field: model.selected_description_field(),
        card: model.card().cloned(),
        traced: model.traced().is_some(),
        selection: model.selection().cloned(),
        custom_object: model.selected_custom_object().cloned(),
        mask_section: model.selected_mask_section().cloned(),
        inserting_at_end: model.is_inserting_at_end(),
        tool: model.tool().clone(),
    }
}

fn hold_the_tail(app: &mut App) {
    let course = app.course().id;
    app.model.set_insertion_target(Some(InsertionAnchor::new(ElementContainer::Course(course), AnchorPosition::Start)));
    app.model.select_mask_section(Some(MaskSectionID::new("m")));
}

fn escape_once(app: &mut App, step: EscapeStep) -> (Held, Held) {
    assert_eq!(app.model.escape_step(), step);
    let before = held(app);
    assert_eq!(app.model.cancel_on_escape(), step);
    (before, held(app))
}

#[test]
fn escape_while_tracing_drops_only_the_trace_in_progress() {
    let mut app = traced();
    let object = custom_object(&mut app);
    hold_the_tail(&mut app);
    app.model.press_down(&app.input(FIRST));
    for at in bowed(FIRST, point(70.0, -15.0), 20).into_iter().skip(1).take(10) {
        app.model.press_moved(at);
    }
    assert!(app.model.tracing().is_some());
    assert_eq!(app.model.selected_custom_object(), Some(&object));
    let (before, after) = escape_once(&mut app, EscapeStep::Tracing);
    assert_eq!(after, Held { tracing: false, ..before });
}

#[test]
fn escape_with_a_kept_trace_drops_it_and_its_note_only() {
    let mut app = traced();
    let object = custom_object(&mut app);
    hold_the_tail(&mut app);
    app.drag_through(&[FIRST, point(45.0, -20.0), point(52.0, -30.0), point(55.0, -45.0)], true);
    assert!(app.model.kept_trace().is_some());
    assert_eq!(app.model.press_note(), Some(PressRefusal::DragToContinueTrace.reason()));
    app.model.set_selected_custom_object(Some(object));
    let (before, after) = escape_once(&mut app, EscapeStep::KeptTrace);
    assert_eq!(after, Held { kept_trace: false, press_note: None, ..before });
}

#[test]
fn escape_with_a_description_field_drops_only_the_field() {
    let mut app = built();
    let object = custom_object(&mut app);
    hold_the_tail(&mut app);
    app.model.open_card_on(Selection::Control(placed(&app, 1)));
    app.model.select_description_field(DescriptionColumn::D);
    app.model.set_selected_custom_object(Some(object.clone()));
    assert_eq!(app.model.selected_description_field(), Some(DescriptionColumn::D));
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
    let (before, after) = escape_once(&mut app, EscapeStep::DescriptionField);
    assert_eq!(after, Held { description_field: None, ..before });
    assert_eq!(app.model.escape_step(), EscapeStep::CardOrSelection);
}

#[test]
fn escape_on_the_trace_card_closes_it_and_forgets_the_traced_leg_only() {
    let mut app = traced();
    let object = custom_object(&mut app);
    app.model.set_selected_custom_object(Some(object));
    hold_the_tail(&mut app);
    assert!(app.model.traced().is_some());
    let (before, after) = escape_once(&mut app, EscapeStep::TraceCard);
    assert_eq!(after, Held { card: None, traced: false, ..before });
}

#[test]
fn escape_with_only_a_custom_object_selected_deselects_it_only() {
    let mut app = built();
    custom_object(&mut app);
    hold_the_tail(&mut app);
    app.model.set_tool(Tool::Curve);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.selection(), None);
    let (before, after) = escape_once(&mut app, EscapeStep::CardOrSelection);
    assert_eq!(after, Held { custom_object: None, ..before });
    assert_eq!(app.model.escape_step(), EscapeStep::MaskSection);
}

#[test]
fn a_trace_released_on_another_circle_asks_for_the_next_one_and_keeps_the_document() {
    let mut app = built();
    app.model.set_tool(Tool::Curve);
    let before = app.model.event().clone();
    let steps = app.model.undo_count();
    app.drag_through(&bowed(START, point(70.0, -15.0), 40), true);
    assert_eq!(app.model.press_note(), Some(TRACE_NEEDS_NEXT_CIRCLE));
    assert_eq!(TRACE_NEEDS_NEXT_CIRCLE, "次のコントロールの円まで引いてください");
    assert_eq!(app.model.event(), &before);
    assert_eq!(app.model.undo_count(), steps);
}

#[test]
fn continuing_a_kept_trace_from_its_end_finishes_the_leg() {
    let mut app = built();
    app.model.set_tool(Tool::Curve);
    let path = bowed(START, FIRST, 40);
    let steps = app.model.undo_count();
    app.drag_through(&path[..21], true);
    let end = app.model.kept_trace().unwrap().points.last().copied().unwrap();
    assert_eq!(end, path[20]);
    assert_eq!(app.model.undo_count(), steps);
    app.drag_through(&path[20..], true);
    assert_eq!(app.model.kept_trace(), None);
    assert_eq!(app.model.undo_action_name(), Some("レッグをなぞる"));
    assert_eq!(app.model.selection(), Some(&Selection::Leg { from: placed(&app, 0), to: placed(&app, 1) }));
    assert_eq!(app.model.traced().unwrap().trace.points.len(), 41 + 1);
}

#[test]
fn starting_a_trace_on_an_empty_spot_notes_the_refusal() {
    let mut app = built();
    app.model.set_tool(Tool::Curve);
    let before = app.model.event().clone();
    let pending = app.model.begin_press(&app.input(point(25.0, -60.0)));
    assert_eq!(app.model.start_gesture_for(omstr_edit::press_rules::PressAction::Trace, &pending), Gesture::Trace);
    assert_eq!(app.model.press_note(), Some("このコントロールはコースに入っていません"));
    assert_eq!(app.model.event(), &before);
}

fn white_stage_with_line_tool() -> (App, Tool) {
    let mut app = built();
    app.model.enter(Stage::WhiteAndSpecial);
    let line = SpecialSymbols::ALL.into_iter().find(|symbol| !SpecialSymbols::is_point(*symbol)).unwrap();
    app.model.set_tool(Tool::Special(line));
    (app, Tool::Special(line))
}

#[test]
fn a_one_shot_custom_point_returns_to_the_previous_tool_unless_pinned() {
    let (mut app, previous) = white_stage_with_line_tool();
    let dot = app.model.add_custom_symbol(CustomSymbolShape::Point).unwrap();
    let tool = Tool::Custom(dot.clone(), CustomSymbolShape::Point);
    app.model.set_tool(tool.clone());
    assert_eq!(app.model.tool_before_one_shot(), Some(&previous));
    app.click(30.0, -40.0);
    assert_eq!(app.model.event().custom.objects.len(), 1);
    assert_eq!(app.model.tool(), &previous);

    app.model.pin_tool(tool.clone());
    app.click(32.0, -42.0);
    app.click(34.0, -44.0);
    assert_eq!(app.model.event().custom.objects.len(), 3);
    assert_eq!(app.model.tool(), &tool);
}

#[test]
fn a_custom_line_finished_with_return_clears_its_points_and_keeps_its_tool() {
    let (mut app, _) = white_stage_with_line_tool();
    let line = app.model.add_custom_symbol(CustomSymbolShape::Line).unwrap();
    let tool = Tool::Custom(line, CustomSymbolShape::Line);
    app.model.set_tool(tool.clone());
    app.click(20.0, -30.0);
    app.click(40.0, -35.0);
    assert_eq!(app.model.pending_points(), &[point(20.0, -30.0), point(40.0, -35.0)]);
    app.model.return_key();
    assert!(app.model.pending_points().is_empty());
    assert_eq!(app.model.event().custom.objects[0].geometry, CustomGeometry::Path { points: vec![point(20.0, -30.0), point(40.0, -35.0)], closed: false });
    assert_eq!(app.model.tool(), &tool);
}
