mod support;

use omstr_edit::document_state::pages::{PageArrival, SidebarPage};
use omstr_edit::document_state::sheets::CanvasMode;
use omstr_edit::document_state::DocumentState;
use omstr_edit::mask_notices::{mask_notices, MaskNoticeKind};
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_editing::{add_sheet, add_window, NewWindow};
use omstr_model::course_mask::{CourseMask, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::PaperPoint;
use support::{ids, state, with_sheet_context};

fn escape_model() -> DocumentState {
    let course_id = CourseID::new("a");
    let mut event = Event::new("Esc", 10000);
    let spots = [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("f", ControlKind::Finish, 6.0, -55.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut course = Course::new(course_id.clone(), "A", 10000);
    course.elements = spots.iter().map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("a-{id}")), ControlID::new(*id)))).collect();
    event.courses = vec![course];
    let sheet = add_sheet(&mut event, &mut ids);
    with_sheet_context(|context| add_window(&mut event, &sheet, NewWindow { course: Some(&course_id), range: None, at: Some(PaperPoint::new(70.0, 100.0)) }, context, &mut ids)).unwrap();
    let window = event.sheets[0].windows[0].id.clone();
    let mut model = state(event);
    model.set_course_id(Some(course_id));
    model.change_stage(Stage::Output, SidebarPage::Controls, PageArrival::new(SidebarPage::PrintArea));
    model.open_sheet_page(&sheet, CanvasMode::Paper);
    model.select_window(Some(&window), None, SidebarPage::Sheets);
    model
}

#[test]
fn escape_closes_the_rows_a_selection_opened_but_keeps_the_pressed_sheet_row() {
    let mut model = escape_model();
    let sheet = model.open_sheet_id().cloned().unwrap();
    assert!(model.selected_window().is_some());
    model.escape_from_canvas(SidebarPage::Sheets);
    assert_eq!(model.selected_window(), None);
    for _ in 0..4 {
        model.escape_from_canvas(SidebarPage::Sheets);
    }
    assert_eq!(model.open_sheet_id(), Some(&sheet));
}

fn masked_event() -> Event {
    let course_id = CourseID::new("masked");
    let mut event = Event::new("Mask", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0), (90.0, -30.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), ControlKind::Control, MapPoint::new(*x, *y)))
        .collect();
    let mut course = Course::new(course_id, "Masked", 10000);
    course.elements = (0..5).map(|index| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("cc{index}")), ControlID::new(format!("c{index}"))))).collect();
    course.print_area = Some(MapRect::new(0.0, -60.0, 100.0, 0.0));
    let edit = |id: &str, operation, shape| MaskEdit { id: MaskEditID::new(id), operation, shape, is_enabled: true };
    course.mask = Some(CourseMask {
        sections: vec![
            MaskSection::new(MaskSectionID::new("w"), CourseControlID::new("cc0"), CourseControlID::new("cc1"), MaskStyle::Window),
            MaskSection::new(MaskSectionID::new("k"), CourseControlID::new("cc3"), CourseControlID::new("cc4"), MaskStyle::Corridor),
        ],
        edits: vec![
            edit("grow", MaskEditOperation::AddToWhiteRange, MaskShape::Rectangle(MapRect::new(80.0, -60.0, 100.0, -50.0))),
            edit("shrink", MaskEditOperation::RemoveFromWhiteRange, MaskShape::Circle { center: MapPoint::new(20.0, -10.0), radius: 4.0 }),
            edit("white", MaskEditOperation::AddWhite, MaskShape::Polygon(vec![MapPoint::new(40.0, -55.0), MapPoint::new(60.0, -55.0), MapPoint::new(50.0, -45.0)])),
            edit("clear", MaskEditOperation::RemoveWhite, MaskShape::Circle { center: MapPoint::new(80.0, -5.0), radius: 3.0 }),
        ],
        ..CourseMask::default()
    });
    event.courses = vec![course];
    event
}

#[test]
fn the_model_lists_notices_for_add_white_edits_over_the_sections() {
    let course_id = CourseID::new("masked");
    let mut model = state(masked_event());
    model.set_course_id(Some(course_id.clone()));
    assert!(mask_notices(model.event()).is_empty());
    let over = MaskEdit { id: MaskEditID::new("over"), operation: MaskEditOperation::AddWhite, shape: MaskShape::Circle { center: MapPoint::new(30.0, -30.0), radius: 10.0 }, is_enabled: true };
    model.add_mask_edit(over, &course_id, None);
    let kinds: Vec<MaskNoticeKind> = mask_notices(model.event()).into_iter().map(|notice| notice.kind).collect();
    assert_eq!(kinds, vec![MaskNoticeKind::WhitensSectionControl, MaskNoticeKind::WhitensSectionRoute, MaskNoticeKind::WhitensKeptClearArea]);
    model.undo();
    assert!(mask_notices(model.event()).is_empty());
}
