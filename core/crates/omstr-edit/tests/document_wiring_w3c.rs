mod support;

use omstr_edit::course_checks::CourseChecks;
use omstr_edit::document_state::finding_rows::{stage_of_target, FindingLists};
use omstr_edit::document_state::rule_set::RuleSetNotice;
use omstr_edit::document_state::DocumentState;
use omstr_edit::finding_destinations::{FindingDestination, FindingTarget};
use omstr_edit::finding_summary::findings_of_every_course;
use omstr_edit::mask_notices::{MaskNotice, MaskNoticeKind};
use omstr_edit::paper_notices::{PaperNotice, PaperNoticeKind};
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_notices::{SheetNotice, SheetNoticeKind, SheetNoticeSubject};
use omstr_edit::split_notices::{SplitNotice, SplitNoticeKind};
use omstr_model::control_description::ControlDescription;
use omstr_model::course_mask::MaskEditID;
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, PurpleBlend, RuleSetReference, Underlay,
    UnderlayID, UnderlayKind,
};
use omstr_model::forking::ForkID;
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::ProjectFormat;
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_model::symbology::CourseSymbolID;
use support::{state, two_courses};

fn undone(s: &mut DocumentState, name: &str, act: impl FnOnce(&mut DocumentState)) {
    let before = s.event().clone();
    let count = s.undo_count();
    act(s);
    assert_ne!(*s.event(), before, "{name}");
    assert_eq!(s.undo_count(), count + 1, "{name}");
    assert_eq!(s.undo_action_name(), Some(name));
    assert!(s.undo());
    assert_eq!(*s.event(), before, "{name}");
}

#[test]
fn creates_renames_assigns_and_deletes_classes_with_undo_and_keeps_them_on_reopen() {
    let mut s = state(two_courses());
    let first = s.course_id().unwrap().clone();
    let m21 = s.add_class_named(" M21A ").unwrap();
    let w21 = s.add_class_named("W21A").unwrap();
    assert_eq!(s.add_class_named("W21A"), None);
    assert!(s.message().is_some());
    s.add_course();
    let second = s.course_id().unwrap().clone();
    s.assign_class(&w21, Some(&second));
    s.rename_class(&m21, "M21E");
    assert_eq!(s.event().class_names_of(&first), vec!["M21E"]);
    assert_eq!(s.event().class_names_of(&second), vec!["W21A"]);

    assert!(s.undo());
    assert_eq!(s.event().class_names_of(&first), vec!["M21A"]);
    assert!(s.undo());
    assert_eq!(s.event().class_names_of(&first), vec!["M21A", "W21A"]);
    assert!(s.redo());
    assert!(s.redo());
    assert_eq!(s.event().class_names_of(&second), vec!["W21A"]);

    s.delete_class(&m21);
    assert!(s.event().competition_class(&m21).is_none());
    assert!(s.undo());
    assert_eq!(s.event().competition_class(&m21).unwrap().name, "M21E");

    let reopened = ProjectFormat::decode(&ProjectFormat::encode(s.event()).unwrap()).unwrap();
    assert_eq!(reopened.classes, s.event().classes);
    assert_eq!(reopened.class_names_of(&second), vec!["W21A"]);
}

#[test]
fn every_class_edit_carries_its_swift_name_and_is_undone_by_one_undo() {
    let mut s = state(two_courses());
    let id = s.add_class_named("M21").unwrap();
    let relay = s.add_class_named("Relay").unwrap();
    undone(&mut s, "クラス名を変える", |s| s.rename_class(&id, "M21E"));
    undone(&mut s, "クラスのコースを変える", |s| s.assign_class(&id, Some(&CourseID::new("course-b"))));
    undone(&mut s, "走数を変える", |s| s.set_relay_leg_count(2, &relay));
    s.set_relay_leg_count(2, &relay);
    undone(&mut s, "2 走のコースを変える", |s| s.set_relay_leg(2, &relay, Some(&CourseID::new("course-b"))));
    undone(&mut s, "個人戦にする", |s| s.set_relay_leg_count(0, &relay));
    undone(&mut s, "クラスを消す", |s| s.delete_class(&id));
}

#[test]
fn building_assignments_creates_entrants_and_one_undo_removes_them() {
    let mut s = state(two_courses());
    let course = s.course_id().unwrap().clone();
    let id = s.add_class_named("M21").unwrap();
    s.assign_class(&id, Some(&course));
    assert_eq!(s.assignment_refusal_reasons(&id), Vec::<String>::new());
    undone(&mut s, "競技者の割り当てを作る", |s| s.build_assignments(&id, 3));
    s.build_assignments(&id, 3);
    assert_eq!(s.entrant_count(&id), 3);
    let rows = s.assignment_rows(&id);
    assert_eq!(rows.len(), 3);
    assert_eq!(s.assignment_entries(&id).len(), 3);
    assert_eq!(s.courses_of_class(&id), vec![course]);
}

#[test]
fn an_unassignable_class_is_refused_with_its_reasons_and_leaves_the_document_alone() {
    let mut s = state(two_courses());
    let id = s.add_class_named("M21").unwrap();
    s.assign_class(&id, None);
    let reasons = s.assignment_refusal_reasons(&id);
    assert!(!reasons.is_empty());
    let before = s.event().clone();
    s.build_assignments(&id, 3);
    assert_eq!(*s.event(), before);
    assert!(s.message().is_some());
}

#[test]
fn course_setting_edits_carry_swift_names_and_are_undone_by_one_undo() {
    let mut s = state(two_courses());
    undone(&mut s, "コース名を変える", |s| s.rename_course("新しい名前"));
    undone(&mut s, "印刷縮尺を変える", |s| s.set_current_print_scale(15000));
    undone(&mut s, "登距離を変える", |s| s.set_current_climb(Some(120.0)));
    undone(&mut s, "印刷範囲を最初の枠に戻す", |s| s.clear_print_area());
    undone(&mut s, "コースを消す", |s| s.delete_current_course());
    let before = s.event().clone();
    s.rename_course("");
    assert_eq!(*s.event(), before);
}

#[test]
fn places_special_symbols_and_sets_print_scale_climb_and_area_settings() {
    let mut s = state(two_courses());
    let course = s.course_id().unwrap().clone();
    s.perform("特殊記号を置く", |event, random_bytes| {
        omstr_edit::event_editing::add_special_symbol(event, CourseSymbolID::OutOfBoundsArea, vec![MapPoint::new(60.0, -60.0), MapPoint::new(70.0, -60.0), MapPoint::new(70.0, -70.0)], None, &mut || random_bytes());
        Ok(())
    });
    let special = s.event().special_symbols[0].id.clone();
    undone(&mut s, "このコースだけに出す", |s| s.set_special_symbol_courses(&special, true));
    s.set_special_symbol_courses(&special, true);
    assert_eq!(s.event().special_symbols[0].courses, Some(vec![course.clone()]));
    undone(&mut s, "全コースに出す", |s| s.set_special_symbol_courses(&special, false));
    s.set_special_symbol_courses(&special, false);
    assert_eq!(s.event().special_symbols[0].courses, None);

    s.set_current_print_scale(15000);
    assert_eq!(s.course().unwrap().print_scale, 15000);
    s.set_current_print_scale(10000);
    assert_eq!(s.course().unwrap().print_scale, 10000);
    let factor = s.view().layout.as_ref().unwrap().sizing.print_factor;
    assert!((factor - 1.5).abs() < 1e-9, "{factor}");
    s.set_current_climb(Some(120.0));
    assert_eq!(s.course().unwrap().climb, Some(120.0));
    s.clear_print_area();
    assert_eq!(s.course().unwrap().print_area, None);
}

fn with_underlay() -> (DocumentState, UnderlayID) {
    let mut event = two_courses();
    let id = UnderlayID::new("map");
    event.underlays = vec![Underlay::new(id.clone(), UnderlayKind::Ocad, "map.ocd"), Underlay::new(UnderlayID::new("other"), UnderlayKind::Ocad, "other.ocd")];
    (state(event), id)
}

#[test]
fn underlay_settings_are_one_undoable_edit_each() {
    let (mut s, id) = with_underlay();
    undone(&mut s, "下絵の表示を変える", |s| s.set_display(&id, false, |display| display.dim_percent = 40.0));
    undone(&mut s, "紫を入れる位置を変える", |s| s.set_lower_purple_position(&id, Some(3)));
    let blend = if s.event().underlay(&id).unwrap().purple_blend == PurpleBlend::Multiply { PurpleBlend::Insert } else { PurpleBlend::Multiply };
    let name = if blend == PurpleBlend::Multiply { "紫を乗算にする" } else { "紫を差し込む" };
    undone(&mut s, name, |s| s.set_purple_blend(&id, blend));
}

#[test]
fn a_live_display_change_previews_only_that_underlay_without_a_history_step_and_commits_as_one() {
    let (mut s, id) = with_underlay();
    let other = UnderlayID::new("other");
    let other_before = s.event().underlay(&other).unwrap().display;
    let count = s.undo_count();
    s.begin_preview();
    s.set_display(&id, true, |display| display.dim_percent = 55.0);
    assert_eq!(s.event().underlay(&id).unwrap().display.dim_percent, 55.0);
    assert_eq!(s.event().underlay(&other).unwrap().display, other_before);
    assert_eq!(s.undo_count(), count);
    s.commit_preview("下絵の表示を変える");
    assert_eq!(s.undo_count(), count + 1);
    assert_eq!(s.undo_action_name(), Some("下絵の表示を変える"));
}

#[test]
fn switching_the_rule_set_is_one_undoable_edit_named_after_the_version() {
    let mut event = two_courses();
    event.rule_set = RuleSetReference::course_checks_version_one();
    let mut s = state(event);
    let newest = RuleSetReference::current();
    assert_eq!(s.rule_set_notice(), Some(RuleSetNotice::Newer(newest.clone())));
    undone(&mut s, &format!("規則セットを v{} に切り替える", newest.version), |s| s.switch_rule_set(newest.clone()));
    s.switch_rule_set(newest);
    assert_eq!(s.rule_set_notice(), None);
}

#[test]
fn rule_set_notice_texts_read_as_swift_wrote_them() {
    let missing = RuleSetReference::new("omstr.course-checks", 99);
    let newer = RuleSetNotice::Newer(RuleSetReference::new("omstr.course-checks", 2));
    assert_eq!(newer.text(), "新しい規則セット omstr.course-checks v2 があります（フォーキングの行が増えました）。このプロジェクトは古い版で検査しています");
    assert_eq!(newer.dot_label(), "新しい規則セットがあります");
    assert!(newer.can_be_dismissed());
    let absent = RuleSetNotice::Missing(missing.clone());
    assert_eq!(absent.dot_label(), "規則セットがアプリにありません");
    assert!(!absent.can_be_dismissed());
    assert_eq!(absent.text(), omstr_rules::RuleSetError::Missing(missing.clone()).message());
    let mut event = two_courses();
    event.rule_set = missing.clone();
    assert_eq!(state(event).rule_set_notice(), Some(RuleSetNotice::Missing(missing)));
}

fn shared_undescribed() -> Event {
    let mut event = Event::new("Shared", 10000);
    let start = Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0));
    let one = Control::new(ControlID::new("a"), "31", ControlKind::Control, MapPoint::new(40.0, 0.0));
    let two = Control::new(ControlID::new("b"), "32", ControlKind::Control, MapPoint::new(60.0, 0.0));
    let finish = Control::new(ControlID::new("f"), "F1", ControlKind::Finish, MapPoint::new(80.0, 0.0));
    event.controls = vec![start.clone(), one.clone(), two.clone(), finish.clone()];
    event.courses = ["A", "B"]
        .iter()
        .map(|name| {
            let mut course = Course::new(CourseID::new(*name), *name, 10000);
            course.elements = [&start, &one, &two, &finish]
                .iter()
                .map(|control| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{name}-{}", control.code)), control.id.clone())))
                .collect();
            course
        })
        .collect();
    event
}

fn every_course(event: &Event) -> Vec<omstr_edit::finding_summary::MergedFinding> {
    let checks = CourseChecks::new(event, vec![]);
    findings_of_every_course(&checks, event, &mut || false).unwrap()
}

#[test]
fn a_row_without_a_feature_carries_the_warning() {
    let mut s = state(shared_undescribed());
    let control = ControlID::new("a");
    s.perform("定義を入れる", |event, _| {
        omstr_edit::description_editing::set_description(event, ControlDescription { feature: Some("1.7".to_string()), ..ControlDescription::default() }, &control)
    });
    let all = every_course(s.event());
    let current = CourseChecks::new(s.event(), vec![]).findings(s.event(), s.course().unwrap());
    let missing = s.controls_missing_description(&all, &current);
    assert!(!missing.contains(&ControlID::new("a")));
    assert!(missing.contains(&ControlID::new("b")));
    assert!(!missing.is_empty());
}

#[test]
fn the_rail_counts_warnings_of_every_course_once_and_ticks_finished_stages() {
    let s = state(shared_undescribed());
    let all = every_course(&s.event().clone());
    let missing = all.iter().filter(|merged| merged.finding().rule_id == "missing-description").count();
    assert!(missing > 0);
    let course = s.progress(Stage::Course, &all, false);
    assert!(course.warnings >= missing);
    assert_eq!(course.is_complete, Some(course.warnings == 0));
    assert_eq!(s.progress(Stage::WhiteAndSpecial, &all, false).is_complete, None);
    let sum: usize = [Stage::Map, Stage::Course, Stage::WhiteAndSpecial, Stage::Output].iter().map(|stage| s.progress(*stage, &all, false).warnings).sum();
    assert_eq!(s.total_warnings(&all), sum);
}

#[test]
fn finding_titles_and_row_headings_read_as_swift_wrote_them() {
    let s = state(shared_undescribed());
    let all = every_course(s.event());
    let missing = all.iter().find(|merged| merged.finding().rule_id == "missing-description").unwrap();
    assert_eq!(s.title_of(missing), "31");
    let missing_titles: Vec<String> = all.iter().filter(|merged| merged.finding().rule_id == "missing-description").map(|merged| s.title_of(merged)).collect();
    assert_eq!(missing_titles, vec!["31".to_string(), "32".to_string()]);
    assert_eq!(s.courses_title_of(missing), "コース A・B で");
    let rows = s.finding_rows(&FindingLists { every_course: &all, mask_notices: &[], sheet_notices: &[], split_notices: &[], paper_notices: &[] });
    assert!(!rows.is_empty());
    let row = rows.iter().find(|row| row.title == "31").unwrap();
    assert_eq!(row.heading(), "警告・31");
    assert_eq!(rows.iter().map(|row| row.id).collect::<Vec<_>>(), (0..rows.len()).collect::<Vec<_>>());
    let lists = FindingLists { every_course: &all, mask_notices: &[], sheet_notices: &[], split_notices: &[], paper_notices: &[] };
    assert_eq!(s.findings_button_title(&lists), format!("検査 警告 {}", s.total_warnings(&all)));
}

#[test]
fn rows_come_in_the_order_rules_masks_sheets_splits_papers_and_notices_count_on_the_button() {
    let mut event = shared_undescribed();
    event.courses[0].mask = Some(omstr_model::course_mask::CourseMask { edits: vec![omstr_model::course_mask::MaskEdit {
        id: MaskEditID::new("e"),
        operation: omstr_model::course_mask::MaskEditOperation::AddToWhiteRange,
        shape: omstr_model::course_mask::MaskShape::Circle { center: MapPoint::new(0.0, 0.0), radius: 1.0 },
        is_enabled: true,
    }], ..Default::default() });
    let s = state(event);
    let all = every_course(s.event());
    let mask = [MaskNotice { course: CourseID::new("A"), course_name: "A".to_string(), edit: MaskEditID::new("e"), kind: MaskNoticeKind::WhitensSectionRoute }];
    let sheet = [SheetNotice {
        sheet: SheetID::new("p"),
        sheet_name: "練習".to_string(),
        subject: SheetNoticeSubject::Window { id: SheetWindowID::new("w"), number: 1 },
        kind: SheetNoticeKind::PaperEdge,
        counterpart: None,
    }];
    let split = [SplitNotice { course: CourseID::new("B"), course_name: "B".to_string(), range: 2, kind: SplitNoticeKind::NotOnAnySheet }];
    let paper = [PaperNotice { course: CourseID::new("A"), course_name: "A".to_string(), print_scale: 10000, paper: "A4 縦".to_string(), kind: PaperNoticeKind::CourseDoesNotFitPaper }];
    let lists = FindingLists { every_course: &all, mask_notices: &mask, sheet_notices: &sheet, split_notices: &split, paper_notices: &paper };
    let rows = s.finding_rows(&lists);
    let tail: Vec<(&str, &str)> = rows[all.len()..].iter().map(|row| (row.title.as_str(), row.courses.as_str())).collect();
    assert_eq!(
        tail,
        vec![
            ("白の手修正 1", "コース A で"),
            ("シート「練習」", "紙の縁"),
            ("Bの分割範囲 2 がどのシートにも入っていません", "コース B で"),
            ("コースが印刷範囲（A4 縦）に入りません（1:10000）", "コース A で"),
        ]
    );
    assert!(rows[all.len()..].iter().all(|row| row.is_notice && !row.is_warning));
    assert_eq!(rows[all.len()].heading(), "注意・白の手修正 1");
    assert_eq!(s.findings_button_title(&lists), format!("検査 警告 {}・注意 4", s.total_warnings(&all)));
    assert_eq!(s.mask_edit_title(&MaskNotice { course: CourseID::new("A"), course_name: "A".to_string(), edit: MaskEditID::new("missing"), kind: MaskNoticeKind::WhitensSectionRoute }), "白の手修正");
}

#[test]
fn every_finding_target_goes_to_its_stage_course_card_and_focus() {
    let subject = support::Forked::new();
    let fork = subject.event.forks()[0].id.clone();
    let course = subject.course_id.clone();
    let mut s = state(subject.event);

    let start_code = s.event().course(&course).unwrap().elements.iter().find_map(|element| element.control().map(|placed| placed.id.clone())).unwrap();
    let go = |s: &mut DocumentState, target: FindingTarget| {
        s.go_to(&FindingDestination { stage: stage_of_target(&target), course: Some(course.clone()), target, location: Some(MapPoint::new(1.0, 2.0)) })
    };

    s.set_stage(Stage::Output);
    let arrival = go(&mut s, FindingTarget::Control(start_code.clone()));
    assert_eq!(s.stage(), Stage::Course);
    assert_eq!(s.selection(), Some(&omstr_edit::picking::Selection::Control(start_code.clone())));
    assert!(s.card().is_some());
    assert_eq!(arrival.focus, Some(MapPoint::new(1.0, 2.0)));

    s.set_stage(Stage::Output);
    go(&mut s, FindingTarget::Fork(fork.clone()));
    assert_eq!(s.stage(), Stage::Course);
    assert_eq!(s.focused_fork(), Some(&fork));
    assert!(s.card().is_none());

    let arrival = go(&mut s, FindingTarget::RelayClass(omstr_model::competition_class::CompetitionClassID::new("r")));
    assert_eq!(s.stage(), Stage::Output);
    assert_eq!(arrival.assignment_class, Some(omstr_model::competition_class::CompetitionClassID::new("r")));
    assert_eq!(s.focused_fork(), None);

    let arrival = go(&mut s, FindingTarget::MaskEdit(MaskEditID::new("none")));
    assert_eq!(s.stage(), Stage::WhiteAndSpecial);
    assert_eq!(arrival.mask_edit, Some(MaskEditID::new("none")));

    for (target, stage) in [
        (FindingTarget::SplitRanges(course.clone()), Stage::Course),
        (FindingTarget::PrintArea(course.clone()), Stage::Output),
        (FindingTarget::SheetWindow(SheetID::new("p"), Some(SheetWindowID::new("w"))), Stage::Output),
    ] {
        go(&mut s, target.clone());
        assert_eq!(s.stage(), stage, "{target:?}");
    }
}

#[test]
fn going_to_a_finding_in_another_course_switches_the_course_before_entering_the_stage() {
    let mut s = state(two_courses());
    let b = CourseID::new("course-b");
    assert_ne!(s.course_id(), Some(&b));
    let placed = s.event().course(&b).unwrap().elements.iter().find_map(|element| element.control().map(|placed| placed.id.clone())).unwrap();
    s.set_stage(Stage::Output);
    let target = FindingTarget::Control(placed.clone());
    s.go_to(&FindingDestination { stage: Stage::Course, course: Some(b.clone()), target, location: None });
    assert_eq!(s.course_id(), Some(&b));
    assert_eq!(s.stage(), Stage::Course);
    assert_eq!(s.selection(), Some(&omstr_edit::picking::Selection::Control(placed)));
    assert!(s.card().is_some());
}

#[test]
fn the_branch_length_notice_lines_are_the_messages_of_the_branch_length_rule() {
    let s = state(two_courses());
    let finding = |rule: &str, message: &str| omstr_rules::RuleFinding {
        rule_id: rule.to_string(),
        severity: omstr_rules::Severity::Warning,
        course: CourseID::new("course-b"),
        subject: omstr_rules::FindingSubject::Fork(ForkID::new("f")),
        location: MapPoint::new(0.0, 0.0),
        message: message.to_string(),
    };
    let id = omstr_rules::RuleSet::bundled(&s.event().rule_set).unwrap().forking.unwrap().branch_length.id;
    let lines = s.branch_length_notices(&[finding(&id, "枝の長さが違います"), finding("control-code", "別の規則")]);
    assert_eq!(lines, vec!["枝の長さが違います".to_string()]);
}

#[test]
fn a_new_project_uses_version_two_and_has_no_rule_set_notice() {
    let s = state(two_courses());
    assert_eq!(s.event().rule_set, RuleSetReference::current());
    assert_eq!(s.rule_set_notice(), None);
}

#[test]
fn every_target_has_its_label_for_the_same_course_and_for_another_course() {
    let s = state(two_courses());
    let event = s.event();
    let a = CourseID::new("course-b");
    let b = CourseID::new("elsewhere");
    let cc = CourseControlID::new("x");
    let with = |target: FindingTarget, course: &CourseID| FindingDestination { stage: stage_of_target(&target), course: Some(course.clone()), target, location: None };
    let named = |name: &str| {
        let mut event = event.clone();
        event.courses.push(Course::new(b.clone(), name, 10000));
        event
    };
    let other = named("Z");
    let rows: Vec<(FindingTarget, &str, &str)> = vec![
        (FindingTarget::Control(cc.clone()), "段階 2 で直す →", "コース Z に替えて直す →"),
        (FindingTarget::Leg { from: cc.clone(), to: cc.clone() }, "段階 2 で直す →", "コース Z に替えて直す →"),
        (FindingTarget::Fork(ForkID::new("f")), "段階 2 で見る →", "コース Z に替えて見る →"),
        (FindingTarget::MaskEdit(MaskEditID::new("m")), "段階 3 で直す →", "コース Z に替えて直す →"),
        (FindingTarget::RelayClass(omstr_model::competition_class::CompetitionClassID::new("r")), "割り当てを見る →", "コース Z に替えて見る →"),
        (FindingTarget::SheetWindow(SheetID::new("p"), None), "紙で見る →", "紙で見る →"),
        (FindingTarget::SplitRanges(a.clone()), "分割範囲を見る →", "分割範囲を見る →"),
        (FindingTarget::PrintArea(a.clone()), "印刷範囲を見る →", "印刷範囲を見る →"),
    ];
    for (target, same, different) in rows {
        assert_eq!(with(target.clone(), &a).label(&other, Some(&a)), same, "{target:?}");
        assert_eq!(with(target.clone(), &b).label(&other, Some(&a)), different, "{target:?}");
    }
}
