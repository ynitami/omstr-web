mod support;

use omstr_edit::document_state::mask_list::MaskRowHalf;
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_model::course_mask::{CourseMask, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegID, LegSegment};
use omstr_model::primitives::{MapPoint, MapRect};
use support::{point, App};

fn course_id() -> CourseID {
    CourseID::new("plain")
}

fn section() -> MaskSectionID {
    MaskSectionID::new("k")
}

fn event() -> Event {
    let mut event = Event::new("Stage three", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0), (90.0, -30.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), ControlKind::Control, point(*x, *y)))
        .collect();
    let mut leg = Leg::new(LegID::new("leg"), ControlID::new("c1"), ControlID::new("c2"));
    leg.shape = vec![LegSegment { bend: Some(point(40.0, -36.0)), ..LegSegment::default() }, LegSegment::default()];
    let mut course = Course::new(course_id(), "Plain", 10000);
    course.elements = (0..5).map(|index| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("cc{index}")), ControlID::new(format!("c{index}"))))).collect();
    course.legs = vec![leg];
    course.print_area = Some(MapRect::new(0.0, -60.0, 100.0, 0.0));
    course.mask = Some(CourseMask { sections: vec![MaskSection::new(section(), CourseControlID::new("cc0"), CourseControlID::new("cc3"), MaskStyle::Corridor)], ..CourseMask::default() });
    event.courses = vec![course];
    event
}

fn opened(stage: Stage) -> App {
    let mut app = App::with(event());
    app.model.set_course_id(Some(course_id()));
    app.model.enter(stage);
    app.model.set_tool(Tool::Select);
    app
}

fn select_leg(app: &mut App) {
    app.click(45.0, -33.0);
    assert_eq!(app.model.selection(), Some(&Selection::Leg { from: CourseControlID::new("cc1"), to: CourseControlID::new("cc2") }));
}

fn drag_bend_without_release(app: &mut App) {
    app.drag_through(&[point(40.0, -36.0), point(40.0, -37.0), point(40.0, -40.0), point(40.0, -44.0)], false);
}

#[test]
fn bending_a_leg_in_stage_three_lightens_the_white_until_the_release() {
    let mut app = opened(Stage::WhiteAndSpecial);
    select_leg(&mut app);
    assert!(!app.model.lightens_white());
    drag_bend_without_release(&mut app);
    assert!(app.model.lightens_white());
    app.model.press_up();
    assert!(!app.model.lightens_white());
}

#[test]
fn bending_a_leg_outside_stage_three_or_dragging_without_a_bend_keeps_the_white() {
    let mut app = opened(Stage::Course);
    select_leg(&mut app);
    drag_bend_without_release(&mut app);
    assert!(!app.model.lightens_white());
    app.model.press_up();

    let mut app = opened(Stage::WhiteAndSpecial);
    app.drag_through(&[point(60.0, -55.0), point(62.0, -55.0), point(66.0, -55.0)], false);
    assert!(!app.model.lightens_white());
    app.model.press_up();
    assert!(!app.model.lightens_white());
}

#[test]
fn the_selected_section_outline_holds_its_shape_while_a_leg_is_dragged() {
    let mut app = opened(Stage::WhiteAndSpecial);
    select_leg(&mut app);
    app.model.select_mask_section(Some(section()));
    let before = app.model.selected_mask_outline().expect("the outline of the corridor");
    assert!(!before.is_empty());
    drag_bend_without_release(&mut app);
    assert!(app.model.is_previewing());
    assert_eq!(app.model.selected_mask_outline(), Some(before.clone()));
    app.model.press_up();
    let after = app.model.selected_mask_outline().expect("the outline of the corridor");
    assert_ne!(after, before);

    app.model.enter(Stage::Course);
    assert_eq!(app.model.selected_mask_outline(), None);
}

#[test]
fn the_chosen_rows_mark_their_controls_only_in_stage_three() {
    let mut unmasked = event();
    unmasked.courses[0].mask = Some(CourseMask::default());
    let mut app = App::with(unmasked);
    app.model.set_course_id(Some(course_id()));
    app.model.enter(Stage::WhiteAndSpecial);
    app.model.click_mask_row(1, MaskRowHalf::Upper, false);
    app.model.click_mask_row(3, MaskRowHalf::Upper, true);
    let rows = app.model.mask_rows().expect("chosen rows");
    assert_eq!((rows.first.raw_value(), rows.last.raw_value()), ("cc1", "cc3"));
    assert_eq!(app.model.mask_row_points(), vec![MapPoint { x: 30.0, y: -30.0 }, MapPoint { x: 50.0, y: -30.0 }, MapPoint { x: 70.0, y: -30.0 }]);
    app.model.enter(Stage::Course);
    assert!(app.model.mask_row_points().is_empty());
}
