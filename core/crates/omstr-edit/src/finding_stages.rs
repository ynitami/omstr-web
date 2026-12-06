use std::collections::HashMap;

use omstr_model::event::{ControlKind, Event};
use omstr_rules::Severity;

use crate::finding_summary::MergedFinding;
use crate::mask_notices::{MaskNotice, MaskNoticeKind};
use crate::paper_notices::{PaperNotice, PaperNoticeKind};
use crate::press_rules::Stage;
use crate::sheet_notices::{SheetNotice, SheetNoticeKind};
use crate::split_notices::{SplitNotice, SplitNoticeKind};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FindingStageKey {
    Rule(String),
    MaskNotice(MaskNoticeKind),
    SheetNotice(SheetNoticeKind),
    SplitNotice(SplitNoticeKind),
    PaperNotice(PaperNoticeKind),
}

pub const RULE_STAGES: [(&str, Stage); 9] = [
    ("forbidden-crossing", Stage::Course),
    ("impassable-crossing", Stage::Course),
    ("missing-description", Stage::Course),
    ("control-code", Stage::Course),
    ("fork-branch-length", Stage::Course),
    ("individual-fork", Stage::Course),
    ("relay-fairness", Stage::Output),
    ("relay-leg-order", Stage::Output),
    ("relay-common-finish", Stage::Output),
];

pub fn stage_of_mask_kind(kind: MaskNoticeKind) -> Stage {
    match kind {
        MaskNoticeKind::WhitensSectionControl => Stage::WhiteAndSpecial,
        MaskNoticeKind::WhitensSectionRoute => Stage::WhiteAndSpecial,
        MaskNoticeKind::WhitensKeptClearArea => Stage::WhiteAndSpecial,
    }
}

pub fn stage_of_sheet_kind(kind: SheetNoticeKind) -> Stage {
    match kind {
        SheetNoticeKind::OutsideMap => Stage::Output,
        SheetNoticeKind::PaperEdge => Stage::Output,
        SheetNoticeKind::Overlap => Stage::Output,
        SheetNoticeKind::SymbolsDoNotFit => Stage::Output,
        SheetNoticeKind::Forked => Stage::Output,
        SheetNoticeKind::NorthLines => Stage::Output,
    }
}

pub fn stage_of_split_kind(kind: SplitNoticeKind) -> Stage {
    match kind {
        SplitNoticeKind::NotOnAnySheet => Stage::Output,
    }
}

pub fn stage_of_paper_kind(kind: PaperNoticeKind) -> Stage {
    match kind {
        PaperNoticeKind::CourseDoesNotFitA3 => Stage::Output,
        PaperNoticeKind::PrintAreaDoesNotFitA3 => Stage::Output,
    }
}

pub fn finding_stages() -> Vec<(FindingStageKey, Stage)> {
    let mut table: Vec<(FindingStageKey, Stage)> = RULE_STAGES.iter().map(|(id, stage)| (FindingStageKey::Rule((*id).to_string()), *stage)).collect();
    table.extend(MaskNoticeKind::ALL.iter().map(|kind| (FindingStageKey::MaskNotice(*kind), stage_of_mask_kind(*kind))));
    table.extend(SheetNoticeKind::ALL.iter().map(|kind| (FindingStageKey::SheetNotice(*kind), stage_of_sheet_kind(*kind))));
    table.extend(SplitNoticeKind::ALL.iter().map(|kind| (FindingStageKey::SplitNotice(*kind), stage_of_split_kind(*kind))));
    table.extend(PaperNoticeKind::ALL.iter().map(|kind| (FindingStageKey::PaperNotice(*kind), stage_of_paper_kind(*kind))));
    table
}

pub fn stage_of_rule(rule_id: &str) -> Stage {
    RULE_STAGES.iter().find(|(id, _)| *id == rule_id).map_or(Stage::Course, |(_, stage)| *stage)
}

pub fn stage_of_mask_notice(notice: &MaskNotice) -> Stage {
    stage_of_mask_kind(notice.kind)
}

pub fn stage_of_sheet_notice(notice: &SheetNotice) -> Stage {
    stage_of_sheet_kind(notice.kind)
}

pub fn stage_of_split_notice(notice: &SplitNotice) -> Stage {
    stage_of_split_kind(notice.kind)
}

pub fn stage_of_paper_notice(notice: &PaperNotice) -> Stage {
    stage_of_paper_kind(notice.kind)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageProgress {
    pub warnings: usize,
    pub is_complete: Option<bool>,
}

pub fn stage_warnings(findings: &[MergedFinding]) -> HashMap<Stage, usize> {
    let mut counts: HashMap<Stage, usize> = HashMap::new();
    for merged in findings.iter().filter(|merged| merged.finding().severity == Severity::Warning) {
        *counts.entry(stage_of_rule(&merged.finding().rule_id)).or_insert(0) += 1;
    }
    counts
}

pub fn every_course_has_start_and_finish(event: &Event) -> bool {
    event.courses.iter().all(|course| {
        let kinds: Vec<ControlKind> = event.control_ids_used_by(course).iter().filter_map(|id| event.control(id).map(|control| control.kind)).collect();
        kinds.contains(&ControlKind::Start) && kinds.contains(&ControlKind::Finish)
    })
}

pub fn every_class_has_a_course(event: &Event) -> bool {
    event.classes.iter().all(|class| match &class.relay_legs {
        None => class.course_id.is_some(),
        Some(legs) => !legs.is_empty() && legs.iter().all(|leg| leg.course_id.is_some()),
    })
}

pub fn progress_of(event: &Event, stage: Stage, findings: &[MergedFinding], georeferenced: bool) -> StageProgress {
    let warnings = stage_warnings(findings).get(&stage).copied().unwrap_or(0);
    match stage {
        Stage::Map => StageProgress { warnings: 0, is_complete: Some(event.reference_underlay_id.is_some() && georeferenced) },
        Stage::Course => StageProgress { warnings, is_complete: Some(warnings == 0 && every_course_has_start_and_finish(event)) },
        Stage::WhiteAndSpecial => StageProgress { warnings: 0, is_complete: None },
        Stage::Output => StageProgress { warnings, is_complete: Some(warnings == 0 && every_class_has_a_course(event)) },
    }
}
