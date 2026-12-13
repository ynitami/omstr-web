use std::collections::HashMap;

use omstr_edit::document_state::pages::{PageArrival, PageContext, PageEntry, PageReach, SidebarPage};
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use super::editor::{stage_number, to_json};
use super::views::{FindingArrivalView, OutlinePageView, OutlineStageView, PageMenuEntryView, PageMenuGroupView, PageView};
use super::CanvasSession;

pub struct PagePlace {
    pub page: SidebarPage,
    pub last_pages: HashMap<Stage, SidebarPage>,
    seen_stage: Stage,
    seen_tool: Tool,
    choosing_tool: bool,
}

impl PagePlace {
    pub fn new(stage: Stage, tool: Tool) -> PagePlace {
        PagePlace { page: SidebarPage::entry_page(stage, false), last_pages: HashMap::new(), seen_stage: stage, seen_tool: tool, choosing_tool: false }
    }
}

fn page_named(name: &str) -> Result<SidebarPage, JsError> {
    SidebarPage::named(name).ok_or_else(|| JsError::new(&format!("ページ {name} は無い")))
}

pub fn page_table_json() -> Value {
    json!({
        "stages": Stage::ALL.iter().map(|stage| json!({
            "number": stage_number(*stage),
            "pages": SidebarPage::pages_of(*stage).into_iter().map(SidebarPage::name).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "outside": SidebarPage::ALL.into_iter().filter(|page| page.stage().is_none()).map(SidebarPage::name).collect::<Vec<_>>(),
    })
}

impl CanvasSession {
    fn page_context(&self) -> PageContext {
        self.state.page_context(self.pages.page, &self.pages.last_pages)
    }

    pub(crate) fn last_page(&self, stage: Stage) -> SidebarPage {
        self.pages.last_pages.get(&stage).copied().unwrap_or_else(|| SidebarPage::entry_page(stage, self.state.course().is_some()))
    }

    pub(crate) fn show_entry(&mut self, entry: PageEntry) {
        if let Some(target) = SidebarPage::destination(&entry, &self.page_context()) {
            self.open_page(target);
        }
    }

    fn open_page(&mut self, target: SidebarPage) {
        let destination = target.stage().unwrap_or(self.state.stage());
        if destination != self.state.stage() {
            self.state.change_stage(destination, self.pages.page, PageArrival::new(target));
        }
        self.set_current_page(target);
        self.pages.seen_stage = self.state.stage();
        self.pages.seen_tool = self.state.tool().clone();
    }

    fn set_current_page(&mut self, page: SidebarPage) {
        if self.pages.page == page {
            return;
        }
        self.pages.page = page;
        if let Some(owner) = page.stage() {
            self.pages.last_pages.insert(owner, page);
        }
        self.open_info = None;
        self.state.page_did_change(page);
    }

    pub(crate) fn choosing_tool<T>(&mut self, call: impl FnOnce(&mut CanvasSession) -> T) -> T {
        self.pages.choosing_tool = true;
        let result = call(self);
        self.follow_page();
        self.pages.choosing_tool = false;
        result
    }

    pub(crate) fn follow_page(&mut self) {
        let stage = self.state.stage();
        let tool = self.state.tool().clone();
        let chose = self.pages.choosing_tool && tool != self.pages.seen_tool;
        if chose {
            let context = PageContext { stage: self.pages.seen_stage, ..self.page_context() };
            if let Some(target) = SidebarPage::destination(&PageEntry::Tool(tool.clone()), &context) {
                self.set_current_page(target);
            }
        }
        if self.pages.page.stage().is_some_and(|owner| owner != stage) || (stage != self.pages.seen_stage && !chose) {
            let last = self.last_page(stage);
            self.set_current_page(last);
        }
        self.pages.seen_stage = stage;
        self.pages.seen_tool = tool;
    }

    pub(crate) fn reopen_page(&mut self) {
        self.pages.last_pages.clear();
        let stage = self.state.stage();
        let target = SidebarPage::destination(&PageEntry::Reopen(stage), &self.page_context()).unwrap_or(self.pages.page);
        self.pages.page = target;
        self.pages.last_pages.insert(stage, target);
        self.open_info = None;
        self.state.page_did_change(target);
        self.pages.seen_stage = stage;
        self.pages.seen_tool = self.state.tool().clone();
    }


    fn reach_title(&self) -> Option<String> {
        let course = self.state.course().map(|course| course.name.clone());
        match self.pages.page.reach() {
            PageReach::Course => course,
            PageReach::AllCourses => Some("全コース".to_string()),
            PageReach::Both => Some(course.map_or_else(|| "全コース".to_string(), |name| format!("{name}・全コース"))),
            PageReach::None => (self.pages.page == SidebarPage::Findings).then(|| "全コース".to_string()),
        }
    }

    pub fn page_view(&self) -> PageView {
        let state = &self.state;
        let page = self.pages.page;
        PageView {
            name: page.name(),
            title: page.title(),
            reach: self.reach_title(),
            panels: state.sidebar_panels(page).into_iter().map(|panel| panel.name()).collect(),
            empty_course: state.shows_empty_course_page(page),
            has_courses: !state.event().courses.is_empty(),
            outline: Stage::ALL
                .iter()
                .map(|stage| OutlineStageView {
                    stage: stage_number(*stage),
                    pages: SidebarPage::pages_of(*stage)
                        .into_iter()
                        .map(|item| OutlinePageView {
                            name: item.name(),
                            title: item.title(),
                            changed: state.is_page_changed_from_default(item),
                            all_courses: item.reach() == PageReach::AllCourses,
                        })
                        .collect(),
                })
                .collect(),
            open_info: self.open_info.clone(),
        }
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn page_table() -> String {
        page_table_json().to_string()
    }

    pub fn show_page(&mut self, name: &str) -> Result<(), JsError> {
        let page = page_named(name)?;
        self.show_entry(PageEntry::Outline(page));
        self.after_change();
        Ok(())
    }

    pub fn step_page(&mut self, offset: i32) {
        let pages = SidebarPage::outlined();
        let current = pages.iter().position(|page| *page == self.pages.page).map_or(if offset > 0 { -1 } else { pages.len() as i64 }, |index| index as i64);
        let next = current + i64::from(offset);
        if next < 0 || next >= pages.len() as i64 {
            return;
        }
        self.show_entry(PageEntry::Outline(pages[next as usize]));
        self.after_change();
    }

    pub fn go_to_finding(&mut self, destination: &str) -> Result<String, JsError> {
        let destination = crate::finding_json::destination_of(destination).map_err(|error| JsError::new(&error))?;
        let arrival = self.state.go_to(&destination);
        self.open_page(arrival.destination_page);
        self.after_change();
        Ok(to_json(&FindingArrivalView { focus: arrival.focus.map(|point| [point.x, point.y]) }))
    }

    pub fn open_findings(&mut self) {
        self.show_entry(PageEntry::Outline(SidebarPage::Findings));
        self.after_change();
    }

    pub fn page_menu() -> String {
        let entry = |page: SidebarPage| PageMenuEntryView { name: page.name(), title: page.title() };
        let groups: Vec<PageMenuGroupView> = Stage::ALL
            .iter()
            .map(|stage| PageMenuGroupView { title: Some(stage.numbered_title()), pages: SidebarPage::pages_of(*stage).into_iter().map(entry).collect() })
            .chain(std::iter::once(PageMenuGroupView { title: None, pages: vec![entry(SidebarPage::Findings)] }))
            .collect();
        to_json(&groups)
    }
}
