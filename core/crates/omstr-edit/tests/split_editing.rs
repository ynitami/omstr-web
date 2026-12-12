#![allow(clippy::type_complexity, reason = "期待の表の一行をタプルで並べ、ループの頭で名前を付ける")]

mod support;

use omstr_edit::event_editing::{add_control, add_course, delete_control, insert_into, remove_from_course};
use omstr_edit::fork_editing::{remove_element, ElementContainer, ElementLocation};
use omstr_model::course_splits::{CourseSplit, SplitNumbering, SplitRangeReference};
use omstr_model::event::{ControlID, ControlKind, Course, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::EntityID;
use omstr_model::sheet::{ManualWindowFrame, PaperPoint, PrintSheet, SheetWindow, WindowShape};
use std::collections::HashMap;
use support::{ids, point};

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

    fn split_at(&mut self, index: usize, numbering: SplitNumbering) {
        let id = self.placed[index].clone();
        let course = self.event.courses.iter_mut().find(|course| course.id == self.course_id).unwrap();
        for element in &mut course.elements {
            if let CourseElement::Control(control) = element {
                if control.id == id {
                    control.split = Some(CourseSplit { numbering, ..CourseSplit::default() });
                }
            }
        }
    }

    fn split_codes(&self) -> Vec<String> {
        self.course()
            .split_indices()
            .into_iter()
            .map(|index| self.event.control(&self.course().elements[index].control().unwrap().control_id).unwrap().code.clone())
            .collect()
    }

    fn add_sheet(&mut self, ranges: Vec<Option<SplitRangeReference>>, manual: bool) {
        let mut sheet = PrintSheet::new(EntityID::from_random_bytes(ids()), format!("シート {}", self.event.sheets.len() + 1));
        sheet.windows = ranges
            .into_iter()
            .map(|range| {
                let mut window = SheetWindow::new(EntityID::from_random_bytes(ids()), self.course_id.clone(), WindowShape::Circle, PaperPoint { x: 100.0, y: 100.0 });
                window.manual_frame = manual.then_some(ManualWindowFrame { map_center: point(0.0, 0.0), width: 80.0, height: 80.0 });
                window.range = range;
                window
            })
            .collect();
        self.event.sheets.push(sheet);
    }

    fn windows(&self) -> Vec<&SheetWindow> {
        self.event.sheets.iter().flat_map(|sheet| &sheet.windows).collect()
    }

    fn after(&self, index: usize) -> SplitRangeReference {
        SplitRangeReference { after: Some(self.placed[index].clone()) }
    }
}

#[test]
fn taking_a_split_control_off_the_course_moves_the_split_to_a_neighbour() {
    let cases: [(&str, &[&str], &[usize], usize, &[&str]); 4] = [
        ("to the control before", &["S", "31", "32", "33", "F"], &[2], 2, &["31"]),
        ("after when the one before is the first element", &["S", "31", "32", "F"], &[1], 1, &["32"]),
        ("after when the one before is a split", &["S", "31", "32", "33", "F"], &[1, 2], 2, &["31", "33"]),
        ("dropped when neither side can take it", &["S", "31", "32", "F"], &[1, 2], 2, &["31"]),
    ];
    for (name, codes, splits, removed, expected) in cases {
        let mut subject = SplitCourse::new(codes);
        for index in splits {
            subject.split_at(*index, SplitNumbering::Restarting);
        }
        remove_element(&mut subject.event, &ElementLocation::new(ElementContainer::Course(subject.course_id.clone()), removed)).unwrap();
        assert_eq!(subject.split_codes(), expected, "{name}");
        assert!(subject.course().split_controls().iter().all(|control| control.split.map(|split| split.numbering) == Some(SplitNumbering::Restarting)), "{name}");
    }
}

#[test]
fn taking_off_and_deleting_carry_windows_and_drop_only_when_nothing_can_take_the_split() {
    let mut subject = SplitCourse::new(&["S", "31", "32", "33", "F"]);
    subject.split_at(2, SplitNumbering::Continuing);
    let (first, after_two) = (SplitRangeReference::FIRST, subject.after(2));
    subject.add_sheet(vec![Some(first.clone()), Some(after_two)], true);
    remove_from_course(&mut subject.event, &subject.placed[2].clone(), &subject.course_id.clone()).unwrap();
    assert_eq!(subject.windows().iter().map(|window| window.range.clone()).collect::<Vec<_>>(), vec![Some(first), Some(subject.after(1))]);
    assert_eq!(subject.windows().iter().map(|window| window.manual_frame.is_some()).collect::<Vec<_>>(), vec![true, false]);

    let mut lone = SplitCourse::new(&["S", "31", "F"]);
    lone.split_at(1, SplitNumbering::Continuing);
    lone.add_sheet(vec![Some(SplitRangeReference::FIRST), Some(lone.after(1))], false);
    let removed = lone.controls["31"].clone();
    delete_control(&mut lone.event, &removed);
    assert_eq!(lone.course().split_indices(), Vec::<usize>::new());
    assert_eq!(lone.windows().iter().map(|window| window.range.clone()).collect::<Vec<_>>(), vec![None, None]);
}
