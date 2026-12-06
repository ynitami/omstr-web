use std::cmp::Ordering;
use std::iter::Peekable;

use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, Event};
use omstr_model::symbology::DescriptionColumn;
use unicode_normalization::UnicodeNormalization;

use crate::description_cell::{description_cells, DescriptionCell};

#[derive(Clone, Debug, PartialEq)]
pub struct ControlListRow {
    pub id: CourseControlID,
    pub control_id: ControlID,
    pub kind: ControlKind,
    pub order: String,
    pub code: String,
    pub leg_metres: Option<f64>,
    pub cells: Vec<DescriptionCell>,
    pub instruction: Option<DescriptionCell>,
}

pub fn list_name(kind: ControlKind) -> &'static str {
    match kind {
        ControlKind::Start => "スタート",
        ControlKind::Control => "コントロール",
        ControlKind::Finish => "ゴール",
        ControlKind::MapIssue => "地図受け取り",
        ControlKind::MapExchange => "地図交換",
    }
}

pub fn control_list(event: &Event, shown_course: &Course) -> Vec<ControlListRow> {
    let legs = event.leg_lengths(shown_course);
    let mut number = 0;
    shown_course
        .course_controls()
        .into_iter()
        .enumerate()
        .filter_map(|(index, course_control)| {
            let control = event.control(&course_control.control_id)?;
            if control.kind == ControlKind::Control {
                number += 1;
            }
            Some(ControlListRow {
                id: course_control.id.clone(),
                control_id: control.id.clone(),
                kind: control.kind,
                order: if control.kind == ControlKind::Control { number.to_string() } else { list_name(control.kind).to_string() },
                code: control.code.clone(),
                leg_metres: if index == 0 { None } else { Some(legs[index - 1].metres) },
                cells: description_cells(&control.description),
                instruction: instruction_cell(course_control, control.kind, index == 0, shown_course),
            })
        })
        .collect()
}

pub fn instruction_cell(after: &CourseControl, kind: ControlKind, is_first: bool, course: &Course) -> Option<DescriptionCell> {
    match kind {
        ControlKind::Finish => Some(DescriptionCell::for_instruction(course.finish_instruction.as_ref(), DescriptionColumn::Finish)),
        ControlKind::Start if is_first => {
            Some(DescriptionCell::for_instruction(after.instruction_after.as_ref(), DescriptionColumn::StartDistance))
        }
        ControlKind::Start | ControlKind::Control | ControlKind::MapIssue | ControlKind::MapExchange => {
            after.instruction_after.as_ref().map(|instruction| DescriptionCell::for_instruction(Some(instruction), DescriptionColumn::Instruction))
        }
    }
}

pub fn all_controls_list(event: &Event) -> Vec<ControlListRow> {
    let mut controls: Vec<(Vec<char>, &Control)> = event.controls.iter().map(|control| (control.code.nfc().collect(), control)).collect();
    insertion_sort(&mut controls, |a, b| compare_characters(&a.0, &b.0) == Ordering::Less);
    controls
        .into_iter()
        .map(|(_, control)| ControlListRow {
            id: CourseControlID::new(control.id.raw_value()),
            control_id: control.id.clone(),
            kind: control.kind,
            order: if control.kind == ControlKind::Control { String::new() } else { list_name(control.kind).to_string() },
            code: control.code.clone(),
            leg_metres: None,
            cells: description_cells(&control.description),
            instruction: None,
        })
        .collect()
}

fn insertion_sort<T>(items: &mut [T], is_in_increasing_order: impl Fn(&T, &T) -> bool) {
    for sorted_end in 1..items.len() {
        let mut index = sorted_end;
        while index > 0 && is_in_increasing_order(&items[index], &items[index - 1]) {
            items.swap(index, index - 1);
            index -= 1;
        }
    }
}

pub fn compare_numerically(a: &str, b: &str) -> Ordering {
    compare_characters(&a.nfc().collect::<Vec<_>>(), &b.nfc().collect::<Vec<_>>())
}

fn compare_characters(a: &[char], b: &[char]) -> Ordering {
    let mut left = a.iter().copied().peekable();
    let mut right = b.iter().copied().peekable();
    loop {
        match (left.peek().copied(), right.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(l), Some(r)) => {
                let order = if decimal_digit(l).is_some() && decimal_digit(r).is_some() {
                    compare_digit_runs(&digit_run(&mut left), &digit_run(&mut right))
                } else {
                    left.next();
                    right.next();
                    l.cmp(&r)
                };
                if order != Ordering::Equal {
                    return order;
                }
            }
        }
    }
}

fn digit_run(characters: &mut Peekable<impl Iterator<Item = char>>) -> Vec<u32> {
    let mut digits = Vec::new();
    while let Some(digit) = characters.peek().copied().and_then(decimal_digit) {
        characters.next();
        if !(digits.is_empty() && digit == 0) {
            digits.push(digit);
        }
    }
    digits
}

fn compare_digit_runs(a: &[u32], b: &[u32]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

const DECIMAL_DIGIT_ZEROS: [u32; 77] = [
    0x30, 0x660, 0x6F0, 0x7C0, 0x966, 0x9E6, 0xA66, 0xAE6, 0xB66, 0xBE6, 0xC66, 0xCE6, 0xD66, 0xDE6, 0xE50, 0xED0, 0xF20, 0x1040, 0x1090,
    0x17E0, 0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90, 0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0,
    0xFF10, 0x104A0, 0x10D30, 0x10D40, 0x11066, 0x110F0, 0x11136, 0x111D0, 0x112F0, 0x11450, 0x114D0, 0x11650, 0x116C0, 0x116D0, 0x116DA,
    0x11730, 0x118E0, 0x11950, 0x11BF0, 0x11C50, 0x11D50, 0x11DA0, 0x11DE0, 0x11F50, 0x16130, 0x16A60, 0x16AC0, 0x16B50, 0x16D70, 0x1CCF0,
    0x1D7CE, 0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6, 0x1E140, 0x1E2F0, 0x1E4F0, 0x1E5F1, 0x1E950, 0x1FBF0,
];

fn decimal_digit(c: char) -> Option<u32> {
    let scalar = u32::from(c);
    let zero = DECIMAL_DIGIT_ZEROS.iter().rev().find(|&&zero| zero <= scalar)?;
    (scalar - zero < 10).then_some(scalar - zero)
}
