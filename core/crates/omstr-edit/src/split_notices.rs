use std::collections::HashSet;

use omstr_model::course_splits::SplitRangeReference;
use omstr_model::event::{CourseID, Event};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SplitNoticeKind {
    NotOnAnySheet,
}

impl SplitNoticeKind {
    pub const ALL: [SplitNoticeKind; 1] = [SplitNoticeKind::NotOnAnySheet];
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SplitNotice {
    pub course: CourseID,
    pub course_name: String,
    pub range: usize,
    pub kind: SplitNoticeKind,
}

impl SplitNotice {
    pub fn message(&self) -> String {
        match self.kind {
            SplitNoticeKind::NotOnAnySheet => format!("{}の分割範囲 {} がどのシートにも入っていません", self.course_name, self.range),
        }
    }
}

pub fn placed_split_ranges(event: &Event, course: &CourseID) -> HashSet<SplitRangeReference> {
    event.sheets.iter().flat_map(|sheet| sheet.windows.iter()).filter(|window| &window.course == course).filter_map(|window| window.range.clone()).collect()
}

pub fn split_notices(event: &Event) -> Vec<SplitNotice> {
    event
        .courses
        .iter()
        .flat_map(|course| {
            let placed = placed_split_ranges(event, &course.id);
            course
                .split_ranges()
                .into_iter()
                .filter(|range| !placed.contains(&range.reference))
                .map(|range| SplitNotice {
                    course: course.id.clone(),
                    course_name: course.name.clone(),
                    range: range.number,
                    kind: SplitNoticeKind::NotOnAnySheet,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}
