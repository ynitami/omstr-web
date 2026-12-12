mod support;

use omstr_edit::event_editing::add_control;
use omstr_edit::leg_editing::{bends, update_leg};
use omstr_edit::leg_handles::handles;
use omstr_edit::leg_plus::LegPlus;
use omstr_model::event::{ControlID, ControlKind, LegSegment};
use omstr_model::primitives::MapPoint;
use support::{ids, point, LegCourseFixture};

fn reach() -> f64 {
    LegPlus::REACH_POINTS * LegCourseFixture::MAP_PER_POINT
}

fn assert_clear_of_grips(fixture: &LegCourseFixture, pluses: &[LegPlus], a: &ControlID, b: &ControlID) {
    let mut grips = bends(&fixture.event, a, b, &fixture.course_id);
    grips.extend(handles(&fixture.event, a, b, &fixture.course_id).into_iter().map(|handle| handle.position));
    for plus in pluses {
        assert!(!grips.iter().any(|grip| grip.distance(&plus.position) <= reach()), "{plus:?}");
        assert!(!fixture.circles(1.0).iter().any(|circle| circle.contains(plus.position)), "{plus:?}");
    }
}

fn segments(pluses: &[LegPlus]) -> Vec<usize> {
    pluses.iter().map(|plus| plus.segment).collect()
}

#[test]
fn a_straight_leg_has_one_plus_in_the_middle_of_what_shows_outside_the_circles() {
    let fixture = LegCourseFixture::new();
    let view = fixture.view();
    let pluses = fixture.pluses(&fixture.start, &fixture.one, 1.0);
    let low = view.radius_of(ControlKind::Start) + LegCourseFixture::TOLERANCE;
    let high = 100.0 - view.radius_of(ControlKind::Control) - LegCourseFixture::TOLERANCE;
    assert_eq!(segments(&pluses), vec![0]);
    assert!((pluses[0].position.x - (low + high) / 2.0).abs() <= 0.01);
    assert!(pluses[0].position.y.abs() <= 1e-9);
}

#[test]
fn every_segment_of_a_bent_leg_gets_a_plus_away_from_its_bends() {
    let mut fixture = LegCourseFixture::new();
    let (start, one, two) = (fixture.start.clone(), fixture.one.clone(), fixture.two.clone());
    fixture.bend(&one, &two, &[point(150.0, 30.0)]);
    let first = fixture.pluses(&one, &two, 1.0);
    assert_eq!(segments(&first), vec![0, 1]);
    assert_clear_of_grips(&fixture, &first, &one, &two);
    fixture.bend(&start, &one, &[point(25.0, 20.0), point(50.0, -20.0), point(75.0, 20.0)]);
    let three = fixture.pluses(&start, &one, 1.0);
    assert_eq!(segments(&three), vec![0, 1, 2, 3]);
    assert_clear_of_grips(&fixture, &three, &start, &one);
}

#[test]
fn a_segment_shorter_than28_points_outside_the_circles_gets_no_plus() {
    let mut fixture = LegCourseFixture::new();
    let (one, two) = (fixture.one.clone(), fixture.two.clone());
    fixture.bend(&one, &two, &[point(150.0, 0.0), point(156.0, 0.0)]);
    const { assert!(6.0 < LegPlus::MINIMUM_VISIBLE_POINTS * LegCourseFixture::MAP_PER_POINT) };
    assert_eq!(segments(&fixture.pluses(&one, &two, 1.0)), vec![0, 2]);
}

#[test]
fn a_segment_whose_handle_lies_within_the_plus_reach_gets_no_plus() {
    let mut fixture = LegCourseFixture::new();
    let (one, two, course) = (fixture.one.clone(), fixture.two.clone(), fixture.course_id.clone());
    update_leg(&mut fixture.event, &one, &two, &course, &mut ids, |leg| {
        leg.shape = vec![
            LegSegment { control1: Some(point(125.0, 2.0)), control2: Some(point(125.0, 2.0)), bend: Some(point(150.0, 0.0)) },
            LegSegment::default(),
        ];
        Ok(())
    })
    .unwrap();
    let pluses = fixture.pluses(&one, &two, 1.0);
    assert_eq!(segments(&pluses), vec![1]);
    assert_clear_of_grips(&fixture, &pluses, &one, &two);
}

#[test]
fn no_plus_falls_inside_the_circle_of_a_control_the_leg_passes_by() {
    let mut fixture = LegCourseFixture::new();
    let near = add_control(&mut fixture.event, ControlKind::Control, point(52.0, 1.0), None, &mut ids);
    let pluses = fixture.pluses(&fixture.start, &fixture.one, 1.0);
    assert_eq!(pluses.len(), 1);
    let circle = fixture.view().control_circles(LegCourseFixture::TOLERANCE).into_iter().find(|shown| shown.control == near).unwrap().circle;
    assert!(circle.reach(pluses[0].position) > 1.0);
    assert!(!fixture.circles(1.0).iter().any(|circle| circle.contains(pluses[0].position)));
}

#[test]
fn zooming_out_drops_pluses_on_short_segments_and_keeps_one_on_the_longest_when_all_would_go() {
    let mut fixture = LegCourseFixture::new();
    let (start, one) = (fixture.start.clone(), fixture.one.clone());
    fixture.bend(&start, &one, &[point(22.0, 5.0), point(44.0, -5.0), point(70.0, 5.0)]);
    assert_eq!(fixture.pluses(&start, &one, 1.0).len(), 4);
    assert_eq!(segments(&fixture.pluses(&start, &one, 0.5)), vec![1, 2, 3]);
    let fallback = fixture.pluses(&start, &one, 0.25);
    let path = fixture.event.leg_path(&start, &one, &fixture.course_id).unwrap();
    let ends: Vec<f64> = (0..path.segments.len()).map(|index| path.distance_to_bend(index)).collect();
    let lengths: Vec<f64> = std::iter::once(0.0).chain(ends.iter().copied()).zip(ends.iter().copied()).map(|(a, b)| b - a).collect();
    let longest = (0..lengths.len()).max_by(|a, b| lengths[*a].total_cmp(&lengths[*b])).unwrap();
    assert_eq!(segments(&fallback), vec![longest]);
    let middle = (if longest == 0 { 0.0 } else { ends[longest - 1] } + ends[longest]) / 2.0;
    assert!(fallback[0].position.distance(&MapPoint::from(path.point_at_distance(middle))) <= 1e-6);
}
