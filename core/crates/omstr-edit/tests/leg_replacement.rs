mod support;

use omstr_edit::event_editing::{add_course, insert_into};
use omstr_edit::leg_editing::{add_bend, add_gap, bend_leg, bends, curve_leg, pull_bend, set_length_measure, set_marked_route};
use omstr_edit::leg_handles::{is_smooth_bend, toggle_smooth_bend};
use omstr_edit::leg_replacement::{courses_using_leg, replace_leg_shape, LegReplacement};
use omstr_model::event::{Event, Leg, LegSegment, LengthMeasure, MarkedSpan};
use omstr_model::primitives::MapPoint;
use omstr_path::SegmentedPath;
use support::{farthest, ids, point, LegCourseFixture};

fn arch() -> Vec<LegSegment> {
    vec![LegSegment { control1: Some(point(30.0, 40.0)), control2: Some(point(70.0, 40.0)), bend: None }]
}

fn replace(fixture: &mut LegCourseFixture, shape: Vec<LegSegment>) -> LegReplacement {
    let (start, one, course) = (fixture.start.clone(), fixture.one.clone(), fixture.course_id.clone());
    replace_leg_shape(&mut fixture.event, &start, &one, &course, shape, &mut ids).unwrap()
}

fn leg(fixture: &LegCourseFixture) -> Leg {
    fixture.event.leg(&fixture.start, &fixture.one, &fixture.course_id).unwrap().clone()
}

fn path(fixture: &LegCourseFixture) -> SegmentedPath {
    fixture.event.leg_path(&fixture.start, &fixture.one, &fixture.course_id).unwrap()
}

fn gap(fixture: &mut LegCourseFixture, at: f64, length: f64) {
    let (start, one, course) = (fixture.start.clone(), fixture.one.clone(), fixture.course_id.clone());
    add_gap(&mut fixture.event, &start, &one, &course, at, length, &mut ids).unwrap();
}

#[test]
fn gaps_move_to_the_nearest_place_on_the_new_path_and_keep_their_length() {
    let mut fixture = LegCourseFixture::new();
    gap(&mut fixture, 20.0, 4.0);
    gap(&mut fixture, 80.0, 6.0);
    let report = replace(&mut fixture, arch());
    assert_eq!(report.gaps_before, 2);
    assert!(!report.merged_gaps());
    assert_eq!(leg(&fixture).gaps.iter().map(|gap| gap.length).collect::<Vec<_>>(), vec![4.0, 6.0]);
    assert_eq!(report.gaps, leg(&fixture).gaps);
    let path = path(&fixture);
    for (gap, old) in leg(&fixture).gaps.iter().zip([point(20.0, 0.0), point(80.0, 0.0)]) {
        let middle = MapPoint::from(path.point_at_distance(gap.start + gap.length / 2.0));
        assert!((middle.distance(&old) - path.nearest(old.point()).distance).abs() <= 0.05);
        assert!(gap.start + gap.length <= path.length());
    }
}

#[test]
fn a_gap_near_the_end_of_a_longer_old_path_stays_inside_the_shorter_new_one() {
    let mut fixture = LegCourseFixture::new();
    replace(&mut fixture, arch());
    let old_length = path(&fixture).length();
    gap(&mut fixture, old_length - 2.0, 8.0);
    replace(&mut fixture, Vec::new());
    let gaps = leg(&fixture).gaps;
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].length, 8.0);
    assert!(gaps[0].start + gaps[0].length <= path(&fixture).length() + 1e-9);
    assert!(gaps[0].start >= 0.0);
}

#[test]
fn gaps_that_land_on_the_same_place_become_one() {
    let mut fixture = LegCourseFixture::new();
    replace(
        &mut fixture,
        vec![LegSegment { control1: Some(point(50.0, 60.0)), control2: Some(point(50.0, 60.0)), bend: Some(point(50.0, 0.0)) }, LegSegment::default()],
    );
    let bend_distance = path(&fixture).distance_to_bend(0);
    gap(&mut fixture, bend_distance - 3.0, 4.0);
    gap(&mut fixture, bend_distance + 3.0, 4.0);
    let report = replace(&mut fixture, Vec::new());
    assert_eq!(report.gaps_before, 2);
    assert!(report.merged_gaps());
    assert_eq!(leg(&fixture).gaps.len(), 1);
}

#[test]
fn a_part_of_a_leg_marked_becomes_the_whole_leg_and_the_measure_stays() {
    let mut fixture = LegCourseFixture::new();
    let (start, one, course) = (fixture.start.clone(), fixture.one.clone(), fixture.course_id.clone());
    fixture.bend(&start, &one, &[point(50.0, 20.0)]);
    set_marked_route(&mut fixture.event, &start, &one, &course, Some(MarkedSpan { from_bend: Some(0), to_bend: None }), &mut ids).unwrap();
    set_length_measure(&mut fixture.event, &start, &one, &course, LengthMeasure::AlongPath, &mut ids).unwrap();
    assert!(replace(&mut fixture, arch()).widened_mark);
    assert_eq!(leg(&fixture).marked_route, Some(MarkedSpan::WHOLE_LEG));
    assert_eq!(leg(&fixture).length_measure, LengthMeasure::AlongPath);
    assert!(!replace(&mut fixture, Vec::new()).widened_mark);
    assert_eq!(leg(&fixture).marked_route, Some(MarkedSpan::WHOLE_LEG));
    set_marked_route(&mut fixture.event, &start, &one, &course, None, &mut ids).unwrap();
    assert!(!replace(&mut fixture, arch()).widened_mark);
    assert_eq!(leg(&fixture).marked_route, None);
}

#[test]
fn other_courses_on_the_same_leg_follow_and_are_counted_but_the_reverse_leg_does_not() {
    let mut fixture = LegCourseFixture::new();
    let same = add_course(&mut fixture.event, "B", 10000, &mut ids);
    for control in [fixture.start.clone(), fixture.one.clone(), fixture.finish.clone()] {
        insert_into(&mut fixture.event, &control, &same, None, &mut ids).unwrap();
    }
    let reverse = add_course(&mut fixture.event, "C", 10000, &mut ids);
    for control in [fixture.one.clone(), fixture.start.clone()] {
        insert_into(&mut fixture.event, &control, &reverse, None, &mut ids).unwrap();
    }
    let report = replace(&mut fixture, arch());
    assert_eq!(report.other_courses, 1);
    assert_eq!(courses_using_leg(&fixture.event, &fixture.start, &fixture.one, None), vec![fixture.course_id.clone(), same]);
    assert_eq!(fixture.event.leg_path(&fixture.start, &fixture.one, &fixture.course_id).unwrap().segments.len(), 1);
    assert!(fixture.event.leg_path(&fixture.one, &fixture.start, &fixture.course_id).unwrap().is_straight());
    assert_eq!(courses_using_leg(&fixture.event, &fixture.one, &fixture.start, None), vec![reverse]);
}

fn bending_path(fixture: &LegCourseFixture, event: &Event) -> SegmentedPath {
    event.leg_path(&fixture.one, &fixture.two, &fixture.course_id).unwrap()
}

fn smooth_leg_with_two_bends(fixture: &mut LegCourseFixture) {
    let (one, two, course) = (fixture.one.clone(), fixture.two.clone(), fixture.course_id.clone());
    fixture.bend(&one, &two, &[point(133.0, 20.0), point(166.0, -20.0)]);
    toggle_smooth_bend(&mut fixture.event, &one, &two, &course, 0, &mut ids).unwrap();
    toggle_smooth_bend(&mut fixture.event, &one, &two, &course, 1, &mut ids).unwrap();
    assert!(is_smooth_bend(&fixture.event, &one, &two, &course, 0));
    assert!(is_smooth_bend(&fixture.event, &one, &two, &course, 1));
}

#[test]
fn adding_a_bend_at_a_plus_or_any_point_on_the_leg_keeps_its_shape() {
    let mut fixture = LegCourseFixture::new();
    smooth_leg_with_two_bends(&mut fixture);
    let (one, two, course) = (fixture.one.clone(), fixture.two.clone(), fixture.course_id.clone());
    let plus = fixture.pluses(&one, &two, 1.0).into_iter().find(|plus| plus.segment == 1).unwrap();
    for near in [plus.position, point(140.0, 18.5)] {
        let mut edited = fixture.event.clone();
        add_bend(&mut edited, &one, &two, &course, near, &mut ids).unwrap();
        assert_eq!(bends(&edited, &one, &two, &course).len(), 3);
        assert!(farthest(&bending_path(&fixture, &edited), &bending_path(&fixture, &fixture.event)) <= 0.01);
        assert!(farthest(&bending_path(&fixture, &fixture.event), &bending_path(&fixture, &edited)) <= 0.01);
    }
}

#[test]
fn bending_a_leg_with_bends_adds_one_where_it_was_grabbed_and_keeps_the_rest_smooth() {
    let mut fixture = LegCourseFixture::new();
    smooth_leg_with_two_bends(&mut fixture);
    let (one, two, course) = (fixture.one.clone(), fixture.two.clone(), fixture.course_id.clone());
    let before = fixture.event.clone();
    let before_path = bending_path(&fixture, &before);
    let grabbed = MapPoint::from(before_path.point_at_distance((before_path.distance_to_bend(0) + before_path.distance_to_bend(1)) / 2.0));
    let target = point(grabbed.x, grabbed.y + 15.0);
    bend_leg(&mut fixture.event, &one, &two, &course, grabbed, target, &mut ids).unwrap();
    assert_eq!(bends(&fixture.event, &one, &two, &course).len(), 3);
    let old_shape = before.leg(&one, &two, &course).unwrap().shape.clone();
    let new_shape = fixture.event.leg(&one, &two, &course).unwrap().shape.clone();
    assert_eq!(new_shape[0], old_shape[0]);
    assert_eq!(new_shape[3], old_shape[2]);
    for index in 0..3 {
        assert!(is_smooth_bend(&fixture.event, &one, &two, &course, index));
    }
    let moved = bends(&fixture.event, &one, &two, &course)[1];
    assert!(moved.distance(&target) <= 0.5);
}

#[test]
fn bending_a_leg_without_bends_curves_it_like_before() {
    let mut fixture = LegCourseFixture::new();
    let (one, two, course) = (fixture.one.clone(), fixture.two.clone(), fixture.course_id.clone());
    let mut curved = fixture.event.clone();
    curve_leg(&mut curved, &one, &two, &course, point(150.0, 20.0), &mut ids).unwrap();
    bend_leg(&mut fixture.event, &one, &two, &course, point(150.0, 0.0), point(150.0, 20.0), &mut ids).unwrap();
    assert_eq!(fixture.event.leg(&one, &two, &course).map(|leg| leg.shape.clone()), curved.leg(&one, &two, &course).map(|leg| leg.shape.clone()));
}

#[test]
fn pulling_a_straight_leg_adds_a_bend_where_it_was_grabbed_and_moves_it() {
    let mut fixture = LegCourseFixture::new();
    let (one, two, course) = (fixture.one.clone(), fixture.two.clone(), fixture.course_id.clone());
    pull_bend(&mut fixture.event, &one, &two, &course, point(150.0, 0.0), point(150.0, 20.0), &mut ids).unwrap();
    assert_eq!(bends(&fixture.event, &one, &two, &course), vec![point(150.0, 20.0)]);
}
