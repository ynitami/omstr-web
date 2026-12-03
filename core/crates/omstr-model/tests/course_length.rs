use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, LegID, LegSegment, LengthMeasure,
    Leg,
};
use omstr_model::primitives::MapPoint;
use omstr_model::event::MarkedSpan;

fn placed(course: &str, control: &Control) -> CourseElement {
    CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{course}-{}", control.code)), control.id.clone()))
}

#[test]
fn each_course_measures_its_own_shape_of_the_same_pair() {
    let mut event = Event::new("Test", 10000);
    let start = Control::new(ControlID::new("control-s1"), "S1", ControlKind::Start, MapPoint { x: 0.0, y: 0.0 });
    let first = Control::new(ControlID::new("control-31"), "31", ControlKind::Control, MapPoint { x: 100.0, y: 0.0 });
    event.controls = vec![start.clone(), first.clone()];
    let mut bent = Course::new(CourseID::new("course-a"), "A", 10000);
    bent.elements = vec![placed("a", &start), placed("a", &first)];
    let mut straight = Course::new(CourseID::new("course-b"), "B", 15000);
    straight.elements = vec![placed("b", &start), placed("b", &first)];
    let mut leg = Leg::new(LegID::new("leg-s1-31"), start.id.clone(), first.id.clone());
    leg.shape = vec![LegSegment { bend: Some(MapPoint { x: 50.0, y: 30.0 }), ..LegSegment::default() }, LegSegment::default()];
    leg.length_measure = LengthMeasure::AlongPath;
    bent.legs = vec![leg];
    event.courses = vec![bent, straight];
    assert!((event.length(&event.courses[0]).millimetres - 2.0 * 50.0_f64.hypot(30.0)).abs() < 1e-6);
    assert!((event.length(&event.courses[1]).millimetres - 100.0).abs() < 1e-9);
}

fn fixture(controls: &[(&str, ControlKind, f64, f64)]) -> Event {
    let mut event = Event::new("Test", 10000);
    let mut course = Course::new(CourseID::new("course-a"), "A", 10000);
    for (code, kind, x, y) in controls {
        let control = Control::new(ControlID::new(format!("control-{code}")), *code, *kind, MapPoint { x: *x, y: *y });
        course.elements.push(placed("a", &control));
        event.controls.push(control);
    }
    event.courses = vec![course];
    event
}

#[test]
fn length_is_straight_centre_to_centre_in_metres() {
    let event = fixture(&[("S1", ControlKind::Start, 0.0, 0.0), ("31", ControlKind::Control, 30.0, 40.0), ("F1", ControlKind::Finish, 30.0, 100.0)]);
    let length = event.length(&event.courses[0]);
    assert!((length.millimetres - 110.0).abs() < 1e-9);
    assert!((length.metres - 1100.0).abs() < 1e-9);
}

#[test]
fn a_bent_leg_keeps_the_straight_length_unless_it_is_marked_or_a_detour() {
    let mut event = fixture(&[("S1", ControlKind::Start, 0.0, 0.0), ("31", ControlKind::Control, 100.0, 0.0)]);
    let mut leg = Leg::new(LegID::new("leg-0"), ControlID::new("control-S1"), ControlID::new("control-31"));
    leg.shape = vec![LegSegment { bend: Some(MapPoint { x: 50.0, y: 50.0 }), ..LegSegment::default() }, LegSegment::default()];
    event.courses[0].legs = vec![leg];
    assert!((event.length(&event.courses[0]).millimetres - 100.0).abs() < 1e-9);

    event.courses[0].legs[0].length_measure = LengthMeasure::AlongPath;
    assert!((event.length(&event.courses[0]).millimetres - 2.0 * 50.0 * 2.0_f64.sqrt()).abs() < 1e-6);

    event.courses[0].legs[0].length_measure = LengthMeasure::Straight;
    event.courses[0].legs[0].marked_route = Some(MarkedSpan::WHOLE_LEG);
    assert!((event.length(&event.courses[0]).millimetres - 2.0 * 50.0 * 2.0_f64.sqrt()).abs() < 1e-6);
}

#[test]
fn a_marked_span_from_a_bend_before_the_start_is_measured_from_the_start() {
    let mut event = fixture(&[("S1", ControlKind::Start, 0.0, 0.0), ("31", ControlKind::Control, 100.0, 0.0)]);
    let mut leg = Leg::new(LegID::new("leg-0"), ControlID::new("control-S1"), ControlID::new("control-31"));
    leg.shape = vec![LegSegment { bend: Some(MapPoint { x: 50.0, y: 50.0 }), ..LegSegment::default() }, LegSegment::default()];
    leg.marked_route = Some(MarkedSpan { from_bend: Some(-3), to_bend: None });
    event.courses[0].legs = vec![leg];
    let length = event
        .marked_route_length(&ControlID::new("control-S1"), &ControlID::new("control-31"), &CourseID::new("course-a"))
        .expect("a marked route");
    assert!((length.millimetres - 2.0 * 50.0 * 2.0_f64.sqrt()).abs() < 1e-6);
}
