use std::collections::HashSet;

use omstr_model::competition_class::CompetitionClassID;
use omstr_model::course_mask::MaskEditID;
use omstr_model::event::ControlID;
use omstr_model::primitives::MapPoint;
use omstr_rules::{FindingSubject, RuleFinding, Severity};

use super::pages::{page_of_finding, PageRequest, SidebarPage};
use super::DocumentState;
use crate::finding_destinations::{FindingDestination, FindingTarget};
use crate::finding_stages::{progress_of, stage_warnings, StageProgress};
use crate::finding_summary::{control_id_of, FindingObject, MergedFinding};
use crate::mask_notices::MaskNotice;
use crate::paper_notices::PaperNotice;
use crate::picking::Selection;
use crate::press_rules::Stage;
use crate::sheet_notices::SheetNotice;
use crate::split_notices::SplitNotice;

#[derive(Clone, Debug, PartialEq)]
pub struct FindingRow {
    pub id: usize,
    pub is_warning: bool,
    pub is_notice: bool,
    pub title: String,
    pub courses: String,
    pub message: String,
    pub destination: FindingDestination,
}

impl FindingRow {
    pub fn heading(&self) -> String {
        format!("{}・{}", if self.is_warning { "警告" } else { "注意" }, self.title)
    }
}

pub struct FindingLists<'a> {
    pub every_course: &'a [MergedFinding],
    pub mask_notices: &'a [MaskNotice],
    pub sheet_notices: &'a [SheetNotice],
    pub split_notices: &'a [SplitNotice],
    pub paper_notices: &'a [PaperNotice],
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EveryCourseFindings {
    pub every_course: Vec<MergedFinding>,
    pub mask_notices: Vec<MaskNotice>,
    pub sheet_notices: Vec<SheetNotice>,
    pub split_notices: Vec<SplitNotice>,
    pub paper_notices: Vec<PaperNotice>,
}

impl EveryCourseFindings {
    pub fn lists(&self) -> FindingLists<'_> {
        FindingLists {
            every_course: &self.every_course,
            mask_notices: &self.mask_notices,
            sheet_notices: &self.sheet_notices,
            split_notices: &self.split_notices,
            paper_notices: &self.paper_notices,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FindingArrival {
    pub focus: Option<MapPoint>,
    pub target: FindingTarget,
    pub assignment_class: Option<CompetitionClassID>,
    pub mask_edit: Option<MaskEditID>,
    pub page: Option<PageRequest>,
    pub destination_page: SidebarPage,
}

pub fn stage_of_target(target: &FindingTarget) -> Stage {
    match target {
        FindingTarget::Control(_) | FindingTarget::Leg { .. } | FindingTarget::Fork(_) | FindingTarget::SplitRanges(_) => Stage::Course,
        FindingTarget::MaskEdit(_) => Stage::WhiteAndSpecial,
        FindingTarget::RelayClass(_) | FindingTarget::SheetWindow(..) | FindingTarget::PrintArea(_) => Stage::Output,
    }
}

impl DocumentState {
    pub fn progress(&self, stage: Stage, every_course: &[MergedFinding], georeferenced: bool) -> StageProgress {
        progress_of(&self.event, stage, every_course, georeferenced)
    }

    pub fn total_warnings(&self, every_course: &[MergedFinding]) -> usize {
        stage_warnings(every_course).values().sum()
    }

    pub fn findings_button_title(&self, lists: &FindingLists) -> String {
        let notices = self.finding_rows(lists).iter().filter(|row| row.is_notice).count();
        let warnings = self.total_warnings(lists.every_course);
        if notices == 0 {
            format!("検査 警告 {warnings}")
        } else {
            format!("検査 警告 {warnings}・注意 {notices}")
        }
    }

    pub fn current_course_findings(&self, every_course: &[MergedFinding]) -> Vec<RuleFinding> {
        let Some(current) = self.course_id.as_ref() else { return Vec::new() };
        every_course.iter().flat_map(|merged| merged.findings.iter()).filter(|finding| &finding.course == current).cloned().collect()
    }

    pub fn finding_markers(&self, every_course: &[MergedFinding]) -> Vec<MapPoint> {
        self.current_course_findings(every_course).iter().filter(|finding| matches!(finding.subject, FindingSubject::Leg { .. })).map(|finding| finding.location).collect()
    }

    pub fn title_of(&self, merged: &MergedFinding) -> String {
        let code = |id: &ControlID| self.event.control(id).map_or("?".to_string(), |control| control.code.clone());
        match &merged.object {
            FindingObject::Control(id) => code(id),
            FindingObject::Leg { from, to, .. } => format!("{}→{}", code(from), code(to)),
            FindingObject::RelayClass(id) => self.event.competition_class(id).map_or("リレー".to_string(), |found| found.name.clone()),
            FindingObject::Fork(id) => format!("分岐 {}", self.event.fork_label(id)),
            FindingObject::Unresolved(..) => "?".to_string(),
        }
    }

    pub fn courses_title_of(&self, merged: &MergedFinding) -> String {
        let names: Vec<String> = merged.courses().iter().map(|id| self.event.course(id).map_or("?".to_string(), |course| course.name.clone())).collect();
        format!("コース {} で", names.join("・"))
    }

    pub fn mask_edit_title(&self, notice: &MaskNotice) -> String {
        let index = self.event.course(&notice.course).and_then(|course| course.mask.as_ref()).and_then(|mask| mask.edits.iter().position(|edit| edit.id == notice.edit));
        format!("白の手修正{}", index.map_or(String::new(), |index| format!(" {}", index + 1)))
    }

    pub fn finding_rows(&self, lists: &FindingLists) -> Vec<FindingRow> {
        let current = self.course_id.as_ref();
        let row = |is_warning: bool, is_notice: bool, title: String, courses: String, message: String, destination: FindingDestination| FindingRow {
            id: 0,
            is_warning,
            is_notice,
            title,
            courses,
            message,
            destination,
        };
        let mut rows: Vec<FindingRow> = Vec::new();
        for merged in lists.every_course {
            rows.push(row(
                merged.finding().severity == Severity::Warning,
                false,
                self.title_of(merged),
                self.courses_title_of(merged),
                merged.finding().message.clone(),
                merged.destination(current),
            ));
        }
        for notice in lists.mask_notices {
            rows.push(row(false, true, self.mask_edit_title(notice), format!("コース {} で", notice.course_name), notice.message(), notice.destination()));
        }
        for notice in lists.sheet_notices {
            rows.push(row(false, true, format!("シート「{}」", notice.sheet_name), notice.kind.tag().to_string(), notice.message(), notice.destination()));
        }
        for notice in lists.split_notices {
            rows.push(row(false, true, notice.message(), format!("コース {} で", notice.course_name), String::new(), notice.destination()));
        }
        for notice in lists.paper_notices {
            rows.push(row(false, true, notice.message(), format!("コース {} で", notice.course_name), String::new(), notice.destination()));
        }
        for (index, found) in rows.iter_mut().enumerate() {
            found.id = index;
        }
        rows
    }

    pub fn go_to(&mut self, destination: &FindingDestination) -> FindingArrival {
        if let Some(course) = &destination.course {
            if self.course_id.as_ref() != Some(course) {
                self.set_course_id(Some(course.clone()));
            }
        }
        self.enter(stage_of_target(&destination.target));
        let mut arrival = FindingArrival { focus: None, target: destination.target.clone(), assignment_class: None, mask_edit: None, page: None, destination_page: page_of_finding(&destination.target) };
        match &destination.target {
            FindingTarget::Control(id) => {
                arrival.focus = destination.location;
                self.open_card_on(Selection::Control(id.clone()));
            }
            FindingTarget::Leg { from, to } => {
                arrival.focus = destination.location;
                self.open_card_on(Selection::Leg { from: from.clone(), to: to.clone() });
            }
            FindingTarget::Fork(id) => self.focused_fork = Some(id.clone()),
            FindingTarget::RelayClass(id) => arrival.assignment_class = Some(id.clone()),
            FindingTarget::MaskEdit(id) => {
                self.selected_mask_edit = Some(id.clone());
                arrival.mask_edit = Some(id.clone());
                arrival.focus = self.course().and_then(|course| course.mask.as_ref()).and_then(|mask| mask.edits.iter().find(|edit| &edit.id == id)).and_then(|edit| {
                    let bounds = edit.shape.path().bounding_box()?;
                    Some(MapPoint::new(bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0))
                });
            }
            FindingTarget::SheetWindow(sheet, window) => arrival.page = self.show_paper(sheet, window.as_ref()),
            FindingTarget::SplitRanges(_) | FindingTarget::PrintArea(_) => {}
        }
        arrival
    }

    pub fn controls_missing_description(&self, every_course: &[MergedFinding], current: &[RuleFinding]) -> HashSet<ControlID> {
        let rule = "missing-description";
        let mut found: HashSet<ControlID> = every_course
            .iter()
            .filter(|merged| merged.finding().rule_id == rule)
            .filter_map(|merged| match &merged.object {
                FindingObject::Control(id) => Some(id.clone()),
                _ => None,
            })
            .collect();
        for finding in current.iter().filter(|finding| finding.rule_id == rule) {
            let omstr_rules::FindingSubject::Control(id) = &finding.subject else { continue };
            let Some(course) = self.event.courses.iter().find(|course| course.id == finding.course) else { continue };
            if let Some(control) = control_id_of(&self.event, id, course) {
                found.insert(control);
            }
        }
        found
    }
}
