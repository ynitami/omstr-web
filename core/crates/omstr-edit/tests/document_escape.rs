mod support;

use omstr_edit::document_state::escape::EscapeStep;
use omstr_edit::fork_editing::ElementContainer;
use omstr_edit::insertion_anchor::{AnchorPosition, InsertionAnchor};
use omstr_edit::document_state::trace::TraceDraft;
use omstr_edit::later_stage::RegistrationSession;
use omstr_edit::trace_target::TraceStartRefusal;
use omstr_edit::map_press::{MapCard, PendingPress, PressInput};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{PressAction, PressRefusal, PressTarget, Stage};
use omstr_edit::tool::Tool;
use omstr_model::course_mask::{CourseMask, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::custom_objects::CustomObjectID;
use omstr_model::event::{ControlKind, UnderlayID};
use omstr_model::symbology::DescriptionColumn;
use omstr_model::primitives::MapPoint;
use support::{point, App, HARNESS_TOLERANCE};

fn draft(points: Vec<MapPoint>) -> TraceDraft {
    TraceDraft {
        pending: PendingPress::new(&PressInput::new(points[0], HARNESS_TOLERANCE), PressTarget::Empty),
        start: Err(TraceStartRefusal::NotInCourse),
        circle: None,
        points,
        map_per_point: 1.0,
        target: None,
        target_tag: None,
    }
}

const STEPS: [EscapeStep; 10] = [
    EscapeStep::Tracing,
    EscapeStep::KeptTrace,
    EscapeStep::Registration,
    EscapeStep::PendingPoints,
    EscapeStep::DescriptionField,
    EscapeStep::TraceCard,
    EscapeStep::CardOrSelection,
    EscapeStep::MaskSection,
    EscapeStep::InsertionTarget,
    EscapeStep::Tool,
];

fn step_index(step: EscapeStep) -> usize {
    match step {
        EscapeStep::Tracing => 0,
        EscapeStep::KeptTrace => 1,
        EscapeStep::Registration => 2,
        EscapeStep::PendingPoints => 3,
        EscapeStep::DescriptionField => 4,
        EscapeStep::TraceCard => 5,
        EscapeStep::CardOrSelection => 6,
        EscapeStep::MaskSection => 7,
        EscapeStep::InsertionTarget => 8,
        EscapeStep::Tool => 9,
        EscapeStep::Nothing => 10,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    tracing: bool,
    kept_trace: bool,
    press_note: Option<String>,
    registration: bool,
    pending_points: Vec<MapPoint>,
    description_field: Option<DescriptionColumn>,
    card: Option<MapCard>,
    selection: Option<Selection>,
    custom_object: Option<CustomObjectID>,
    mask_section: Option<MaskSectionID>,
    inserting_at_end: bool,
    tool: Tool,
}

fn snapshot(app: &App) -> Snapshot {
    let model = &app.model;
    Snapshot {
        tracing: model.tracing().is_some(),
        kept_trace: model.kept_trace().is_some(),
        press_note: model.press_note().map(str::to_string),
        registration: model.registration().is_some(),
        pending_points: model.pending_points().to_vec(),
        description_field: model.description_field(),
        card: model.card().cloned(),
        selection: model.selection().cloned(),
        custom_object: model.selected_custom_object().cloned(),
        mask_section: model.selected_mask_section().cloned(),
        inserting_at_end: model.is_inserting_at_end(),
        tool: model.tool().clone(),
    }
}

fn holding_from(step: EscapeStep) -> App {
    let from = step_index(step);
    let holds = |held: EscapeStep| step_index(held) >= from;
    let mut app = App::new();
    app.build_course();
    app.model.set_tool(Tool::Select);
    if holds(EscapeStep::Registration) {
        app.model.start_registration(RegistrationSession::new(UnderlayID::new("u")));
    } else {
        app.model.set_tool(Tool::Add(ControlKind::Control));
    }
    let placed = app.course().course_controls()[1].id.clone();
    if holds(EscapeStep::CardOrSelection) {
        app.model.open_card_on(Selection::Control(placed));
        app.model.set_selected_custom_object_for_test(Some(CustomObjectID::new("o")));
    }
    if holds(EscapeStep::TraceCard) && !holds(EscapeStep::DescriptionField) {
        app.model.set_card_for_test(Some(MapCard::Trace));
    }
    if holds(EscapeStep::InsertionTarget) {
        let course = app.course().id;
        app.model.set_insertion_target(Some(InsertionAnchor::new(ElementContainer::Course(course), AnchorPosition::Start)));
    }
    if holds(EscapeStep::MaskSection) {
        app.model.select_mask_section(Some(MaskSectionID::new("m")));
    }
    if holds(EscapeStep::DescriptionField) {
        app.model.set_description_field_for_test(Some(DescriptionColumn::D));
    }
    if holds(EscapeStep::PendingPoints) {
        app.model.set_pending_points_for_test(vec![point(5.0, -5.0)]);
    }
    if holds(EscapeStep::KeptTrace) {
        app.model.perform_click(PressAction::Nothing(PressRefusal::NeedsLeg), &PendingPress::new(&PressInput::new(point(0.0, 0.0), HARNESS_TOLERANCE), PressTarget::Empty));
        app.model.set_kept_trace_for_test(Some(draft(vec![point(1.0, -1.0), point(2.0, -2.0)])));
    }
    if holds(EscapeStep::Tracing) {
        app.model.set_tracing_for_test(Some(draft(vec![point(3.0, -3.0)])));
    }
    app
}

fn expected_after(step: EscapeStep, before: &Snapshot) -> Snapshot {
    let mut after = before.clone();
    match step {
        EscapeStep::Tracing => after.tracing = false,
        EscapeStep::KeptTrace => {
            after.kept_trace = false;
            after.press_note = None;
        }
        EscapeStep::Registration => {
            after.registration = false;
            after.tool = Tool::Select;
            after.pending_points = Vec::new();
        }
        EscapeStep::PendingPoints => after.pending_points = Vec::new(),
        EscapeStep::DescriptionField => after.description_field = None,
        EscapeStep::TraceCard => after.card = None,
        EscapeStep::CardOrSelection => {
            after.card = None;
            after.selection = None;
            after.custom_object = None;
            after.description_field = None;
        }
        EscapeStep::MaskSection => after.mask_section = None,
        EscapeStep::InsertionTarget => after.inserting_at_end = true,
        EscapeStep::Tool => {
            after.tool = Tool::Select;
            after.pending_points = Vec::new();
        }
        EscapeStep::Nothing => {}
    }
    after
}

#[test]
fn every_escape_step_is_listed() {
    let mut indices: Vec<usize> = STEPS.iter().map(|step| step_index(*step)).collect();
    indices.push(step_index(EscapeStep::Nothing));
    assert_eq!(indices, (0..=10).collect::<Vec<_>>());
}

#[test]
fn each_escape_clears_only_its_own_step_with_every_later_step_held() {
    for step in STEPS {
        let mut app = holding_from(step);
        assert_eq!(app.model.escape_step(), step);
        let before = snapshot(&app);
        assert_eq!(app.model.cancel_on_escape(), step);
        assert_eq!(snapshot(&app), expected_after(step, &before), "{step:?}");
        let next = STEPS.iter().position(|candidate| *candidate == step).unwrap() + 1;
        let expected_next = if step == EscapeStep::DescriptionField { EscapeStep::CardOrSelection } else { STEPS.get(next).copied().unwrap_or(EscapeStep::Nothing) };
        let expected_next = if step == EscapeStep::Registration { EscapeStep::DescriptionField } else { expected_next };
        assert_eq!(app.model.escape_step(), expected_next, "after {step:?}");
    }
}

#[test]
fn the_held_states_are_what_each_step_reads() {
    let app = holding_from(EscapeStep::Tracing);
    let held = snapshot(&app);
    assert!(held.tracing && held.kept_trace && held.registration);
    assert_eq!(held.press_note.as_deref(), Some("レッグを押してください"));
    assert_eq!(held.pending_points, vec![point(5.0, -5.0)]);
    assert_eq!(app.model.selected_description_field(), Some(DescriptionColumn::D));
    assert_eq!(held.card, Some(MapCard::Selection));
    assert!(held.selection.is_some() && held.custom_object.is_some() && held.mask_section.is_some());
    assert!(!held.inserting_at_end);
    assert_eq!(held.tool, Tool::Register);
}

#[test]
fn an_insertion_target_at_the_end_or_no_course_lets_escape_reach_the_tool() {
    let mut app = App::new();
    app.build_course();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.model.set_insertion_target(None);
    assert!(app.model.is_inserting_at_end());
    assert_eq!(app.model.cancel_on_escape(), EscapeStep::Tool);
    assert_eq!(app.model.tool(), &Tool::Select);

    let mut empty = support::state(omstr_model::event::Event::new("E", 10000));
    empty.set_tool(Tool::Add(ControlKind::Control));
    assert!(empty.course().is_none());
    assert_eq!(empty.escape_step(), EscapeStep::Tool);
    assert_eq!(empty.cancel_on_escape(), EscapeStep::Tool);
    assert_eq!(empty.cancel_on_escape(), EscapeStep::Nothing);
    assert_eq!(empty.tool(), &Tool::Select);
}

#[test]
fn escape_drops_unfinished_vertices_then_returns_to_selection() {
    let mut app = App::new();
    app.model.set_tool(Tool::Special(omstr_model::symbology::CourseSymbolID::OutOfBoundsArea));
    app.click(10.0, -10.0);
    app.click(20.0, -10.0);
    assert_eq!(app.model.pending_points().len(), 2);
    app.model.cancel_on_escape();
    assert!(app.model.pending_points().is_empty());
    assert_eq!(app.model.tool(), &Tool::Special(omstr_model::symbology::CourseSymbolID::OutOfBoundsArea));
    app.model.cancel_on_escape();
    assert_eq!(app.model.tool(), &Tool::Select);
}

#[test]
fn escape_closes_the_mask_section_row_at_the_step_that_clears_the_selection() {
    let mut app = App::new();
    app.build_course();
    app.model.enter(Stage::WhiteAndSpecial);
    app.model.close_card();
    let course = app.course();
    let (first, last) = (course.course_controls()[0].id.clone(), course.course_controls()[1].id.clone());
    let id = course.id.clone();
    let mut edited = app.model.event().clone();
    let target = edited.courses.iter_mut().find(|candidate| candidate.id == id).unwrap();
    target.mask = Some(CourseMask { sections: vec![MaskSection::new(MaskSectionID::new("s"), first, last, MaskStyle::Window)], ..CourseMask::default() });
    app.model.replace_without_undo(edited);
    app.model.select_mask_section(Some(MaskSectionID::new("s")));
    app.model.cancel_on_escape();
    assert_eq!(app.model.selected_mask_section(), None);
}

#[test]
fn names_the_current_mode() {
    let cases: [(Tool, &str); 5] = [
        (Tool::Select, "選ぶ"),
        (Tool::Add(ControlKind::Start), "スタートを置く"),
        (Tool::Special(omstr_model::symbology::CourseSymbolID::OutOfBoundsArea), "立入禁止区域を置く"),
        (Tool::PrintArea, "印刷範囲を動かす"),
        (Tool::Gap, "線を切る"),
    ];
    for (tool, title) in cases {
        assert_eq!(tool.mode_title(), title);
    }
    assert!(Tool::Special(omstr_model::symbology::CourseSymbolID::OutOfBoundsArea).hint().contains("Return で確定"));
}
