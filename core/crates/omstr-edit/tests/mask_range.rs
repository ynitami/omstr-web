#![allow(clippy::type_complexity, reason = "期待の表の一行をタプルで並べ、ループの頭で名前を付ける")]

use omstr_edit::mask_editing::{add_mask_section, remove_mask_section, set_white_opacity, update_mask_section, MaskEditError};
use omstr_edit::mask_problems::{mask_problems_added, mask_troubles, MaskTrouble};
use omstr_edit::mask_ranges::{
    end_to_move, mask_range_clash_between, mask_row_indices, mask_section_has_problem, moving_end, MaskRangeMove, MaskSectionEnd,
    MaskShiftClick,
};
use omstr_model::course_mask::{CourseMask, MapLength, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{ForkID, Loop, LoopID};
use omstr_model::mask_sections::MaskSectionProblem;
use omstr_model::primitives::MapPoint;

fn course_id() -> CourseID {
    CourseID::new("k")
}

fn cc(index: usize) -> CourseControlID {
    CourseControlID::new(format!("cc{index}"))
}

fn id(name: &str) -> MaskSectionID {
    MaskSectionID::new(name)
}

fn section(name: &str, first: usize, last: usize) -> MaskSection {
    MaskSection::new(id(name), cc(first), cc(last), MaskStyle::Window)
}

fn course_with(sections: Vec<MaskSection>, controls: usize) -> Course {
    let mut course = Course::new(course_id(), "K", 10000);
    course.elements = (0..controls).map(|index| CourseElement::Control(CourseControl::new(cc(index), ControlID::new(format!("c{index}"))))).collect();
    course.mask = Some(CourseMask { sections, ..CourseMask::default() });
    course
}

fn course(sections: Vec<MaskSection>) -> Course {
    course_with(sections, 8)
}

fn event(sections: Vec<MaskSection>) -> Event {
    let mut event = Event::new("E", 10000);
    event.controls = (0..8)
        .map(|index| Control::new(ControlID::new(format!("c{index}")), (31 + index).to_string(), ControlKind::Control, MapPoint::new(20.0 * index as f64, -50.0)))
        .collect();
    event.courses = vec![course(sections)];
    event
}

fn troubled(sections: Vec<MaskSection>) -> Event {
    let mut event = event(Vec::new());
    event.courses[0].mask = Some(CourseMask { sections, ..CourseMask::default() });
    event
}

fn moved(first: usize, last: usize) -> MaskRangeMove {
    MaskRangeMove::Moved { first: cc(first), last: cc(last) }
}

fn stopped(first: usize, last: usize, by: &str) -> MaskRangeMove {
    MaskRangeMove::Stopped { first: cc(first), last: cc(last), by: id(by) }
}

fn section_bounds(event: &Event) -> Vec<(CourseControlID, CourseControlID)> {
    event.course(&course_id()).unwrap().mask.as_ref().unwrap().sections.iter().map(|section| (section.first.clone(), section.last.clone())).collect()
}

#[test]
fn a_range_can_be_added_when_free_one_row_or_sharing_a_boundary_and_otherwise_names_the_first_clash_in_course_order() {
    let wide = course(vec![section("later", 6, 7), section("b", 2, 5)]);
    let cases: [(&str, usize, usize, Option<&str>); 10] = [
        ("free", 0, 1, None),
        ("one row", 0, 0, None),
        ("shares the start", 1, 2, None),
        ("shares the end", 5, 6, None),
        ("contains another", 1, 6, Some("b")),
        ("contained", 3, 4, Some("b")),
        ("partly overlaps", 4, 6, Some("b")),
        ("the same range", 2, 5, Some("b")),
        ("inside a single row", 3, 3, Some("b")),
        ("spans two, names the earlier in the course", 1, 7, Some("b")),
    ];
    for (name, first, last, expected) in cases {
        assert_eq!(mask_range_clash_between(&wide, &cc(first), &cc(last), None), expected.map(id), "{name}");
    }
    let single = course(vec![section("one", 4, 4)]);
    assert_eq!(mask_range_clash_between(&single, &cc(4), &cc(4), None), Some(id("one")));
    assert_eq!(mask_range_clash_between(&single, &cc(4), &cc(6), None), None);
}

#[test]
fn shift_click_moves_the_start_above_the_end_below_and_the_nearer_end_inside() {
    let wide = course_with(vec![section("s", 2, 5), section("even", 7, 7)], 10);
    let cases: [(&str, &str, usize, MaskShiftClick); 9] = [
        ("above", "s", 0, MaskShiftClick::Move(MaskSectionEnd::First)),
        ("below", "s", 6, MaskShiftClick::Move(MaskSectionEnd::Last)),
        ("inside, nearer the start", "s", 3, MaskShiftClick::Move(MaskSectionEnd::First)),
        ("inside, nearer the end", "s", 4, MaskShiftClick::Move(MaskSectionEnd::Last)),
        ("the start row", "s", 2, MaskShiftClick::EndRow),
        ("the end row", "s", 5, MaskShiftClick::EndRow),
        ("one-row section, above", "even", 6, MaskShiftClick::Move(MaskSectionEnd::First)),
        ("one-row section, below", "even", 9, MaskShiftClick::Move(MaskSectionEnd::Last)),
        ("one-row section, itself", "even", 7, MaskShiftClick::EndRow),
    ];
    for (name, section_id, row, expected) in cases {
        assert_eq!(end_to_move(&wide, &id(section_id), &cc(row)), expected, "{name}");
    }
    let equal = course(vec![section("e", 2, 6)]);
    assert_eq!(end_to_move(&equal, &id("e"), &cc(4)), MaskShiftClick::Move(MaskSectionEnd::Last));
    let reversed = course(vec![section("r", 5, 2)]);
    assert_eq!(end_to_move(&reversed, &id("r"), &cc(0)), MaskShiftClick::Reversed);
    assert_eq!(end_to_move(&equal, &id("e"), &CourseControlID::new("nowhere")), MaskShiftClick::NotARow);
}

#[test]
fn moving_an_end_stops_at_the_nearest_neighbour_and_reports_it() {
    let cases: Vec<(&str, Vec<MaskSection>, &str, MaskSectionEnd, usize, MaskRangeMove)> = vec![
        ("up to the end of the section above", vec![section("a", 0, 1), section("b", 3, 4)], "b", MaskSectionEnd::First, 0, stopped(1, 4, "a")),
        ("down to the start of the section below", vec![section("a", 1, 2), section("b", 5, 6)], "a", MaskSectionEnd::Last, 7, stopped(1, 5, "b")),
        (
            "already touching, nothing changes",
            vec![section("a", 0, 2), section("b", 2, 4)],
            "b",
            MaskSectionEnd::First,
            0,
            MaskRangeMove::Blocked { by: id("a") },
        ),
        (
            "past two sections, stops at the nearer",
            vec![section("a", 0, 1), section("b", 2, 3), section("c", 5, 6)],
            "a",
            MaskSectionEnd::Last,
            7,
            stopped(0, 2, "b"),
        ),
        ("the start of the one-row section next door", vec![section("a", 1, 3), section("b", 5, 5)], "a", MaskSectionEnd::Last, 7, stopped(1, 5, "b")),
    ];
    assert_eq!(cases.len(), 5);
    for (name, sections, section_id, end, row, expected) in cases {
        assert_eq!(moving_end(&course(sections), end, &id(section_id), &cc(row)), expected, "{name}");
    }
}

#[test]
fn the_list_moves_one_end_and_carries_the_other_when_it_overtakes_it() {
    let cases: Vec<(&str, Vec<MaskSection>, &str, MaskSectionEnd, usize, MaskRangeMove)> = vec![
        ("the start past the end", vec![section("b", 2, 3)], "b", MaskSectionEnd::First, 5, moved(5, 5)),
        ("the end before the start", vec![section("b", 4, 5)], "b", MaskSectionEnd::Last, 1, moved(1, 1)),
        (
            "carried into another section",
            vec![section("a", 0, 2), section("b", 4, 5)],
            "b",
            MaskSectionEnd::Last,
            1,
            MaskRangeMove::Refused { by: id("a") },
        ),
        ("not carried, backs off to the neighbour", vec![section("a", 0, 2), section("b", 4, 5)], "b", MaskSectionEnd::First, 1, stopped(2, 5, "a")),
        ("jumps a neighbour into free rows", vec![section("a", 0, 1), section("b", 2, 3)], "a", MaskSectionEnd::First, 5, moved(5, 5)),
        ("the same row", vec![section("b", 2, 3)], "b", MaskSectionEnd::Last, 3, MaskRangeMove::Unchanged),
        ("shrinks inside", vec![section("b", 2, 6)], "b", MaskSectionEnd::Last, 4, moved(2, 4)),
    ];
    assert_eq!(cases.len(), 7);
    for (name, sections, section_id, end, row, expected) in cases {
        assert_eq!(moving_end(&course(sections), end, &id(section_id), &cc(row)), expected, "{name}");
    }
}

#[test]
fn ranges_count_forks_and_loops_as_elements_and_never_stop_on_them() {
    let mut course = course_with(vec![section("a", 0, 1), section("b", 2, 3)], 0);
    course.elements = vec![
        CourseElement::Control(CourseControl::new(cc(0), ControlID::new("c0"))),
        CourseElement::Fork(ForkID::new("f")),
        CourseElement::Control(CourseControl::new(cc(1), ControlID::new("c1"))),
        CourseElement::Loop(Loop { id: LoopID::new("l"), center: CourseControl::new(CourseControlID::new("centre"), ControlID::new("c9")), branches: Vec::new() }),
        CourseElement::Control(CourseControl::new(cc(2), ControlID::new("c2"))),
        CourseElement::Control(CourseControl::new(cc(3), ControlID::new("c3"))),
    ];
    assert_eq!(mask_row_indices(&course), vec![0, 2, 4, 5]);
    assert_eq!(course.element_range(&section("x", 0, 2)), Some(0..=4));
    assert_eq!(mask_range_clash_between(&course, &cc(0), &cc(2), Some(&id("a"))), None);
    assert_eq!(moving_end(&course, MaskSectionEnd::Last, &id("a"), &cc(3)), stopped(0, 2, "b"));
    assert_eq!(end_to_move(&course, &id("a"), &CourseControlID::new("centre")), MaskShiftClick::NotARow);
}

#[test]
fn an_end_of_a_troubled_section_moves_only_when_the_result_is_clean() {
    let twins = course(vec![section("a", 1, 3), section("b", 1, 3)]);
    assert_eq!(moving_end(&twins, MaskSectionEnd::Last, &id("a"), &cc(5)), MaskRangeMove::Refused { by: id("b") });
    assert_eq!(moving_end(&twins, MaskSectionEnd::First, &id("a"), &cc(2)), MaskRangeMove::Refused { by: id("b") });
    assert_eq!(moving_end(&twins, MaskSectionEnd::First, &id("a"), &cc(3)), moved(3, 3));
    let overlapping = course(vec![section("a", 1, 3), section("b", 2, 5)]);
    assert_eq!(moving_end(&overlapping, MaskSectionEnd::Last, &id("a"), &cc(2)), moved(1, 2));
    let reversed = course(vec![section("r", 4, 2)]);
    assert_eq!(moving_end(&reversed, MaskSectionEnd::First, &id("r"), &cc(1)), moved(1, 2));
    assert_eq!(moving_end(&reversed, MaskSectionEnd::Last, &id("r"), &cc(0)), MaskRangeMove::RefusedReversed);
    assert_eq!(moving_end(&reversed, MaskSectionEnd::Last, &id("r"), &cc(6)), moved(4, 6));
    assert!(mask_section_has_problem(&twins, &id("a")));
    assert!(mask_section_has_problem(&reversed, &id("r")));
    assert!(!mask_section_has_problem(&course(vec![section("a", 1, 3)]), &id("a")));
}

#[test]
fn the_start_to_one_and_two_to_three_case_moves_in_two_steps_and_shift_click_stops() {
    let mut event = event(vec![section("a", 0, 1), section("b", 2, 3)]);
    let a = id("a");
    let to_four = moving_end(event.course(&course_id()).unwrap(), MaskSectionEnd::First, &a, &cc(4)).range().unwrap();
    assert_eq!(to_four, (cc(4), cc(4)));
    update_mask_section(&mut event, &a, &course_id(), |section| {
        section.first = to_four.0.clone();
        section.last = to_four.1.clone();
    })
    .unwrap();
    let to_six = moving_end(event.course(&course_id()).unwrap(), MaskSectionEnd::Last, &a, &cc(6)).range().unwrap();
    update_mask_section(&mut event, &a, &course_id(), |section| {
        section.first = to_six.0.clone();
        section.last = to_six.1.clone();
    })
    .unwrap();
    assert_eq!(section_bounds(&event)[0], (cc(4), cc(6)));

    let stopping = self::event(vec![section("a", 0, 1), section("b", 2, 3)]);
    let stopping = stopping.course(&course_id()).unwrap();
    assert_eq!(end_to_move(stopping, &a, &cc(6)), MaskShiftClick::Move(MaskSectionEnd::Last));
    assert_eq!(moving_end(stopping, MaskSectionEnd::Last, &a, &cc(6)), stopped(0, 2, "b"));
}

#[test]
fn removing_one_of_each_twin_passes_until_the_course_has_no_problems() {
    let mut event = troubled(vec![section("a", 1, 2), section("a2", 1, 2), section("b", 4, 5), section("b2", 4, 5)]);
    assert_eq!(event.mask_section_problems().len(), 2);
    remove_mask_section(&mut event, &id("a"), &course_id()).unwrap();
    assert_eq!(event.mask_section_problems().len(), 1);
    remove_mask_section(&mut event, &id("b2"), &course_id()).unwrap();
    assert!(event.mask_section_problems().is_empty());
}

#[test]
fn a_troubled_course_takes_changes_that_add_no_problem() {
    let mut event = troubled(vec![section("a", 1, 2), section("a2", 1, 2), section("c", 5, 6)]);
    set_white_opacity(&mut event, 40.0, &course_id()).unwrap();
    update_mask_section(&mut event, &id("c"), &course_id(), |section| section.radius = MapLength::metres(30.0)).unwrap();
    update_mask_section(&mut event, &id("a"), &course_id(), |section| section.style = MaskStyle::Corridor).unwrap();
    let mask = event.course(&course_id()).unwrap().mask.clone().unwrap();
    assert_eq!(mask.white_opacity_percent, 40.0);
    assert_eq!(mask.sections.last().unwrap().radius, MapLength::metres(30.0));
}

#[test]
fn a_new_overlap_is_refused_naming_the_changed_section_in_any_course() {
    let mut troubled = troubled(vec![section("a", 1, 2), section("a2", 1, 2), section("c", 5, 6)]);
    let mut sharing = troubled.clone();
    assert!(add_mask_section(&mut sharing, section("new", 6, 7), &course_id()).is_ok());
    let overlapping = |first: &str, second: &str| {
        MaskEditError::InvalidSection(MaskSectionProblem::Overlapping { course: course_id(), first: id(first), second: id(second) })
    };
    assert_eq!(add_mask_section(&mut troubled, section("new", 4, 7), &course_id()), Err(overlapping("c", "new")));
    assert_eq!(update_mask_section(&mut troubled, &id("a"), &course_id(), |section| section.last = cc(6)), Err(overlapping("c", "a")));
    let mut clean = event(vec![section("b", 2, 3), section("d", 5, 6)]);
    assert_eq!(update_mask_section(&mut clean, &id("d"), &course_id(), |section| section.first = cc(2)), Err(overlapping("b", "d")));
    assert_eq!(
        update_mask_section(&mut clean, &id("b"), &course_id(), |section| section.first = cc(4)),
        Err(MaskEditError::InvalidSection(MaskSectionProblem::Reversed { course: course_id(), section: id("b") }))
    );
}

#[test]
fn removing_the_wide_section_of_three_keeps_the_old_overlap_of_the_other_two() {
    let mut event = troubled(vec![section("a", 1, 5), section("b", 2, 3), section("c", 2, 4)]);
    assert_eq!(event.mask_section_problems().len(), 2);
    remove_mask_section(&mut event, &id("a"), &course_id()).unwrap();
    let names: Vec<String> = event.course(&course_id()).unwrap().mask.as_ref().unwrap().sections.iter().map(|section| section.id.raw_value().to_string()).collect();
    assert_eq!(names, ["b", "c"]);
}

#[test]
fn comparing_the_first_partner_values_would_refuse_removing_the_wide_section() {
    let before = troubled(vec![section("a", 1, 5), section("b", 2, 3), section("c", 2, 4)]);
    let mut after = before.clone();
    after.courses[0].mask.as_mut().unwrap().sections.remove(0);
    let old_values = before.courses[0].mask_section_problems();
    let new_values = after.courses[0].mask_section_problems();
    assert!(new_values.iter().any(|problem| !old_values.contains(problem)));
    assert_eq!(mask_problems_added(&after.courses[0], &before.courses[0]), None);
}

#[test]
fn mask_troubles_list_every_problem_in_the_order_of_the_sections() {
    let mut event = troubled(vec![
        section("same2", 5, 6),
        MaskSection::new(id("gone"), CourseControlID::new("nowhere"), cc(1), MaskStyle::Window),
        section("rev", 3, 2),
        section("same1", 5, 6),
        section("wide", 0, 7),
    ]);
    event.courses[0].mask.as_mut().unwrap().sections.swap(0, 3);
    let troubles = mask_troubles(&event.courses[0]);
    assert_eq!(
        troubles,
        vec![
            MaskTrouble::NotOnCourse { position: 2 },
            MaskTrouble::Reversed(id("rev")),
            MaskTrouble::SameRange(id("same1"), id("same2")),
            MaskTrouble::Overlapping(id("wide"), id("same1")),
            MaskTrouble::Overlapping(id("wide"), id("same2")),
        ]
    );
}
