use omstr_model::competition_class::CompetitionClassID;
use omstr_model::course_mask::MaskEditID;
use omstr_model::event::{CourseControlID, CourseID, Event};
use omstr_model::forking::ForkID;
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_rules::FindingSubject;

use crate::finding_stages::{
    stage_of_mask_notice, stage_of_paper_notice, stage_of_rule, stage_of_sheet_notice,
};
use crate::finding_summary::MergedFinding;
use crate::mask_notices::MaskNotice;
use crate::paper_notices::PaperNotice;
use crate::press_rules::Stage;
use crate::sheet_notices::SheetNotice;
use crate::split_notices::SplitNotice;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FindingTarget {
    Control(CourseControlID),
    Leg { from: CourseControlID, to: CourseControlID },
    Fork(ForkID),
    RelayClass(CompetitionClassID),
    MaskEdit(MaskEditID),
    SheetWindow(SheetID, Option<SheetWindowID>),
    SplitRanges(CourseID),
    PrintArea(CourseID),
}

#[derive(Clone, Debug, PartialEq)]
pub struct FindingDestination {
    pub stage: Stage,
    pub course: Option<CourseID>,
    pub target: FindingTarget,
    pub location: Option<MapPoint>,
}

impl FindingDestination {
    pub fn label(&self, event: &Event, current: Option<&CourseID>) -> String {
        let verb = match &self.target {
            FindingTarget::Fork(_) | FindingTarget::RelayClass(_) => "見る",
            FindingTarget::Control(_)
            | FindingTarget::Leg { .. }
            | FindingTarget::MaskEdit(_)
            | FindingTarget::SheetWindow(..)
            | FindingTarget::SplitRanges(_)
            | FindingTarget::PrintArea(_) => "直す",
        };
        match &self.target {
            FindingTarget::SheetWindow(..) => return "紙で見る →".to_string(),
            FindingTarget::SplitRanges(_) => return "分割範囲を見る →".to_string(),
            FindingTarget::PrintArea(_) => return "印刷範囲を見る →".to_string(),
            _ => {}
        }
        if let Some(course) = &self.course {
            if Some(course) != current {
                let name = event.course(course).map_or("?".to_string(), |found| found.name.clone());
                return format!("コース {name} に替えて{verb} →");
            }
        }
        if matches!(self.target, FindingTarget::RelayClass(_)) {
            return "割り当てを見る →".to_string();
        }
        format!("段階 {} で{verb} →", self.stage.raw_value())
    }
}

impl MergedFinding {
    pub fn destination(&self, current: Option<&CourseID>) -> FindingDestination {
        let finding = self.finding_in(current);
        let target = match &finding.subject {
            FindingSubject::Control(id) => FindingTarget::Control(id.clone()),
            FindingSubject::Leg { from, to, .. } => FindingTarget::Leg { from: from.clone(), to: to.clone() },
            FindingSubject::Fork(id) => FindingTarget::Fork(id.clone()),
            FindingSubject::RelayClass(id) => FindingTarget::RelayClass(id.clone()),
        };
        let course = if matches!(target, FindingTarget::RelayClass(_)) { None } else { Some(finding.course.clone()) };
        FindingDestination { stage: stage_of_rule(&finding.rule_id), course, target, location: Some(finding.location) }
    }
}

impl MaskNotice {
    pub fn destination(&self) -> FindingDestination {
        FindingDestination {
            stage: stage_of_mask_notice(self),
            course: Some(self.course.clone()),
            target: FindingTarget::MaskEdit(self.edit.clone()),
            location: None,
        }
    }
}

impl SheetNotice {
    pub fn destination(&self) -> FindingDestination {
        FindingDestination {
            stage: stage_of_sheet_notice(self),
            course: None,
            target: FindingTarget::SheetWindow(self.sheet.clone(), self.window().cloned()),
            location: None,
        }
    }
}

impl SplitNotice {
    pub fn destination(&self) -> FindingDestination {
        FindingDestination { stage: Stage::Course, course: Some(self.course.clone()), target: FindingTarget::SplitRanges(self.course.clone()), location: None }
    }
}

impl PaperNotice {
    pub fn destination(&self) -> FindingDestination {
        FindingDestination {
            stage: stage_of_paper_notice(self),
            course: Some(self.course.clone()),
            target: FindingTarget::PrintArea(self.course.clone()),
            location: None,
        }
    }
}
