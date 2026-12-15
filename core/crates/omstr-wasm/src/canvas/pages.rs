use std::collections::HashMap;

use omstr_edit::document_state::pages::{PageArrival, PageContext, PageEntry, PageReach, PageRequest, SidebarPage};
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use super::editor::{stage_number, to_json};
use super::views::{OutlinePageView, OutlineStageView, PageActionView, PageMenuEntryView, PageMenuGroupView, PageView};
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

const INFO_TOPICS: [(&str, &str); 23] = [
    ("course-length", "レッグは直線で測ります。マークトルートと「線に沿う」レッグは経路の長さです。"),
    ("fork-tree", "枝を押すと、置き場所と地図の代表がその枝に替わります。コントロールを押すとカードが開きます。次に足すコントロールは置き場所に入ります。"),
    ("course-display", "代表は直すための見え方で、ほかの枝を破線で薄く出します。全体図は PDF と同じ見え方です。"),
    ("splits", "分割範囲はシートの窓に入れて刷ります。長さ・検査・IOF XML・コースの PDF と OCAD はコース全体のままです。"),
    ("georeference-points", "＋ を押して地図の点をクリックし、地図サービスからコピーした「緯度, 経度」を貼り付けます。2 点以上で合わせます。3 点からは点ごとの残差が出ます。"),
    ("symbol-hiding", "ここで隠した記号は、このコースの地図からだけ消えます。ほかのコースと下絵のファイルはそのままです。"),
    ("hiding-columns", "全体: どこにも描かない。白で: 白の部分にだけ描かない。白い箱の灰色の ✓ は全体で隠しているもの。破線の箱は OCAD で非表示。数はまとめの記号の数（使っていない記号も数える）。"),
    ("custom-colors", "色は重なり順を持ちます。行の右の段で、下絵との重なりを選びます。同じ段の中は、行の ••• の上へ・下へで並べます。白（マスク）は下絵だけにかかり、カスタムのオブジェクトにはかかりません。"),
    ("description-table", "地図に貼る表と同じ物です。定義はコントロールのカードで直します。欄の大きさは IOF の 5〜7 mm から選びます（既定は 6 mm）。"),
    ("sheets", "シートは 1 枚の紙に地図の窓を並べて刷ります。シートに入れたコースも、コースごとの印刷範囲で 1 枚ずつ書き出せます。"),
    ("windows", "地図だけを窓で切り抜き、コースの記号は切りません。隠す設定はコースのまま。分割範囲の窓の記号と白は、その分割範囲から作ります。窓の順は行をドラッグするか ••• で変えます。"),
    ("course-north-lines", "描かないにすると、このコースの地図・PDF・シートの窓・OCAD への書き出しに磁北線を描きません。ほかのコースと下絵のファイルはそのままです。"),
    ("north-line-symbols", "白の中に下絵の磁北線を描き直すときの記号です。磁北線を描かないコースでは、ここで決まる記号を消します。"),
    ("drawn-north-lines", "「下絵に無ければ白に」は、下絵に磁北線が無いとき白の中に引きます。"),
    ("omit-north-lines", "の地図・PDF・OCAD にも磁北線を描きません。シートの見出しの角度も書きません。⌘Z で戻せます。"),
    ("assignments", "選んだクラスの人数かチーム数だけ、コースの組み合わせを割り当てます。作り直すと前の割り当ては消えます。行の ••• で別のクラスへ移せます。"),
    ("window-position", "位置は紙の左上から窓の中心まで、向きは時計回りです。"),
    ("mask-sections", "マスク区間のところだけ地図を見せ、ほかを白にします。並びで行を選び、⇧ クリックで間も選んでから、ウィンドウかコリドーで見せます。区間を選んで行を ⇧ クリックすると、近い方の端が動きます。地図でレッグを押すと出るカードからも足せます"),
    ("mask-edits", "地図に描いて、白の範囲を足したり除いたりします。上の行から順に適用します。チェックを外すと効かなくなります。"),
    ("keep-clear", "マスク区間の外のレッグを、この距離まで白から守ります。"),
    ("mask-radius", "コントロールの周りの白の半径です。"),
    ("mask-width", "レッグに沿う白の幅です。"),
    ("finish-instruction", "空なら最後のレッグから決めます。記号を右クリックすると欄を消せます。"),
];

const RULE_SET_TOPIC: &str = "rule-set";

fn header_info(page: SidebarPage) -> Option<&'static str> {
    match page {
        SidebarPage::MapSymbols => Some("symbol-hiding"),
        _ => None,
    }
}

fn info_topic(id: &str) -> Option<&'static str> {
    INFO_TOPICS.iter().find(|(topic, _)| *topic == id).map(|(_, text)| *text).or_else(|| super::white_page::white_info_text(id))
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

    pub(crate) fn follow_request(&mut self, request: Option<PageRequest>) {
        if let Some(PageRequest::Open(page)) = request {
            self.open_page(page);
        }
    }

    pub(crate) fn open_page(&mut self, target: SidebarPage) {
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
            info: header_info(page),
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
            info_text: self.open_info.as_deref().and_then(|id| self.info_text(id)),
            actions: self.page_actions(),
        }
    }

    fn page_actions(&self) -> Vec<PageActionView> {
        match self.pages.page {
            SidebarPage::CourseSettings if self.state.course().is_some() => vec![PageActionView { name: "delete-course", title: "このコースを消す", destructive: true }],
            _ => Vec::new(),
        }
    }

    fn info_text(&self, id: &str) -> Option<String> {
        if id == RULE_SET_TOPIC {
            return self.state.rule_set_notice().map(|notice| notice.text());
        }
        let text = info_topic(id)?;
        let course = self.state.course();
        Some(match id {
            "course-length" if course.is_some_and(|course| course.has_forking_elements()) => format!("代表のバリエーションの長さです。{text}"),
            "omit-north-lines" => format!("{}{text}", course.map_or("", |course| course.name.as_str())),
            _ => text.to_string(),
        })
    }

    fn escape_from(&mut self, origin: EscapeOrigin) {
        if self.open_info.take().is_some() {
            return;
        }
        match origin {
            EscapeOrigin::Canvas => self.state.escape_from_canvas(self.pages.page),
            EscapeOrigin::Card => {
                self.state.cancel_on_escape();
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EscapeOrigin {
    Canvas,
    Card,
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

    pub fn open_findings(&mut self) {
        self.show_entry(PageEntry::Outline(SidebarPage::Findings));
        self.after_change();
    }

    pub fn toggle_info(&mut self, id: &str) -> Result<(), JsError> {
        if id != RULE_SET_TOPIC {
            info_topic(id).ok_or_else(|| JsError::new(&format!("説明 {id} は無い")))?;
        }
        self.open_info = if self.open_info.as_deref() == Some(id) { None } else { Some(id.to_string()) };
        Ok(())
    }

    pub fn run_page_action(&mut self, name: &str) -> Result<(), JsError> {
        if !self.page_actions().iter().any(|action| action.name == name) {
            return Err(JsError::new(&format!("このページに操作 {name} は無い")));
        }
        self.state.delete_current_course();
        self.after_change();
        Ok(())
    }

    pub fn close_info(&mut self) {
        self.open_info = None;
    }

    pub fn escape(&mut self, origin: &str) -> Result<(), JsError> {
        let origin = match origin {
            "canvas" => EscapeOrigin::Canvas,
            "card" => EscapeOrigin::Card,
            _ => return Err(JsError::new(&format!("Esc の出どころ {origin} は無い"))),
        };
        self.escape_from(origin);
        self.after_change();
        Ok(())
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
