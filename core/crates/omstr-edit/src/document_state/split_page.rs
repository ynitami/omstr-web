use omstr_model::course_splits::CourseSplit;
use omstr_model::event::{ControlKind, CourseControlID};
use omstr_model::split_ranges::SplitRange;

use super::trace::end_label;
use super::DocumentState;
use crate::control_list::{control_list, list_name, ControlListRow};
use crate::fork_editing::ElementContainer;
use crate::split_editing::{split_move_refusal, SplitMoveDirection, SplitRefusal};

#[derive(Clone, Debug, PartialEq)]
pub struct SplitRangeRow {
    pub range: SplitRange,
    pub ends: String,
    pub length: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SplitPointRow {
    pub course_control: CourseControlID,
    pub split: CourseSplit,
    pub range: usize,
    pub title: String,
    pub end_label: String,
    pub kind: ControlKind,
    pub continuing_from: Option<usize>,
}

pub fn kilometres(metres: f64) -> String {
    format!("{:.2} km", metres / 1000.0)
}

fn split_point_title(row: &ControlListRow, rows: &[ControlListRow]) -> String {
    if row.kind == ControlKind::Control {
        return format!("{}（{}）", row.order, row.code);
    }
    let nth = rows.iter().filter(|other| other.control_id == row.control_id).position(|other| other.id == row.id).unwrap_or(0) + 1;
    let visit = if nth > 1 { format!("・{nth} 回目") } else { String::new() };
    format!("{}（{}{visit}）", row.code, list_name(row.kind))
}

impl DocumentState {
    fn split_rows(&self) -> Vec<ControlListRow> {
        self.course().map(|course| control_list(&self.event, course)).unwrap_or_default()
    }

    pub fn occurrence_note(&self, id: &CourseControlID) -> Option<String> {
        let rows = self.control_list();
        let row = rows.iter().find(|row| &row.id == id)?;
        let same: Vec<&ControlListRow> = rows.iter().filter(|other| other.control_id == row.control_id).collect();
        if same.len() <= 1 {
            return None;
        }
        if row.kind == ControlKind::Control {
            return Some(format!("順 {}", row.order));
        }
        let nth = same.iter().position(|other| &other.id == id).unwrap_or(0) + 1;
        (nth > 1).then(|| format!("{nth} 回目"))
    }

    pub fn split_range_rows(&self) -> Vec<SplitRangeRow> {
        let Some(course) = self.course() else { return Vec::new() };
        let rows = self.split_rows();
        let label = |index: usize| rows.get(index).map(end_label).unwrap_or_else(|| "?".to_string());
        course
            .split_ranges()
            .into_iter()
            .map(|range| SplitRangeRow {
                ends: format!("{}〜{}", label(*range.bounds.start()), label(*range.bounds.end())),
                length: kilometres(self.event.split_range_length(&range, course).metres),
                range,
            })
            .collect()
    }

    pub fn split_points(&self) -> Vec<SplitPointRow> {
        let Some(course) = self.course() else { return Vec::new() };
        let rows = self.split_rows();
        course
            .split_ranges()
            .into_iter()
            .skip(1)
            .filter_map(|range| {
                let index = *range.bounds.start();
                let row = rows.get(index)?;
                let control = course.elements.get(index)?.control()?;
                let split = control.split?;
                let continuing_from = rows[index + 1..].iter().find(|next| next.kind == ControlKind::Control).and_then(|next| next.order.parse().ok());
                Some(SplitPointRow {
                    course_control: control.id.clone(),
                    split,
                    range: range.number,
                    title: split_point_title(row, &rows),
                    end_label: end_label(row),
                    kind: row.kind,
                    continuing_from,
                })
            })
            .collect()
    }

    pub fn split_move_title(&self, point: &SplitPointRow, direction: SplitMoveDirection) -> Option<String> {
        let course = self.course()?;
        let index = course.top_level_index(&point.course_control)?;
        let rows = self.split_rows();
        let target = rows.get(direction.step(index)?)?;
        Some(split_point_title(target, &rows))
    }

    pub fn split_move_refusal_of(&self, point: &SplitPointRow, direction: SplitMoveDirection) -> Option<SplitRefusal> {
        let Some(course) = self.course() else { return Some(SplitRefusal::NoCourseControl) };
        split_move_refusal(&point.course_control, course, direction)
    }

    pub fn split_end_note(&self, point: &SplitPointRow) -> String {
        let how = match point.kind {
            ControlKind::Control => "番号つきの円",
            ControlKind::MapExchange => "番号の無い円",
            ControlKind::Start | ControlKind::Finish | ControlKind::MapIssue => "全体の地図と同じ記号",
        };
        let either = if matches!(point.kind, ControlKind::Control | ControlKind::MapExchange) { "どちらでも" } else { "" };
        format!("分割範囲 {} の終わりの {} は、{either}{how}で描きます", point.range - 1, point.end_label)
    }

    pub fn split_numbering_note(&self, point: &SplitPointRow) -> String {
        let from = point.continuing_from.map(|from| format!(" {from} からのまま")).unwrap_or_else(|| "全体の番号のまま".to_string());
        format!("1 から振るのは窓の中だけです。定義表とコースの PDF は{from}です")
    }

    pub fn split_summary_line(&self) -> String {
        let Some(course) = self.course() else { return String::new() };
        format!("{}・{} つ・コース全体 {}", course.name, course.split_ranges().len(), kilometres(self.event.length(course).metres))
    }

    pub fn split_divider_after(&self, row: &ControlListRow) -> Option<usize> {
        self.range_starting(&row.id)
    }

    pub fn insertion_mark_title(&self) -> String {
        let title = self.insertion_target_title();
        let number = self.course().zip(self.insertion_location()).and_then(|(course, location)| {
            let in_course = matches!(location.container, ElementContainer::Course(_));
            if !in_course || location.index == 0 || location.index > course.elements.len() {
                return None;
            }
            let placed = course.elements[location.index - 1].control()?;
            self.range_starting(&placed.id)
        });
        match number {
            Some(number) => format!("{title}（分割範囲 {number} の始め）"),
            None => title,
        }
    }
}
