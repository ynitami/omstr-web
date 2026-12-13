use std::collections::{HashMap, HashSet};

use omstr_edit::document_state::pages::{CanvasPick, CardSubjectKind, PageContext, PageEntry, PageReach, SidebarPage, SidebarPanel};
use omstr_edit::finding_destinations::FindingTarget;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::{CustomSymbolShape, MaskShapeKind, Tool};
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::course_mask::{MaskEditID, MaskEditOperation};
use omstr_model::custom_objects::CustomSymbolID;
use omstr_model::event::{ControlKind, CourseControlID, CourseID};
use omstr_model::forking::ForkID;
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_model::symbology::CourseSymbolID;

fn context(page: SidebarPage, stage: Stage) -> PageContext {
    PageContext { page, stage, last_pages: HashMap::new(), has_course: true }
}

fn remembering(page: SidebarPage, stage: Stage, last: &[(Stage, SidebarPage)]) -> PageContext {
    PageContext { last_pages: last.iter().copied().collect(), ..context(page, stage) }
}

fn without_course(page: SidebarPage, stage: Stage) -> PageContext {
    PageContext { has_course: false, ..context(page, stage) }
}

fn titles(stage: Stage) -> Vec<&'static str> {
    SidebarPage::pages_of(stage).into_iter().map(SidebarPage::title).collect()
}

fn pages_where(keep: impl Fn(SidebarPage) -> bool) -> HashSet<SidebarPage> {
    SidebarPage::ALL.into_iter().filter(|page| keep(*page)).collect()
}

#[test]
fn every_panel_lives_on_exactly_one_page() {
    for panel in SidebarPanel::ALL {
        let pages: Vec<SidebarPage> = SidebarPage::ALL.into_iter().filter(|page| page.panels().contains(&panel)).collect();
        assert_eq!(pages.len(), 1, "{panel:?} → {pages:?}");
        assert!(!panel.home().is_empty());
        assert!(panel.home().contains(&format!("「{}」", pages[0].title())), "{panel:?}: {}", panel.home());
    }
}

#[test]
fn the_outline_lists_thirteen_pages_under_four_stages_and_findings_outside() {
    assert_eq!(titles(Stage::Map), ["下絵", "緯度経度"]);
    assert_eq!(titles(Stage::Course), ["コントロール", "コースの設定", "分岐と周回", "分割範囲"]);
    assert_eq!(titles(Stage::WhiteAndSpecial), ["白", "地図の記号", "磁北線", "カスタム"]);
    assert_eq!(titles(Stage::Output), ["印刷範囲と定義表", "シート", "クラスと割り当て"]);
    assert_eq!(SidebarPage::outlined().len(), 13);
    assert_eq!(SidebarPage::Findings.stage(), None);
    assert!(!SidebarPage::outlined().contains(&SidebarPage::Findings));
}

#[test]
fn every_page_has_a_name_a_stage_and_a_reach() {
    for page in SidebarPage::ALL {
        assert!(!page.title().is_empty());
    }
    assert_eq!(pages_where(|page| page.reach() == PageReach::AllCourses), HashSet::from([SidebarPage::Custom, SidebarPage::Sheets, SidebarPage::Classes]));
    assert_eq!(pages_where(|page| page.reach() == PageReach::None), HashSet::from([SidebarPage::Underlays, SidebarPage::Georeference, SidebarPage::Findings]));
    assert_eq!(pages_where(|page| page.reach() == PageReach::Both), HashSet::from([SidebarPage::NorthLines]));
    assert_eq!(
        pages_where(SidebarPage::needs_course),
        HashSet::from([SidebarPage::CourseSettings, SidebarPage::Forks, SidebarPage::Splits, SidebarPage::White, SidebarPage::MapSymbols, SidebarPage::PrintArea])
    );
}

#[test]
fn outline_items_and_stage_rows() {
    use SidebarPage::*;
    let rows: Vec<(PageEntry, PageContext, Option<SidebarPage>, &str)> = vec![
        (PageEntry::Outline(Forks), context(Controls, Stage::Course), Some(Forks), "目次の項目はそのページ"),
        (PageEntry::Outline(Controls), context(Controls, Stage::Course), None, "今のページの項目は何もしない"),
        (PageEntry::Outline(Sheets), context(Underlays, Stage::Map), Some(Sheets), "ほかの段階のページ"),
        (PageEntry::Stage(Stage::WhiteAndSpecial), remembering(Controls, Stage::Course, &[(Stage::WhiteAndSpecial, NorthLines)]), Some(NorthLines), "覚えたページ"),
        (PageEntry::Stage(Stage::Map), context(Controls, Stage::Course), Some(Underlays), "既定は下絵"),
        (PageEntry::Stage(Stage::Course), context(White, Stage::WhiteAndSpecial), Some(Controls), "既定はコントロール"),
        (PageEntry::Stage(Stage::WhiteAndSpecial), context(Controls, Stage::Course), Some(White), "既定は白"),
        (PageEntry::Stage(Stage::Output), context(Controls, Stage::Course), Some(PrintArea), "既定は印刷範囲と定義表"),
        (PageEntry::Stage(Stage::Output), without_course(Controls, Stage::Course), Some(Sheets), "コースが無いときの段階 4 はシート"),
        (PageEntry::Stage(Stage::Course), context(Forks, Stage::Course), None, "今と同じ段階では何もしない"),
        (PageEntry::Stage(Stage::Course), remembering(Findings, Stage::Course, &[(Stage::Course, Splits)]), Some(Splits), "検査から今の段階は覚えたページ"),
        (PageEntry::Stage(Stage::Course), context(Findings, Stage::Course), Some(Controls), "検査から今の段階、覚えていなければ既定"),
        (PageEntry::Stage(Stage::Output), context(Findings, Stage::Course), Some(PrintArea), "検査からほかの段階"),
    ];
    for (entry, context, expected, note) in rows {
        assert_eq!(SidebarPage::destination(&entry, &context), expected, "{note}");
    }
}

#[test]
fn tools_that_change_the_stage() {
    let custom = CustomSymbolID::new("c");
    let rows: Vec<(Tool, SidebarPage)> = vec![
        (Tool::Register, SidebarPage::Underlays),
        (Tool::GeoreferencePoint, SidebarPage::Georeference),
        (Tool::Add(ControlKind::Control), SidebarPage::Controls),
        (Tool::Add(ControlKind::Start), SidebarPage::Controls),
        (Tool::Add(ControlKind::Finish), SidebarPage::Controls),
        (Tool::Add(ControlKind::MapExchange), SidebarPage::Controls),
        (Tool::Add(ControlKind::MapIssue), SidebarPage::Controls),
        (Tool::Curve, SidebarPage::Controls),
        (Tool::Gap, SidebarPage::Controls),
        (Tool::MarkedRoute, SidebarPage::Controls),
        (Tool::MaskEdit(MaskEditOperation::RemoveFromWhiteRange, MaskShapeKind::Circle), SidebarPage::White),
        (Tool::Custom(custom, CustomSymbolShape::Point), SidebarPage::Custom),
        (Tool::PrintArea, SidebarPage::PrintArea),
        (Tool::DescriptionTable, SidebarPage::PrintArea),
        (Tool::Window, SidebarPage::Sheets),
    ];
    for (tool, page) in rows {
        let elsewhere = if tool.stage() == Some(Stage::Map) { Stage::Output } else { Stage::Map };
        assert_eq!(SidebarPage::destination(&PageEntry::Tool(tool.clone()), &context(SidebarPage::Underlays, elsewhere)), Some(page), "{tool:?}");
    }
    let first_aid = Tool::Special(CourseSymbolID::FirstAidPost);
    assert_eq!(SidebarPage::destination(&PageEntry::Tool(first_aid.clone()), &context(SidebarPage::Controls, Stage::Course)), Some(SidebarPage::White));
    assert_eq!(
        SidebarPage::destination(&PageEntry::Tool(first_aid), &remembering(SidebarPage::Controls, Stage::Course, &[(Stage::WhiteAndSpecial, SidebarPage::MapSymbols)])),
        Some(SidebarPage::MapSymbols)
    );
    assert_eq!(SidebarPage::destination(&PageEntry::Tool(Tool::Select), &context(SidebarPage::White, Stage::WhiteAndSpecial)), None);
}

#[test]
fn tools_inside_the_same_stage_keep_the_page_except_their_own_input_pages() {
    let custom = CustomSymbolID::new("c");
    let destination = |tool: Tool, page: SidebarPage, stage: Stage| SidebarPage::destination(&PageEntry::Tool(tool), &context(page, stage));
    assert_eq!(destination(Tool::Add(ControlKind::Control), SidebarPage::Forks, Stage::Course), None);
    assert_eq!(destination(Tool::MaskEdit(MaskEditOperation::RemoveFromWhiteRange, MaskShapeKind::Polygon), SidebarPage::MapSymbols, Stage::WhiteAndSpecial), None);
    assert_eq!(destination(Tool::Custom(custom.clone(), CustomSymbolShape::Point), SidebarPage::White, Stage::WhiteAndSpecial), None);
    assert_eq!(destination(Tool::Register, SidebarPage::Georeference, Stage::Map), None);
    assert_eq!(destination(Tool::Window, SidebarPage::PrintArea, Stage::Output), None);
    assert_eq!(destination(Tool::GeoreferencePoint, SidebarPage::Underlays, Stage::Map), Some(SidebarPage::Georeference));
    assert_eq!(destination(Tool::Custom(custom.clone(), CustomSymbolShape::Text), SidebarPage::White, Stage::WhiteAndSpecial), Some(SidebarPage::Custom));
    assert_eq!(destination(Tool::Custom(custom, CustomSymbolShape::Text), SidebarPage::Custom, Stage::WhiteAndSpecial), None);
}

#[test]
fn card_stage_and_return() {
    let destination = |entry: PageEntry, context: PageContext| SidebarPage::destination(&entry, &context);
    assert_eq!(destination(PageEntry::Card(CardSubjectKind::CourseObject), context(SidebarPage::White, Stage::WhiteAndSpecial)), Some(SidebarPage::Controls));
    assert_eq!(destination(PageEntry::Card(CardSubjectKind::Special), context(SidebarPage::Forks, Stage::Course)), Some(SidebarPage::White));
    assert_eq!(
        destination(PageEntry::Card(CardSubjectKind::Special), remembering(SidebarPage::Forks, Stage::Course, &[(Stage::WhiteAndSpecial, SidebarPage::NorthLines)])),
        Some(SidebarPage::NorthLines)
    );
    assert_eq!(destination(PageEntry::Card(CardSubjectKind::CustomObject), context(SidebarPage::Controls, Stage::Course)), Some(SidebarPage::Custom));
    assert_eq!(destination(PageEntry::CardReturn(SidebarPage::Forks), context(SidebarPage::White, Stage::WhiteAndSpecial)), Some(SidebarPage::Forks));
    assert_eq!(destination(PageEntry::CardReturn(SidebarPage::Findings), context(SidebarPage::White, Stage::WhiteAndSpecial)), Some(SidebarPage::Findings));
}

#[test]
fn findings_open_the_page_of_their_target() {
    let control = CourseControlID::new("cc");
    let sheet = SheetID::new("s");
    let rows: Vec<(FindingTarget, SidebarPage)> = vec![
        (FindingTarget::Control(control.clone()), SidebarPage::Controls),
        (FindingTarget::Leg { from: control.clone(), to: control }, SidebarPage::Controls),
        (FindingTarget::Fork(ForkID::new("f")), SidebarPage::Forks),
        (FindingTarget::RelayClass(CompetitionClassID::new("r")), SidebarPage::Classes),
        (FindingTarget::MaskEdit(MaskEditID::new("m")), SidebarPage::White),
        (FindingTarget::SheetWindow(sheet.clone(), None), SidebarPage::Sheets),
        (FindingTarget::SheetWindow(sheet, Some(SheetWindowID::new("w"))), SidebarPage::Sheets),
        (FindingTarget::SplitRanges(CourseID::new("c")), SidebarPage::Splits),
        (FindingTarget::PrintArea(CourseID::new("c")), SidebarPage::PrintArea),
    ];
    for (target, page) in rows {
        assert_eq!(SidebarPage::destination(&PageEntry::Finding(target.clone()), &context(SidebarPage::Findings, Stage::Map)), Some(page), "{target:?}");
    }
}

#[test]
fn reopening_a_file_opens_the_entry_page_of_the_remembered_stage() {
    let reopen = |stage: Stage, context: PageContext| SidebarPage::destination(&PageEntry::Reopen(stage), &context);
    assert_eq!(reopen(Stage::WhiteAndSpecial, remembering(SidebarPage::Underlays, Stage::Map, &[(Stage::WhiteAndSpecial, SidebarPage::Custom)])), Some(SidebarPage::White));
    assert_eq!(reopen(Stage::Output, context(SidebarPage::Underlays, Stage::Map)), Some(SidebarPage::PrintArea));
    assert_eq!(reopen(Stage::Output, without_course(SidebarPage::Underlays, Stage::Map)), Some(SidebarPage::Sheets));
}

#[test]
fn canvas_picks_switch_the_page_only_in_stages_three_and_four() {
    use SidebarPage::*;
    let rows: Vec<(CanvasPick, PageContext, Option<SidebarPage>)> = vec![
        (CanvasPick::MaskSection, context(MapSymbols, Stage::WhiteAndSpecial), Some(White)),
        (CanvasPick::MaskEdit, context(Custom, Stage::WhiteAndSpecial), Some(White)),
        (CanvasPick::CustomObject, context(White, Stage::WhiteAndSpecial), Some(Custom)),
        (CanvasPick::Window, context(PrintArea, Stage::Output), Some(Sheets)),
        (CanvasPick::MaskSection, context(White, Stage::WhiteAndSpecial), None),
        (CanvasPick::Window, context(Sheets, Stage::Output), None),
        (CanvasPick::MaskSection, context(Controls, Stage::Course), None),
        (CanvasPick::CustomObject, context(Forks, Stage::Course), None),
        (CanvasPick::Window, context(Controls, Stage::Course), None),
        (CanvasPick::MaskEdit, context(PrintArea, Stage::Output), None),
    ];
    for (pick, context, expected) in rows {
        let page = context.page;
        assert_eq!(SidebarPage::destination(&PageEntry::Canvas(pick), &context), expected, "{pick:?} on {page:?}");
    }
}
