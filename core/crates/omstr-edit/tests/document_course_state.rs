mod support;

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::fork_editing::{insert_at, insert_fork, ElementContainer, ElementLocation};
use omstr_edit::insertion_anchor::{AnchorPosition, InsertionAnchor};
use omstr_edit::leg_editing::bends;
use omstr_edit::map_press::{PendingPress, PressInput};
use omstr_edit::picking::{CourseDisplay, Selection};
use omstr_edit::press_rules::{PressGesture, PressTarget, Stage};
use omstr_edit::selection_group::SelectionGroup;
use omstr_edit::tool::Tool;
use omstr_model::course_mask::{CourseMask, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapRect;
use omstr_model::variations::Variation;
use support::{ids, point, App, HARNESS_TOLERANCE};

fn masked_event() -> Event {
    let mut event = Event::new("Mask", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0), (90.0, -30.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), ControlKind::Control, point(*x, *y)))
        .collect();
    let mut course = Course::new(CourseID::new("masked"), "Masked", 10000);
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
            edit("shrink", MaskEditOperation::RemoveFromWhiteRange, MaskShape::Circle { center: point(20.0, -10.0), radius: 4.0 }),
            edit("white", MaskEditOperation::AddWhite, MaskShape::Polygon(vec![point(40.0, -55.0), point(60.0, -55.0), point(50.0, -45.0)])),
            edit("clear", MaskEditOperation::RemoveWhite, MaskShape::Circle { center: point(80.0, -5.0), radius: 3.0 }),
        ],
        ..CourseMask::default()
    });
    event.courses = vec![course];
    event
}

fn masked_app() -> App {
    let mut app = App::with(masked_event());
    app.model.set_course_id(Some(CourseID::new("masked")));
    app.model.enter(Stage::Course);
    app
}

fn edits(app: &App) -> Vec<MaskEdit> {
    app.course().mask.unwrap().edits
}

#[test]
fn course_edits_undo_without_touching_the_edit_list() {
    let mut app = masked_app();
    let original = app.model.event().clone();
    let before = edits(&app);

    app.model.set_tool(Tool::Select);
    app.drag(point(50.0, -30.0), point(50.0, -40.0));
    assert_eq!(app.model.event().control(&ControlID::new("c2")).unwrap().position, point(50.0, -40.0));
    assert_eq!(edits(&app), before);
    app.click(80.0, -30.0);
    let plus = app.pluses()[0].position;
    app.drag(plus, point(plus.x, plus.y + 10.0));
    let course = CourseID::new("masked");
    assert_eq!(bends(app.model.event(), &ControlID::new("c3"), &ControlID::new("c4"), &course).len(), 1);
    assert_eq!(edits(&app), before);

    app.model.undo();
    assert!(bends(app.model.event(), &ControlID::new("c3"), &ControlID::new("c4"), &course).is_empty());
    assert_eq!(edits(&app), before);
    app.model.undo();
    assert_eq!(app.model.event(), &original);

    app.model.redo();
    app.model.redo();
    assert_eq!(app.model.event().control(&ControlID::new("c2")).unwrap().position, point(50.0, -40.0));
    assert_eq!(bends(app.model.event(), &ControlID::new("c3"), &ControlID::new("c4"), &course).len(), 1);
}

fn pressed_leg(app: &mut App, x: f64, y: f64) -> omstr_edit::press_rules::Press {
    let pending = app.model.begin_press(&PressInput::new(point(x, y), HARNESS_TOLERANCE));
    assert_eq!(pending.target, PressTarget::Leg, "({x}, {y})");
    app.model.press(&pending, PressGesture::Click)
}

#[test]
fn a_leg_inside_a_mask_section_is_flagged_and_one_outside_is_not() {
    let mut app = masked_app();
    let inside = pressed_leg(&mut app, 80.0, -30.0);
    assert!(inside.leg_inside_section);
    assert!(!inside.leg_off_main_line);
    let outside = pressed_leg(&mut app, 40.0, -30.0);
    assert!(!outside.leg_inside_section);
    assert!(!outside.leg_off_main_line);
}

#[test]
fn a_leg_inside_a_section_whose_ends_are_reversed_is_still_inside() {
    let mut event = masked_event();
    let section = &mut event.courses[0].mask.as_mut().unwrap().sections[1];
    section.first = CourseControlID::new("cc4");
    section.last = CourseControlID::new("cc3");
    let mut app = App::with(event);
    app.model.set_course_id(Some(CourseID::new("masked")));
    app.model.enter(Stage::Course);
    assert!(pressed_leg(&mut app, 80.0, -30.0).leg_inside_section);
}

struct ForkedWithLead {
    event: Event,
    course: CourseID,
    start: CourseControlID,
    lead: CourseControlID,
    up: CourseControlID,
}

fn forked_with_lead() -> ForkedWithLead {
    let mut event = Event::new("E", 10000);
    let course = add_course(&mut event, "A", 10000, &mut ids);
    let start_control = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
    let lead_control = add_control(&mut event, ControlKind::Control, point(50.0, 0.0), None, &mut ids);
    let up_control = add_control(&mut event, ControlKind::Control, point(100.0, 50.0), None, &mut ids);
    let down_control = add_control(&mut event, ControlKind::Control, point(100.0, -50.0), None, &mut ids);
    let finish_control = add_control(&mut event, ControlKind::Finish, point(200.0, 0.0), None, &mut ids);
    let start = insert_into(&mut event, &start_control, &course, None, &mut ids).unwrap();
    let lead = insert_into(&mut event, &lead_control, &course, None, &mut ids).unwrap();
    insert_into(&mut event, &finish_control, &course, None, &mut ids).unwrap();
    let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course.clone()), 2), 2, &mut ids).unwrap();
    let branches: Vec<_> = event.fork(&fork).unwrap().branches.iter().map(|branch| branch.id.clone()).collect();
    let up = insert_at(&mut event, &up_control, &ElementLocation::new(ElementContainer::Branch(branches[0].clone()), 0), &mut ids).unwrap();
    insert_at(&mut event, &down_control, &ElementLocation::new(ElementContainer::Branch(branches[1].clone()), 0), &mut ids).unwrap();
    let index = event.courses.iter().position(|candidate| candidate.id == course).unwrap();
    event.courses[index].mask = Some(CourseMask {
        sections: vec![MaskSection::new(MaskSectionID::new("s"), start.clone(), lead.clone(), MaskStyle::Window)],
        ..CourseMask::default()
    });
    ForkedWithLead { event, course, start, lead, up }
}

fn press_on(app: &App, picked: Selection) -> omstr_edit::press_rules::Press {
    let mut pending = PendingPress::new(&PressInput::new(point(25.0, 0.0), HARNESS_TOLERANCE), PressTarget::Leg);
    pending.picked = Some(picked);
    app.model.press(&pending, PressGesture::Click)
}

#[test]
fn the_overview_of_a_forked_course_cannot_edit_the_mask_so_no_leg_is_inside_a_section() {
    let f = forked_with_lead();
    let mut app = App::with(f.event.clone());
    app.model.set_course_id(Some(f.course.clone()));
    app.model.enter(Stage::Course);
    let lead_leg = Selection::Leg { from: f.start.clone(), to: f.lead.clone() };

    app.model.set_course_display(CourseDisplay::Variation);
    assert_eq!(app.model.mask_editable_course_id(), Some(f.course.clone()));
    assert!(press_on(&app, lead_leg.clone()).leg_inside_section);

    app.model.set_course_display(CourseDisplay::Overview);
    assert_eq!(app.model.mask_editable_course_id(), None);
    assert!(!press_on(&app, lead_leg).leg_inside_section);
}

#[test]
fn a_leg_with_an_end_inside_a_fork_is_off_the_main_line() {
    let f = forked_with_lead();
    let mut app = App::with(f.event.clone());
    app.model.set_course_id(Some(f.course.clone()));
    app.model.enter(Stage::Course);
    app.model.set_course_display(CourseDisplay::Variation);
    let into_branch = press_on(&app, Selection::Leg { from: f.lead.clone(), to: f.up.clone() });
    assert!(into_branch.leg_off_main_line);
    assert!(!into_branch.leg_inside_section);
    assert!(!press_on(&app, Selection::Leg { from: f.start.clone(), to: f.lead.clone() }).leg_off_main_line);
}

#[test]
fn changing_the_course_drops_the_selection_group_card_insertion_target_and_preferred_variation() {
    let event = support::two_courses();
    let first = event.courses[0].id.clone();
    let second = event.courses[1].id.clone();
    let placed = event.courses[0].course_controls()[1].id.clone();
    let others = [event.courses[0].course_controls()[1].id.clone(), event.courses[0].course_controls()[2].id.clone()];
    let mut app = App::with(event);

    app.model.set_course_id(Some(first.clone()));
    app.model.open_card_on(Selection::Control(placed.clone()));
    app.model.set_insertion_target(Some(InsertionAnchor::new(ElementContainer::Course(first.clone()), AnchorPosition::Start)));
    app.model.set_preferred_variation(Some(Variation::straight()));
    assert!(app.model.selection().is_some() && app.model.card().is_some());
    app.model.set_course_id(Some(second.clone()));
    assert_eq!(app.model.selection(), None);
    assert_eq!(app.model.card(), None);
    assert_eq!(app.model.insertion_target(), None);
    assert_eq!(app.model.preferred_variation(), None);

    app.model.set_course_id(Some(first.clone()));
    app.model.show_group(SelectionGroup::new(others.iter().cloned().map(Selection::Control).collect()));
    assert!(app.model.group().is_group());
    app.model.step_course(1);
    assert_eq!(app.model.course_id(), Some(&second));
    assert!(app.model.group().members().is_empty());
    assert_eq!(app.model.card(), None);
}

#[test]
fn setting_a_selection_drops_the_group() {
    let event = support::two_courses();
    let first = event.courses[0].id.clone();
    let members: Vec<Selection> = event.courses[0].course_controls()[1..3].iter().map(|placed| Selection::Control(placed.id.clone())).collect();
    let mut app = App::with(event);
    app.model.set_course_id(Some(first));
    app.model.show_group(SelectionGroup::new(members.clone()));
    assert_eq!(app.model.group().members(), members.as_slice());
    app.model.set_selection(Some(members[0].clone()));
    assert!(app.model.group().members().is_empty());
}
