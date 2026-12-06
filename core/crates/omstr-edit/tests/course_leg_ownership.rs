mod support;

use omstr_edit::event_editing::{add_control, add_course, delete_control, delete_course, insert_into, remove_from_course, EditError};
use omstr_edit::leg_editing::{
    add_bend, add_gap, bends, clear_gaps, move_bend, remove_bend, set_length_measure, set_marked_route, straighten_leg, update_leg,
};
use omstr_edit::leg_replacement::replace_leg_shape;
use omstr_model::event::{AngleGap, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, LegSegment, LengthMeasure, MarkedSpan};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use support::{ids, point, LegCourseFixture};

struct Owned {
    fixture: LegCourseFixture,
    other: CourseID,
}

impl Owned {
    fn new() -> Owned {
        let mut fixture = LegCourseFixture::new();
        let other = add_course(&mut fixture.event, "B", 10000, &mut ids);
        for control in [fixture.start.clone(), fixture.one.clone(), fixture.two.clone(), fixture.finish.clone()] {
            insert_into(&mut fixture.event, &control, &other, None, &mut ids).unwrap();
        }
        let (a, b, mine) = (fixture.one.clone(), fixture.two.clone(), fixture.course_id.clone());
        fixture.bend(&a, &b, &[point(150.0, 30.0)]);
        add_gap(&mut fixture.event, &a, &b, &mine, 22.0, 4.0, &mut ids).unwrap();
        set_marked_route(&mut fixture.event, &a, &b, &mine, Some(MarkedSpan { from_bend: Some(0), to_bend: None }), &mut ids).unwrap();
        let shaped = fixture.event.leg(&a, &b, &mine).unwrap().clone();
        update_leg(&mut fixture.event, &a, &b, &other, &mut ids, |leg| {
            *leg = shaped;
            Ok(())
        })
        .unwrap();
        Owned { fixture, other }
    }

    fn mine(&self) -> CourseID {
        self.fixture.course_id.clone()
    }

    fn a(&self) -> ControlID {
        self.fixture.one.clone()
    }

    fn b(&self) -> ControlID {
        self.fixture.two.clone()
    }
}

type LegEdit = Box<dyn Fn(&mut Event, &ControlID, &ControlID, &CourseID) -> Result<(), EditError>>;

#[test]
fn every_leg_edit_in_one_course_leaves_the_other_course_alone() {
    let owned = Owned::new();
    let edits: Vec<(&str, LegEdit)> = vec![
        ("add a bend", Box::new(|event, a, b, course| add_bend(event, a, b, course, point(180.0, 15.0), &mut ids).map(|_| ()))),
        ("move a bend", Box::new(|event, a, b, course| move_bend(event, a, b, course, 0, point(150.0, 50.0), &mut ids))),
        ("remove a bend", Box::new(|event, a, b, course| remove_bend(event, a, b, course, 0, &mut ids))),
        ("straighten", Box::new(|event, a, b, course| straighten_leg(event, a, b, course, &mut ids))),
        ("cut", Box::new(|event, a, b, course| add_gap(event, a, b, course, 62.0, 4.0, &mut ids))),
        ("clear the gaps", Box::new(|event, a, b, course| clear_gaps(event, a, b, course, &mut ids))),
        ("mark the whole leg", Box::new(|event, a, b, course| set_marked_route(event, a, b, course, Some(MarkedSpan::WHOLE_LEG), &mut ids))),
        ("unmark", Box::new(|event, a, b, course| set_marked_route(event, a, b, course, None, &mut ids))),
        ("measure along the path", Box::new(|event, a, b, course| set_length_measure(event, a, b, course, LengthMeasure::AlongPath, &mut ids))),
        (
            "trace",
            Box::new(|event, a, b, course| {
                let shape = vec![LegSegment { control1: Some(point(120.0, -40.0)), control2: Some(point(180.0, -40.0)), bend: None }];
                replace_leg_shape(event, a, b, course, shape, &mut ids).map(|_| ())
            }),
        ),
    ];
    let event = &owned.fixture.event;
    let (a, b) = (owned.a(), owned.b());
    for (name, edit) in &edits {
        for (edited, untouched) in [(owned.mine(), owned.other.clone()), (owned.other.clone(), owned.mine())] {
            let mut changed = event.clone();
            let before = changed.leg(&a, &b, &untouched).cloned();
            edit(&mut changed, &a, &b, &edited).unwrap();
            assert_ne!(changed.leg(&a, &b, &edited), event.leg(&a, &b, &edited), "{name}");
            assert_eq!(changed.leg(&a, &b, &untouched).cloned(), before, "{name}");
        }
    }
}

#[test]
fn a_pair_used_for_the_first_time_in_a_course_starts_straight() {
    let mut owned = Owned::new();
    let third = add_course(&mut owned.fixture.event, "C", 10000, &mut ids);
    for control in [owned.fixture.start.clone(), owned.a(), owned.b()] {
        insert_into(&mut owned.fixture.event, &control, &third, None, &mut ids).unwrap();
    }
    assert!(owned.fixture.event.leg(&owned.a(), &owned.b(), &third).is_none());
    assert_eq!(owned.fixture.event.leg_path(&owned.a(), &owned.b(), &third).map(|path| path.segments.len()), Some(1));
}

#[test]
fn a_course_that_stops_using_a_pair_gets_its_shape_back_when_it_uses_the_pair_again() {
    let mut owned = Owned::new();
    let (a, b, mine, other) = (owned.a(), owned.b(), owned.mine(), owned.other.clone());
    let event = &mut owned.fixture.event;
    let shape = event.leg(&a, &b, &mine).unwrap().clone();
    let placed_b: CourseControlID = event.course(&mine).unwrap().course_controls().iter().find(|placed| placed.control_id == b).unwrap().id.clone();
    remove_from_course(event, &placed_b, &mine).unwrap();
    let course = event.course(&mine).unwrap().clone();
    assert!(!event.legs_in_order(&course).iter().any(|(from, to)| from.control_id == a && to.control_id == b));
    straighten_leg(event, &a, &b, &other, &mut ids).unwrap();
    insert_into(event, &b, &mine, Some(2), &mut ids).unwrap();
    assert_eq!(event.leg(&a, &b, &mine), Some(&shape));
}

#[test]
fn deleting_a_control_forgets_the_shapes_of_its_pairs_in_every_course() {
    let mut owned = Owned::new();
    let (a, b, mine, other) = (owned.a(), owned.b(), owned.mine(), owned.other.clone());
    delete_control(&mut owned.fixture.event, &b);
    let event = &owned.fixture.event;
    assert!(event.course(&mine).and_then(|course| course.leg(&a, &b)).is_none());
    assert!(event.course(&other).and_then(|course| course.leg(&a, &b)).is_none());
    assert!(event.courses.iter().all(|course| course.legs.iter().all(|leg| leg.from != b && leg.to != b)));
}

#[test]
fn deleting_a_course_takes_its_shapes_with_it() {
    let mut owned = Owned::new();
    let (a, b, mine, other) = (owned.a(), owned.b(), owned.mine(), owned.other.clone());
    delete_course(&mut owned.fixture.event, &mine);
    assert!(owned.fixture.event.leg(&a, &b, &other).is_some());
    assert!(owned.fixture.event.leg(&a, &b, &mine).is_none());
}

fn circle_gaps_of(event: &Event, control: &ControlID, course: &CourseID) -> Vec<AngleGap> {
    let course = event.course(course).unwrap();
    event.course_controls_in_tree(course).iter().find(|placed| &placed.control_id == control).map(|placed| placed.circle_gaps.clone()).unwrap_or_default()
}

#[test]
fn two_courses_sharing_a_fork_keep_their_own_legs_inside_it_but_share_the_circle_gaps() {
    let mut event = Event::new("E", 10000);
    let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
    let left = add_control(&mut event, ControlKind::Control, point(100.0, 50.0), None, &mut ids);
    let right = add_control(&mut event, ControlKind::Control, point(100.0, -50.0), None, &mut ids);
    let finish = add_control(&mut event, ControlKind::Finish, point(200.0, 0.0), None, &mut ids);
    let mut left_placed = CourseControl::new(CourseControlID::from_random_bytes(ids()), left.clone());
    let fork_id = ForkID::from_random_bytes(ids());
    let fork = |left_placed: &CourseControl| Fork {
        id: fork_id.clone(),
        branches: vec![
            Branch { id: BranchID::new("left"), elements: vec![CourseElement::Control(left_placed.clone())] },
            Branch { id: BranchID::new("right"), elements: vec![CourseElement::Control(CourseControl::new(CourseControlID::new("right-placed"), right.clone()))] },
        ],
    };
    event.set_fork(fork(&left_placed)).unwrap();
    let courses: Vec<CourseID> = ["A", "B"]
        .iter()
        .map(|name| {
            let mut course = Course::new(CourseID::from_random_bytes(ids()), *name, 10000);
            course.elements = vec![
                CourseElement::Control(CourseControl::new(CourseControlID::from_random_bytes(ids()), start.clone())),
                CourseElement::Fork(fork_id.clone()),
                CourseElement::Control(CourseControl::new(CourseControlID::from_random_bytes(ids()), finish.clone())),
            ];
            let id = course.id.clone();
            event.courses.push(course);
            id
        })
        .collect();
    add_bend(&mut event, &start, &left, &courses[0], point(50.0, 25.0), &mut ids).unwrap();
    left_placed.circle_gaps = vec![AngleGap { start_degrees: 10.0, sweep_degrees: 40.0 }];
    event.set_fork(fork(&left_placed)).unwrap();
    assert_eq!(bends(&event, &start, &left, &courses[0]).len(), 1);
    assert_eq!(bends(&event, &start, &left, &courses[1]), Vec::new());
    assert_eq!(circle_gaps_of(&event, &left, &courses[1]), vec![AngleGap { start_degrees: 10.0, sweep_degrees: 40.0 }]);
}
