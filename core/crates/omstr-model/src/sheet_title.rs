use std::collections::HashSet;

use crate::event::{Course, Event};
use crate::sheet::{PrintSheet, SheetAngle};
use crate::split_ranges::SplitRange;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetTitleWindowEntry {
    pub number: usize,
    pub course: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetTitleEntries {
    pub name: String,
    pub scale: Option<String>,
    pub windows: Vec<SheetTitleWindowEntry>,
}

pub struct SheetTitle;

impl SheetTitle {
    pub fn orientation_text(degrees: f64, omits_north_lines: bool) -> String {
        if SheetTitle::is_north_up(degrees) {
            return "北が上".to_string();
        }
        if omits_north_lines {
            "回した地図".to_string()
        } else {
            format!("{}° 回した地図", SheetTitle::shown_degrees(degrees))
        }
    }

    pub fn is_north_up(degrees: f64) -> bool {
        SheetTitle::shown_degrees(degrees) == 0
    }

    pub fn shown_degrees(degrees: f64) -> i64 {
        (SheetAngle::normalized(degrees).round() as i64) % 360
    }

    pub fn scale_text(scale: i64) -> String {
        format!("1:{scale}")
    }

    pub fn length_text(event: &Event, course: &Course) -> String {
        if course.has_forking_elements() {
            return "分岐あり".to_string();
        }
        kilometres(event.length(course).metres)
    }

    pub fn range_length_text(event: &Event, course: &Course, range: Option<&SplitRange>) -> String {
        match range {
            None => SheetTitle::length_text(event, course),
            Some(range) => kilometres(event.split_range_length(range, course).metres),
        }
    }

    pub fn window_name(course: &Course, range: Option<&SplitRange>) -> String {
        match range {
            None => course.name.clone(),
            Some(range) => format!("{}・分割範囲 {}", course.name, range.number),
        }
    }

    pub fn entries(event: &Event, sheet: &PrintSheet) -> SheetTitleEntries {
        let scales: HashSet<i64> = sheet.windows.iter().filter_map(|window| event.course(&window.course)).map(|course| course.print_scale).collect();
        let shared_scale = if scales.len() == 1 { scales.into_iter().next() } else { None };
        let windows = sheet
            .windows
            .iter()
            .enumerate()
            .filter_map(|(index, window)| {
                let course = event.course(&window.course)?;
                let range = if course.has_forking_elements() { None } else { course.split_range(window.range.as_ref()) };
                let mut parts = vec![
                    SheetTitle::range_length_text(event, course, range.as_ref()),
                    SheetTitle::orientation_text(window.rotation_degrees, course.omits_north_lines),
                ];
                if shared_scale.is_none() {
                    parts.insert(0, SheetTitle::scale_text(course.print_scale));
                }
                Some(SheetTitleWindowEntry {
                    number: index + 1,
                    course: SheetTitle::window_name(course, range.as_ref()),
                    detail: parts.join("・"),
                })
            })
            .collect();
        SheetTitleEntries { name: sheet.name.clone(), scale: shared_scale.map(SheetTitle::scale_text), windows }
    }
}

fn kilometres(metres: f64) -> String {
    format!("{:.2} km", metres / 1000.0)
}
