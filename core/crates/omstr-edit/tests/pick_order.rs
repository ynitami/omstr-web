mod support;

use omstr_edit::event_editing::{add_control, add_special_symbol};
use omstr_edit::leg_handles::{handles, move_handle, HandleEnd};
use omstr_edit::leg_plus::LegPlus;
use omstr_edit::pick_order::{MapPick, PickContext};
use omstr_edit::picking::Selection;
use omstr_model::event::ControlKind;
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::CourseSymbolID;
use omstr_edit::picking::CourseDisplay;
use support::{ids, point, Forked, LegCourseFixture};

fn context(selected: Option<Selection>, pluses: Vec<LegPlus>, trace_end: Option<MapPoint>, curve: bool) -> PickContext {
    PickContext {
        map_per_point: LegCourseFixture::MAP_PER_POINT,
        tolerance: LegCourseFixture::TOLERANCE,
        selected,
        pluses,
        trace_end,
        controls_first: curve,
    }
}

fn pick(fixture: &LegCourseFixture, at: MapPoint, context: PickContext) -> Option<MapPick> {
    fixture.view().pick_in_order(at, &context, |_| true)
}

fn leg(fixture: &LegCourseFixture, a: &omstr_model::event::ControlID, b: &omstr_model::event::ControlID) -> Selection {
    Selection::Leg { from: fixture.placed(a), to: fixture.placed(b) }
}

fn control_radius(fixture: &LegCourseFixture) -> f64 {
    fixture.view().radius_of(ControlKind::Control)
}

#[test]
fn a_handle_under_a_plus_wins() {
    let mut f = LegCourseFixture::new();
    move_handle(&mut f.event, &f.one, &f.two, &f.course_id, 0, HandleEnd::Start, point(150.0, 10.0), true, &mut ids).unwrap();
    let handle = handles(&f.event, &f.one, &f.two, &f.course_id)[0];
    let plus = LegPlus::new(0, handle.position + point(1.0, 0.0));
    let picked = pick(&f, handle.position, context(Some(leg(&f, &f.one, &f.two)), vec![plus], None, false));
    assert_eq!(
        picked,
        Some(MapPick::Picked(Selection::Handle { from: f.placed(&f.one), to: f.placed(&f.two), segment: 0, end: HandleEnd::Start }))
    );
}

#[test]
fn a_bend_under_a_plus_wins() {
    let mut f = LegCourseFixture::new();
    let (one, two) = (f.one.clone(), f.two.clone());
    f.bend(&one, &two, &[point(150.0, 20.0)]);
    let plus = LegPlus::new(0, point(151.0, 20.0));
    assert_eq!(
        pick(&f, point(150.0, 20.0), context(Some(leg(&f, &one, &two)), vec![plus], None, false)),
        Some(MapPick::Picked(Selection::Bend { from: f.placed(&one), to: f.placed(&two), index: 0 }))
    );
}

#[test]
fn a_control_circle_under_a_plus_wins_and_a_number_counts_as_the_control() {
    let f = LegCourseFixture::new();
    let edge = point(100.0 + control_radius(&f), 0.0);
    let selected = Some(leg(&f, &f.one, &f.two));
    assert_eq!(
        pick(&f, edge, context(selected.clone(), vec![LegPlus::new(0, edge)], None, false)),
        Some(MapPick::Picked(Selection::Control(f.placed(&f.one))))
    );
    let number = f.view().number_center(&f.placed(&f.one)).unwrap();
    assert_eq!(
        pick(&f, number, context(selected, vec![LegPlus::new(0, number)], None, false)),
        Some(MapPick::Picked(Selection::Number(f.placed(&f.one))))
    );
}

#[test]
fn a_plus_comes_before_the_leg_line() {
    let f = LegCourseFixture::new();
    let plus = LegPlus::new(0, point(150.0, 0.0));
    let selected = Some(leg(&f, &f.one, &f.two));
    assert_eq!(pick(&f, point(151.0, 0.0), context(selected.clone(), vec![plus], None, false)), Some(MapPick::Plus(plus)));
    assert_eq!(pick(&f, point(160.0, 0.0), context(selected.clone(), vec![plus], None, false)), Some(MapPick::Picked(selected.unwrap())));
}

#[test]
fn a_control_outside_every_course_comes_before_the_leg_line_but_after_a_plus() {
    let mut f = LegCourseFixture::new();
    let pool = add_control(&mut f.event, ControlKind::Control, point(150.0, 1.0), None, &mut ids);
    assert_eq!(pick(&f, point(150.0, 0.0), context(None, Vec::new(), None, false)), Some(MapPick::Picked(Selection::PoolControl(pool))));
    let plus = LegPlus::new(0, point(150.0, 0.0));
    assert_eq!(pick(&f, point(150.0, 0.0), context(Some(leg(&f, &f.one, &f.two)), vec![plus], None, false)), Some(MapPick::Plus(plus)));
}

#[test]
fn with_the_curve_tool_a_press_inside_the_drawn_circle_takes_the_control_before_the_last_legs_bend_on_its_rim() {
    let mut f = LegCourseFixture::new();
    let radius = control_radius(&f);
    let (start, one) = (f.start.clone(), f.one.clone());
    f.bend(&start, &one, &[point(100.0 - radius, 0.5)]);
    let bend = Selection::Bend { from: f.placed(&start), to: f.placed(&one), index: 0 };
    let selected = Some(leg(&f, &start, &one));
    let inside = point(100.0 - radius + 0.6, 0.5);
    assert_eq!(pick(&f, inside, context(selected.clone(), Vec::new(), None, true)), Some(MapPick::Picked(Selection::Control(f.placed(&one)))));
    assert_eq!(pick(&f, inside, context(selected.clone(), Vec::new(), None, false)), Some(MapPick::Picked(bend.clone())));
    let outside = point(100.0 - radius - 0.6, 0.5);
    assert_eq!(pick(&f, outside, context(selected, Vec::new(), None, true)), Some(MapPick::Picked(bend)));
}

#[test]
fn with_the_curve_tool_a_handle_inside_the_circle_gives_way_to_the_control_but_a_handle_outside_does_not() {
    let mut f = LegCourseFixture::new();
    let radius = control_radius(&f);
    move_handle(&mut f.event, &f.one, &f.two, &f.course_id, 0, HandleEnd::Start, point(100.0 + radius / 2.0, 0.5), true, &mut ids).unwrap();
    move_handle(&mut f.event, &f.one, &f.two, &f.course_id, 0, HandleEnd::End, point(170.0, 10.0), true, &mut ids).unwrap();
    let (from, to) = (f.placed(&f.one), f.placed(&f.two));
    let selected = Some(leg(&f, &f.one, &f.two));
    let inner = point(100.0 + radius / 2.0, 0.5);
    let outer = point(170.0, 10.0);
    assert_eq!(pick(&f, inner, context(selected.clone(), Vec::new(), None, true)), Some(MapPick::Picked(Selection::Control(from.clone()))));
    assert_eq!(
        pick(&f, inner, context(selected.clone(), Vec::new(), None, false)),
        Some(MapPick::Picked(Selection::Handle { from: from.clone(), to: to.clone(), segment: 0, end: HandleEnd::Start }))
    );
    assert_eq!(
        pick(&f, outer, context(selected, Vec::new(), None, true)),
        Some(MapPick::Picked(Selection::Handle { from, to, segment: 0, end: HandleEnd::End }))
    );
}

#[test]
fn a_bend_of_a_leg_that_is_not_selected_is_part_of_its_line() {
    let mut f = LegCourseFixture::new();
    let (one, two) = (f.one.clone(), f.two.clone());
    f.bend(&one, &two, &[point(150.0, 20.0)]);
    let line = MapPick::Picked(leg(&f, &one, &two));
    assert_eq!(pick(&f, point(150.0, 20.0), context(Some(leg(&f, &f.start, &one)), Vec::new(), None, false)), Some(line.clone()));
    assert_eq!(pick(&f, point(150.0, 20.0), context(None, Vec::new(), None, false)), Some(line));
}

#[test]
fn the_end_of_a_left_trace_comes_first() {
    let mut f = LegCourseFixture::new();
    let (one, two) = (f.one.clone(), f.two.clone());
    f.bend(&one, &two, &[point(150.0, 20.0)]);
    let near = 11.0 * LegCourseFixture::MAP_PER_POINT;
    let picked = pick(&f, point(150.0, 20.0), context(Some(leg(&f, &one, &two)), Vec::new(), Some(point(150.0 + near, 20.0)), true));
    assert_eq!(picked, Some(MapPick::TraceEnd));
    assert_eq!(pick(&f, point(100.0, 0.0), context(None, Vec::new(), Some(point(100.0 + near, 0.0)), true)), Some(MapPick::TraceEnd));
    let far = 13.0 * LegCourseFixture::MAP_PER_POINT;
    assert_eq!(
        pick(&f, point(100.0, 0.0), context(None, Vec::new(), Some(point(100.0 + far, 0.0)), true)),
        Some(MapPick::Picked(Selection::Control(f.placed(&one))))
    );
}

#[test]
fn a_refused_item_in_front_gives_way_to_the_accepted_one_behind_it_in_order() {
    let mut f = LegCourseFixture::new();
    let aid = add_special_symbol(&mut f.event, CourseSymbolID::FirstAidPost, vec![point(100.0, 0.0)], None, &mut ids);
    let near = add_control(&mut f.event, ControlKind::Control, point(150.0, 80.0), None, &mut ids);
    let far = add_control(&mut f.event, ControlKind::Control, point(153.0, 80.0), None, &mut ids);
    let view = f.view();
    let plain = context(None, Vec::new(), None, false);
    let curve = context(None, Vec::new(), None, true);
    for context in [&plain, &curve] {
        assert_eq!(
            view.pick_in_order(point(100.0, 0.0), context, |selection| !matches!(selection, Selection::Special(_))),
            Some(MapPick::Picked(Selection::Control(f.placed(&f.one))))
        );
        assert_eq!(
            view.pick_in_order(point(100.0, 0.0), context, |selection| !matches!(selection, Selection::Control(_))),
            Some(MapPick::Picked(Selection::Special(aid.clone())))
        );
        assert_eq!(
            view.pick_in_order(point(151.0, 80.0), context, |selection| selection != &Selection::PoolControl(near.clone())),
            Some(MapPick::Picked(Selection::PoolControl(far.clone())))
        );
    }
    assert_eq!(
        view.pick_in_order(point(100.0 + 0.5, 0.0), &curve, |selection| selection != &Selection::Control(f.placed(&f.one))),
        Some(MapPick::Picked(Selection::Special(aid)))
    );
}

#[test]
fn the_overview_of_a_forked_course_picks_nothing_in_order() {
    let forked = Forked::new();
    let at = forked.event.control(&forked.up).unwrap().position;
    let everything = context(None, Vec::new(), None, true);
    assert!(forked.view(CourseDisplay::Variation).pick_in_order(at, &everything, |_| true).is_some()
        || forked.view(CourseDisplay::Variation).pick_in_order(forked.event.control(&forked.down).unwrap().position, &everything, |_| true).is_some());
    let overview = forked.view(CourseDisplay::Overview);
    assert!(overview.shows_overview);
    assert!(overview.control_circles(0.0).is_empty());
    assert_eq!(overview.pick_in_order(at, &everything, |_| true), None);
    assert_eq!(overview.pick_in_order(forked.event.control(&forked.down).unwrap().position, &everything, |_| true), None);
}

#[test]
fn a_refused_grip_in_front_gives_way_to_the_accepted_one_behind_it() {
    let mut f = LegCourseFixture::new();
    move_handle(&mut f.event, &f.one, &f.two, &f.course_id, 0, HandleEnd::Start, point(150.0, 10.0), true, &mut ids).unwrap();
    move_handle(&mut f.event, &f.one, &f.two, &f.course_id, 0, HandleEnd::End, point(150.8, 10.0), true, &mut ids).unwrap();
    let start = Selection::Handle { from: f.placed(&f.one), to: f.placed(&f.two), segment: 0, end: HandleEnd::Start };
    let end = Selection::Handle { from: f.placed(&f.one), to: f.placed(&f.two), segment: 0, end: HandleEnd::End };
    let selected = context(Some(leg(&f, &f.one, &f.two)), Vec::new(), None, false);
    assert_eq!(f.view().pick_in_order(point(150.0, 10.0), &selected, |_| true), Some(MapPick::Picked(start.clone())));
    assert_eq!(f.view().pick_in_order(point(150.0, 10.0), &selected, |selection| selection != &start), Some(MapPick::Picked(end)));
}

#[test]
fn a_refused_bend_in_front_gives_way_to_the_accepted_bend_behind_it() {
    let mut f = LegCourseFixture::new();
    let (one, two) = (f.one.clone(), f.two.clone());
    f.bend(&one, &two, &[point(150.0, 20.0), point(150.8, 20.0)]);
    let found = bends_of(&f, &one, &two);
    let nearer = found.iter().position(|bend| bend.distance(&point(150.0, 20.0)) < 1e-6).unwrap();
    let selected = context(Some(leg(&f, &one, &two)), Vec::new(), None, false);
    let refused = Selection::Bend { from: f.placed(&one), to: f.placed(&two), index: nearer };
    assert_eq!(f.view().pick_in_order(point(150.0, 20.0), &selected, |_| true), Some(MapPick::Picked(refused.clone())));
    assert_eq!(
        f.view().pick_in_order(point(150.0, 20.0), &selected, |selection| selection != &refused),
        Some(MapPick::Picked(Selection::Bend { from: f.placed(&one), to: f.placed(&two), index: 1 - nearer }))
    );
}

fn bends_of(f: &LegCourseFixture, a: &omstr_model::event::ControlID, b: &omstr_model::event::ControlID) -> Vec<MapPoint> {
    omstr_edit::leg_editing::bends(&f.event, a, b, &f.course_id)
}
