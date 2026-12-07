use super::DocumentState;
use crate::press_rules::Stage;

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

impl SidebarPage {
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
    Window,
}

impl CanvasPick {
    pub fn page(self) -> SidebarPage {
        match self {
            CanvasPick::MaskSection => SidebarPage::White,
            CanvasPick::Window => SidebarPage::Sheets,
        }
    }
}

impl DocumentState {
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
