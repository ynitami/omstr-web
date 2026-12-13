use std::collections::HashMap;

use super::DocumentState;
use crate::finding_destinations::FindingTarget;
use crate::press_rules::Stage;
use crate::tool::{CustomSymbolShape, Tool};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarPage {
    Underlays,
    Georeference,
    Controls,
    CourseSettings,
    Forks,
    Splits,
    White,
    MapSymbols,
    NorthLines,
    Custom,
    PrintArea,
    Sheets,
    Classes,
    Findings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageReach {
    Course,
    AllCourses,
    Both,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarPanel {
    CourseSettings,
    ControlList,
    PoolControls,
    Structure,
    Variations,
    CourseDisplay,
    Mask,
    MapSymbols,
    NorthLines,
    Custom,
    Classes,
    Assignments,
    Georeference,
    DescriptionTable,
    PrintArea,
    Findings,
    Underlays,
    Sheets,
    Sheet,
    Splits,
}

impl SidebarPanel {
    pub const ALL: [SidebarPanel; 20] = [
        SidebarPanel::CourseSettings,
        SidebarPanel::ControlList,
        SidebarPanel::PoolControls,
        SidebarPanel::Structure,
        SidebarPanel::Variations,
        SidebarPanel::CourseDisplay,
        SidebarPanel::Mask,
        SidebarPanel::MapSymbols,
        SidebarPanel::NorthLines,
        SidebarPanel::Custom,
        SidebarPanel::Classes,
        SidebarPanel::Assignments,
        SidebarPanel::Georeference,
        SidebarPanel::DescriptionTable,
        SidebarPanel::PrintArea,
        SidebarPanel::Findings,
        SidebarPanel::Underlays,
        SidebarPanel::Sheets,
        SidebarPanel::Sheet,
        SidebarPanel::Splits,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SidebarPanel::CourseSettings => "courseSettings",
            SidebarPanel::ControlList => "controlList",
            SidebarPanel::PoolControls => "poolControls",
            SidebarPanel::Structure => "structure",
            SidebarPanel::Variations => "variations",
            SidebarPanel::CourseDisplay => "courseDisplay",
            SidebarPanel::Mask => "mask",
            SidebarPanel::MapSymbols => "mapSymbols",
            SidebarPanel::NorthLines => "northLines",
            SidebarPanel::Custom => "custom",
            SidebarPanel::Classes => "classes",
            SidebarPanel::Assignments => "assignments",
            SidebarPanel::Georeference => "georeference",
            SidebarPanel::DescriptionTable => "descriptionTable",
            SidebarPanel::PrintArea => "printArea",
            SidebarPanel::Findings => "findings",
            SidebarPanel::Underlays => "underlays",
            SidebarPanel::Sheets => "sheets",
            SidebarPanel::Sheet => "sheet",
            SidebarPanel::Splits => "splits",
        }
    }

    pub fn home(self) -> &'static str {
        match self {
            SidebarPanel::Underlays => "段階 1 の「下絵」のページ",
            SidebarPanel::Georeference => "段階 1 の「緯度経度」のページ",
            SidebarPanel::ControlList => "段階 2 の「コントロール」のページの一覧",
            SidebarPanel::PoolControls => "段階 2 の「コントロール」のページの最後の行「このコースに無いコントロールを出す」",
            SidebarPanel::CourseSettings => "段階 2 の「コースの設定」のページ",
            SidebarPanel::Structure => "段階 2 の「分岐と周回」のページの木",
            SidebarPanel::CourseDisplay => "段階 2 の「分岐と周回」のページの「画面に描くもの」",
            SidebarPanel::Variations => "段階 2 の「分岐と周回」のページの「画面に描くもの」の下",
            SidebarPanel::Splits => "段階 2 の「分割範囲」のページ",
            SidebarPanel::Mask => "段階 3 の「白」のページ",
            SidebarPanel::MapSymbols => "段階 3 の「地図の記号」のページ",
            SidebarPanel::NorthLines => "段階 3 の「磁北線」のページ",
            SidebarPanel::Custom => "段階 3 の「カスタム」のページ",
            SidebarPanel::PrintArea => "段階 4 の「印刷範囲と定義表」のページの「印刷範囲」",
            SidebarPanel::DescriptionTable => "段階 4 の「印刷範囲と定義表」のページの「定義表」",
            SidebarPanel::Sheets => "段階 4 の「シート」のページの一覧",
            SidebarPanel::Sheet => "段階 4 の「シート」のページで開いたシートの行",
            SidebarPanel::Classes => "段階 4 の「クラスと割り当て」のページの「クラス」",
            SidebarPanel::Assignments => "段階 4 の「クラスと割り当て」のページの「割り当て」",
            SidebarPanel::Findings => "目次の一番下と上の帯の「検査」から開く「検査」のページ",
        }
    }
}

impl SidebarPage {
    pub const ALL: [SidebarPage; 14] = [
        SidebarPage::Underlays,
        SidebarPage::Georeference,
        SidebarPage::Controls,
        SidebarPage::CourseSettings,
        SidebarPage::Forks,
        SidebarPage::Splits,
        SidebarPage::White,
        SidebarPage::MapSymbols,
        SidebarPage::NorthLines,
        SidebarPage::Custom,
        SidebarPage::PrintArea,
        SidebarPage::Sheets,
        SidebarPage::Classes,
        SidebarPage::Findings,
    ];

    pub fn outlined() -> Vec<SidebarPage> {
        SidebarPage::ALL.into_iter().filter(|page| page.stage().is_some()).collect()
    }

    pub fn pages_of(stage: Stage) -> Vec<SidebarPage> {
        SidebarPage::ALL.into_iter().filter(|page| page.stage() == Some(stage)).collect()
    }

    pub fn menu_order() -> Vec<SidebarPage> {
        let mut pages = SidebarPage::outlined();
        pages.push(SidebarPage::Findings);
        pages
    }

    pub fn name(self) -> &'static str {
        match self {
            SidebarPage::Underlays => "underlays",
            SidebarPage::Georeference => "georeference",
            SidebarPage::Controls => "controls",
            SidebarPage::CourseSettings => "courseSettings",
            SidebarPage::Forks => "forks",
            SidebarPage::Splits => "splits",
            SidebarPage::White => "white",
            SidebarPage::MapSymbols => "mapSymbols",
            SidebarPage::NorthLines => "northLines",
            SidebarPage::Custom => "custom",
            SidebarPage::PrintArea => "printArea",
            SidebarPage::Sheets => "sheets",
            SidebarPage::Classes => "classes",
            SidebarPage::Findings => "findings",
        }
    }

    pub fn named(name: &str) -> Option<SidebarPage> {
        SidebarPage::ALL.into_iter().find(|page| page.name() == name)
    }

    pub fn title(self) -> &'static str {
        match self {
            SidebarPage::Underlays => "下絵",
            SidebarPage::Georeference => "緯度経度",
            SidebarPage::Controls => "コントロール",
            SidebarPage::CourseSettings => "コースの設定",
            SidebarPage::Forks => "分岐と周回",
            SidebarPage::Splits => "分割範囲",
            SidebarPage::White => "白",
            SidebarPage::MapSymbols => "地図の記号",
            SidebarPage::NorthLines => "磁北線",
            SidebarPage::Custom => "カスタム",
            SidebarPage::PrintArea => "印刷範囲と定義表",
            SidebarPage::Sheets => "シート",
            SidebarPage::Classes => "クラスと割り当て",
            SidebarPage::Findings => "検査",
        }
    }

    pub fn reach(self) -> PageReach {
        match self {
            SidebarPage::Underlays | SidebarPage::Georeference | SidebarPage::Findings => PageReach::None,
            SidebarPage::Controls | SidebarPage::CourseSettings | SidebarPage::Forks | SidebarPage::Splits | SidebarPage::White | SidebarPage::MapSymbols | SidebarPage::PrintArea => PageReach::Course,
            SidebarPage::NorthLines => PageReach::Both,
            SidebarPage::Custom | SidebarPage::Sheets | SidebarPage::Classes => PageReach::AllCourses,
        }
    }

    pub fn needs_course(self) -> bool {
        matches!(self, SidebarPage::CourseSettings | SidebarPage::Forks | SidebarPage::Splits | SidebarPage::White | SidebarPage::MapSymbols | SidebarPage::PrintArea)
    }

    pub fn panels(self) -> &'static [SidebarPanel] {
        match self {
            SidebarPage::Underlays => &[SidebarPanel::Underlays],
            SidebarPage::Georeference => &[SidebarPanel::Georeference],
            SidebarPage::Controls => &[SidebarPanel::ControlList, SidebarPanel::PoolControls],
            SidebarPage::CourseSettings => &[SidebarPanel::CourseSettings],
            SidebarPage::Forks => &[SidebarPanel::Structure, SidebarPanel::CourseDisplay, SidebarPanel::Variations],
            SidebarPage::Splits => &[SidebarPanel::Splits],
            SidebarPage::White => &[SidebarPanel::Mask],
            SidebarPage::MapSymbols => &[SidebarPanel::MapSymbols],
            SidebarPage::NorthLines => &[SidebarPanel::NorthLines],
            SidebarPage::Custom => &[SidebarPanel::Custom],
            SidebarPage::PrintArea => &[SidebarPanel::PrintArea, SidebarPanel::DescriptionTable],
            SidebarPage::Sheets => &[SidebarPanel::Sheets, SidebarPanel::Sheet],
            SidebarPage::Classes => &[SidebarPanel::Classes, SidebarPanel::Assignments],
            SidebarPage::Findings => &[SidebarPanel::Findings],
        }
    }

    pub fn entry_page(stage: Stage, has_course: bool) -> SidebarPage {
        match stage {
            Stage::Map => SidebarPage::Underlays,
            Stage::Course => SidebarPage::Controls,
            Stage::WhiteAndSpecial => SidebarPage::White,
            Stage::Output => {
                if has_course {
                    SidebarPage::PrintArea
                } else {
                    SidebarPage::Sheets
                }
            }
        }
    }

    pub fn destination(entry: &PageEntry, context: &PageContext) -> Option<SidebarPage> {
        let last = |stage: Stage| context.last_pages.get(&stage).copied().unwrap_or_else(|| SidebarPage::entry_page(stage, context.has_course));
        match entry {
            PageEntry::Outline(page) => (*page != context.page).then_some(*page),
            PageEntry::Stage(stage) => {
                if *stage != context.stage {
                    return Some(last(*stage));
                }
                (context.page == SidebarPage::Findings).then(|| last(*stage))
            }
            PageEntry::Tool(tool) => {
                let owner = tool.stage()?;
                if owner != context.stage {
                    return Some(page_of_tool(tool).unwrap_or_else(|| last(owner)));
                }
                page_within_stage(tool).filter(|page| *page != context.page)
            }
            PageEntry::Card(kind) => Some(match kind {
                CardSubjectKind::CourseObject => SidebarPage::Controls,
                CardSubjectKind::Special => last(Stage::WhiteAndSpecial),
                CardSubjectKind::CustomObject => SidebarPage::Custom,
            }),
            PageEntry::CardReturn(page) => Some(*page),
            PageEntry::Finding(target) => Some(page_of_finding(target)),
            PageEntry::Reopen(stage) => Some(SidebarPage::entry_page(*stage, context.has_course)),
            PageEntry::Canvas(pick) => {
                if context.stage != Stage::WhiteAndSpecial && context.stage != Stage::Output {
                    return None;
                }
                let page = pick.page();
                (page != context.page && page.stage() == Some(context.stage)).then_some(page)
            }
        }
    }

    pub fn stage(self) -> Option<Stage> {
        match self {
            SidebarPage::Underlays | SidebarPage::Georeference => Some(Stage::Map),
            SidebarPage::Controls | SidebarPage::CourseSettings | SidebarPage::Forks | SidebarPage::Splits => Some(Stage::Course),
            SidebarPage::White | SidebarPage::MapSymbols | SidebarPage::NorthLines | SidebarPage::Custom => Some(Stage::WhiteAndSpecial),
            SidebarPage::PrintArea | SidebarPage::Sheets | SidebarPage::Classes => Some(Stage::Output),
            SidebarPage::Findings => None,
        }
    }

    pub fn keeps_sheet_open(self) -> bool {
        matches!(self, SidebarPage::Sheets | SidebarPage::Findings)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageArrival {
    pub page: SidebarPage,
    pub restores_output_place: bool,
}

impl PageArrival {
    pub fn new(page: SidebarPage) -> PageArrival {
        PageArrival { page, restores_output_place: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageRequest {
    Open(SidebarPage),
    RememberLast(Stage, SidebarPage),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasPick {
    MaskSection,
    MaskEdit,
    CustomObject,
    Window,
}

impl CanvasPick {
    pub fn page(self) -> SidebarPage {
        match self {
            CanvasPick::MaskSection | CanvasPick::MaskEdit => SidebarPage::White,
            CanvasPick::CustomObject => SidebarPage::Custom,
            CanvasPick::Window => SidebarPage::Sheets,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSubjectKind {
    CourseObject,
    Special,
    CustomObject,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageEntry {
    Outline(SidebarPage),
    Stage(Stage),
    Tool(Tool),
    Card(CardSubjectKind),
    CardReturn(SidebarPage),
    Finding(FindingTarget),
    Reopen(Stage),
    Canvas(CanvasPick),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PageContext {
    pub page: SidebarPage,
    pub stage: Stage,
    pub last_pages: HashMap<Stage, SidebarPage>,
    pub has_course: bool,
}

pub fn page_of_tool(tool: &Tool) -> Option<SidebarPage> {
    match tool {
        Tool::Select | Tool::Special(_) => None,
        Tool::Register => Some(SidebarPage::Underlays),
        Tool::GeoreferencePoint => Some(SidebarPage::Georeference),
        Tool::Add(_) | Tool::Curve | Tool::Gap | Tool::MarkedRoute => Some(SidebarPage::Controls),
        Tool::MaskEdit(..) => Some(SidebarPage::White),
        Tool::Custom(..) => Some(SidebarPage::Custom),
        Tool::PrintArea | Tool::DescriptionTable => Some(SidebarPage::PrintArea),
        Tool::Window => Some(SidebarPage::Sheets),
    }
}

pub fn page_within_stage(tool: &Tool) -> Option<SidebarPage> {
    match tool {
        Tool::GeoreferencePoint => Some(SidebarPage::Georeference),
        Tool::Custom(_, CustomSymbolShape::Text) => Some(SidebarPage::Custom),
        _ => None,
    }
}

pub fn page_of_finding(target: &FindingTarget) -> SidebarPage {
    match target {
        FindingTarget::Control(_) | FindingTarget::Leg { .. } => SidebarPage::Controls,
        FindingTarget::Fork(_) => SidebarPage::Forks,
        FindingTarget::RelayClass(_) => SidebarPage::Classes,
        FindingTarget::MaskEdit(_) => SidebarPage::White,
        FindingTarget::SheetWindow(..) => SidebarPage::Sheets,
        FindingTarget::SplitRanges(_) => SidebarPage::Splits,
        FindingTarget::PrintArea(_) => SidebarPage::PrintArea,
    }
}

impl DocumentState {
    pub fn page_context(&self, page: SidebarPage, last_pages: &HashMap<Stage, SidebarPage>) -> PageContext {
        PageContext { page, stage: self.stage, last_pages: last_pages.clone(), has_course: self.course().is_some() }
    }

    pub fn shows_empty_course_page(&self, page: SidebarPage) -> bool {
        page.needs_course() && self.course().is_none()
    }

    pub fn sidebar_panels(&self, page: SidebarPage) -> Vec<SidebarPanel> {
        if self.shows_empty_course_page(page) {
            return Vec::new();
        }
        page.panels().iter().copied().filter(|panel| self.is_panel_shown(*panel)).collect()
    }

    pub fn is_panel_shown(&self, panel: SidebarPanel) -> bool {
        let course = self.course();
        match panel {
            SidebarPanel::Mask | SidebarPanel::PrintArea | SidebarPanel::PoolControls | SidebarPanel::MapSymbols | SidebarPanel::Splits | SidebarPanel::CourseSettings => course.is_some(),
            SidebarPanel::Variations | SidebarPanel::CourseDisplay => course.is_some_and(|course| course.has_forking_elements()),
            SidebarPanel::Sheet => self.open_sheet().is_some(),
            _ => true,
        }
    }

    pub fn is_page_changed_from_default(&self, page: SidebarPage) -> bool {
        let Some(course) = self.course() else { return false };
        match page {
            SidebarPage::Forks => course.has_forking_elements(),
            SidebarPage::Splits => !course.has_forking_elements() && course.has_splits(),
            SidebarPage::MapSymbols => course.symbol_hiding.iter().any(|hiding| !hiding.is_empty()),
            SidebarPage::NorthLines => course.omits_north_lines,
            _ => false,
        }
    }

    pub fn is_on_sheet_page(&self, page: SidebarPage) -> bool {
        self.open_sheet_id.is_some() && page.keeps_sheet_open()
    }

    pub fn change_stage(&mut self, next: Stage, leaving: SidebarPage, arriving: PageArrival) {
        if self.stage == next {
            return;
        }
        let previous = std::mem::replace(&mut self.stage, next);
        self.stage_did_change_on(previous, Some(leaving), Some(arriving));
        self.restore_remembered_tool();
    }

    pub(super) fn open_page(&mut self, target: SidebarPage, restores_output_place: bool) -> Option<PageRequest> {
        let destination = target.stage().unwrap_or(self.stage);
        if destination != self.stage {
            let previous = std::mem::replace(&mut self.stage, destination);
            self.stage_did_change_on(previous, None, Some(PageArrival { page: target, restores_output_place }));
            self.restore_remembered_tool();
        }
        Some(PageRequest::Open(target))
    }

    pub(super) fn show_canvas(&mut self, pick: CanvasPick, page: Option<SidebarPage>) -> Option<PageRequest> {
        if self.stage != Stage::WhiteAndSpecial && self.stage != Stage::Output {
            return None;
        }
        let target = pick.page();
        if Some(target) == page || target.stage() != Some(self.stage) {
            return None;
        }
        self.open_page(target, true)
    }

    pub fn page_did_change(&mut self, page: SidebarPage) {
        if !page.keeps_sheet_open() && self.open_sheet_id.is_some() {
            self.sheet_page_did_close();
        }
    }
}
