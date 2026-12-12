#![allow(clippy::type_complexity, reason = "期待の表の一行をタプルで並べ、ループの頭で名前を付ける")]

mod support;

use std::collections::HashMap;

use omstr_edit::event_editing::{add_control, add_course, delete_control, insert_into, remove_from_course, EditError};
use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
use omstr_edit::finding_stages::stage_of_split_notice;
use omstr_edit::fork_editing::{insert_existing_fork, insert_fork, make_loop, remove_element, ElementContainer, ElementLocation};
use omstr_edit::map_menu::{map_menu, MapMenuCommand, MapMenuEntry, MapMenuItem, MapMenuState, MapMenuSubject};
use omstr_edit::picking::{CourseView, Selection};
use omstr_edit::press_rules::Stage;
use omstr_edit::selection_group::SelectionGroup;
use omstr_edit::sheet_editing::{set_course, SheetContext};
use omstr_edit::split_editing::{
    fork_refusal_of_course, insert_split, move_split, remove_split, set_split_numbering, set_split_start_mark, split_insertion_refusal,
    split_move_refusal, SplitMoveDirection, SplitRefusal,
};
use omstr_edit::split_notices::split_notices;
use omstr_edit::split_windows::{
    arrange_unplaced_split_ranges, next_window_range, set_range, split_arrange_refusal, SplitArrangeError, SplitArrangeRefusal,
};
use omstr_model::course_splits::{CourseSplit, SplitNumbering, SplitRangeReference, SplitStartMark};
use omstr_model::event::{ControlID, ControlKind, Course, CourseControlID, CourseID, Event};
use omstr_model::primitives::EntityID;
use omstr_model::sheet::{ManualWindowFrame, PaperOrientation, PaperPoint, PaperSize, PrintSheet, SheetID, SheetPaper, SheetWindow, WindowShape};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_text::FontLibrary;
use support::{ids, point};

fn with_context<T>(body: impl FnOnce(&SheetContext) -> T) -> T {
    let library = FontLibrary::latin_only();
    let measures = TitleMeasures::BUNDLED;
    body(&SheetContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() })
}

#[derive(Clone)]
struct SplitCourse {
    event: Event,
    course_id: CourseID,
    placed: Vec<CourseControlID>,
    controls: HashMap<String, ControlID>,
}

impl SplitCourse {
    fn new(codes: &[&str]) -> SplitCourse {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "フリップ練習", 10000, &mut ids);
        let mut controls = HashMap::new();
        let mut placed = Vec::new();
        for (index, code) in codes.iter().enumerate() {
            let control = controls
                .entry(code.to_string())
                .or_insert_with(|| {
                    let kind = match code.chars().next() {
                        Some('S') => ControlKind::Start,
                        Some('F') => ControlKind::Finish,
                        Some('M') => ControlKind::MapExchange,
                        _ => ControlKind::Control,
                    };
                    add_control(&mut event, kind, point(index as f64 * 50.0, (index % 2) as f64 * 30.0), Some(code), &mut ids)
                })
                .clone();
            placed.push(insert_into(&mut event, &control, &course_id, None, &mut ids).unwrap());
        }
        SplitCourse { event, course_id, placed, controls }
    }

    fn course(&self) -> &Course {
        self.event.course(&self.course_id).unwrap()
    }

    fn split_positions(&self) -> Vec<usize> {
        self.course().split_indices()
    }

    fn codes_at(&self, indices: &[usize]) -> Vec<String> {
        indices.iter().map(|index| self.event.control(&self.course().elements[*index].control().unwrap().control_id).unwrap().code.clone()).collect()
    }

    fn split_codes(&self) -> Vec<String> {
        self.codes_at(&self.split_positions())
    }

    fn splits(&self) -> HashMap<String, CourseSplit> {
        self.split_positions()
            .into_iter()
            .map(|index| (format!("{}@{index}", self.codes_at(&[index])[0]), self.course().elements[index].control().unwrap().split.unwrap()))
            .collect()
    }

    fn insert(&mut self, index: usize) -> Result<(), EditError> {
        let placed = self.placed[index].clone();
        insert_split(&mut self.event, &placed, &self.course_id.clone())
    }

    fn add_sheet(&mut self, ranges: Vec<Option<SplitRangeReference>>, manual: bool) -> SheetID {
        let mut sheet = PrintSheet::new(EntityID::from_random_bytes(ids()), format!("シート {}", self.event.sheets.len() + 1));
        sheet.windows = ranges
            .into_iter()
            .map(|range| {
                let mut window =
                    SheetWindow::new(EntityID::from_random_bytes(ids()), self.course_id.clone(), WindowShape::Circle, PaperPoint { x: 100.0, y: 100.0 });
                window.manual_frame = manual.then_some(ManualWindowFrame { map_center: point(0.0, 0.0), width: 80.0, height: 80.0 });
                window.range = range;
                window
            })
            .collect();
        let id = sheet.id.clone();
        self.event.sheets.push(sheet);
        id
    }

    fn windows(&self) -> Vec<&SheetWindow> {
        self.event.sheets.iter().flat_map(|sheet| &sheet.windows).collect()
    }

    fn ranges(&self) -> Vec<Option<SplitRangeReference>> {
        self.windows().iter().map(|window| window.range.clone()).collect()
    }

    fn manual(&self) -> Vec<bool> {
        self.windows().iter().map(|window| window.manual_frame.is_some()).collect()
    }

    fn after(&self, index: usize) -> SplitRangeReference {
        SplitRangeReference { after: Some(self.placed[index].clone()) }
    }

    fn location(&self, index: usize) -> ElementLocation {
        ElementLocation::new(ElementContainer::Course(self.course_id.clone()), index)
    }
}

fn first() -> Option<SplitRangeReference> {
    Some(SplitRangeReference::FIRST)
}

#[test]
fn inserting_uses_the_default_mark_for_the_kind_and_continues_the_numbers() {
    let mut subject = SplitCourse::new(&["S", "31", "M1", "32", "F"]);
    subject.insert(1).unwrap();
    subject.insert(2).unwrap();
    let expected = HashMap::from([
        ("31@1".to_string(), CourseSplit { start_mark: SplitStartMark::Start, numbering: SplitNumbering::Continuing }),
        ("M1@2".to_string(), CourseSplit { start_mark: SplitStartMark::MapExchange, numbering: SplitNumbering::Continuing }),
    ]);
    assert_eq!(subject.splits(), expected);
}

#[test]
fn where_a_split_can_go_is_decided_by_position_not_kind() {
    let cases: [(&str, &[&str], usize, Option<SplitRefusal>); 7] = [
        ("the first element", &["S", "31", "F"], 0, Some(SplitRefusal::FirstElement)),
        ("the last element", &["S", "31", "F"], 2, Some(SplitRefusal::LastElement)),
        ("the last control of a course without a finish", &["S", "31", "32"], 2, Some(SplitRefusal::LastElement)),
        ("the first control of a course without a start", &["31", "32", "F"], 0, Some(SplitRefusal::FirstElement)),
        ("a start in the middle", &["S", "31", "S", "32", "F"], 2, None),
        ("a finish in the middle", &["S", "31", "F", "32", "F"], 2, None),
        ("a map exchange in the middle", &["S", "M1", "F"], 1, None),
    ];
    for (name, codes, index, refusal) in cases {
        let mut subject = SplitCourse::new(codes);
        assert_eq!(split_insertion_refusal(&subject.placed[index], subject.course()), refusal, "{name}");
        match refusal {
            Some(refusal) => assert_eq!(subject.insert(index), Err(EditError::Split(refusal)), "{name}"),
            None => assert_eq!(subject.insert(index), Ok(()), "{name}"),
        }
    }
}

#[test]
fn forks_and_splits_refuse_each_other() {
    let mut forked = SplitCourse::new(&["S", "31", "32", "F"]);
    let location = forked.location(2);
    insert_fork(&mut forked.event, &location, 2, &mut ids).unwrap();
    let refused = forked.insert(1).unwrap_err();
    assert_eq!(refused.description(), "分岐のあるコースは分けられません");

    let mut split = SplitCourse::new(&["S", "31", "32", "F"]);
    split.insert(1).unwrap();
    let mut event = split.event.clone();
    let other_course = add_course(&mut event, "B", 10000, &mut ids);
    insert_into(&mut event, &split.controls["31"], &other_course, None, &mut ids).unwrap();
    let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(other_course.clone()), 1), 2, &mut ids).unwrap();
    let location = split.location(2);
    let attempts: [(&str, Box<dyn Fn(&mut Event) -> Result<(), EditError>>); 3] = [
        ("insertFork", Box::new(|event| insert_fork(event, &location, 2, &mut ids).map(|_| ()))),
        ("insertExistingFork", Box::new(|event| insert_existing_fork(event, &fork, &location))),
        ("makeLoop", Box::new(|event| make_loop(event, &location, 2, &mut ids).map(|_| ()))),
    ];
    for (name, attempt) in attempts {
        let mut edited = event.clone();
        let error = attempt(&mut edited).unwrap_err();
        assert_eq!(error.description(), "分割範囲のあるコースには分岐を入れられません", "{name}");
        assert_eq!(edited, event, "{name}");
    }
    assert_eq!(fork_refusal_of_course(&event, Some(&other_course)), None);
    assert_eq!(fork_refusal_of_course(&event, Some(&split.course_id)), Some(SplitRefusal::CourseHasSplits));
    assert_eq!(fork_refusal_of_course(&event, None), None);
}

#[test]
fn inserting_inside_a_range_keeps_windows_on_the_first_part() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33", "34", "F"]);
    subject.insert(1).unwrap();
    let after_one = subject.after(1);
    subject.add_sheet(vec![None, first(), Some(after_one.clone())], true);
    subject.insert(3).unwrap();
    assert_eq!(subject.ranges(), vec![None, first(), Some(after_one)]);
    assert_eq!(subject.manual(), vec![true, true, true]);
}

#[test]
fn removing_a_split_joins_ranges_and_moves_windows_to_the_joined_range() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33", "F"]);
    for index in [1, 2, 3] {
        subject.insert(index).unwrap();
    }
    let (one, two, three) = (subject.after(1), subject.after(2), subject.after(3));
    subject.add_sheet(vec![None, first(), Some(one.clone()), Some(two), Some(three.clone())], true);
    let course = subject.course_id.clone();

    remove_split(&mut subject.event, &subject.placed[2].clone(), &course).unwrap();
    assert_eq!(subject.ranges(), vec![None, first(), Some(one.clone()), Some(one), Some(three.clone())]);
    assert_eq!(subject.manual(), vec![true, true, true, false, true]);

    remove_split(&mut subject.event, &subject.placed[1].clone(), &course).unwrap();
    assert_eq!(subject.ranges(), vec![None, first(), first(), first(), Some(three)]);

    remove_split(&mut subject.event, &subject.placed[3].clone(), &course).unwrap();
    assert_eq!(subject.ranges(), vec![None, None, None, None, None]);
    assert_eq!(subject.windows().len(), 5);
}

#[test]
fn removing_a_control_that_is_not_a_split_is_refused() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "F"]);
    subject.insert(1).unwrap();
    let before = subject.event.clone();
    let course = subject.course_id.clone();
    assert_eq!(remove_split(&mut subject.event, &subject.placed[2].clone(), &course), Err(EditError::Split(SplitRefusal::NotSplit)));
    assert_eq!(set_split_numbering(&mut subject.event, SplitNumbering::Restarting, &subject.placed[2].clone(), &course), Err(EditError::Split(SplitRefusal::NotSplit)));
    assert_eq!(set_split_start_mark(&mut subject.event, SplitStartMark::MapExchange, &subject.placed[2].clone(), &course), Err(EditError::Split(SplitRefusal::NotSplit)));
    assert_eq!(subject.event, before);
}

#[test]
fn moving_a_split_carries_its_mark_numbering_and_windows() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33", "F"]);
    let course = subject.course_id.clone();
    let at = subject.placed[2].clone();
    subject.insert(2).unwrap();
    set_split_start_mark(&mut subject.event, SplitStartMark::MapExchange, &at, &course).unwrap();
    set_split_numbering(&mut subject.event, SplitNumbering::Restarting, &at, &course).unwrap();
    let after_two = subject.after(2);
    subject.add_sheet(vec![first(), Some(after_two)], true);

    let moved = move_split(&mut subject.event, &at, &course, SplitMoveDirection::Backward).unwrap();
    assert_eq!(moved, subject.placed[1]);
    assert_eq!(
        subject.splits(),
        HashMap::from([("31@1".to_string(), CourseSplit { start_mark: SplitStartMark::MapExchange, numbering: SplitNumbering::Restarting })])
    );
    assert_eq!(subject.ranges(), vec![first(), Some(subject.after(1))]);
    assert_eq!(subject.manual(), vec![true, false]);
}

#[test]
fn a_split_cannot_move_onto_the_ends_or_onto_another_split() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33", "F"]);
    subject.insert(1).unwrap();
    subject.insert(2).unwrap();
    let course = subject.course().clone();
    let p = subject.placed.clone();
    assert_eq!(split_move_refusal(&p[1], &course, SplitMoveDirection::Backward), Some(SplitRefusal::NoNeighbour));
    assert_eq!(split_move_refusal(&p[1], &course, SplitMoveDirection::Forward), Some(SplitRefusal::NeighbourIsSplit));
    assert_eq!(split_move_refusal(&p[2], &course, SplitMoveDirection::Backward), Some(SplitRefusal::NeighbourIsSplit));
    assert_eq!(split_move_refusal(&p[2], &course, SplitMoveDirection::Forward), None);
    assert_eq!(split_move_refusal(&p[3], &course, SplitMoveDirection::Forward), Some(SplitRefusal::NotSplit));
    move_split(&mut subject.event, &p[2], &course.id, SplitMoveDirection::Forward).unwrap();
    assert_eq!(split_move_refusal(&p[3], subject.course(), SplitMoveDirection::Forward), Some(SplitRefusal::NoNeighbour));
    assert_eq!(move_split(&mut subject.event, &p[3], &course.id, SplitMoveDirection::Forward), Err(EditError::Split(SplitRefusal::NoNeighbour)));
}

#[test]
fn a_split_that_ends_up_last_is_dropped() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33"]);
    subject.insert(2).unwrap();
    let after_two = subject.after(2);
    subject.add_sheet(vec![Some(after_two)], false);
    remove_from_course(&mut subject.event, &subject.placed[3].clone(), &subject.course_id.clone()).unwrap();
    assert_eq!(subject.split_positions(), Vec::<usize>::new());
    assert_eq!(subject.ranges(), vec![None]);
}

#[test]
fn removing_a_split_control_together_with_the_one_before_gives_the_same_result_in_either_order() {
    let cases: [(&str, &[&str], usize, &[&str]); 2] =
        [("moves back", &["S", "31", "32", "33", "34", "F"], 3, &["31"]), ("moves forward", &["S", "31", "32", "33", "F"], 2, &["33"])];
    for (name, codes, split, expected) in cases {
        let mut subject = SplitCourse::new(codes);
        subject.insert(split).unwrap();
        let after = subject.after(split);
        subject.add_sheet(vec![Some(after)], false);
        let pair = vec![Selection::Control(subject.placed[split].clone()), Selection::Control(subject.placed[split - 1].clone())];
        let mut reversed = pair.clone();
        reversed.reverse();
        let mut results = Vec::new();
        let mut windows = Vec::new();
        for members in [pair, reversed] {
            let edited = CourseView::new(&subject.event, Some(&subject.course_id)).deleting(&SelectionGroup::new(members)).unwrap();
            let mut view = subject.clone();
            view.event = edited;
            results.push(view.split_codes());
            windows.push(view.ranges());
        }
        let expected: Vec<String> = expected.iter().map(|code| code.to_string()).collect();
        assert_eq!(results, vec![expected.clone(), expected], "{name}");
        assert_eq!(windows[0], windows[1], "{name}");
    }
}

#[test]
fn deleting_a_control_whose_visits_are_both_splits_pushes_the_later_one_further_or_drops_it() {
    let cases: [(&str, &[&str], &[&str]); 3] = [
        ("pushed one further", &["S", "31", "31", "32", "33", "F"], &["32", "33"]),
        ("dropped when the next is the last element", &["S", "31", "31", "32", "F"], &["32"]),
        ("each to its own neighbour", &["S", "30", "31", "31", "32", "F"], &["30", "32"]),
    ];
    for (name, codes, expected) in cases {
        let mut subject = SplitCourse::new(codes);
        for index in (0..codes.len()).filter(|index| codes[*index] == "31") {
            subject.insert(index).unwrap();
        }
        let control = subject.controls["31"].clone();
        delete_control(&mut subject.event, &control);
        assert_eq!(subject.split_codes(), expected.to_vec(), "{name}");
    }
}

#[test]
fn replacing_a_map_exchange_is_undone_by_one_move() {
    let mut subject = SplitCourse::new(&["S", "31", "M1", "32", "F"]);
    let course = subject.course_id.clone();
    subject.insert(2).unwrap();
    remove_from_course(&mut subject.event, &subject.placed[2].clone(), &course).unwrap();
    let replacement = add_control(&mut subject.event, ControlKind::MapExchange, point(90.0, 0.0), Some("M2"), &mut ids);
    let inserted = insert_into(&mut subject.event, &replacement, &course, Some(2), &mut ids).unwrap();
    move_split(&mut subject.event, &subject.placed[1].clone(), &course, SplitMoveDirection::Forward).unwrap();
    let splits = subject.course().split_controls();
    assert_eq!(splits.iter().map(|control| control.id.clone()).collect::<Vec<_>>(), vec![inserted]);
    assert_eq!(splits[0].split.map(|split| split.start_mark), Some(SplitStartMark::MapExchange));
}

#[test]
fn a_window_keeps_its_hand_set_frame_when_only_the_contents_of_its_range_change() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "F"]);
    let course = subject.course_id.clone();
    subject.insert(1).unwrap();
    let after_one = subject.after(1);
    subject.add_sheet(vec![Some(after_one.clone())], true);
    let added = add_control(&mut subject.event, ControlKind::Control, point(60.0, 60.0), Some("40"), &mut ids);
    insert_into(&mut subject.event, &added, &course, Some(3), &mut ids).unwrap();
    remove_from_course(&mut subject.event, &subject.placed[2].clone(), &course).unwrap();
    assert_eq!(subject.ranges(), vec![Some(after_one)]);
    assert!(subject.windows()[0].manual_frame.is_some());
}

#[test]
fn taking_a_split_control_off_the_course_moves_the_split_to_a_neighbour_through_insert_split() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33", "F"]);
    let course = subject.course_id.clone();
    subject.insert(1).unwrap();
    subject.insert(2).unwrap();
    for index in [1, 2] {
        set_split_numbering(&mut subject.event, SplitNumbering::Restarting, &subject.placed[index].clone(), &course).unwrap();
    }
    let location = subject.location(2);
    remove_element(&mut subject.event, &location).unwrap();
    assert_eq!(subject.split_codes(), vec!["31", "33"]);
    assert!(subject.course().split_controls().iter().all(|control| control.split.map(|split| split.numbering) == Some(SplitNumbering::Restarting)));
}

fn split_three() -> SplitCourse {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33", "F"]);
    subject.insert(1).unwrap();
    subject.insert(3).unwrap();
    subject
}

#[test]
fn changing_the_course_of_a_window_shows_the_whole_course() {
    let mut subject = split_three();
    let after_one = subject.after(1);
    let sheet = subject.add_sheet(vec![Some(after_one)], false);
    let other = add_course(&mut subject.event, "B", 10000, &mut ids);
    insert_into(&mut subject.event, &subject.controls["31"].clone(), &other, None, &mut ids).unwrap();
    let window = subject.windows()[0].id.clone();
    assert!(subject.windows()[0].range.is_some());
    with_context(|context| set_course(&mut subject.event, &other, &window, &sheet, context)).unwrap();
    assert_eq!(subject.windows()[0].range, None);
    assert_eq!(subject.windows()[0].course, other);
}

#[test]
fn choosing_a_range_falls_back_to_fitting_the_symbols() {
    let mut subject = split_three();
    let sheet = subject.add_sheet(vec![None], true);
    let window = subject.windows()[0].id.clone();
    let after_one = subject.after(1);
    let change = with_context(|context| set_range(&mut subject.event, Some(&after_one), &window, &sheet, context)).unwrap();
    assert!(change.reverted_to_fitted);
    assert_eq!(subject.windows()[0].range, Some(after_one));
    assert!(subject.windows()[0].manual_frame.is_none());
    let not_a_split = subject.after(2);
    with_context(|context| set_range(&mut subject.event, Some(&not_a_split), &window, &sheet, context)).unwrap();
    assert_eq!(subject.windows()[0].range, None);
}

#[test]
fn the_next_window_takes_the_first_range_not_on_any_sheet_then_the_whole_course() {
    let mut subject = split_three();
    let course = subject.course_id.clone();
    assert_eq!(next_window_range(&subject.event, Some(&course)), first());
    subject.add_sheet(vec![first(), None], false);
    assert_eq!(next_window_range(&subject.event, Some(&course)), Some(subject.after(1)));
    let (three, one) = (subject.after(3), subject.after(1));
    subject.add_sheet(vec![Some(three), Some(one)], false);
    assert_eq!(next_window_range(&subject.event, Some(&course)), None);
    assert_eq!(next_window_range(&SplitCourse::new(&["S", "31", "F"]).event, None), None);
}

#[test]
fn arranging_puts_the_ranges_not_on_any_sheet_on_one_new_sheet() {
    let mut subject = split_three();
    let course = subject.course_id.clone();
    let all = with_context(|context| arrange_unplaced_split_ranges(&mut subject.event, &course, context, &mut ids)).unwrap();
    let made = subject.event.sheet(&all).unwrap().clone();
    assert_eq!(made.name, "フリップ練習 分割範囲");
    assert_eq!(made.paper, SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Landscape });
    assert_eq!(made.windows.iter().map(|window| window.range.clone()).collect::<Vec<_>>(), vec![first(), Some(subject.after(1)), Some(subject.after(3))]);
    assert!(made.windows.iter().all(|window| window.shape == WindowShape::Circle && window.rotation_degrees == 0.0 && window.manual_frame.is_none()));
    assert_eq!(split_arrange_refusal(&subject.event, &course), Some(SplitArrangeRefusal::EveryRangeIsOnASheet));
    let again = with_context(|context| arrange_unplaced_split_ranges(&mut subject.event, &course, context, &mut ids));
    assert_eq!(again, Err(SplitArrangeError::Refused(SplitArrangeRefusal::EveryRangeIsOnASheet)));

    let mut partly = split_three();
    let after_one = partly.after(1);
    partly.add_sheet(vec![Some(after_one)], false);
    partly.event.sheets.push(PrintSheet::new(EntityID::from_random_bytes(ids()), "フリップ練習 分割範囲"));
    let partly_course = partly.course_id.clone();
    let rest = with_context(|context| arrange_unplaced_split_ranges(&mut partly.event, &partly_course, context, &mut ids)).unwrap();
    let second = partly.event.sheet(&rest).unwrap();
    assert_eq!(second.name, "フリップ練習 分割範囲（2）");
    assert_eq!(second.paper, SheetPaper::A4_LANDSCAPE);
    assert_eq!(second.windows.iter().map(|window| window.range.clone()).collect::<Vec<_>>(), vec![first(), Some(partly.after(3))]);

    let plain = SplitCourse::new(&["S", "31", "F"]);
    assert_eq!(split_arrange_refusal(&plain.event, &plain.course_id), Some(SplitArrangeRefusal::NoSplits));
}

#[test]
fn a_notice_for_each_range_not_on_any_sheet_even_with_a_whole_course_window() {
    let mut subject = split_three();
    subject.add_sheet(vec![None], false);
    assert_eq!(
        split_notices(&subject.event).iter().map(|notice| notice.message()).collect::<Vec<_>>(),
        vec![
            "フリップ練習の分割範囲 1 がどのシートにも入っていません",
            "フリップ練習の分割範囲 2 がどのシートにも入っていません",
            "フリップ練習の分割範囲 3 がどのシートにも入っていません",
        ]
    );
    let after_one = subject.after(1);
    subject.add_sheet(vec![Some(after_one)], false);
    assert_eq!(split_notices(&subject.event).iter().map(|notice| notice.range).collect::<Vec<_>>(), vec![1, 3]);
    let notice = split_notices(&subject.event).into_iter().next().unwrap();
    assert_eq!(stage_of_split_notice(&notice), Stage::Output);
    assert_eq!(
        notice.destination(),
        FindingDestination {
            stage: Stage::Course,
            course: Some(subject.course_id.clone()),
            target: FindingTarget::SplitRanges(subject.course_id.clone()),
            location: None
        }
    );
    assert_eq!(notice.destination().label(&subject.event, None), "分割範囲を見る →");
    assert_eq!(split_notices(&SplitCourse::new(&["S", "31", "F"]).event), vec![]);
}

#[test]
fn adding_a_window_for_each_range_clears_the_notices() {
    let mut subject = split_three();
    let course = subject.course_id.clone();
    assert_eq!(split_notices(&subject.event).len(), 3);
    with_context(|context| arrange_unplaced_split_ranges(&mut subject.event, &course, context, &mut ids)).unwrap();
    assert_eq!(split_notices(&subject.event), vec![]);
}

fn menu_items(subject: &SplitCourse, index: usize) -> Vec<MapMenuItem> {
    let state = MapMenuState { course: Some(subject.course_id.clone()), ..MapMenuState::default() };
    map_menu(&subject.event, &MapMenuSubject::CourseControl(subject.placed[index].clone()), &state)
        .iter()
        .flat_map(MapMenuEntry::items)
        .cloned()
        .collect()
}

#[test]
fn the_split_item_is_shown_checked_or_greyed_like_the_card() {
    let mut split = SplitCourse::new(&["S", "31", "32", "F"]);
    split.insert(2).unwrap();
    let mut forked = SplitCourse::new(&["S", "31", "32", "F"]);
    let location = forked.location(2);
    insert_fork(&mut forked.event, &location, 2, &mut ids).unwrap();
    let cases: [(&str, SplitCourse, usize, bool, bool, bool, Option<&str>); 7] = [
        ("a middle control", split.clone(), 1, true, true, false, None),
        ("a split", split.clone(), 2, true, true, true, None),
        ("the start", split.clone(), 0, false, false, false, None),
        ("the finish", split.clone(), 3, false, false, false, None),
        ("the last control of a course without a finish", SplitCourse::new(&["S", "31", "32"]), 2, true, false, false, Some("後ろにコントロールかゴールを足すと、ここで分けられます")),
        ("the first control of a course without a start", SplitCourse::new(&["31", "32", "F"]), 0, true, false, false, Some("前にスタートかコントロールを足すと、ここで分けられます")),
        ("a forked course", forked, 1, true, false, false, Some("分岐のあるコースは分けられません")),
    ];
    let mut shown = 0;
    for (name, subject, index, is_shown, enabled, checked, help) in cases {
        let found = menu_items(&subject, index).into_iter().find(|item| item.command == MapMenuCommand::ToggleSplit);
        assert_eq!(found.is_some(), is_shown, "{name}");
        let Some(found) = found else { continue };
        shown += 1;
        assert_eq!(found.title, "ここでコースを分ける", "{name}");
        assert_eq!(found.is_enabled, enabled, "{name}");
        assert_eq!(found.is_checked, checked, "{name}");
        assert_eq!(found.help.as_deref(), help, "{name}");
    }
    assert_eq!(shown, 5);
}

#[test]
fn the_split_item_sits_just_above_make_finish_and_fork_items_are_greyed_on_a_split_course() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "F"]);
    subject.insert(2).unwrap();
    let items = menu_items(&subject, 1);
    assert_eq!(
        items.iter().map(|item| item.title.as_str()).collect::<Vec<_>>(),
        vec!["後に新しい分岐", "周回をつくる…", "複製", "選択に足す", "このコースから外す", "ここでコースを分ける", "ゴールにする", "コントロールを消す…"]
    );
    for command in [MapMenuCommand::ForkAfter, MapMenuCommand::MakeLoop] {
        let item = items.iter().find(|item| item.command == command).unwrap();
        assert!(!item.is_enabled);
        assert_eq!(item.help.as_deref(), Some("分割範囲のあるコースには分岐を入れられません"));
    }
}

#[test]
fn every_split_arrange_refusal_has_its_swift_reason() {
    let reasons: Vec<&str> = SplitArrangeRefusal::ALL
        .iter()
        .map(|refusal| match refusal {
            SplitArrangeRefusal::NoSplits | SplitArrangeRefusal::EveryRangeIsOnASheet => refusal.reason(),
        })
        .collect();
    assert_eq!(reasons, vec!["このコースには分割範囲がありません", "どの分割範囲ももうシートの窓にあります"]);
    assert_eq!(SplitArrangeError::Refused(SplitArrangeRefusal::NoSplits).message(), "このコースには分割範囲がありません");
}
