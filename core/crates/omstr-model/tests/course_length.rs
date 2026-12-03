use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, LegID, LegSegment, LengthMeasure,
    Leg,
};
use omstr_model::primitives::MapPoint;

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
