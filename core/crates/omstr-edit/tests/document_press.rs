mod support;

use omstr_edit::document_state::map_windows::{DescriptionCorner, DescriptionPage};
use omstr_edit::document_state::pages::{PageRequest, SidebarPage};
use omstr_edit::document_state::DocumentState;
use omstr_edit::later_stage::{LaterStage, Outcome};
use omstr_edit::leg_editing::bends;
use omstr_edit::leg_plus::LegPlus;
use omstr_edit::map_press::{CardSubject, Gesture, CanvasHits, MapCard, MapWindowHit, PendingPress, PressInput, PrintAreaHit};
use omstr_edit::print_area_handles::{PrintAreaHandle, Side};
use omstr_edit::picking::{CourseDisplay, Selection};
use omstr_edit::press_rules::{PressAction, PressRefusal, PressTarget, SectionCardButton, Stage};
use omstr_edit::selection_group::SelectionGroup;
use omstr_edit::tool::{CustomSymbolShape, MaskShapeKind, SpecialSymbols, Tool, MASK_EDIT_OPERATIONS};
use omstr_model::course_mask::{MaskEditOperation, MaskShape};
use omstr_model::custom_objects::{
    CustomColor, CustomColorID, CustomGeometry, CustomSymbol, CustomSymbolID, CustomSymbolKind, LayerOrder, LayerTier, LineDash,
};
use omstr_model::north_lines::RGBColor;
use omstr_model::event::{ControlKind, CourseControlID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{SheetID, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::SheetSize;
use omstr_model::symbology::CourseSymbolID;
use omstr_path::AffineTransform;
use support::{map_center, point, window_size, with_window, App, Forked, HARNESS_TOLERANCE};

fn built() -> App {
    let mut app = App::new();
    app.build_course();
    app
}

fn placed(app: &App, index: usize) -> CourseControlID {
    app.course().course_controls()[index].id.clone()
}

fn pending(at: MapPoint, target: PressTarget, picked: Option<Selection>) -> PendingPress {
    let mut pending = PendingPress::new(&PressInput::new(at, HARNESS_TOLERANCE), target);
    pending.picked = picked;
    pending
}

fn with_description_table(app: &mut App) {
    let page = DescriptionPage { paper_size: SheetSize::new(210.0, 297.0), canonical_to_paper: AffineTransform::IDENTITY, table_size: SheetSize::new(40.0, 60.0) };
    app.model.place_description_table(Some(DescriptionCorner::TopLeft), 6.0, Some(&page));
}

fn later_stage(outcome: &Outcome) -> Option<LaterStage> {
    outcome.later().map(|call| call.stage())
}

fn arm_index(action: PressAction) -> usize {
    match action {
        PressAction::Place => 0,
        PressAction::AddToCourse => 1,
        PressAction::AddVertex => 2,
        PressAction::FinishDrawing => 3,
        PressAction::CloseDrawing => 4,
        PressAction::Draw => 5,
        PressAction::SelectAndOpenCard => 6,
        PressAction::Select => 7,
        PressAction::Move => 8,
        PressAction::Reshape => 9,
        PressAction::AddBend => 10,
        PressAction::InsertBend => 11,
        PressAction::Trace => 12,
        PressAction::ContinueTrace => 13,
        PressAction::EditLeg => 14,
        PressAction::Pan => 15,
        PressAction::Marquee => 16,
        PressAction::ToggleInSelection => 17,
        PressAction::Duplicate => 18,
        PressAction::CloseCard => 19,
        PressAction::Deselect => 20,
        PressAction::OtherStageCard(_) => 21,
        PressAction::SectionCard(_) => 22,
        PressAction::ShowBranch => 23,
        PressAction::SelectWindow => 24,
        PressAction::Nothing(_) => 25,
    }
}

const TESTED_ARMS: [PressAction; 26] = [
    PressAction::Place,
    PressAction::AddToCourse,
    PressAction::AddVertex,
    PressAction::FinishDrawing,
    PressAction::CloseDrawing,
    PressAction::Draw,
    PressAction::SelectAndOpenCard,
    PressAction::Select,
    PressAction::Move,
    PressAction::Reshape,
    PressAction::AddBend,
    PressAction::InsertBend,
    PressAction::Trace,
    PressAction::ContinueTrace,
    PressAction::EditLeg,
    PressAction::Pan,
    PressAction::Marquee,
    PressAction::ToggleInSelection,
    PressAction::Duplicate,
    PressAction::CloseCard,
    PressAction::Deselect,
    PressAction::OtherStageCard(Stage::Course),
    PressAction::SectionCard(SectionCardButton::AddSection),
    PressAction::ShowBranch,
    PressAction::SelectWindow,
    PressAction::Nothing(PressRefusal::NeedsLeg),
];

#[test]
fn every_press_action_arm_has_a_click_test() {
    let mut indices: Vec<usize> = TESTED_ARMS.iter().map(|action| arm_index(*action)).collect();
    indices.sort();
    assert_eq!(indices, (0..26).collect::<Vec<_>>());
}

#[test]
fn click_place_puts_a_control_at_the_point_after_the_anchor() {
    let mut app = built();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    let outcome = app.model.perform_click(PressAction::Place, &pending(point(20.0, -50.0), PressTarget::Empty, None));
    assert_eq!(outcome, Outcome::Done);
    assert_eq!(app.codes(), vec!["S1", "31", "32", "33", "F1"]);
    assert_eq!(app.controls()[3].position, point(20.0, -50.0));
    assert_eq!(app.model.undo_action_name(), Some("コントロールを置く"));
}

#[test]
fn click_add_to_course_puts_the_pool_control_itself_into_the_course() {
    let mut app = built();
    let shared = app.controls()[1].id.clone();
    app.model.add_course();
    let outcome = app.model.perform_click(PressAction::AddToCourse, &pending(point(40.0, -20.0), PressTarget::PoolControl, Some(Selection::PoolControl(shared.clone()))));
    assert_eq!(outcome, Outcome::Done);
    assert_eq!(app.course().course_controls().iter().map(|placed| placed.control_id.clone()).collect::<Vec<_>>(), vec![shared]);
    assert_eq!(app.model.event().controls.len(), 4);
}

#[test]
fn click_add_vertex_keeps_the_point_until_the_line_is_finished() {
    let mut app = built();
    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsRoute));
    let before = app.model.event().clone();
    app.model.perform_click(PressAction::AddVertex, &pending(point(10.0, -50.0), PressTarget::Empty, None));
    assert_eq!(app.model.pending_points(), &[point(10.0, -50.0)]);
    assert_eq!(app.model.event(), &before);
}

#[test]
fn click_finish_drawing_places_the_line_with_its_points() {
    let mut app = built();
    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsRoute));
    app.model.set_pending_points_for_test(vec![point(10.0, -50.0), point(30.0, -55.0)]);
    let mut finish = pending(point(30.0, -55.0), PressTarget::LastVertex, None);
    finish.click_count = 2;
    app.model.perform_click(PressAction::FinishDrawing, &finish);
    let special = &app.model.event().special_symbols[0];
    assert_eq!(special.symbol, CourseSymbolID::OutOfBoundsRoute);
    assert_eq!(special.points, vec![point(10.0, -50.0), point(30.0, -55.0)]);
    assert!(app.model.pending_points().is_empty());
    assert_eq!(app.model.undo_action_name(), Some("通行禁止の道を置く"));
}

#[test]
fn click_close_drawing_places_the_area_on_the_first_vertex() {
    let mut app = built();
    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsArea));
    app.model.set_pending_points_for_test(vec![point(60.0, -60.0), point(70.0, -60.0), point(70.0, -70.0)]);
    app.model.perform_click(PressAction::CloseDrawing, &pending(point(60.0, -60.0), PressTarget::FirstVertex, None));
    assert_eq!(app.model.event().special_symbols[0].points.len(), 3);
}

#[test]
fn click_select_and_open_card_selects_and_opens_the_card() {
    let mut app = built();
    let picked = Selection::Control(placed(&app, 1));
    app.model.perform_click(PressAction::SelectAndOpenCard, &pending(point(40.0, -20.0), PressTarget::Control, Some(picked.clone())));
    assert_eq!(app.model.selection(), Some(&picked));
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
    assert_eq!(app.model.insertion_target_title(), "31 の後");
}

#[test]
fn click_select_selects_without_a_card() {
    let mut app = built();
    app.model.open_card_on(Selection::Control(placed(&app, 2)));
    let picked = Selection::Leg { from: placed(&app, 1), to: placed(&app, 2) };
    app.model.perform_click(PressAction::Select, &pending(point(55.0, -17.5), PressTarget::Leg, Some(picked.clone())));
    assert_eq!(app.model.selection(), Some(&picked));
    assert_eq!(app.model.card(), None);
}

#[test]
fn click_edit_leg_cuts_a_one_millimetre_gap_at_print_scale() {
    let mut app = built();
    app.model.set_current_print_scale(15000);
    app.model.set_tool(Tool::Gap);
    let picked = Selection::Leg { from: placed(&app, 1), to: placed(&app, 2) };
    app.model.perform_click(PressAction::EditLeg, &pending(point(55.0, -17.5), PressTarget::Leg, Some(picked.clone())));
    let course = app.course().id;
    let gaps = app.model.event().leg(&app.controls()[1].id, &app.controls()[2].id, &course).unwrap().gaps.clone();
    assert_eq!(gaps.len(), 1);
    assert!((gaps[0].length - 1.5).abs() < 1e-9);
    assert_eq!(app.model.selection(), Some(&picked));
    assert_eq!(app.model.undo_action_name(), Some("線を切る"));
}

#[test]
fn click_close_card_and_deselect_close_the_card_and_the_selection() {
    for action in [PressAction::CloseCard, PressAction::Deselect] {
        let mut app = built();
        app.model.open_card_on(Selection::Control(placed(&app, 1)));
        assert!(app.model.card().is_some());
        app.model.perform_click(action, &pending(point(20.0, 20.0), PressTarget::Empty, None));
        assert_eq!(app.model.card(), None);
        assert_eq!(app.model.selection(), None);
    }
}

#[test]
fn click_select_window_opens_the_sheets_page_and_selects_the_window() {
    let mut app = built();
    let (sheet, window) = with_window(&mut app, WindowShape::Circle);
    app.model.enter(Stage::Output);
    app.model.select_window(None, None, SidebarPage::PrintArea);
    app.model.open_card_on(Selection::Control(placed(&app, 1)));
    let before = app.model.event().clone();
    let mut press = pending(point(20.0, 20.0), PressTarget::WindowLine, None);
    press.window = Some(MapWindowHit::new(sheet.clone(), window.clone()));
    let outcome = app.model.perform_click(PressAction::SelectWindow, &press);
    assert_eq!(outcome, Outcome::Opened(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(app.model.selected_window(), Some(&window));
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.selection(), None);
    assert_eq!(app.model.event(), &before);
}

#[test]
fn click_other_stage_card_opens_the_small_card_without_selecting() {
    let mut app = built();
    app.model.enter(Stage::WhiteAndSpecial);
    let picked = Selection::Control(placed(&app, 1));
    app.model.perform_click(PressAction::OtherStageCard(Stage::Course), &pending(point(40.0, -20.0), PressTarget::Control, Some(picked.clone())));
    assert_eq!(app.model.card(), Some(&MapCard::OtherStage(Stage::Course, CardSubject::Selection(picked))));
    assert_eq!(app.model.selection(), None);
}

#[test]
fn click_section_card_selects_the_leg_and_opens_the_section_card() {
    let mut app = built();
    app.model.enter(Stage::WhiteAndSpecial);
    let (from, to) = (placed(&app, 1), placed(&app, 2));
    let picked = Selection::Leg { from: from.clone(), to: to.clone() };
    app.model.perform_click(PressAction::SectionCard(SectionCardButton::AddSection), &pending(point(55.0, -17.5), PressTarget::Leg, Some(picked.clone())));
    assert_eq!(app.model.selection(), Some(&picked));
    assert_eq!(app.model.card(), Some(&MapCard::Section { from, to, button: SectionCardButton::AddSection }));
}

#[test]
fn click_show_branch_moves_the_anchor_into_the_branch_and_shows_it() {
    let forked = Forked::new();
    let mut model = support::state(forked.event.clone());
    model.set_course_id(Some(forked.course_id.clone()));
    model.set_course_display(CourseDisplay::Overview);
    let fork = model.event().forks()[0].clone();
    let branch = fork.branches[1].id.clone();
    let mut press = pending(point(100.0, -50.0), PressTarget::OtherBranch, None);
    press.other_branch = Some(branch.clone());
    model.perform_click(PressAction::ShowBranch, &press);
    assert_eq!(model.course_display(), CourseDisplay::Variation);
    assert_eq!(model.preferred_variation().and_then(|variation| variation.branch_of(&fork.id)), Some(&branch));
    let down = model.event().control(&forked.down).unwrap().code.clone();
    assert_eq!(model.insertion_target_title(), format!("枝 B の{down} の後"));
}

#[test]
fn click_toggle_in_selection_makes_a_group() {
    let mut app = built();
    app.model.open_card_on(Selection::Control(placed(&app, 1)));
    let other = Selection::Control(placed(&app, 2));
    app.model.perform_click(PressAction::ToggleInSelection, &pending(point(70.0, -15.0), PressTarget::Control, Some(other.clone())));
    assert_eq!(app.model.group().members(), &[Selection::Control(placed(&app, 1)), other]);
    assert_eq!(app.model.card(), Some(&MapCard::Group));
}

#[test]
fn click_insert_bend_adds_a_bend_at_the_plus_and_selects_it() {
    let mut app = built();
    let (from, to) = (placed(&app, 1), placed(&app, 2));
    app.model.set_selection(Some(Selection::Leg { from: from.clone(), to: to.clone() }));
    let mut press = pending(point(55.0, -17.5), PressTarget::LegPlus, Some(Selection::Leg { from: from.clone(), to: to.clone() }));
    press.plus = Some(LegPlus::new(0, point(55.0, -17.5)));
    app.model.perform_click(PressAction::InsertBend, &press);
    let course = app.course().id;
    let bent = bends(app.model.event(), &app.controls()[1].id, &app.controls()[2].id, &course);
    assert_eq!(bent.len(), 1);
    assert!(bent[0].distance(&point(55.0, -17.5)) < 1e-6);
    assert_eq!(app.model.selection(), Some(&Selection::Bend { from, to, index: 0 }));
    assert_eq!(app.model.just_inserted_bend(), app.model.selection());
}

#[test]
fn click_nothing_shows_the_refusal() {
    let mut app = built();
    app.model.perform_click(PressAction::Nothing(PressRefusal::NeedsLeg), &pending(point(20.0, 20.0), PressTarget::Empty, None));
    assert_eq!(app.model.press_note(), Some("レッグを押してください"));
}

#[test]
fn click_on_drag_only_arms_changes_nothing() {
    for action in [
        PressAction::Draw,
        PressAction::Move,
        PressAction::Reshape,
        PressAction::AddBend,
        PressAction::Pan,
        PressAction::Marquee,
        PressAction::Duplicate,
        PressAction::Trace,
        PressAction::ContinueTrace,
    ] {
        let mut app = built();
        let before = app.model.event().clone();
        let outcome = app.model.perform_click(action, &pending(point(40.0, -20.0), PressTarget::Control, Some(Selection::Control(placed(&app, 1)))));
        assert_eq!(outcome, Outcome::Done, "{action:?}");
        assert_eq!(app.model.event(), &before, "{action:?}");
    }
}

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
        Tool::Window,
    ];
    tools.extend(SpecialSymbols::ALL.into_iter().map(Tool::Special));
    for operation in MASK_EDIT_OPERATIONS {
        tools.extend(MaskShapeKind::ALL.into_iter().map(|shape| Tool::MaskEdit(operation, shape)));
    }
    tools.extend(CustomSymbolShape::ALL.into_iter().map(|shape| Tool::Custom(CustomSymbolID::new("c"), shape)));
    tools
}

fn with_tool(tool: &Tool) -> App {
    let mut app = built();
    if let Tool::Custom(id, shape) = tool {
        add_symbol(&mut app, id, *shape);
    }
    app.model.set_tool(tool.clone());
    app
}

fn add_symbol(app: &mut App, id: &CustomSymbolID, shape: CustomSymbolShape) {
    let color = CustomColorID::new("red");
    let kind = match shape {
        CustomSymbolShape::Point => CustomSymbolKind::Point { color: color.clone(), diameter: 1.5 },
        CustomSymbolShape::Line => CustomSymbolKind::Line { color: color.clone(), width: 0.35, dash: LineDash::Solid },
        CustomSymbolShape::Area => CustomSymbolKind::Area { fill: Some(color.clone()), border: None, border_width: 0.25 },
        CustomSymbolShape::Text => {
            CustomSymbolKind::Text { color: color.clone(), font_name: "Hiragino Sans".to_string(), size: 4.0, bold: false, italic: false }
        }
    };
    let mut event = app.model.event().clone();
    event.custom.colors.push(CustomColor {
        id: color,
        name: "赤".to_string(),
        rgb: RGBColor { red: 1.0, green: 0.0, blue: 0.0 },
        layer: LayerOrder { tier: LayerTier::Top, position: 0 },
    });
    event.custom.symbols.push(CustomSymbol { id: id.clone(), name: "記号".to_string(), kind });
    app.model.replace_without_undo(event);
}

#[test]
fn place_with_each_tool_places_waits_or_is_left_to_a_later_stage() {
    for tool in every_tool() {
        let mut app = with_tool(&tool);
        let before = app.model.event().clone();
        let outcome = app.model.place_with_tool(point(20.0, -50.0), PressAction::Place);
        match &tool {
            Tool::Add(_) => assert_eq!(app.model.event().controls.len(), before.controls.len() + 1, "{tool:?}"),
            Tool::Special(symbol) => {
                if SpecialSymbols::is_point(*symbol) {
                    assert_eq!(app.model.event().special_symbols.len(), 1, "{tool:?}");
                } else {
                    assert_eq!(app.model.pending_points(), &[point(20.0, -50.0)], "{tool:?}");
                }
            }
            Tool::Custom(_, shape) => {
                assert_eq!(outcome, Outcome::Done, "{tool:?}");
                let expected = match shape {
                    CustomSymbolShape::Point | CustomSymbolShape::Text => vec![CustomGeometry::Point(point(20.0, -50.0))],
                    CustomSymbolShape::Line | CustomSymbolShape::Area => Vec::new(),
                };
                assert_eq!(app.model.event().custom.objects.iter().map(|object| object.geometry.clone()).collect::<Vec<_>>(), expected, "{tool:?}");
            }
            Tool::Register => {
                assert_eq!(later_stage(&outcome), Some(LaterStage::W4a), "{tool:?}");
                assert_eq!(app.model.event(), &before);
            }
            Tool::GeoreferencePoint => assert_eq!(app.model.pending_georeference_point(), Some(point(20.0, -50.0))),
            Tool::Select | Tool::Curve | Tool::Gap | Tool::MarkedRoute | Tool::PrintArea | Tool::DescriptionTable | Tool::MaskEdit(_, _) | Tool::Window => {
                assert_eq!(outcome, Outcome::Done, "{tool:?}");
                assert_eq!(app.model.event(), &before, "{tool:?}");
            }
        }
    }
}

#[test]
fn finishing_pending_points_with_each_tool() {
    let three = vec![point(60.0, -60.0), point(70.0, -60.0), point(70.0, -70.0)];
    for tool in every_tool() {
        let mut app = with_tool(&tool);
        app.model.set_pending_points_for_test(three.clone());
        let before = app.model.event().clone();
        let outcome = app.model.return_key();
        match &tool {
            Tool::MaskEdit(operation, MaskShapeKind::Polygon) => {
                assert_eq!(outcome, Outcome::Done, "{tool:?}");
                let edits = app.course().mask.map(|mask| mask.edits).unwrap_or_default();
                assert_eq!(edits.iter().map(|edit| (edit.operation, edit.shape.clone(), edit.is_enabled)).collect::<Vec<_>>(), vec![(*operation, MaskShape::Polygon(three.clone()), true)], "{tool:?}");
                assert_eq!(app.model.selected_mask_edit(), Some(&edits[0].id), "{tool:?}");
                assert!(app.model.pending_points().is_empty(), "{tool:?}");
                app.model.undo();
                assert_eq!(app.model.event(), &before, "{tool:?}");
            }
            Tool::Custom(_, shape) => {
                assert_eq!(outcome, Outcome::Done, "{tool:?}");
                let expected = match shape {
                    CustomSymbolShape::Point | CustomSymbolShape::Text => CustomGeometry::Point(three[0]),
                    CustomSymbolShape::Line => CustomGeometry::Path { points: three.clone(), closed: false },
                    CustomSymbolShape::Area => CustomGeometry::Path { points: three.clone(), closed: true },
                };
                assert_eq!(app.model.event().custom.objects.iter().map(|object| object.geometry.clone()).collect::<Vec<_>>(), vec![expected], "{tool:?}");
                assert!(app.model.pending_points().is_empty(), "{tool:?}");
            }
            Tool::Special(symbol) => {
                assert_eq!(app.model.event().special_symbols.len(), 1, "{tool:?}");
                assert_eq!(app.model.event().special_symbols[0].symbol, *symbol);
                assert_eq!(app.model.event().special_symbols[0].points, three);
            }
            Tool::MaskEdit(_, MaskShapeKind::Circle | MaskShapeKind::Rectangle)
            | Tool::Select
            | Tool::Add(_)
            | Tool::Curve
            | Tool::Gap
            | Tool::MarkedRoute
            | Tool::PrintArea
            | Tool::DescriptionTable
            | Tool::Register
            | Tool::GeoreferencePoint
            | Tool::Window => {
                assert_eq!(outcome, Outcome::Done, "{tool:?}");
                assert_eq!(app.model.event(), &before, "{tool:?}");
            }
        }
        assert_eq!(outcome.later(), None, "{tool:?}");
    }
}

#[test]
fn starting_to_draw_with_each_tool() {
    for tool in every_tool() {
        let mut app = with_tool(&tool);
        let gesture = app.model.start_gesture_for(PressAction::Draw, &pending(point(5.0, -90.0), PressTarget::Empty, None));
        match &tool {
            Tool::PrintArea => assert_eq!(gesture, Gesture::PrintArea { start: point(5.0, -90.0), current: point(5.0, -90.0) }),
            Tool::MaskEdit(_, shape @ (MaskShapeKind::Circle | MaskShapeKind::Rectangle)) => {
                assert_eq!(gesture, Gesture::MaskShape { shape: *shape, start: point(5.0, -90.0), current: point(5.0, -90.0) })
            }
            Tool::MaskEdit(_, MaskShapeKind::Polygon) | Tool::Special(_) | Tool::Custom(_, _) if tool.draws_by_vertices() => {
                assert_eq!(gesture, Gesture::Vertex { current: point(5.0, -90.0), tolerance: HARNESS_TOLERANCE }, "{tool:?}");
                assert_eq!(app.model.pending_points(), &[point(5.0, -90.0)], "{tool:?}");
            }
            Tool::MaskEdit(_, MaskShapeKind::Polygon)
            | Tool::Special(_)
            | Tool::Custom(_, _)
            | Tool::Select
            | Tool::Add(_)
            | Tool::Curve
            | Tool::Gap
            | Tool::MarkedRoute
            | Tool::DescriptionTable
            | Tool::Register
            | Tool::GeoreferencePoint
            | Tool::Window => assert_eq!(gesture, Gesture::Pan, "{tool:?}"),
        }
    }
}

#[test]
fn starting_a_move_on_a_window_a_print_area_or_the_description_table() {
    let area = MapRect::new(5.0, -90.0, 90.0, -5.0);
    let mut app = built();
    let (sheet, window) = with_window(&mut app, WindowShape::Circle);
    app.model.set_tool(Tool::PrintArea);
    app.model.released(Gesture::PrintArea { start: point(5.0, -90.0), current: point(90.0, -5.0) });
    with_description_table(&mut app);
    app.model.set_tool(Tool::Select);
    let base = app.model.event().clone();
    let center = map_center(&app, &sheet, &window);

    let mut press = pending(point(20.0, -50.0), PressTarget::WindowCenter, None);
    press.window = Some(MapWindowHit::new(sheet.clone(), window.clone()));
    let gesture = app.model.start_gesture_for(PressAction::Move, &press);
    assert_eq!(gesture, Gesture::WindowCenter { sheet: sheet.clone(), window: window.clone(), start: point(20.0, -50.0), center });
    let gesture = app.model.dragged(gesture, point(23.0, -46.0));
    assert_eq!(app.model.released(gesture), Outcome::Done);
    assert!(map_center(&app, &sheet, &window).distance(&point(center.x + 3.0, center.y + 4.0)) < 1e-6);
    assert_eq!(app.model.undo_action_name(), Some("見せる所を動かす"));
    app.model.undo();
    assert_eq!(app.model.event(), &base);

    let mut press = pending(point(20.0, -50.0), PressTarget::PrintFrame, None);
    press.print_area_hit = Some(PrintAreaHit::Inside);
    press.editable_print_area = Some(area);
    let gesture = app.model.start_gesture_for(PressAction::Move, &press);
    assert_eq!(gesture, Gesture::PrintAreaEdit { hit: PrintAreaHit::Inside, area, start: point(20.0, -50.0), base: base.clone() });
    let gesture = app.model.dragged(gesture, point(22.0, -49.0));
    app.model.released(gesture);
    assert_eq!(app.course().print_area, Some(MapRect::new(7.0, -89.0, 92.0, -4.0)));
    assert_eq!(app.model.undo_action_name(), Some("印刷範囲を動かす"));
    app.model.undo();
    assert_eq!(app.model.event(), &base);

    let top_left = app.course().description_placement.unwrap().top_left;
    let gesture = app.model.start_gesture_for(PressAction::Move, &pending(point(20.0, -50.0), PressTarget::DescriptionTable, None));
    assert_eq!(gesture, Gesture::DescriptionMove { start: point(20.0, -50.0), base: base.clone() });
    let gesture = app.model.dragged(gesture, point(25.0, -52.0));
    app.model.released(gesture);
    assert!(app.course().description_placement.unwrap().top_left.distance(&point(top_left.x + 5.0, top_left.y - 2.0)) < 1e-6);
    assert_eq!(app.model.undo_action_name(), Some("定義表を動かす"));
    app.model.undo();
    assert_eq!(app.model.event(), &base);
}

#[test]
fn starting_a_reshape_on_a_window_edge_or_a_print_handle() {
    let area = MapRect::new(5.0, -90.0, 90.0, -5.0);
    let mut app = built();
    let (sheet, window) = with_window(&mut app, WindowShape::Rectangle);
    app.model.set_tool(Tool::PrintArea);
    app.model.released(Gesture::PrintArea { start: point(5.0, -90.0), current: point(90.0, -5.0) });
    app.model.set_tool(Tool::Select);
    let base = app.model.event().clone();

    for (edge, horizontal) in [(None, true), (Some(true), true), (Some(false), false)] {
        let mut press = pending(point(20.0, -50.0), PressTarget::WindowEdge, None);
        press.window = Some(MapWindowHit { sheet: sheet.clone(), window: window.clone(), horizontal_edge: edge });
        let gesture = app.model.start_gesture_for(PressAction::Reshape, &press);
        assert_eq!(gesture, Gesture::WindowEdge { sheet: sheet.clone(), window: window.clone(), horizontal }, "{edge:?}");
        let before = window_size(&app, &sheet, &window);
        let center = map_center(&app, &sheet, &window);
        let gesture = app.model.dragged(gesture, point(center.x + 200.0, center.y + 200.0));
        app.model.released(gesture);
        let after = window_size(&app, &sheet, &window);
        assert_eq!((after.width != before.width, after.height != before.height), (horizontal, !horizontal), "{edge:?}");
        assert_eq!(app.model.undo_action_name(), Some("窓の大きさを変える"));
        app.model.undo();
        assert_eq!(app.model.event(), &base, "{edge:?}");
    }

    let handle = PrintAreaHit::Handle(PrintAreaHandle::new(Side::Low, Side::Low));
    let mut press = pending(point(5.0, -90.0), PressTarget::PrintHandle, None);
    press.print_area_hit = Some(handle);
    press.editable_print_area = Some(area);
    let gesture = app.model.start_gesture_for(PressAction::Reshape, &press);
    assert_eq!(gesture, Gesture::PrintAreaEdit { hit: handle, area, start: point(5.0, -90.0), base: base.clone() });
    let gesture = app.model.dragged(gesture, point(10.0, -80.0));
    app.model.released(gesture);
    assert_eq!(app.course().print_area, Some(MapRect::new(10.0, -80.0, 90.0, -5.0)));
    assert_eq!(app.model.undo_action_name(), Some("印刷範囲の大きさを変える"));
    app.model.undo();
    assert_eq!(app.model.event(), &base);

    let mut unknown = pending(point(20.0, -50.0), PressTarget::WindowEdge, None);
    unknown.window = Some(MapWindowHit::new(SheetID::new("s"), SheetWindowID::new("w")));
    assert_eq!(app.model.start_gesture_for(PressAction::Reshape, &unknown), Gesture::Pan);
    let mut without_area = pending(point(5.0, -90.0), PressTarget::PrintHandle, None);
    without_area.print_area_hit = Some(handle);
    assert_eq!(app.model.start_gesture_for(PressAction::Reshape, &without_area), Gesture::Pan);
}

#[test]
fn trace_drags_start_a_trace_and_continue_only_a_kept_one() {
    let mut app = built();
    app.model.set_tool(Tool::Curve);
    let before = app.model.event().clone();
    let press = pending(point(40.0, -20.0), PressTarget::Control, Some(Selection::Control(placed(&app, 1))));
    assert_eq!(app.model.start_gesture_for(PressAction::ContinueTrace, &press), Gesture::Pan);
    assert_eq!(app.model.tracing(), None);
    assert_eq!(app.model.start_gesture_for(PressAction::Trace, &press), Gesture::Trace);
    assert_eq!(app.model.tracing().map(|draft| draft.points.clone()), Some(vec![point(40.0, -20.0)]));
    assert_eq!(app.model.event(), &before);
}

#[test]
fn a_later_stage_hit_wins_over_the_control_under_it() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    let plain = app.model.begin_press(&PressInput::new(point(40.0, -20.0), HARNESS_TOLERANCE));
    assert_eq!(plain.target, PressTarget::Control);
    let hits = CanvasHits { print_area: Some(PrintAreaHit::Inside), ..CanvasHits::default() };
    let covered = app.model.begin_press(&PressInput::new(point(40.0, -20.0), HARNESS_TOLERANCE).hits(hits));
    assert_eq!(covered.target, PressTarget::PrintFrame);
    assert_eq!(covered.picked, None);
    let tag = CanvasHits { split_tag: Some(placed(&app, 2)), ..CanvasHits::default() };
    let split = app.model.begin_press(&PressInput::new(point(40.0, -20.0), HARNESS_TOLERANCE).hits(tag));
    assert_eq!(split.target, PressTarget::SplitTag);
    assert_eq!(split.picked, Some(Selection::Control(placed(&app, 2))));
}

#[test]
fn leg_grips_and_controls_first_follow_the_swift_expressions_for_every_stage_and_tool() {
    for stage in Stage::ALL {
        for tool in every_tool() {
            let mut model = DocumentState::new(Event::new("E", 10000), Box::new(support::ids));
            model.set_tool(tool.clone());
            model.set_stage(stage);
            let expected_grips = match stage {
                Stage::Course => tool == Tool::Select || tool == Tool::Curve,
                Stage::WhiteAndSpecial => tool == Tool::Select,
                Stage::Map | Stage::Output => false,
            };
            assert_eq!(model.shows_leg_grips(), expected_grips, "{stage:?} {tool:?}");
            assert_eq!(model.controls_first(), stage == Stage::Course && tool == Tool::Curve, "{stage:?} {tool:?}");
            assert_eq!(model.keeps_card_while_bending(), stage == Stage::WhiteAndSpecial);
        }
    }
}

#[test]
fn map_per_point_is_the_tolerance_over_four() {
    assert_eq!(omstr_edit::map_press::map_per_point(2.0), 0.5);
    assert_eq!(omstr_edit::map_press::PICK_TOLERANCE_POINTS, 4.0);
    assert_eq!(omstr_edit::map_press::DRAG_THRESHOLD_POINTS, 4.0);
}

#[test]
fn a_drag_shorter_than_four_points_is_a_click() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    let before = app.controls()[1].position;
    app.model.press_down(&PressInput::new(point(40.0, -20.0), HARNESS_TOLERANCE));
    app.model.press_moved(point(40.0 + 0.6, -20.0));
    assert!(app.model.gesture().is_none());
    app.model.press_up();
    assert_eq!(app.controls()[1].position, before);
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
}

#[test]
fn moving_a_control_previews_while_dragging_and_one_undo_step_on_release() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    let undo = app.model.undo_count();
    app.model.press_down(&PressInput::new(point(40.0, -20.0), HARNESS_TOLERANCE));
    app.model.press_moved(point(43.0, -22.0));
    assert_eq!(app.controls()[1].position, point(43.0, -22.0));
    assert_eq!(app.model.undo_count(), undo);
    app.model.press_moved(point(45.0, -25.0));
    app.model.press_up();
    assert_eq!(app.controls()[1].position, point(45.0, -25.0));
    assert_eq!(app.model.undo_count(), undo + 1);
    assert_eq!(app.model.undo_action_name(), Some("移動"));
}

#[test]
fn moving_a_control_back_to_where_it_started_records_nothing() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    let undo = app.model.undo_count();
    app.drag_through(&[point(40.0, -20.0), point(45.0, -25.0), point(40.0, -20.0)], true);
    assert_eq!(app.controls()[1].position, point(40.0, -20.0));
    assert_eq!(app.model.undo_count(), undo);
}

#[test]
fn pulling_a_plus_back_to_where_it_started_still_records_the_new_bend() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(80.0, -37.5);
    let plus = app.pluses()[0].position;
    let undo = app.model.undo_count();
    app.drag_through(&[plus, point(plus.x - 5.0, plus.y - 5.0), plus], true);
    let course = app.course().id;
    let bent = bends(app.model.event(), &app.controls()[2].id, &app.controls()[3].id, &course);
    assert_eq!(bent.len(), 1);
    assert!(bent[0].distance(&plus) < 1e-6);
    assert_eq!(app.model.undo_count(), undo + 1);
    assert_eq!(app.model.undo_action_name(), Some("レッグを曲げる"));
}

#[test]
fn dragging_a_bend_moves_it_and_names_the_step() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(80.0, -37.5);
    let plus = app.pluses()[0].position;
    app.drag(plus, point(70.0, -45.0));
    app.drag(point(70.0, -45.0), point(72.0, -50.0));
    let course = app.course().id;
    let bent = bends(app.model.event(), &app.controls()[2].id, &app.controls()[3].id, &course);
    assert_eq!(bent.len(), 1);
    assert!(bent[0].distance(&point(72.0, -50.0)) < 1e-6);
    assert_eq!(app.model.undo_action_name(), Some("曲げ点を動かす"));
}

#[test]
fn duplicating_previews_the_copy_and_records_it_even_when_dropped_on_the_original() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    let undo = app.model.undo_count();
    let input = PressInput::new(point(70.0, -15.0), HARNESS_TOLERANCE).modifiers(omstr_edit::press_rules::PressModifiers::OPTION);
    app.model.press_down(&input);
    app.model.press_moved(point(75.0, -15.0));
    assert_eq!(app.controls().len(), 5);
    assert_eq!(app.controls()[3].position, point(75.0, -15.0));
    assert_eq!(app.model.undo_count(), undo);
    app.model.press_moved(point(70.0, -15.0));
    app.model.press_up();
    assert_eq!(app.codes(), vec!["S1", "31", "32", "33", "F1"]);
    assert_eq!(app.controls()[3].position, point(70.0, -15.0));
    assert_eq!(app.model.undo_count(), undo + 1);
    assert_eq!(app.model.undo_action_name(), Some("複製"));
}

#[test]
fn dragging_a_selected_legs_handle_reshapes_and_names_the_step() {
    let mut app = built();
    app.model.set_tool(Tool::Curve);
    app.drag(point(25.0, -15.0), point(25.0, -8.0));
    app.model.set_tool(Tool::Select);
    let (from, to) = (placed(&app, 0), placed(&app, 1));
    app.model.set_selection(Some(Selection::Leg { from: from.clone(), to: to.clone() }));
    let handle = app.model.view().handle(&from, &to, 0, omstr_edit::leg_handles::HandleEnd::Start).unwrap();
    let picked = app.model.pick(handle.position, HARNESS_TOLERANCE);
    assert_eq!(picked, Some(Selection::Handle { from: from.clone(), to: to.clone(), segment: 0, end: omstr_edit::leg_handles::HandleEnd::Start }));
    app.drag(handle.position, handle.position + point(0.0, 3.0));
    let moved = app.model.view().handle(&from, &to, 0, omstr_edit::leg_handles::HandleEnd::Start).unwrap();
    assert!(moved.position.distance(&(handle.position + point(0.0, 3.0))) < 1e-6);
    assert_eq!(app.model.undo_action_name(), Some("方向線を動かす"));
}

#[test]
fn releasing_each_gesture() {
    let mut app = built();
    app.model.set_tool(Tool::PrintArea);
    let outcome = app.model.released(Gesture::PrintArea { start: point(5.0, -90.0), current: point(90.0, -5.0) });
    assert_eq!(outcome, Outcome::Done);
    assert_eq!(app.course().print_area.map(|area| (area.min_x, area.max_y)), Some((5.0, -5.0)));
    let undo = app.model.undo_count();
    app.model.released(Gesture::PrintArea { start: point(5.0, -90.0), current: point(5.5, -5.0) });
    assert_eq!(app.model.undo_count(), undo);

    app.model.set_tool(Tool::MaskEdit(MaskEditOperation::AddWhite, MaskShapeKind::Circle));
    let before = app.model.event().clone();
    let outcome = app.model.released(Gesture::MaskShape { shape: MaskShapeKind::Circle, start: point(10.0, -10.0), current: point(20.0, -10.0) });
    assert_eq!(outcome, Outcome::Done);
    let edits = app.course().mask.map(|mask| mask.edits).unwrap_or_default();
    assert_eq!(edits.iter().map(|edit| (edit.operation, edit.shape.clone())).collect::<Vec<_>>(), vec![(MaskEditOperation::AddWhite, MaskShape::Circle { center: point(10.0, -10.0), radius: 10.0 })]);
    assert_eq!(app.model.selected_mask_edit(), Some(&edits[0].id));
    app.model.undo();
    assert_eq!(app.model.event(), &before);

    assert_eq!(app.model.stage(), Stage::WhiteAndSpecial);
    app.model.enter(Stage::Course);
    app.model.set_tool(Tool::Select);
    app.model.released(Gesture::Marquee { start: point(30.0, -10.0), current: point(75.0, -25.0) });
    assert_eq!(app.model.group().members(), &[Selection::Control(placed(&app, 1)), Selection::Control(placed(&app, 2))]);
    assert_eq!(app.model.released(Gesture::Pan), Outcome::Done);

    app.model.set_tool(Tool::Special(CourseSymbolID::OutOfBoundsRoute));
    app.model.released(Gesture::Vertex { current: point(1.0, -1.0), tolerance: HARNESS_TOLERANCE });
    assert_eq!(app.model.pending_points(), &[point(1.0, -1.0)]);
}

#[test]
fn a_selection_group_drag_moves_every_member() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.model.show_group(SelectionGroup::new(vec![Selection::Control(placed(&app, 1)), Selection::Control(placed(&app, 2))]));
    app.drag(point(40.0, -20.0), point(42.0, -21.0));
    assert_eq!(app.controls()[1].position, point(42.0, -21.0));
    assert_eq!(app.controls()[2].position, point(72.0, -16.0));
    assert_eq!(app.model.undo_action_name(), Some("2 個を動かす"));
}
