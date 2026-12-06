use omstr_edit::description_editing::{place_descriptions, set_description, set_finish_instruction, set_instruction};
use omstr_edit::event_editing::EditError;
use omstr_model::control_description::{ControlDescription, DescriptionDimensions, DescriptionInstruction, DescriptionPlacement};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;

struct Fixture {
    event: Event,
    control: ControlID,
    course: CourseID,
    course_control: CourseControlID,
}

fn fixture() -> Fixture {
    let control = ControlID::new("c");
    let course = CourseID::new("A");
    let course_control = CourseControlID::new("A-c");
    let mut event = Event::new("Test", 10000);
    event.controls = vec![Control::new(control.clone(), "31", ControlKind::Control, MapPoint::new(0.0, 0.0))];
    let mut created = Course::new(course.clone(), "A", 10000);
    created.elements = vec![CourseElement::Control(CourseControl::new(course_control.clone(), control.clone()))];
    event.courses = vec![created];
    Fixture { event, control, course, course_control }
}

fn instruction(symbol: &str, length: Option<f64>) -> DescriptionInstruction {
    DescriptionInstruction { symbol: symbol.to_string(), length }
}

#[test]
fn a_description_is_shared_by_every_course_that_visits_the_control() {
    let Fixture { mut event, control, .. } = fixture();
    let description = ControlDescription {
        similar: Some("0.2".into()),
        feature: Some("1.13".into()),
        appearance: Some("8.5".into()),
        dimensions: Some(DescriptionDimensions::Text("2".into())),
        location: Some("11.1".into()),
        other: Some("12.1".into()),
    };
    set_description(&mut event, description.clone(), &control).unwrap();
    assert_eq!(event.control(&control).map(|found| &found.description), Some(&description));
    assert_eq!(set_description(&mut event, description, &ControlID::new("missing")), Err(EditError::NoSuchControl));
}

#[test]
fn course_rows_are_kept_on_the_course_control_and_on_the_course() {
    let Fixture { mut event, course, course_control, .. } = fixture();
    set_instruction(&mut event, Some(instruction("13.3", Some(120.0))), &course_control, &course).unwrap();
    set_finish_instruction(&mut event, Some(instruction("14.1", Some(60.0))), &course).unwrap();
    let found = event.course(&course).unwrap();
    assert_eq!(found.course_controls().first().unwrap().instruction_after, Some(instruction("13.3", Some(120.0))));
    assert_eq!(found.finish_instruction.as_ref().and_then(|finish| finish.length), Some(60.0));
    assert!(set_instruction(&mut event, None, &CourseControlID::new("missing"), &course).is_err());
}

#[test]
fn the_placement_needs_a_positive_cell_size() {
    let Fixture { mut event, course, .. } = fixture();
    place_descriptions(&mut event, Some(DescriptionPlacement { top_left: MapPoint::new(10.0, -10.0), cell_size: 6.0 }), &course).unwrap();
    assert_eq!(event.course(&course).unwrap().description_placement.map(|placement| placement.cell_size), Some(6.0));
    assert!(place_descriptions(&mut event, Some(DescriptionPlacement { top_left: MapPoint::new(0.0, 0.0), cell_size: 0.0 }), &course).is_err());
    place_descriptions(&mut event, None, &course).unwrap();
    assert_eq!(event.course(&course).unwrap().description_placement, None);
}

#[test]
fn a_cell_size_that_is_not_a_number_is_refused_and_leaves_the_placement() {
    let Fixture { mut event, course, .. } = fixture();
    let placed = DescriptionPlacement { top_left: MapPoint::new(1.0, 2.0), cell_size: 5.0 };
    place_descriptions(&mut event, Some(placed), &course).unwrap();
    let refused = place_descriptions(&mut event, Some(DescriptionPlacement { top_left: MapPoint::new(0.0, 0.0), cell_size: f64::NAN }), &course);
    assert!(matches!(refused, Err(EditError::InvalidCellSize(size)) if size.is_nan()));
    assert_eq!(event.course(&course).unwrap().description_placement, Some(placed));
}

#[test]
fn an_instruction_is_set_only_on_a_control_at_the_top_of_the_course() {
    let Fixture { mut event, course, .. } = fixture();
    assert_eq!(set_instruction(&mut event, None, &CourseControlID::new("A-c"), &CourseID::new("missing")), Err(EditError::NoSuchCourse));
    assert_eq!(set_instruction(&mut event, None, &CourseControlID::new("other"), &course), Err(EditError::NoSuchCourseControl));
}
