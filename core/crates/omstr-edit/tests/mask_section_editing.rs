#[path = "../../omstr-model/tests/support/mask_oracle.rs"]
mod mask_oracle;
mod mask_support;

use std::collections::HashSet;

use mask_support::{assert_white_follows_the_definition, ids, MaskCaseGenerator, SampleParts, CHANGE_NAMES};
use omstr_edit::event_editing::{add_control, delete_control, insert_into, move_control, remove_from_course};
use omstr_edit::fork_editing::{make_loop, remove_element, ElementContainer, ElementLocation};
use omstr_edit::leg_editing::{add_bend, curve_leg, move_bend};
use omstr_edit::mask_editing::{
    add_mask_edit, add_mask_section, move_mask_edit, remove_mask_edit, remove_mask_section, set_keep_clear, set_mask_edit_enabled,
    set_white_opacity, update_mask_edit, update_mask_section, MaskEditError,
};
use omstr_edit::mask_notices::{mask_notices, MaskNoticeKind};
use omstr_model::course_mask::{
    CourseMask, LengthUnit, MapLength, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle,
};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::mask_sections::MaskSectionProblem;
use omstr_model::primitives::{EntityID, MapPoint, MapRect};
use omstr_model::project_format::ProjectFormat;

fn course_id() -> CourseID {
    CourseID::new("k")
}

fn cc(index: usize) -> CourseControlID {
    CourseControlID::new(format!("cc{index}"))
}

fn straight(count: usize, keep_clear: MapLength) -> Event {
    let mut event = Event::new("E", 10000);
    event.controls = (0..count)
        .map(|index| {
            Control::new(ControlID::new(format!("c{index}")), (31 + index).to_string(), ControlKind::Control, MapPoint::new(20.0 + 30.0 * index as f64, -100.0))
        })
        .collect();
    let mut course = Course::new(course_id(), "K", 10000);
    course.elements = (0..count).map(|index| CourseElement::Control(CourseControl::new(cc(index), ControlID::new(format!("c{index}"))))).collect();
    course.print_area = Some(MapRect::new(0.0, -200.0, 200.0, 0.0));
    course.mask = Some(CourseMask { keep_clear, ..CourseMask::default() });
    event.courses = vec![course];
    event
}

fn plain(count: usize) -> Event {
    straight(count, CourseMask::DEFAULT_KEEP_CLEAR)
}

fn new_section(first: usize, last: usize, style: MaskStyle) -> MaskSection {
    MaskSection::new(EntityID::from_random_bytes(ids()), cc(first), cc(last), style)
}

fn new_edit(operation: MaskEditOperation, shape: MaskShape) -> MaskEdit {
    MaskEdit { id: EntityID::from_random_bytes(ids()), operation, shape, is_enabled: true }
}

fn circle(x: f64, y: f64, radius: f64) -> MaskShape {
    MaskShape::Circle { center: MapPoint::new(x, y), radius }
}

fn mask(event: &Event) -> CourseMask {
    event.course(&course_id()).and_then(|course| course.mask.clone()).unwrap()
}

fn sections(event: &Event) -> Vec<MaskSection> {
    mask(event).sections
}

fn location(event: &Event, index: usize) -> ElementLocation {
    ElementLocation::new(ElementContainer::Course(course_id()), event.course(&course_id()).unwrap().top_level_index(&cc(index)).unwrap())
}

#[test]
fn sections_and_edits_are_added_changed_reordered_toggled_and_removed() {
    let mut event = plain(6);
    let window = add_mask_section(&mut event, new_section(0, 1, MaskStyle::Window), &course_id()).unwrap();
    let corridor = add_mask_section(&mut event, new_section(3, 5, MaskStyle::Corridor), &course_id()).unwrap();
    update_mask_section(&mut event, &corridor, &course_id(), |section| {
        section.width = MapLength::metres(150.0);
        section.style = MaskStyle::Window;
    })
    .unwrap();
    assert_eq!(sections(&event).iter().map(|section| section.style).collect::<Vec<_>>(), [MaskStyle::Window, MaskStyle::Window]);
    assert_eq!(sections(&event)[1].width, MapLength::metres(150.0));
    let grow = add_mask_edit(&mut event, new_edit(MaskEditOperation::AddToWhiteRange, circle(10.0, -10.0, 5.0)), &course_id(), None).unwrap();
    let white = add_mask_edit(
        &mut event,
        new_edit(MaskEditOperation::AddWhite, MaskShape::Rectangle(MapRect::new(0.0, -5.0, 5.0, 0.0))),
        &course_id(),
        None,
    )
    .unwrap();
    let triangle = MaskShape::Polygon(vec![MapPoint::new(0.0, 0.0), MapPoint::new(5.0, 0.0), MapPoint::new(0.0, -5.0)]);
    let first = add_mask_edit(&mut event, new_edit(MaskEditOperation::RemoveWhite, triangle), &course_id(), Some(0)).unwrap();
    let edit_ids = |event: &Event| mask(event).edits.iter().map(|edit| edit.id.clone()).collect::<Vec<_>>();
    assert_eq!(edit_ids(&event), [first.clone(), grow.clone(), white.clone()]);
    move_mask_edit(&mut event, &first, 2, &course_id()).unwrap();
    assert_eq!(edit_ids(&event), [grow.clone(), white.clone(), first.clone()]);
    set_mask_edit_enabled(&mut event, &white, false, &course_id()).unwrap();
    assert_eq!(mask(&event).edits.iter().map(|edit| edit.is_enabled).collect::<Vec<_>>(), [true, false, true]);
    update_mask_edit(&mut event, &grow, &course_id(), |edit| {
        edit.operation = MaskEditOperation::RemoveFromWhiteRange;
        edit.id = MaskEditID::new("other");
    })
    .unwrap();
    assert_eq!(mask(&event).edits[0].id, grow);
    assert_eq!(mask(&event).edits[0].operation, MaskEditOperation::RemoveFromWhiteRange);
    remove_mask_edit(&mut event, &white, &course_id()).unwrap();
    remove_mask_section(&mut event, &window, &course_id()).unwrap();
    assert_eq!(sections(&event).iter().map(|section| section.id.clone()).collect::<Vec<_>>(), [corridor]);
    set_white_opacity(&mut event, 40.0, &course_id()).unwrap();
    set_keep_clear(&mut event, MapLength::metres(20.0), &course_id()).unwrap();
    assert_eq!(mask(&event).white_opacity_percent, 40.0);
    assert_eq!(mask(&event).keep_clear, MapLength::metres(20.0));
}

#[test]
fn invalid_sections_and_values_are_refused_without_changing_the_event() {
    let mut event = plain(6);
    let section = add_mask_section(&mut event, new_section(1, 3, MaskStyle::Window), &course_id()).unwrap();
    let before = event.clone();
    assert!(add_mask_section(&mut event, new_section(2, 4, MaskStyle::Corridor), &course_id()).is_err());
    assert!(add_mask_section(&mut event, new_section(5, 4, MaskStyle::Corridor), &course_id()).is_err());
    let nowhere = MaskSection::new(EntityID::from_random_bytes(ids()), CourseControlID::new("nowhere"), cc(4), MaskStyle::Corridor);
    assert!(add_mask_section(&mut event, nowhere, &course_id()).is_err());
    assert!(update_mask_section(&mut event, &section, &course_id(), |section| section.radius = MapLength::metres(0.0)).is_err());
    assert_eq!(
        update_mask_section(&mut event, &MaskSectionID::new("missing"), &course_id(), |section| section.style = MaskStyle::Corridor),
        Err(MaskEditError::NoSuchSection)
    );
    assert_eq!(set_white_opacity(&mut event, 120.0, &course_id()), Err(MaskEditError::OpacityOutOfRange(120.0)));
    assert_eq!(remove_mask_edit(&mut event, &MaskEditID::new("missing"), &course_id()), Err(MaskEditError::NoSuchEdit));
    assert_eq!(event, before);
}

#[test]
fn moving_start_to_one_onto_four_to_six_one_end_at_a_time_is_refused_either_way() {
    let mut event = plain(8);
    let moved = add_mask_section(&mut event, new_section(0, 1, MaskStyle::Window), &course_id()).unwrap();
    add_mask_section(&mut event, new_section(2, 3, MaskStyle::Window), &course_id()).unwrap();
    let mut end_first = event.clone();
    let refused = update_mask_section(&mut end_first, &moved, &course_id(), |section| section.last = cc(6));
    assert!(matches!(refused, Err(MaskEditError::InvalidSection(MaskSectionProblem::Overlapping { .. }))), "{refused:?}");
    let mut start_first = event.clone();
    let refused = update_mask_section(&mut start_first, &moved, &course_id(), |section| section.first = cc(4));
    assert!(matches!(refused, Err(MaskEditError::InvalidSection(MaskSectionProblem::Reversed { .. }))), "{refused:?}");
    assert_eq!(end_first, event);
    assert_eq!(start_first, event);
}

#[test]
fn removing_a_boundary_control_moves_the_boundary_inward_and_drops_an_emptied_section() {
    let mut event = plain(7);
    add_mask_section(&mut event, new_section(1, 4, MaskStyle::Window), &course_id()).unwrap();
    add_mask_section(&mut event, new_section(5, 5, MaskStyle::Corridor), &course_id()).unwrap();
    remove_from_course(&mut event, &cc(1), &course_id()).unwrap();
    assert_eq!(sections(&event).iter().map(|section| section.first.clone()).collect::<Vec<_>>(), [cc(2), cc(5)]);
    delete_control(&mut event, &ControlID::new("c4"));
    assert_eq!(sections(&event).iter().map(|section| section.last.clone()).collect::<Vec<_>>(), [cc(3), cc(5)]);
    let at = location(&event, 5);
    remove_element(&mut event, &at).unwrap();
    assert_eq!(sections(&event).len(), 1);
    let at = location(&event, 2);
    make_loop(&mut event, &at, 2, &mut ids).unwrap();
    assert!(sections(&event).is_empty());
    assert!(event.mask_section_problems().is_empty());
}

type Change = Box<dyn Fn(&mut Event)>;

#[test]
fn edits_survive_every_kind_of_course_edit_and_saving() {
    let mut event = straight(6, MapLength::metres(50.0));
    add_mask_section(&mut event, new_section(0, 2, MaskStyle::Window), &course_id()).unwrap();
    let corridor = add_mask_section(&mut event, new_section(3, 4, MaskStyle::Corridor), &course_id()).unwrap();
    let edits = [
        (MaskEditOperation::AddToWhiteRange, MaskShape::Rectangle(MapRect::new(150.0, -190.0, 195.0, -150.0))),
        (MaskEditOperation::RemoveFromWhiteRange, circle(30.0, -60.0, 12.0)),
        (
            MaskEditOperation::AddWhite,
            MaskShape::Polygon(vec![MapPoint::new(60.0, -95.0), MapPoint::new(90.0, -95.0), MapPoint::new(75.0, -80.0)]),
        ),
        (MaskEditOperation::RemoveWhite, circle(120.0, -130.0, 10.0)),
    ];
    for (operation, shape) in edits {
        add_mask_edit(&mut event, new_edit(operation, shape), &course_id(), None).unwrap();
    }
    let edits = mask(&event).edits;
    let c = |name: &str| ControlID::new(name);
    let corridor_for_range = corridor.clone();
    let corridor_for_style = corridor.clone();
    let corridor_for_size = corridor.clone();
    let changes: Vec<(&str, Change)> = vec![
        ("move a control", Box::new(move |event| move_control(event, &c("c2"), MapPoint::new(85.0, -120.0)).unwrap())),
        (
            "bend a leg",
            Box::new(move |event| {
                let index = add_bend(event, &c("c3"), &c("c4"), &course_id(), MapPoint::new(125.0, -100.0), &mut ids).unwrap();
                move_bend(event, &c("c3"), &c("c4"), &course_id(), index, MapPoint::new(125.0, -140.0), &mut ids).unwrap();
            }),
        ),
        ("curve a leg", Box::new(move |event| curve_leg(event, &c("c0"), &c("c1"), &course_id(), MapPoint::new(35.0, -80.0), &mut ids).unwrap())),
        (
            "add a control",
            Box::new(|event| {
                let added = add_control(event, ControlKind::Control, MapPoint::new(100.0, -60.0), None, &mut ids);
                insert_into(event, &added, &course_id(), Some(4), &mut ids).unwrap();
            }),
        ),
        ("remove a control", Box::new(|event| remove_from_course(event, &cc(1), &course_id()).unwrap())),
        (
            "change the section's range",
            Box::new(move |event| update_mask_section(event, &corridor_for_range, &course_id(), |section| section.last = cc(5)).unwrap()),
        ),
        (
            "change the section's style",
            Box::new(move |event| update_mask_section(event, &corridor_for_style, &course_id(), |section| section.style = MaskStyle::Window).unwrap()),
        ),
        (
            "change R and W",
            Box::new(move |event| {
                update_mask_section(event, &corridor_for_size, &course_id(), |section| {
                    section.radius = MapLength::metres(120.0);
                    section.width = MapLength::new(4.0, LengthUnit::PrintMillimetres);
                })
                .unwrap()
            }),
        ),
    ];
    assert_eq!(changes.len(), 8);
    for (name, change) in changes {
        let mut edited = event.clone();
        change(&mut edited);
        assert_ne!(edited, event, "{name}");
        assert_eq!(mask(&edited).edits, edits, "{name}");
        assert_white_follows_the_definition(&edited, &course_id(), name, 400, 7);
        let reopened = ProjectFormat::decode(&ProjectFormat::encode(&edited).unwrap()).unwrap();
        assert_eq!(reopened, edited, "{name}");
        assert_eq!(mask(&reopened).edits, edits, "{name}");
        event = edited;
    }
}

const RANDOM_CHANGES: SampleParts = SampleParts { count: 60, parts: 4 };

struct RandomChange {
    seed: u64,
    course: CourseID,
    name: &'static str,
    edits: Vec<MaskEdit>,
    edited: Event,
}

fn make_random_changes() -> Vec<Vec<RandomChange>> {
    let mut generator = MaskCaseGenerator::new(0x4544_4954);
    (0..RANDOM_CHANGES.count)
        .map(|_| {
            let sample = generator.make();
            let mut event = sample.event;
            let id = sample.course_id;
            for edit in generator.edits() {
                add_mask_edit(&mut event, edit, &id, None).unwrap();
            }
            let edits = mask_of(&event, &id).edits;
            let mut changes = Vec::new();
            for _ in 0..4 {
                let mut edited = event.clone();
                let Ok(name) = generator.change(&mut edited, &id) else { continue };
                changes.push(RandomChange { seed: sample.seed, course: id.clone(), name, edits: edits.clone(), edited: edited.clone() });
                event = edited;
            }
            changes
        })
        .collect()
}

fn mask_of(event: &Event, id: &CourseID) -> CourseMask {
    event.course(id).and_then(|course| course.mask.clone()).unwrap()
}

fn check_random_changes(part: usize) {
    let all = make_random_changes();
    let chosen: Vec<&RandomChange> = all[RANDOM_CHANGES.range(part)].iter().flatten().collect();
    assert!(!chosen.is_empty());
    for change in chosen {
        let label = format!("seed {} {}", change.seed, change.name);
        assert_eq!(mask_of(&change.edited, &change.course).edits, change.edits, "{label}");
        assert!(change.edited.mask_section_problems().is_empty(), "{label}");
        assert_white_follows_the_definition(&change.edited, &change.course, &label, 120, change.seed);
        assert_eq!(ProjectFormat::decode(&ProjectFormat::encode(&change.edited).unwrap()).unwrap(), change.edited, "{label}");
    }
}

#[test]
fn random_changes_make_every_kind_of_change() {
    let names: HashSet<&str> = make_random_changes().iter().flatten().map(|change| change.name).collect();
    assert_eq!(names, CHANGE_NAMES.into_iter().collect::<HashSet<_>>());
}

#[test]
fn random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part1() {
    check_random_changes(1);
}

#[test]
fn random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part2() {
    check_random_changes(2);
}

#[test]
fn random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part3() {
    check_random_changes(3);
}

#[test]
fn random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part4() {
    check_random_changes(4);
}

#[test]
fn every_part_of_the_random_changes_has_its_own_test() {
    let parts: Vec<std::ops::Range<usize>> = (1..=RANDOM_CHANGES.parts).map(|part| RANDOM_CHANGES.range(part)).collect();
    assert_eq!(parts, vec![0..15, 15..30, 30..45, 45..60]);
}

#[test]
fn notices_name_add_white_edits_that_cover_sections_or_kept_areas_in_every_course_sharing_the_control() {
    let mut event = straight(6, MapLength::metres(50.0));
    add_mask_section(&mut event, new_section(0, 2, MaskStyle::Window), &course_id()).unwrap();
    add_mask_edit(&mut event, new_edit(MaskEditOperation::AddWhite, circle(100.0, -170.0, 8.0)), &course_id(), None).unwrap();
    assert!(mask_notices(&event).is_empty());
    let over_control = add_mask_edit(&mut event, new_edit(MaskEditOperation::AddWhite, circle(50.0, -100.0, 3.0)), &course_id(), None).unwrap();
    let over_route = add_mask_edit(&mut event, new_edit(MaskEditOperation::AddWhite, circle(20.0, -105.0, 2.0)), &course_id(), None).unwrap();
    add_mask_edit(&mut event, new_edit(MaskEditOperation::AddWhite, circle(125.0, -102.0, 2.0)), &course_id(), None).unwrap();
    add_mask_edit(&mut event, new_edit(MaskEditOperation::RemoveWhite, circle(125.0, -102.0, 3.0)), &course_id(), None).unwrap();
    let found: Vec<(MaskEditID, MaskNoticeKind)> = mask_notices(&event).into_iter().map(|notice| (notice.edit, notice.kind)).collect();
    assert_eq!(
        found,
        vec![
            (over_control.clone(), MaskNoticeKind::WhitensSectionControl),
            (over_control.clone(), MaskNoticeKind::WhitensSectionRoute),
            (over_route.clone(), MaskNoticeKind::WhitensSectionRoute),
        ]
    );
    set_mask_edit_enabled(&mut event, &over_control, false, &course_id()).unwrap();
    set_mask_edit_enabled(&mut event, &over_route, false, &course_id()).unwrap();
    assert!(mask_notices(&event).is_empty());

    let mut other = Course::new(CourseID::new("other"), "Other", 10000);
    other.elements = vec![
        CourseElement::Control(CourseControl::new(CourseControlID::new("o1"), ControlID::new("c5"))),
        CourseElement::Control(CourseControl::new(CourseControlID::new("o2"), ControlID::new("c4"))),
    ];
    other.print_area = Some(MapRect::new(0.0, -200.0, 200.0, 0.0));
    other.mask = Some(CourseMask {
        sections: vec![MaskSection::new(EntityID::from_random_bytes(ids()), CourseControlID::new("o1"), CourseControlID::new("o1"), MaskStyle::Window)],
        edits: vec![MaskEdit { id: MaskEditID::new("other-white"), operation: MaskEditOperation::AddWhite, shape: circle(100.0, -150.0, 6.0), is_enabled: true }],
        ..CourseMask::default()
    });
    event.courses.push(other);
    assert!(mask_notices(&event).is_empty());
    move_control(&mut event, &ControlID::new("c4"), MapPoint::new(100.0, -150.0)).unwrap();
    let notices = mask_notices(&event);
    assert_eq!(notices.iter().map(|notice| notice.course.clone()).collect::<Vec<_>>(), [CourseID::new("other")]);
    assert_eq!(notices.iter().map(|notice| notice.kind).collect::<Vec<_>>(), [MaskNoticeKind::WhitensKeptClearArea]);
    assert!(notices[0].message().starts_with("Other: "));
    move_control(&mut event, &ControlID::new("c4"), MapPoint::new(20.0, -10.0)).unwrap();
    assert!(mask_notices(&event).is_empty());
}

#[test]
fn mask_edit_errors_read_as_the_swift_texts() {
    let section = MaskSectionID::new("s");
    let texts = [
        (MaskEditError::NoSuchSection, "そのマスク区間はもうありません"),
        (MaskEditError::NoSuchEdit, "その手修正はもうありません"),
        (
            MaskEditError::InvalidSection(MaskSectionProblem::BoundaryNotOnCourse { course: course_id(), section: section.clone() }),
            "マスク区間の始めか終わりが、コースのコントロールではありません",
        ),
        (MaskEditError::InvalidSection(MaskSectionProblem::Reversed { course: course_id(), section: section.clone() }), "マスク区間の終わりが始めより前にあります"),
        (
            MaskEditError::InvalidSection(MaskSectionProblem::Overlapping { course: course_id(), first: section.clone(), second: section.clone() }),
            "マスク区間がほかのマスク区間と重なります",
        ),
        (MaskEditError::OpacityOutOfRange(120.0), "白の濃さは 0〜100 % で決めます"),
        (MaskEditError::NonPositiveLength(MapLength::metres(0.0)), "長さは 0 より大きくします"),
    ];
    assert_eq!(texts.len(), 7);
    for (error, text) in texts {
        assert_eq!(error.error_description(), text);
    }
}
