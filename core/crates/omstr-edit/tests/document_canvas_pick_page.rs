mod support;

use omstr_edit::document_state::pages::{PageArrival, PageRequest, SidebarPage};
use omstr_edit::map_press::MapWindowHit;
use omstr_edit::press_rules::Stage;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use support::{state, with_sheet_context};

fn plain_event_with_print_area() -> Event {
    let course_id = CourseID::new("plain");
    let mut event = Event::new("Plain", 10000);
    let spots = [("s", ControlKind::Start, 20.0, -20.0), ("31", ControlKind::Control, 60.0, -30.0), ("f", ControlKind::Finish, 100.0, -60.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut course = Course::new(course_id, "Plain", 10000);
    course.elements = spots.iter().map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("p-{id}")), ControlID::new(*id)))).collect();
    course.print_area = Some(MapRect::new(0.0, -100.0, 140.0, 0.0));
    event.courses = vec![course];
    event
}

#[test]
fn picking_a_window_on_the_map_in_stage_four_opens_the_sheet_page_and_stage_two_keeps_its_page() {
    let mut model = state(plain_event_with_print_area());
    model.set_course_id(Some(CourseID::new("plain")));
    model.change_stage(Stage::Output, SidebarPage::Controls, PageArrival::new(SidebarPage::Sheets));
    model.add_sheet();
    let sheet = model.open_sheet_id().cloned().expect("the new sheet is open");
    let (window, _) = with_sheet_context(|context| model.add_window(&sheet, None, SidebarPage::Sheets, context));
    let window = window.expect("a window");
    model.page_did_change(SidebarPage::PrintArea);
    assert_eq!(model.open_sheet_id(), None);

    let request = model.select_window_on_map(&MapWindowHit::new(sheet.clone(), window.clone()), Some(SidebarPage::PrintArea));
    assert_eq!(request, Some(PageRequest::Open(SidebarPage::Sheets)));
    assert_eq!(model.open_sheet_id(), Some(&sheet));
    assert_eq!(model.selected_window(), Some(&window));
    assert_eq!(model.stage(), Stage::Output);

    model.enter(Stage::Course);
    assert_eq!(model.stage(), Stage::Course);
}
