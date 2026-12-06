mod support;

use std::collections::HashSet;
use std::path::PathBuf;

use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
use omstr_edit::finding_stages::{
    finding_stages, progress_of, stage_of_rule, FindingStageKey, StageProgress,
};
use omstr_edit::finding_summary::{FindingObject, MergedFinding};
use omstr_edit::mask_notices::{MaskNotice, MaskNoticeKind};
use omstr_edit::paper_notices::{PaperNotice, PaperNoticeKind};
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_notices::{SheetNotice, SheetNoticeCounterpart, SheetNoticeKind, SheetNoticeSubject};
use omstr_edit::split_notices::SplitNoticeKind;
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::course_mask::MaskEditID;
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, UnderlayID,
};
use omstr_model::forking::ForkID;
use omstr_model::primitives::MapPoint;
use omstr_model::relay::RelayLeg;
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_rules::{FeatureOrigin, FindingKind, FindingSubject, RuleFinding, Severity};

fn rule_row_ids(value: &serde_json::Value, found: &mut HashSet<String>) {
    match value {
        serde_json::Value::Object(object) => {
            if object.contains_key("severity") {
                if let Some(id) = object.get("id").and_then(|id| id.as_str()) {
                    found.insert(id.to_string());
                }
            }
            object.values().for_each(|inner| rule_row_ids(inner, found));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|inner| rule_row_ids(inner, found)),
        _ => {}
    }
}

fn bundled_rule_rows() -> HashSet<String> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../omstr-rules/resources");
    let mut rows = HashSet::new();
    let mut files = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }
        files += 1;
        let mut here = HashSet::new();
        rule_row_ids(&serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap(), &mut here);
        assert!(!here.contains("omstr.course-checks"));
        rows.extend(here);
    }
    assert!(files > 0);
    rows
}

#[test]
fn every_rule_row_and_every_notice_has_a_stage() {
    let mut keys: HashSet<FindingStageKey> = HashSet::new();
    keys.extend(MaskNoticeKind::ALL.iter().map(|kind| FindingStageKey::MaskNotice(*kind)));
    keys.extend(SheetNoticeKind::ALL.iter().map(|kind| FindingStageKey::SheetNotice(*kind)));
    keys.extend(SplitNoticeKind::ALL.iter().map(|kind| FindingStageKey::SplitNotice(*kind)));
    keys.extend(PaperNoticeKind::ALL.iter().map(|kind| FindingStageKey::PaperNotice(*kind)));
    keys.extend(bundled_rule_rows().into_iter().map(FindingStageKey::Rule));

    let table: HashSet<FindingStageKey> = finding_stages().into_iter().map(|(key, _)| key).collect();
    assert_eq!(keys.difference(&table).collect::<Vec<_>>(), Vec::<&FindingStageKey>::new());
    assert_eq!(table.difference(&keys).collect::<Vec<_>>(), Vec::<&FindingStageKey>::new());
}

#[test]
fn the_notice_kind_lists_hold_every_kind_in_swifts_order() {
    assert_eq!(
        MaskNoticeKind::ALL,
        [MaskNoticeKind::WhitensSectionControl, MaskNoticeKind::WhitensSectionRoute, MaskNoticeKind::WhitensKeptClearArea]
    );
    assert_eq!(
        SheetNoticeKind::ALL,
        [
            SheetNoticeKind::OutsideMap,
            SheetNoticeKind::PaperEdge,
            SheetNoticeKind::Overlap,
            SheetNoticeKind::SymbolsDoNotFit,
            SheetNoticeKind::Forked,
            SheetNoticeKind::NorthLines
        ]
    );
    assert_eq!(SplitNoticeKind::ALL, [SplitNoticeKind::NotOnAnySheet]);
    assert_eq!(PaperNoticeKind::ALL, [PaperNoticeKind::CourseDoesNotFitA3, PaperNoticeKind::PrintAreaDoesNotFitA3]);
}

fn stage_in_table(key: FindingStageKey) -> Stage {
    finding_stages().into_iter().find(|(found, _)| *found == key).map(|(_, stage)| stage).unwrap()
}

#[test]
fn class_and_assignment_findings_go_to_output_and_the_rest_to_course() {
    for id in ["relay-fairness", "relay-leg-order", "relay-common-finish"] {
        assert_eq!(stage_in_table(FindingStageKey::Rule(id.to_string())), Stage::Output, "{id}");
        assert_eq!(stage_of_rule(id), Stage::Output, "{id}");
    }
    for id in ["forbidden-crossing", "impassable-crossing", "missing-description", "control-code", "fork-branch-length", "individual-fork"] {
        assert_eq!(stage_in_table(FindingStageKey::Rule(id.to_string())), Stage::Course, "{id}");
        assert_eq!(stage_of_rule(id), Stage::Course, "{id}");
    }
    for kind in MaskNoticeKind::ALL {
        assert_eq!(stage_in_table(FindingStageKey::MaskNotice(kind)), Stage::WhiteAndSpecial);
    }
    for kind in SheetNoticeKind::ALL {
        assert_eq!(stage_in_table(FindingStageKey::SheetNotice(kind)), Stage::Output);
    }
    for kind in SplitNoticeKind::ALL {
        assert_eq!(stage_in_table(FindingStageKey::SplitNotice(kind)), Stage::Output);
    }
    for kind in PaperNoticeKind::ALL {
        assert_eq!(stage_in_table(FindingStageKey::PaperNotice(kind)), Stage::Output);
    }
}

fn finding(rule_id: &str, severity: Severity) -> MergedFinding {
    MergedFinding {
        findings: vec![RuleFinding {
            rule_id: rule_id.to_string(),
            severity,
            course: CourseID::new("A"),
            subject: FindingSubject::Control(CourseControlID::new("x")),
            location: MapPoint::new(0.0, 0.0),
            message: String::new(),
        }],
        object: FindingObject::Control(ControlID::new("x")),
    }
}

fn event_with_a_complete_course() -> Event {
    let mut event = Event::new("Test", 10000);
    let start = Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0));
    let finish = Control::new(ControlID::new("f"), "F1", ControlKind::Finish, MapPoint::new(50.0, 0.0));
    event.controls = vec![start.clone(), finish.clone()];
    let mut course = Course::new(CourseID::new("A"), "A", 10000);
    course.elements = [&start, &finish]
        .iter()
        .map(|control| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("A-{}", control.code)), control.id.clone())))
        .collect();
    event.courses = vec![course];
    event.classes = vec![class("M21", Some("A"))];
    event
}

fn class(name: &str, course: Option<&str>) -> CompetitionClass {
    CompetitionClass {
        id: CompetitionClassID::new(name),
        name: name.to_string(),
        course_id: course.map(CourseID::new),
        relay_legs: None,
    }
}

#[test]
fn only_warnings_count_and_only_their_own_stage() {
    let event = event_with_a_complete_course();
    let findings = [finding("missing-description", Severity::Warning), finding("control-code", Severity::Notice), finding("relay-fairness", Severity::Warning)];
    assert_eq!(progress_of(&event, Stage::Course, &findings, true).warnings, 1);
    assert_eq!(progress_of(&event, Stage::Output, &findings, true).warnings, 1);
    assert_eq!(progress_of(&event, Stage::WhiteAndSpecial, &findings, true), StageProgress { warnings: 0, is_complete: None });
}

#[test]
fn the_course_stage_is_complete_without_warnings_and_with_a_start_and_finish_in_every_course() {
    let mut event = event_with_a_complete_course();
    assert_eq!(progress_of(&event, Stage::Course, &[], false).is_complete, Some(true));
    assert_eq!(progress_of(&event, Stage::Course, &[finding("missing-description", Severity::Warning)], false).is_complete, Some(false));
    event.courses.push(Course::new(CourseID::new("B"), "B", 10000));
    assert_eq!(progress_of(&event, Stage::Course, &[], false).is_complete, Some(false));
}

#[test]
fn the_output_stage_is_complete_when_every_class_has_a_course() {
    let mut event = event_with_a_complete_course();
    assert_eq!(progress_of(&event, Stage::Output, &[], false).is_complete, Some(true));
    event.classes.push(class("W21", None));
    assert_eq!(progress_of(&event, Stage::Output, &[], false).is_complete, Some(false));
    let mut relay = class("Relay", None);
    relay.relay_legs = Some(vec![RelayLeg { course_id: Some(CourseID::new("A")) }, RelayLeg { course_id: None }]);
    event.classes[1] = relay.clone();
    assert_eq!(progress_of(&event, Stage::Output, &[], false).is_complete, Some(false));
    relay.relay_legs = Some(vec![RelayLeg { course_id: Some(CourseID::new("A")) }]);
    event.classes[1] = relay;
    assert_eq!(progress_of(&event, Stage::Output, &[], false).is_complete, Some(true));
}

#[test]
fn the_map_stage_needs_a_reference_map_and_latitude_and_longitude() {
    let mut event = event_with_a_complete_course();
    assert_eq!(progress_of(&event, Stage::Map, &[], true).is_complete, Some(false));
    event.reference_underlay_id = Some(UnderlayID::new("map"));
    assert_eq!(progress_of(&event, Stage::Map, &[], false).is_complete, Some(false));
    assert_eq!(progress_of(&event, Stage::Map, &[], true).is_complete, Some(true));
}

fn event_with_two_courses() -> Event {
    let mut event = Event::new("Jynkänvuori のコース設定", 10000);
    event.courses = vec![Course::new(CourseID::new("A"), "A", 10000), Course::new(CourseID::new("B"), "B", 10000)];
    event
}

fn located(rule_id: &str, course: &str, subject: FindingSubject) -> RuleFinding {
    RuleFinding {
        rule_id: rule_id.to_string(),
        severity: Severity::Warning,
        course: CourseID::new(course),
        subject,
        location: MapPoint::new(1.0, 2.0),
        message: String::new(),
    }
}

#[test]
fn a_control_finding_goes_to_stage_2_in_the_current_course_when_that_course_has_it() {
    let event = event_with_two_courses();
    let a = CourseID::new("A");
    let b = CourseID::new("B");
    let merged = MergedFinding {
        findings: vec![
            located("missing-description", "A", FindingSubject::Control(CourseControlID::new("a-31"))),
            located("missing-description", "B", FindingSubject::Control(CourseControlID::new("b-31"))),
        ],
        object: FindingObject::Control(ControlID::new("31")),
    };
    let in_b = merged.destination(Some(&b));
    assert_eq!(
        in_b,
        FindingDestination {
            stage: Stage::Course,
            course: Some(b.clone()),
            target: FindingTarget::Control(CourseControlID::new("b-31")),
            location: Some(MapPoint::new(1.0, 2.0))
        }
    );
    assert_eq!(in_b.label(&event, Some(&b)), "段階 2 で直す →");
    let from_all = merged.destination(None);
    assert_eq!(from_all.course, Some(a));
    assert_eq!(from_all.label(&event, None), "コース A に替えて直す →");
}

#[test]
fn each_kind_of_object_has_its_own_stage_and_label() {
    let event = event_with_two_courses();
    let a = CourseID::new("A");
    let b = CourseID::new("B");

    let leg = MergedFinding {
        findings: vec![located(
            "forbidden-crossing",
            "A",
            FindingSubject::Leg {
                from: CourseControlID::new("s"),
                to: CourseControlID::new("31"),
                feature: FeatureOrigin::Underlay { isom: 520, symbol: "520.0".to_string() },
                kind: FindingKind::Crosses,
            },
        )],
        object: FindingObject::Control(ControlID::new("x")),
    };
    assert_eq!(leg.destination(Some(&a)).target, FindingTarget::Leg { from: CourseControlID::new("s"), to: CourseControlID::new("31") });
    assert_eq!(leg.destination(Some(&a)).label(&event, Some(&a)), "段階 2 で直す →");

    let fork = MergedFinding {
        findings: vec![located("fork-branch-length", "B", FindingSubject::Fork(ForkID::new("f")))],
        object: FindingObject::Fork(ForkID::new("f")),
    };
    assert_eq!(fork.destination(Some(&b)).stage, Stage::Course);
    assert_eq!(fork.destination(Some(&b)).label(&event, Some(&b)), "段階 2 で見る →");
    assert_eq!(fork.destination(Some(&a)).label(&event, Some(&a)), "コース B に替えて見る →");

    let relay = MergedFinding {
        findings: vec![located("relay-fairness", "A", FindingSubject::RelayClass(CompetitionClassID::new("r")))],
        object: FindingObject::RelayClass(CompetitionClassID::new("r")),
    };
    let to_relay = relay.destination(Some(&b));
    assert_eq!(to_relay.stage, Stage::Output);
    assert_eq!(to_relay.course, None);
    assert_eq!(to_relay.label(&event, Some(&b)), "割り当てを見る →");

    let notice = MaskNotice { course: a.clone(), course_name: "A".to_string(), edit: MaskEditID::new("e"), kind: MaskNoticeKind::WhitensSectionRoute };
    assert_eq!(
        notice.destination(),
        FindingDestination { stage: Stage::WhiteAndSpecial, course: Some(a.clone()), target: FindingTarget::MaskEdit(MaskEditID::new("e")), location: None }
    );
    assert_eq!(notice.destination().label(&event, Some(&a)), "段階 3 で直す →");

    let sheet_notice = SheetNotice {
        sheet: SheetID::new("p"),
        sheet_name: "練習".to_string(),
        subject: SheetNoticeSubject::Window { id: SheetWindowID::new("w"), number: 1 },
        kind: SheetNoticeKind::Overlap,
        counterpart: Some(SheetNoticeCounterpart::Title),
    };
    assert_eq!(
        sheet_notice.destination(),
        FindingDestination {
            stage: Stage::Output,
            course: None,
            target: FindingTarget::SheetWindow(SheetID::new("p"), Some(SheetWindowID::new("w"))),
            location: None
        }
    );
    assert_eq!(sheet_notice.destination().label(&event, Some(&b)), "紙で見る →");
}

#[test]
fn a_paper_notice_leads_to_the_print_area_page() {
    let event = event_with_two_courses();
    let a = CourseID::new("A");
    let notice = PaperNotice { course: a.clone(), course_name: "A".to_string(), print_scale: 10000, kind: PaperNoticeKind::CourseDoesNotFitA3 };
    assert_eq!(notice.destination().stage, Stage::Output);
    assert_eq!(notice.destination().course, Some(a.clone()));
    assert_eq!(notice.destination().target, FindingTarget::PrintArea(a.clone()));
    assert_eq!(notice.destination().label(&event, Some(&a)), "印刷範囲を見る →");
}
