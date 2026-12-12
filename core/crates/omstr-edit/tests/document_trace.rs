mod support;

use omstr_edit::document_state::trace::TRACE_NEEDS_NEXT_CIRCLE;
use omstr_edit::document_state::DocumentState;
use omstr_edit::leg_editing::{add_gap, bends};
use omstr_edit::leg_trace::{ControlCircle, TraceTolerance};
use omstr_edit::map_menu::MapMenuEntry;
use omstr_edit::map_press::{map_per_point, MapCard};
use omstr_edit::picking::{CourseDisplay, Selection};
use omstr_edit::press_rules::{PressModifiers, PressRefusal, SectionCardButton, Stage};
use omstr_edit::tool::Tool;
use omstr_edit::trace_record::{RecordedAt, TraceRecord};
use omstr_edit::trace_target::{CourseLeg, TraceStartRefusal};
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event, Leg};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use omstr_model::primitives::MapPoint;
use omstr_model::relay::RelayLeg;
use omstr_path::SegmentedPath;
use support::{ids, point, print_area, App, HARNESS_TOLERANCE};

fn build_course(app: &mut App) {
    app.model.set_tool(Tool::Add(ControlKind::Start));
    app.click(10.0, -10.0);
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    app.click(70.0, -20.0);
    app.model.set_tool(Tool::Add(ControlKind::Finish));
    app.click(90.0, -60.0);
    assert_eq!(app.course().course_controls().len(), 4);
}

fn built() -> App {
    let mut app = App::new();
    app.model.enter(Stage::Course);
    build_course(&mut app);
    app
}

fn built_with_a_second_course() -> (App, CourseID) {
    let mut app = App::new();
    let first = app.model.course_id().unwrap().clone();
    app.model.add_course();
    let second = app.model.course_id().unwrap().clone();
    app.model.set_course_id(Some(first));
    app.model.enter(Stage::Course);
    build_course(&mut app);
    (app, second)
}

fn placed(app: &App, index: usize) -> CourseControlID {
    app.course().course_controls()[index].id.clone()
}

fn leg_selection(app: &App) -> Selection {
    Selection::Leg { from: placed(app, 1), to: placed(app, 2) }
}

fn course_leg(app: &App) -> CourseLeg {
    CourseLeg::new(placed(app, 1), placed(app, 2))
}

fn controls(app: &App) -> (ControlID, ControlID) {
    let course = app.course();
    let placed = course.course_controls();
    (placed[1].control_id.clone(), placed[2].control_id.clone())
}

fn course_id(app: &App) -> CourseID {
    app.model.course_id().unwrap().clone()
}

fn leg_bends(app: &App) -> Vec<MapPoint> {
    let (a, b) = controls(app);
    bends(app.model.event(), &a, &b, &course_id(app))
}

fn the_leg(app: &App, a: &ControlID, b: &ControlID) -> Option<Leg> {
    app.model.event().leg(a, b, &course_id(app)).cloned()
}

fn leg_31_32(app: &App) -> Leg {
    let (a, b) = controls(app);
    the_leg(app, &a, &b).unwrap()
}

fn leg_path(app: &App) -> SegmentedPath {
    let (a, b) = controls(app);
    app.model.event().leg_path(&a, &b, &course_id(app)).unwrap()
}

fn halfway(path: &SegmentedPath) -> MapPoint {
    path.point_at_distance(path.length() / 2.0).into()
}

fn arc(start: MapPoint, end: MapPoint, bulge: f64) -> Vec<MapPoint> {
    let steps = 60;
    (0..=steps)
        .map(|step| {
            let t = step as f64 / steps as f64;
            let normal = point(-(end.y - start.y), end.x - start.x);
            let length = (normal.x * normal.x + normal.y * normal.y).sqrt();
            let lift = bulge * (std::f64::consts::PI * t).sin() / length;
            point(start.x + (end.x - start.x) * t + normal.x * lift, start.y + (end.y - start.y) * t + normal.y * lift)
        })
        .collect()
}

fn wiggle(start: MapPoint, end: MapPoint, waves: f64, amplitude: f64) -> Vec<MapPoint> {
    let steps = 90;
    let length = start.distance(&end);
    let normal = point(-(end.y - start.y) / length, (end.x - start.x) / length);
    (0..=steps)
        .map(|step| {
            let t = step as f64 / steps as f64;
            let lift = amplitude * (waves * std::f64::consts::PI * t).sin();
            point(start.x + (end.x - start.x) * t + normal.x * lift, start.y + (end.y - start.y) * t + normal.y * lift)
        })
        .collect()
}

fn trace_leg_31_to_32(app: &mut App) {
    app.model.set_tool(Tool::Curve);
    app.drag_through(&arc(point(40.0, -20.0), point(70.0, -20.0), -8.0), true);
}

fn trace_leg_32_to_finish(app: &mut App) {
    app.drag_through(&arc(point(70.0, -20.0), point(90.0, -60.0), 6.0), true);
}

fn keep_half_a_trace(app: &mut App) -> Vec<MapPoint> {
    app.model.set_tool(Tool::Curve);
    let half = arc(point(40.0, -20.0), point(55.0, -40.0), 3.0);
    app.drag_through(&half, true);
    half
}

fn escape(app: &mut App) {
    app.model.cancel_on_escape();
}

fn legs_of_every_course(event: &Event) -> Vec<Vec<Leg>> {
    event.courses.iter().map(|course| course.legs.clone()).collect()
}

fn add_one_gap_to_leg_31_32(app: &mut App) {
    let (a, b) = controls(app);
    let course = course_id(app);
    let mut edited = app.model.event().clone();
    let mut random_bytes = ids;
    add_gap(&mut edited, &a, &b, &course, 15.0, 1.5, &mut random_bytes).unwrap();
    app.model.replace_without_undo(edited);
    assert_eq!(leg_31_32(app).gaps.len(), 1);
}

fn wiggle_leg_31_to_32(app: &mut App) {
    app.model.set_tool(Tool::Curve);
    app.drag_through(&wiggle(point(40.0, -20.0), point(70.0, -20.0), 3.0, 2.0), true);
}

fn segment_ends_in_hundredths(leg: &Leg) -> Vec<Option<(i64, i64)>> {
    leg.shape.iter().map(|segment| segment.bend.map(|bend| ((bend.x * 100.0).round() as i64, (bend.y * 100.0).round() as i64))).collect()
}

#[test]
fn a_plus_sits_on_every_segment_of_the_selected_leg_and_stays_while_a_bend_is_selected() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(55.0, -20.0);
    app.drag(point(55.0, -20.0), point(55.0, -30.0));
    assert_eq!(leg_bends(&app).len(), 1);
    assert_eq!(app.model.selection(), Some(&leg_selection(&app)));
    assert_eq!(app.pluses().len(), 2);
    app.click(55.0, -30.0);
    assert_eq!(app.model.selection(), Some(&Selection::Bend { from: placed(&app, 1), to: placed(&app, 2), index: 0 }));
    assert_eq!(app.pluses().len(), 2);
    app.model.set_tool(Tool::Curve);
    assert_eq!(app.pluses().len(), 2);
    for tool in [Tool::Gap, Tool::MarkedRoute] {
        app.model.set_tool(tool.clone());
        app.model.set_selection(Some(leg_selection(&app)));
        assert_eq!(app.pluses(), vec![], "{tool:?}");
        assert_eq!(app.model.drawn_bends(), Vec::<MapPoint>::new(), "{tool:?}");
    }
}

#[test]
fn clicking_a_plus_inserts_a_bend_without_changing_the_shape_and_a_double_click_does_not_turn_it_smooth() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(55.0, -20.0);
    let plus = app.pluses()[0].position;
    assert!(plus.distance(&point(55.0, -20.0)) < 0.05);
    let before = leg_path(&app);
    app.click_at(plus);
    let placed_bends = leg_bends(&app);
    assert_eq!(placed_bends.len(), 1);
    assert!(placed_bends[0].distance(&plus) < 0.05);
    assert!((leg_path(&app).length() - before.length()).abs() < 0.01);
    assert_eq!(app.model.selection(), Some(&Selection::Bend { from: placed(&app, 1), to: placed(&app, 2), index: 0 }));
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.undo_action_name(), Some("曲げ点を足す"));
    let (a, b) = controls(&app);
    let course = course_id(&app);
    app.click_with(app.input(plus).clicks(2));
    assert!(!omstr_edit::leg_handles::is_smooth_bend(app.model.event(), &a, &b, &course, 0));
    app.click_at(plus);
    app.click_with(app.input(plus).clicks(2));
    assert!(omstr_edit::leg_handles::is_smooth_bend(app.model.event(), &a, &b, &course, 0));
}

#[test]
fn dragging_a_plus_adds_a_bend_with_the_select_and_the_curve_tools() {
    let mut app = built();
    for tool in [Tool::Select, Tool::Curve] {
        app.model.set_tool(tool.clone());
        app.model.set_selection(None);
        app.click(55.0, -20.0);
        assert_eq!(app.model.selection(), Some(&leg_selection(&app)), "{tool:?}");
        let plus = app.pluses()[0].position;
        let to = point(plus.x, plus.y - 8.0);
        app.drag(plus, to);
        let placed_bends = leg_bends(&app);
        assert_eq!(placed_bends.len(), 1, "{tool:?}");
        assert!(placed_bends[0].distance(&to) < 0.05, "{tool:?}");
        assert_eq!(app.model.undo_action_name(), Some("レッグを曲げる"), "{tool:?}");
        app.model.undo();
        assert_eq!(leg_bends(&app), vec![], "{tool:?}");
    }
}

#[test]
fn bends_of_an_unselected_leg_are_hidden_and_a_click_there_selects_the_leg() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(55.0, -20.0);
    app.drag(point(55.0, -20.0), point(55.0, -30.0));
    assert_eq!(leg_bends(&app).len(), 1);
    escape(&mut app);
    app.model.set_selection(None);
    assert_eq!(app.model.drawn_bends(), vec![]);
    assert_eq!(app.pluses(), vec![]);
    app.click(55.0, -30.0);
    assert_eq!(app.model.selection(), Some(&leg_selection(&app)));
    assert_eq!(app.model.drawn_bends().len(), 1);
}

#[test]
fn a_zoomed_out_leg_still_shows_a_plus() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(55.0, -20.0);
    let zoomed_out = map_per_point(HARNESS_TOLERANCE * 6.0 / 0.6);
    assert_eq!(app.model.leg_pluses(zoomed_out).len(), 1);
}

#[test]
fn the_curve_tool_bends_a_leg_with_bends_where_it_is_grabbed() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(55.0, -20.0);
    app.drag(point(55.0, -20.0), point(55.0, -30.0));
    assert_eq!(leg_bends(&app).len(), 1);
    app.model.set_tool(Tool::Curve);
    app.drag(point(62.5, -25.0), point(66.0, -32.0));
    let placed_bends = leg_bends(&app);
    assert_eq!(placed_bends.len(), 2);
    assert!(placed_bends.iter().any(|bend| bend.distance(&point(66.0, -32.0)) < 0.05));
    assert!(placed_bends.iter().any(|bend| bend.distance(&point(55.0, -30.0)) < 0.05));
    assert_eq!(app.model.undo_action_name(), Some("レッグを曲げる"));
}

#[test]
fn option_dragging_a_control_with_the_curve_tool_duplicates_it() {
    let mut app = built();
    let count = app.model.event().controls.len();
    app.model.set_tool(Tool::Curve);
    app.drag_with(app.input(point(40.0, -20.0)).modifiers(PressModifiers::OPTION), point(40.0, -40.0));
    assert_eq!(app.model.event().controls.len(), count + 1);
    assert_eq!(app.model.event().control(&controls(&app).0).unwrap().position, point(40.0, -20.0));
}

#[test]
fn tracing_to_the_next_circle_replaces_the_leg_and_the_card_changes_how_closely_it_follows() {
    let mut app = built();
    let original = app.model.event().clone();
    trace_leg_31_to_32(&mut app);
    assert_eq!(app.model.selection(), Some(&leg_selection(&app)));
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    assert_eq!(app.model.undo_action_name(), Some("レッグをなぞる"));
    let traced = app.model.traced().unwrap().clone();
    assert_eq!(traced.tolerance, TraceTolerance::Normal);
    assert_eq!(leg_bends(&app).len(), traced.fits[TraceTolerance::Normal].bends.len());
    assert!(halfway(&leg_path(&app)).y < -26.0);
    assert_eq!(app.model.trace_heading(), "レッグ 1 → 2 をなぞった形にしました");

    for tolerance in TraceTolerance::ALL_CASES {
        app.model.choose_trace_tolerance(tolerance);
        assert_eq!(leg_bends(&app).len(), traced.fits[tolerance].bends.len(), "{}", tolerance.title());
        assert_eq!(app.model.trace_tolerance_title(tolerance), format!("{}・{} 点", tolerance.title(), traced.fits[tolerance].bends.len()));
    }
    assert_eq!(app.model.undo_action_name(), Some("レッグをなぞる"));
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    app.drag(point(20.0, -50.0), point(25.0, -45.0));
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    app.model.undo();
    assert_eq!(legs_of_every_course(app.model.event()), legs_of_every_course(&original));
    assert_ne!(app.model.card(), Some(&MapCard::Trace));
}

#[test]
fn the_chosen_tolerance_is_used_for_the_next_trace() {
    let mut app = built();
    trace_leg_31_to_32(&mut app);
    app.model.choose_trace_tolerance(TraceTolerance::Exact);
    trace_leg_32_to_finish(&mut app);
    assert_eq!(app.model.traced().map(|traced| traced.tolerance), Some(TraceTolerance::Exact));
}

#[test]
fn a_small_drag_inside_the_circle_opens_the_controls_card() {
    let mut app = built();
    app.model.set_tool(Tool::Curve);
    app.drag(point(40.0, -20.0), point(41.0, -20.5));
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
    assert_eq!(app.model.selection(), Some(&Selection::Control(placed(&app, 1))));
    assert_eq!(app.model.event().control(&controls(&app).0).unwrap().position, point(40.0, -20.0));
}

#[test]
fn tracing_the_next_leg_keeps_the_one_traced_before() {
    let mut app = built();
    trace_leg_31_to_32(&mut app);
    let first = leg_31_32(&app).shape;
    assert!(!first.is_empty());
    trace_leg_32_to_finish(&mut app);
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    assert_eq!(leg_31_32(&app).shape, first);
    let (_, two) = controls(&app);
    let finish = app.course().course_controls().last().unwrap().control_id.clone();
    assert!(!the_leg(&app, &two, &finish).unwrap().shape.is_empty());
}

#[test]
fn an_empty_click_with_the_curve_tool_closes_the_trace_card_and_then_asks_for_a_leg() {
    let mut app = built();
    trace_leg_31_to_32(&mut app);
    app.click(20.0, -50.0);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.selection(), None);
    app.click(20.0, -50.0);
    assert_eq!(app.model.press_note(), Some(PressRefusal::NeedsLegOrTrace.reason()));
}

#[test]
fn escape_stops_a_trace_without_changes_and_then_closes_only_the_card() {
    let mut app = built();
    let original = app.model.event().clone();
    app.model.set_tool(Tool::Curve);
    let points = arc(point(40.0, -20.0), point(70.0, -20.0), -8.0);
    app.drag_through(&points, false);
    assert!(app.model.tracing().is_some());
    escape(&mut app);
    assert!(app.model.tracing().is_none());
    app.model.press_up();
    assert_eq!(app.model.event(), &original);

    app.drag_through(&points, true);
    let traced = leg_bends(&app);
    escape(&mut app);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.selection(), Some(&leg_selection(&app)));
    assert_eq!(leg_bends(&app), traced);
}

#[test]
fn releasing_in_another_circle_or_starting_at_the_finish_leaves_the_course_as_it_was() {
    let mut app = built();
    let original = app.model.event().clone();
    app.model.set_tool(Tool::Curve);
    app.drag_through(&arc(point(40.0, -20.0), point(10.0, -10.0), 4.0), true);
    assert_eq!(app.model.event(), &original);
    assert_eq!(app.model.kept_trace(), None);
    assert_eq!(app.model.press_note(), Some(TRACE_NEEDS_NEXT_CIRCLE));
    app.drag(point(90.0, -60.0), point(80.0, -40.0));
    assert_eq!(app.model.event(), &original);
    assert_eq!(app.model.press_note(), Some(TraceStartRefusal::NoNextLeg.reason()));
}

#[test]
fn the_card_says_when_other_courses_share_the_traced_leg() {
    let mut app = built();
    let first = course_id(&app);
    app.model.add_course();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    app.click(70.0, -20.0);
    app.model.set_course_id(Some(first));
    trace_leg_31_to_32(&mut app);
    assert_eq!(app.model.traced().map(|traced| traced.replacement.other_courses), Some(1));
    assert_eq!(app.model.trace_notices().map(|notices| notices.line), Some("ほかに 1 コースで使用".to_string()));
}

#[test]
fn releasing_far_away_keeps_the_trace_and_dragging_from_its_end_continues_it() {
    let mut app = built();
    let original = app.model.event().clone();
    let half = keep_half_a_trace(&mut app);
    assert_eq!(app.model.event(), &original);
    assert!(app.model.kept_trace().map_or(0, |kept| kept.points.len()) >= half.len() - 2);
    assert_eq!(app.model.press_note(), Some(PressRefusal::DragToContinueTrace.reason()));

    assert!(app.model.kept_trace().is_some());
    app.click(55.5, -40.0);
    assert!(app.model.kept_trace().is_some());
    assert_eq!(app.model.press_note(), Some(PressRefusal::DragToContinueTrace.reason()));

    let rest: Vec<MapPoint> = (0..=20).map(|step| point(55.5 + 14.5 * step as f64 / 20.0, -40.0 + 20.0 * step as f64 / 20.0)).collect();
    app.drag_through(&rest, true);
    assert_eq!(app.model.kept_trace(), None);
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    assert_eq!(app.model.undo_action_name(), Some("レッグをなぞる"));
    let traced = app.model.traced().unwrap();
    assert!(traced.trace.points.len() > half.len() + rest.len() - 2);
    assert!(halfway(&leg_path(&app)).y < -28.0);
}

#[test]
fn a_kept_trace_is_dropped_by_presses_elsewhere_escape_tool_changes_and_undo() {
    let mut app = built();
    keep_half_a_trace(&mut app);
    app.click(20.0, -50.0);
    assert_eq!(app.model.kept_trace(), None);
    assert_eq!(app.model.press_note(), Some(PressRefusal::NeedsLegOrTrace.reason()));

    keep_half_a_trace(&mut app);
    escape(&mut app);
    assert_eq!(app.model.kept_trace(), None);
    assert_eq!(app.model.tool(), &Tool::Curve);

    keep_half_a_trace(&mut app);
    app.model.set_tool(Tool::Select);
    assert_eq!(app.model.kept_trace(), None);

    trace_leg_31_to_32(&mut app);
    keep_half_a_trace(&mut app);
    assert!(app.model.kept_trace().is_some());
    app.model.undo();
    assert_eq!(app.model.kept_trace(), None);
}

#[test]
fn moved_gaps_stay_marked_until_the_leg_is_selected_again() {
    let mut app = built();
    app.model.set_tool(Tool::Gap);
    app.click(55.0, -20.0);
    assert_eq!(leg_31_32(&app).gaps.len(), 1);
    trace_leg_31_to_32(&mut app);
    assert_eq!(app.model.traced().map(|traced| traced.replacement.gaps_before), Some(1));
    assert_eq!(app.model.moved_gap_legs(), &[course_leg(&app)]);
    assert_eq!(leg_31_32(&app).gaps.len(), 1);
    trace_leg_32_to_finish(&mut app);
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    assert_eq!(app.model.moved_gap_legs(), &[course_leg(&app)]);
    assert_eq!(leg_31_32(&app).gaps.len(), 1);
    let path = leg_path(&app);
    app.model.set_tool(Tool::Select);
    app.click_at(path.point_at_distance(path.length() * 0.3).into());
    assert_eq!(app.model.selection(), Some(&leg_selection(&app)));
    assert_eq!(app.model.moved_gap_legs(), &[] as &[CourseLeg]);
}

fn forked_relay_event_with_print_area() -> Event {
    let mut event = Event::new("Relay", 10000);
    let kinds = [("S1", ControlKind::Start), ("31", ControlKind::Control), ("32", ControlKind::Control), ("33", ControlKind::Control), ("F1", ControlKind::Finish)];
    event.controls = kinds
        .iter()
        .enumerate()
        .map(|(index, (code, kind))| Control::new(ControlID::new(*code), *code, *kind, point(20.0 * index as f64, -10.0 * (index % 2) as f64)))
        .collect();
    let placed = |id: &str, tag: &str| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}-{tag}")), ControlID::new(id)));
    event
        .set_fork(Fork {
            id: ForkID::new("fork"),
            branches: vec![
                Branch { id: BranchID::new("left"), elements: vec![placed("31", "left")] },
                Branch { id: BranchID::new("right"), elements: vec![placed("32", "right")] },
            ],
        })
        .unwrap();
    let mut course = Course::new(CourseID::new("R"), "R", 10000);
    course.kind = CourseKind::RelayLeg;
    course.elements = vec![placed("S1", "start"), CourseElement::Fork(ForkID::new("fork")), placed("33", "after"), placed("F1", "finish")];
    let relay = CompetitionClassID::new("relay");
    event.classes = vec![CompetitionClass {
        id: relay.clone(),
        name: "Relay".to_string(),
        course_id: None,
        relay_legs: Some(vec![RelayLeg { course_id: Some(course.id.clone()) }, RelayLeg { course_id: Some(course.id.clone()) }]),
    }];
    event.courses = vec![course];
    let mut random_bytes = ids;
    event.add_teams(2, &relay, 1, &mut random_bytes);
    event.assign_relay(&relay).unwrap();
    event.courses[0].print_area = Some(print_area());
    event
}

#[test]
fn dragging_from_a_control_in_the_fork_overview_with_the_curve_tool_says_to_pick_a_variation() {
    let mut app = App::with(forked_relay_event_with_print_area());
    app.model.set_course_display(CourseDisplay::Overview);
    app.model.enter(Stage::Course);
    app.model.set_tool(Tool::Curve);
    let before = app.model.event().clone();
    app.drag(point(20.0, -10.0), point(30.0, -16.0));
    assert_eq!(app.model.event(), &before);
    assert_eq!(app.model.press_note(), Some(TraceStartRefusal::Overview.reason()));
}

#[test]
fn add_bend_here_on_a_zoomed_out_leg_keeps_its_shape() {
    let mut app = built();
    app.model.set_tool(Tool::Select);
    app.click(55.0, -20.0);
    app.drag(point(55.0, -20.0), point(55.0, -30.0));
    assert_eq!(leg_bends(&app).len(), 1);
    let path = leg_path(&app);
    let on_path: MapPoint = path.point_at_distance(path.length() * 0.2).into();
    let selection = leg_selection(&app);
    let menu = app.model.map_menu(&selection, &app.model.selected_members(), Some(on_path));
    let item = menu.iter().flat_map(MapMenuEntry::items).find(|item| item.title == "ここに曲げ点を足す").unwrap().clone();
    app.model.run_menu(item.command, &selection);
    assert_eq!(leg_bends(&app).len(), 2);
    assert_eq!(app.model.undo_action_name(), Some("曲げ点を足す"));
    let after = leg_path(&app);
    for step in 0..=20 {
        assert!(after.nearest(path.point_at_distance(path.length() * step as f64 / 20.0)).distance <= 0.01);
    }
}

#[test]
fn pouring_a_record_into_a_leg_moves_it_to_the_legs_start_and_chooses_the_tolerance() {
    let mut app = built();
    let points: Vec<MapPoint> = (0..=90)
        .map(|step| {
            let t = step as f64 / 90.0;
            point(200.0 + 30.0 * t, 100.0 + 10.0 * (2.0 * std::f64::consts::PI * t).sin())
        })
        .collect();
    let record = TraceRecord::new(
        points,
        1.0 / 6.0,
        212.0,
        RecordedAt::from_seconds_since_1970(0.0),
        ControlCircle::new(point(200.0, 100.0), 3.0),
        ControlCircle::new(point(230.0, 100.0), 3.0),
    );
    let leg = course_leg(&app);
    assert!(app.model.pour_trace(&record, &leg, Some(TraceTolerance::Exact)));
    assert_eq!(app.model.card(), Some(&MapCard::Trace));
    assert_eq!(app.model.selection(), Some(&leg_selection(&app)));
    let traced = app.model.traced().unwrap();
    assert_eq!(traced.tolerance, TraceTolerance::Exact);
    assert_eq!(traced.trace.points.first(), Some(&point(40.0, -20.0)));
    assert_eq!(traced.trace.end.center, point(70.0, -20.0));
    assert!(!leg_bends(&app).is_empty());
}

#[test]
fn showing_a_leg_in_the_white_stage_opens_the_section_card() {
    let mut app = built();
    app.model.enter(Stage::WhiteAndSpecial);
    let leg = course_leg(&app);
    app.model.show_leg(&leg);
    assert_eq!(app.model.selection(), Some(&leg_selection(&app)));
    assert_eq!(app.model.card(), Some(&MapCard::Section { from: leg.from.clone(), to: leg.to.clone(), button: SectionCardButton::AddSection }));
}

#[test]
fn a_new_state_traces_with_the_normal_tolerance_until_another_is_chosen_on_the_trace_card() {
    let fresh = DocumentState::new(Event::new("E", 10000), Box::new(ids));
    assert_eq!(fresh.trace_tolerance(), TraceTolerance::Normal);

    let mut app = built();
    assert_eq!(app.model.trace_tolerance(), TraceTolerance::Normal);
    wiggle_leg_31_to_32(&mut app);
    let traced = app.model.traced().unwrap().clone();
    assert_eq!(leg_31_32(&app).shape, traced.fits[TraceTolerance::Normal].shape);
    app.model.choose_trace_tolerance(TraceTolerance::Exact);
    assert_eq!(app.model.trace_tolerance(), TraceTolerance::Exact);
    app.drag_through(&wiggle(point(70.0, -20.0), point(90.0, -60.0), 3.0, 2.0), true);
    let next = app.model.traced().unwrap().clone();
    let (_, two) = controls(&app);
    let finish = app.course().course_controls().last().unwrap().control_id.clone();
    assert_eq!(next.tolerance, TraceTolerance::Exact);
    assert_eq!(the_leg(&app, &two, &finish).unwrap().shape, next.fits[TraceTolerance::Exact].shape);
    assert_ne!(next.fits[TraceTolerance::Exact].shape, next.fits[TraceTolerance::Normal].shape);
}

#[test]
fn choosing_a_tolerance_off_the_trace_card_changes_nothing() {
    let mut app = built();
    app.model.choose_trace_tolerance(TraceTolerance::Exact);
    assert_eq!(app.model.trace_tolerance(), TraceTolerance::Normal);
}

#[test]
fn changing_the_shown_course_drops_the_kept_trace_and_the_moved_gap_marks() {
    let (mut app, second) = built_with_a_second_course();
    add_one_gap_to_leg_31_32(&mut app);
    trace_leg_31_to_32(&mut app);
    keep_half_a_trace(&mut app);
    assert_eq!(app.model.moved_gap_legs(), &[course_leg(&app)]);
    assert!(app.model.kept_trace().is_some());
    app.model.set_course_id(Some(second));
    assert_eq!(app.model.kept_trace(), None);
    assert_eq!(app.model.moved_gap_legs(), &[] as &[CourseLeg]);
}

#[test]
fn changing_the_stage_drops_the_moved_gap_marks() {
    let mut app = built();
    add_one_gap_to_leg_31_32(&mut app);
    trace_leg_31_to_32(&mut app);
    assert_eq!(app.model.moved_gap_legs(), &[course_leg(&app)]);
    app.model.enter(Stage::WhiteAndSpecial);
    assert_eq!(app.model.moved_gap_legs(), &[] as &[CourseLeg]);
}

#[test]
fn selecting_a_leg_again_drops_only_its_moved_gap_mark() {
    let mut app = built();
    add_one_gap_to_leg_31_32(&mut app);
    trace_leg_31_to_32(&mut app);
    let leg = course_leg(&app);
    assert_eq!(app.model.moved_gap_legs(), std::slice::from_ref(&leg));
    app.model.set_selection(Some(leg_selection(&app)));
    assert_eq!(app.model.moved_gap_legs(), std::slice::from_ref(&leg));
    app.model.set_selection(None);
    assert_eq!(app.model.moved_gap_legs(), std::slice::from_ref(&leg));
    app.model.set_selection(Some(Selection::Leg { from: placed(&app, 2), to: placed(&app, 3) }));
    assert_eq!(app.model.moved_gap_legs(), std::slice::from_ref(&leg));
    app.model.set_selection(Some(leg_selection(&app)));
    assert_eq!(app.model.moved_gap_legs(), &[] as &[CourseLeg]);
}

#[test]
fn a_card_other_than_the_trace_card_drops_the_traced_leg() {
    let mut app = built();
    trace_leg_31_to_32(&mut app);
    assert!(app.model.traced().is_some());
    app.model.set_card_for_test(Some(MapCard::Trace));
    assert!(app.model.traced().is_some());
    app.model.set_card_for_test(Some(MapCard::Selection));
    assert_eq!(app.model.traced(), None);
}

#[test]
fn a_trace_is_one_undo_step_that_choosing_a_tolerance_reshapes_in_place() {
    let mut app = built();
    let before = app.model.event().clone();
    let undo_steps = app.model.undo_count();
    let (a, b) = controls(&app);
    assert_eq!(the_leg(&app, &a, &b).map_or(0, |leg| leg.shape.len()), 0);
    wiggle_leg_31_to_32(&mut app);
    assert_eq!(app.model.undo_count(), undo_steps + 1);
    assert_eq!(app.model.undo_action_name(), Some("レッグをなぞる"));
    assert_ne!(app.model.event(), &before);
    let normal = leg_31_32(&app);
    assert_eq!(normal.shape.len(), 4);
    assert_eq!(segment_ends_in_hundredths(&normal), vec![Some((4398, -1812)), Some((5000, -2000)), Some((6413, -1810)), None]);
    let path = leg_path(&app);
    assert_eq!((MapPoint::from(path.start), MapPoint::from(path.point_at_distance(path.length()))), (point(40.0, -20.0), point(70.0, -20.0)));

    app.model.choose_trace_tolerance(TraceTolerance::Exact);
    assert_eq!(app.model.undo_count(), undo_steps + 1);
    assert_eq!(app.model.undo_action_name(), Some("レッグをなぞる"));
    let exact = leg_31_32(&app);
    assert_eq!(exact.shape.len(), 5);
    assert_eq!(
        segment_ends_in_hundredths(&exact),
        vec![Some((4398, -1812)), Some((5000, -2000)), Some((5504, -2197)), Some((6413, -1810)), None]
    );

    app.model.undo();
    assert_eq!(app.model.event(), &before);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.traced(), None);
    assert_eq!(app.model.kept_trace(), None);

    app.model.redo();
    assert_eq!(leg_31_32(&app), exact);
    assert_eq!(app.model.undo_action_name(), Some("レッグをなぞる"));
}

#[test]
fn the_trace_card_texts_match_the_swift_wording() {
    let (mut app, second) = built_with_a_second_course();
    let first = course_id(&app);
    assert_eq!(app.model.trace_target_tag(&course_leg(&app)), "1 → 2 をなぞります");
    assert_eq!(app.model.trace_tolerance_title(TraceTolerance::Normal), "ふつう");
    app.model.set_course_id(Some(second));
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    app.click(70.0, -20.0);
    app.model.set_course_id(Some(first));
    add_one_gap_to_leg_31_32(&mut app);
    assert_eq!(app.model.other_courses_using(&course_leg(&app)), 1);
    assert_eq!(app.model.trace_target_tag(&course_leg(&app)), "1 → 2 をなぞります（ほかに 1 コースでも使用）");

    app.model.set_tool(Tool::Curve);
    app.drag_through(&wiggle(point(40.0, -20.0), point(70.0, -20.0), 3.0, 2.0), false);
    assert_eq!(app.model.tracing().and_then(|draft| draft.target_tag.as_deref()), Some("1 → 2 をなぞります（ほかに 1 コースでも使用）"));
    app.model.press_up();
    assert_eq!(app.model.trace_heading(), "レッグ 1 → 2 をなぞった形にしました");
    assert_eq!(
        TraceTolerance::ALL_CASES.map(|tolerance| app.model.trace_tolerance_title(tolerance)),
        ["おおまか・2 点", "ふつう・3 点", "ぴったり・4 点"].map(String::from)
    );
    assert_eq!(app.model.trace_summary(), "曲げ点 3・ずれ 最大 0.5 mm（印刷で）");
    let notices = app.model.trace_notices().unwrap();
    assert_eq!(notices.line, "切れ目 1 つを移しました・ほかに 1 コースで使用");
    assert_eq!(notices.detail, "切れ目 1 つを新しい道に移しました。位置を確かめてください\nほかに 1 コースでも使っているレッグです");
}

#[test]
fn the_trace_refusals_match_the_swift_wording() {
    assert_eq!(TRACE_NEEDS_NEXT_CIRCLE, "次のコントロールの円まで引いてください");
    let mut app = built();
    keep_half_a_trace(&mut app);
    assert_eq!(app.model.press_note(), Some("続けて引くか、Esc でやめます（コントロールを動かすときは「選ぶ」で引きます）"));
    escape(&mut app);
    app.drag_through(&arc(point(40.0, -20.0), point(10.0, -10.0), 4.0), true);
    assert_eq!(app.model.press_note(), Some("次のコントロールの円まで引いてください"));
}
