mod support;

use omstr_edit::event_editing::{add_control, insert_into, move_control};
use omstr_edit::fork_editing::{insert_at, insert_fork, ElementContainer, ElementLocation};
use omstr_edit::leg_trace::ControlCircle;
use omstr_edit::picking::{CourseDisplay, CourseView, Selection};
use omstr_edit::trace_target::{CourseLeg, TraceRelease, TraceStart, TraceStartRefusal};
use omstr_model::event::{ControlID, ControlKind};
use omstr_model::primitives::MapPoint;
use support::{ids, LegCourseFixture};

fn start(fixture: &LegCourseFixture, control: &ControlID, view: &CourseView) -> TraceStart {
    view.trace_start(&Selection::Control(fixture.placed(control))).unwrap()
}

fn release(fixture: &LegCourseFixture, control: &ControlID, point: MapPoint) -> TraceRelease {
    let view = fixture.view();
    release_in(fixture, control, point, &view)
}

fn release_in(fixture: &LegCourseFixture, control: &ControlID, point: MapPoint, view: &CourseView) -> TraceRelease {
    view.trace_release(&start(fixture, control, view), point, 0.0)
}

fn leg(fixture: &LegCourseFixture, a: &ControlID, b: &ControlID) -> CourseLeg {
    CourseLeg::new(fixture.placed(a), fixture.placed(b))
}

fn control_radius(fixture: &LegCourseFixture) -> f64 {
    fixture.view().radius_of(ControlKind::Control)
}

fn overview(fixture: &LegCourseFixture) -> CourseView<'_> {
    CourseView::with(&fixture.event, Some(&fixture.course_id), CourseDisplay::Overview, None, true)
}

fn fork_at_two(fixture: &mut LegCourseFixture) -> omstr_model::forking::ForkID {
    insert_fork(&mut fixture.event, &ElementLocation::new(ElementContainer::Course(fixture.course_id.clone()), 2), 2, &mut ids).unwrap()
}

#[test]
fn releasing_inside_the_next_circle_or_within_three_radii_picks_the_next_leg() {
    let fixture = LegCourseFixture::new();
    let radius = control_radius(&fixture);
    let (one, two) = (fixture.one.clone(), fixture.two.clone());
    assert_eq!(start(&fixture, &one, &fixture.view()).legs, vec![leg(&fixture, &one, &two)]);
    assert_eq!(release(&fixture, &one, MapPoint::new(200.0 + radius / 2.0, 0.0)), TraceRelease::Leg(leg(&fixture, &one, &two)));
    assert_eq!(release(&fixture, &one, MapPoint::new(200.0, 2.9 * radius)), TraceRelease::Leg(leg(&fixture, &one, &two)));
    assert_eq!(release(&fixture, &one, MapPoint::new(200.0, 3.1 * radius)), TraceRelease::Far);
}

#[test]
fn releasing_in_the_circle_of_the_previous_control_or_the_start_changes_nothing() {
    let fixture = LegCourseFixture::new();
    let one = fixture.one.clone();
    assert_eq!(release(&fixture, &one, MapPoint::new(0.0, 0.0)), TraceRelease::OtherCircle);
    assert_eq!(release(&fixture, &one, MapPoint::new(100.0, 1.0)), TraceRelease::OtherCircle);
}

#[test]
fn a_circle_that_is_not_the_next_one_wins_over_the_next_ones_reach() {
    let mut fixture = LegCourseFixture::new();
    let radius = control_radius(&fixture);
    add_control(&mut fixture.event, ControlKind::Control, MapPoint::new(200.0, 3.0 * radius), None, &mut ids);
    let one = fixture.one.clone();
    assert_eq!(release(&fixture, &one, MapPoint::new(200.0, 2.5 * radius)), TraceRelease::OtherCircle);
}

#[test]
fn overlapping_circles_go_to_the_one_whose_centre_is_nearest_for_its_radius() {
    let mut fixture = LegCourseFixture::new();
    let radius = control_radius(&fixture);
    let start_radius = fixture.view().radius_of(ControlKind::Start);
    assert_ne!(start_radius, radius);
    let start_id = fixture.start.clone();
    move_control(&mut fixture.event, &start_id, MapPoint::new(200.0 + radius + start_radius * 0.5, 0.0)).unwrap();
    let near_two = MapPoint::new(200.0 + radius * 0.6, 0.0);
    let start_circle = ControlCircle::new(fixture.event.control(&start_id).unwrap().position, start_radius);
    assert!(start_circle.contains(near_two));
    let (one, two) = (fixture.one.clone(), fixture.two.clone());
    assert_eq!(release(&fixture, &one, near_two), TraceRelease::Leg(leg(&fixture, &one, &two)));
    let near_start = MapPoint::new(200.0 + radius * 0.9, 0.0);
    assert!(ControlCircle::new(MapPoint::new(200.0, 0.0), radius).contains(near_start));
    assert_eq!(release(&fixture, &one, near_start), TraceRelease::OtherCircle);
}

#[test]
fn a_control_visited_twice_offers_both_of_its_next_legs() {
    let mut fixture = LegCourseFixture::new();
    let (one, two, finish) = (fixture.one.clone(), fixture.two.clone(), fixture.finish.clone());
    let course = fixture.course_id.clone();
    let again = insert_into(&mut fixture.event, &one, &course, Some(3), &mut ids).unwrap();
    let legs = start(&fixture, &one, &fixture.view()).legs;
    assert_eq!(legs, vec![leg(&fixture, &one, &two), CourseLeg::new(again.clone(), fixture.placed(&finish))]);
    assert_eq!(fixture.view().trace_start(&Selection::Control(again.clone())).unwrap().legs, legs);
    assert_eq!(release(&fixture, &one, MapPoint::new(300.0, 1.0)), TraceRelease::Leg(CourseLeg::new(again, fixture.placed(&finish))));
    assert_eq!(release(&fixture, &one, MapPoint::new(200.0, 1.0)), TraceRelease::Leg(leg(&fixture, &one, &two)));
}

#[test]
fn only_the_shown_branch_of_a_fork_is_a_candidate() {
    let mut fixture = LegCourseFixture::new();
    let fork = fork_at_two(&mut fixture);
    let branches: Vec<_> = fixture.event.fork(&fork).unwrap().branches.iter().map(|branch| branch.id.clone()).collect();
    let a = add_control(&mut fixture.event, ControlKind::Control, MapPoint::new(150.0, 60.0), None, &mut ids);
    let b = add_control(&mut fixture.event, ControlKind::Control, MapPoint::new(150.0, -60.0), None, &mut ids);
    insert_at(&mut fixture.event, &a, &ElementLocation::new(ElementContainer::Branch(branches[0].clone()), 0), &mut ids).unwrap();
    insert_at(&mut fixture.event, &b, &ElementLocation::new(ElementContainer::Branch(branches[1].clone()), 0), &mut ids).unwrap();
    let view = fixture.view();
    let one = fixture.one.clone();
    let legs = start(&fixture, &one, &view).legs;
    assert_eq!(legs.iter().filter_map(|leg| view.control_id_of(&leg.to)).collect::<Vec<_>>(), vec![a]);
    assert_eq!(release_in(&fixture, &one, MapPoint::new(150.0, 60.0), &view), TraceRelease::Leg(legs[0].clone()));
    assert!(!matches!(release_in(&fixture, &one, MapPoint::new(150.0, -60.0), &view), TraceRelease::Leg(_)), "the hidden branch must not be traced");
}

#[test]
fn the_finish_a_control_outside_the_course_no_course_and_the_overview_refuse_to_start() {
    let mut fixture = LegCourseFixture::new();
    let finish = fixture.finish.clone();
    assert_eq!(fixture.view().trace_start(&Selection::Control(fixture.placed(&finish))), Err(TraceStartRefusal::NoNextLeg));
    let pool = add_control(&mut fixture.event, ControlKind::Control, MapPoint::new(150.0, 80.0), None, &mut ids);
    assert_eq!(fixture.view().trace_start(&Selection::PoolControl(pool.clone())), Err(TraceStartRefusal::NotInCourse));
    assert_eq!(CourseView::new(&fixture.event, None).trace_start(&Selection::PoolControl(pool)), Err(TraceStartRefusal::NoCourse));
    fork_at_two(&mut fixture);
    let one = fixture.one.clone();
    assert_eq!(overview(&fixture).trace_start(&Selection::Control(fixture.placed(&one))), Err(TraceStartRefusal::Overview));
    assert_eq!(TraceStartRefusal::NoNextLeg.reason(), "このコントロールから出るレッグがありません");
}

#[test]
fn pressing_a_control_in_the_fork_overview_is_refused_with_the_overview_reason() {
    let mut fixture = LegCourseFixture::new();
    assert_eq!(fixture.view().overview_trace_refusal(MapPoint::new(100.0, 0.0), 0.0), None);
    fork_at_two(&mut fixture);
    let radius = control_radius(&fixture);
    let overview = overview(&fixture);
    assert_eq!(overview.overview_trace_refusal(MapPoint::new(100.0 + radius * 0.9, 0.0), 0.0), Some(TraceStartRefusal::Overview));
    assert_eq!(overview.overview_trace_refusal(MapPoint::new(100.0 + radius + 1.0, 0.0), 1.5), Some(TraceStartRefusal::Overview));
    assert_eq!(overview.overview_trace_refusal(MapPoint::new(150.0, 40.0), 0.0), None);
}

#[test]
fn every_refusal_reason_is_the_swift_text() {
    let swift = [
        (TraceStartRefusal::NoCourse, "コースを選ぶと、レッグをなぞれます"),
        (TraceStartRefusal::Overview, "変化を 1 つ選ぶと、レッグをなぞれます"),
        (TraceStartRefusal::NotInCourse, "このコントロールはコースに入っていません"),
        (TraceStartRefusal::NoNextLeg, "このコントロールから出るレッグがありません"),
    ];
    for (refusal, reason) in swift {
        assert_eq!(refusal.reason(), reason);
    }
    assert_eq!(TraceRelease::REACH_RADII, 3.0);
}
