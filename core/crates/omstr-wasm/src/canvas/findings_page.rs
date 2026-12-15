use omstr_edit::document_state::finding_rows::{EveryCourseFindings, FindingRow};
use omstr_edit::document_state::rule_set::RuleSetNotice;
use omstr_edit::finding_destinations::FindingTarget;
use omstr_model::primitives::MapPoint;
use wasm_bindgen::prelude::*;

use super::editor::to_json;
use super::views::{FindingArrivalView, FindingRowView, FindingsView, RuleSetNoticeView};
use super::CanvasSession;

fn target_name(target: &FindingTarget) -> &'static str {
    match target {
        FindingTarget::Control(_) => "control",
        FindingTarget::Leg { .. } => "leg",
        FindingTarget::Fork(_) => "fork",
        FindingTarget::RelayClass(_) => "relayClass",
        FindingTarget::MaskEdit(_) => "maskEdit",
        FindingTarget::SheetWindow(..) => "sheetWindow",
        FindingTarget::SplitRanges(_) => "splitRanges",
        FindingTarget::PrintArea(_) => "printArea",
    }
}

fn rule_set_notice_view(notice: &RuleSetNotice) -> RuleSetNoticeView {
    let (kind, newer_version) = match notice {
        RuleSetNotice::Missing(_) => ("missing", None),
        RuleSetNotice::Newer(reference) => ("newer", Some(reference.version)),
    };
    RuleSetNoticeView { kind, text: notice.text(), dot_label: notice.dot_label(), newer_version, can_be_dismissed: notice.can_be_dismissed() }
}

impl CanvasSession {
    fn finding_rows(&self) -> Vec<FindingRow> {
        self.every_course.as_ref().map(|found| self.state.finding_rows(&found.lists())).unwrap_or_default()
    }

    pub(crate) fn findings_view(&self) -> FindingsView {
        let state = &self.state;
        let event = state.event();
        let rows = self.finding_rows();
        let (button_title, warnings) = match &self.every_course {
            Some(found) => (state.findings_button_title(&found.lists()), state.total_warnings(&found.every_course)),
            None => ("検査".to_string(), 0),
        };
        FindingsView {
            checking: self.every_course.is_none(),
            has_courses: !event.courses.is_empty(),
            notices: rows.iter().filter(|row| row.is_notice).count(),
            rows: rows
                .iter()
                .map(|row| FindingRowView {
                    id: row.id,
                    warning: row.is_warning,
                    notice: row.is_notice,
                    heading: row.heading(),
                    courses: row.courses.clone(),
                    message: row.message.clone(),
                    label: row.destination.label(event, state.course_id()),
                    target: target_name(&row.destination.target),
                })
                .collect(),
            button_title,
            warnings,
            rule_set_version: event.rule_set.version,
            rule_set_notice: state.rule_set_notice().as_ref().map(rule_set_notice_view),
        }
    }

    pub(crate) fn finding_markers(&self) -> Vec<MapPoint> {
        self.every_course.as_ref().map(|found| self.state.finding_markers(&found.every_course)).unwrap_or_default()
    }

    pub(crate) fn branch_length_notices(&self) -> Vec<String> {
        let current = self.every_course.as_ref().map(|found| self.state.current_course_findings(&found.every_course)).unwrap_or_default();
        self.state.branch_length_notices(&current)
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn set_every_course_findings(&mut self, lists: Option<String>) -> Result<(), JsError> {
        self.every_course = match lists {
            Some(text) => Some(serde_json::from_str::<EveryCourseFindings>(&text).map_err(|error| JsError::new(&format!("検査の結果を読めない: {error}")))?),
            None => None,
        };
        Ok(())
    }

    pub fn go_to_finding(&mut self, id: u32) -> Result<String, JsError> {
        let row = self.finding_rows().into_iter().find(|row| row.id == id as usize).ok_or_else(|| JsError::new(&format!("所見の {id} 番は無い")))?;
        let arrival = self.state.go_to(&row.destination);
        self.open_page(arrival.destination_page);
        self.after_change();
        Ok(to_json(&FindingArrivalView {
            focus: arrival.focus.map(|point| [point.x, point.y]),
            assignment_class: arrival.assignment_class.map(|id| id.raw_value().to_owned()),
        }))
    }

    pub fn switch_rule_set(&mut self) {
        if let Some(RuleSetNotice::Newer(reference)) = self.state.rule_set_notice() {
            self.state.switch_rule_set(reference);
            self.after_change();
        }
    }
}
