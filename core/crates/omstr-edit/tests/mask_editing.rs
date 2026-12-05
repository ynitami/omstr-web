mod support;

use omstr_edit::event_editing::{delete_control, remove_from_course};
use omstr_edit::fork_editing::{make_loop, remove_element, ElementContainer, ElementLocation};
use omstr_model::course_mask::{CourseMask, MaskSection, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{EntityID, MapRect};
use omstr_model::project_format::ProjectFormat;
use support::{ids, point};

fn course_id() -> CourseID {
    CourseID::new("k")
}

fn cc(index: usize) -> CourseControlID {
    CourseControlID::new(format!("cc{index}"))
}

fn straight(count: usize) -> Event {
    let mut event = Event::new("E", 10000);
    event.controls = (0..count)
        .map(|index| Control::new(ControlID::new(format!("c{index}")), (31 + index).to_string(), ControlKind::Control, point(20.0 + 30.0 * index as f64, -100.0)))
        .collect();
    let mut course = Course::new(course_id(), "K", 10000);
    course.elements = (0..count).map(|index| CourseElement::Control(CourseControl::new(cc(index), ControlID::new(format!("c{index}"))))).collect();
    course.print_area = Some(MapRect { min_x: 0.0, min_y: -200.0, max_x: 200.0, max_y: 0.0 });
    course.mask = Some(CourseMask::default());
    event.courses = vec![course];
    event
}

fn section(first: usize, last: usize, style: MaskStyle) -> MaskSection {
    MaskSection::new(EntityID::from_random_bytes(ids()), cc(first), cc(last), style)
}

fn sections(event: &Event) -> Vec<MaskSection> {
    event.course(&course_id()).and_then(|course| course.mask.as_ref()).map(|mask| mask.sections.clone()).unwrap_or_default()
}

fn at(event: &Event, index: usize) -> ElementLocation {
    ElementLocation::new(ElementContainer::Course(course_id()), event.course(&course_id()).unwrap().top_level_index(&cc(index)).unwrap())
}

#[test]
fn a_section_left_with_one_control_is_dropped_while_a_one_control_section_stays() {
    type Removal = fn(&mut Event);
    let removals: [(&str, Removal); 4] = [
        ("remove from the course", |event| remove_from_course(event, &cc(4), &course_id()).unwrap()),
        ("delete the control", |event| delete_control(event, &ControlID::new("c4"))),
        ("remove the element", |event| {
            let location = at(event, 4);
            remove_element(event, &location).unwrap();
        }),
        ("make it a loop", |event| {
            let location = at(event, 4);
            make_loop(event, &location, 2, &mut ids).unwrap();
        }),
    ];
    for (name, removal) in removals {
        let mut event = straight(7);
        let single = section(3, 3, MaskStyle::Window);
        let single_id = single.id.clone();
        event.courses[0].mask.as_mut().unwrap().sections = vec![single, section(3, 4, MaskStyle::Corridor)];
        assert_eq!(sections(&event).len(), 2, "{name}");
        removal(&mut event);
        assert_eq!(sections(&event).into_iter().map(|found| found.id).collect::<Vec<_>>(), vec![single_id], "{name}");
        assert!(event.mask_section_problems().is_empty(), "{name}");
        assert_eq!(ProjectFormat::decode(&ProjectFormat::encode(&event).unwrap()).unwrap(), event, "{name}");
    }
}

#[test]
fn sections_sharing_a_boundary_drop_only_the_one_left_with_one_control() {
    let mut event = straight(7);
    event.courses[0].mask.as_mut().unwrap().sections = vec![section(1, 2, MaskStyle::Window), section(2, 5, MaskStyle::Corridor)];
    let wide = sections(&event)[1].id.clone();
    delete_control(&mut event, &ControlID::new("c1"));
    assert_eq!(sections(&event).into_iter().map(|found| found.id).collect::<Vec<_>>(), vec![wide]);
    delete_control(&mut event, &ControlID::new("c2"));
    assert_eq!(sections(&event).into_iter().map(|found| vec![found.first, found.last]).collect::<Vec<_>>(), vec![vec![cc(3), cc(5)]]);
    assert!(event.mask_section_problems().is_empty());
}
