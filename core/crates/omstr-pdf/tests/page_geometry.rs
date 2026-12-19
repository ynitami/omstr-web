use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_path::Point;
use omstr_pdf::geometry::PageGeometry;

fn event_with(print_scale: i64, print_area: Option<MapRect>, controls: &[(f64, f64)]) -> (Event, Course) {
    let mut event = Event::new("Pages", 10000);
    let mut course = Course::new(CourseID::new("A"), "A", print_scale);
    for (index, (x, y)) in controls.iter().enumerate() {
        let id = ControlID::new(format!("c{index}"));
        event.controls.push(Control::new(id.clone(), format!("{}", 31 + index), ControlKind::Control, MapPoint { x: *x, y: *y }));
        course.elements.push(CourseElement::Control(CourseControl::new(CourseControlID::new(format!("c{index}@1")), id)));
    }
    course.print_area = print_area;
    event.courses.push(course.clone());
    (event, course)
}

#[test]
fn printing_a_one_to_ten_thousand_map_at_fifteen_thousand_shrinks_the_area() {
    let (event, course) = event_with(15000, Some(MapRect { min_x: 0.0, min_y: -420.0, max_x: 300.0, max_y: 0.0 }), &[(150.0, -210.0)]);
    let page = PageGeometry::of(&event, &course).expect("a page");
    assert!((page.paper_per_canonical - 2.0 / 3.0).abs() < 1e-12);
    assert_eq!(page.paper_size, (210.0, 297.0));
}

#[test]
fn an_automatic_page_centres_the_paper_on_the_course() {
    let (event, course) = event_with(10000, None, &[(10.0, -50.0), (110.0, 10.0)]);
    let page = PageGeometry::of(&event, &course).expect("a page");
    assert_eq!(page.paper_size, (210.0, 297.0));
    assert!((page.print_area.width - 210.0).abs() < 1e-9 && (page.print_area.height - 297.0).abs() < 1e-9);
    let content = event.automatic_print_content_around(&course, event.course_extent(&course)).expect("the content");
    let centre = page.paper_point(Point::new(content.mid_x(), content.mid_y()));
    assert!((centre.x - 105.0).abs() < 1e-9 && (centre.y - 148.5).abs() < 1e-9, "{centre:?}");
}
