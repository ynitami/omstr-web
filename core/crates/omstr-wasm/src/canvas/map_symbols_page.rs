use std::collections::{BTreeSet, HashMap, HashSet};

use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::document_state::symbol_hiding::UnderlaySymbols;
use omstr_edit::symbol_hiding_editing::SymbolHidingNoticeKind;
use omstr_edit::symbol_hiding_list::{GroupCheck, HidingCheck, HidingColumn, SymbolGroupKind, SymbolHidingGroup, SymbolHidingList, SymbolHidingRow, SymbolHidingSummary};
use omstr_edit::symbol_tree::{SymbolTree, SymbolTreeCursor, SymbolTreeItem, SymbolTreeKey};
use omstr_export::north_line_choice::north_line_codes;
use omstr_model::event::{CourseID, UnderlayID};
use omstr_model::north_line_omission::NorthLineOmission;
use omstr_model::symbol_hiding::WhiteContent;
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, MapSymbolShape, WholeMapInCirclesText};
use wasm_bindgen::prelude::*;

use super::editor::to_json;
use super::views::{
    ChoiceView, CopyTargetView, HiddenSymbolsBadgeView, HidingActionView, HidingCheckView, MapSymbolsPageView, PageNoticeView, SymbolGroupView, SymbolHidingTreeView, SymbolRowView, SymbolTreeCursorView,
    SymbolTreeOutcomeView, WholeMapCirclesView,
};
use super::CanvasSession;

const COPY_EXPLANATION: &str = "この下絵で隠している記号を、選んだコースに上書きで写します。「円の中は隠す前の地図を描く」も写します。白の部分（白で塗る／記号を減らした地図）は写しません。白の無いコースには「全体で隠す」だけを写します。";
const OCAD_ONLY: &str = "OCAD の下絵だけ選べます";
const NO_OCAD: &str = "OCAD の下絵だけ選べます。OCAD の下絵がありません";

struct HidingSource {
    underlay: UnderlayID,
    symbols: Vec<MapSymbolEntry>,
    north_line_codes: HashSet<String>,
}

impl HidingSource {
    fn borrowed(&self) -> UnderlaySymbols<'_> {
        UnderlaySymbols { underlay: &self.underlay, symbols: &self.symbols, north_line_codes: &self.north_line_codes }
    }
}

struct TreeInput {
    search: String,
    shows_unused: bool,
    opened: BTreeSet<SymbolGroupKind>,
}

fn group_key(kind: SymbolGroupKind) -> String {
    match kind {
        SymbolGroupKind::Hundreds(hundreds) => format!("hundreds-{hundreds}"),
        SymbolGroupKind::OutsideCategories => "outside".to_owned(),
        SymbolGroupKind::MissingFromMap => "missing".to_owned(),
    }
}

fn group_kind(key: &str) -> Result<SymbolGroupKind, JsError> {
    match key {
        "outside" => Ok(SymbolGroupKind::OutsideCategories),
        "missing" => Ok(SymbolGroupKind::MissingFromMap),
        _ => key.strip_prefix("hundreds-").and_then(|number| number.parse().ok()).map(SymbolGroupKind::Hundreds).ok_or_else(|| JsError::new(&format!("記号のまとめ {key} は無い"))),
    }
}

fn column_name(column: HidingColumn) -> &'static str {
    match column {
        HidingColumn::Everywhere => "everywhere",
        HidingColumn::InWhite => "inWhite",
    }
}

fn column_named(name: &str) -> Result<HidingColumn, JsError> {
    HidingColumn::ALL.into_iter().find(|column| column_name(*column) == name).ok_or_else(|| JsError::new(&format!("隠す列 {name} は無い")))
}

fn item_name(item: &SymbolTreeItem) -> String {
    match item {
        SymbolTreeItem::Group(kind) => format!("group:{}", group_key(*kind)),
        SymbolTreeItem::Symbol(code) => format!("symbol:{code}"),
    }
}

fn item_named(name: &str) -> Result<SymbolTreeItem, JsError> {
    if let Some(key) = name.strip_prefix("group:") {
        return group_kind(key).map(SymbolTreeItem::Group);
    }
    name.strip_prefix("symbol:").map(|code| SymbolTreeItem::Symbol(code.to_owned())).ok_or_else(|| JsError::new(&format!("木の行 {name} は無い")))
}

fn key_named(name: &str) -> Result<SymbolTreeKey, JsError> {
    Ok(match name {
        "up" => SymbolTreeKey::Up,
        "down" => SymbolTreeKey::Down,
        "left" => SymbolTreeKey::Left,
        "right" => SymbolTreeKey::Right,
        "tab" => SymbolTreeKey::Tab,
        "backTab" => SymbolTreeKey::BackTab,
        "space" => SymbolTreeKey::Space,
        _ => return Err(JsError::new(&format!("木のキー {name} は無い"))),
    })
}

fn row_look(check: HidingCheck) -> &'static str {
    match check {
        HidingCheck::Off => "off",
        HidingCheck::Chosen => "chosen",
        HidingCheck::ImpliedByEverywhere => "implied",
        HidingCheck::HiddenInOcad => "ocadHidden",
    }
}

fn group_look(check: GroupCheck) -> &'static str {
    match check {
        GroupCheck::Off => "off",
        GroupCheck::Some => "partial",
        GroupCheck::All => "chosen",
        GroupCheck::ImpliedByEverywhere => "implied",
    }
}

fn shape_name(shape: MapSymbolShape) -> &'static str {
    match shape {
        MapSymbolShape::Area => "area",
        MapSymbolShape::Line => "line",
        MapSymbolShape::Point => "point",
        MapSymbolShape::Text => "text",
    }
}

fn css_color(symbol: &MapSymbolEntry) -> Option<String> {
    let color = symbol.color.as_ref()?;
    let channel = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(format!("#{:02x}{:02x}{:02x}", channel(color.red), channel(color.green), channel(color.blue)))
}

fn opened_kinds(opened: &str) -> Result<BTreeSet<SymbolGroupKind>, JsError> {
    let keys: Vec<String> = serde_json::from_str(opened).map_err(|_| JsError::new("開いたまとめの一覧が読めない"))?;
    keys.iter().map(|key| group_kind(key)).collect()
}

fn outcome_view(cursor: &SymbolTreeCursor, opened: &BTreeSet<SymbolGroupKind>, handled: bool) -> SymbolTreeOutcomeView {
    SymbolTreeOutcomeView {
        cursor: SymbolTreeCursorView { item: cursor.item.as_ref().map(item_name), column: column_name(cursor.column) },
        opened: opened.iter().map(|kind| group_key(*kind)).collect(),
        handled,
    }
}

impl CanvasSession {
    fn hiding_source(&self, underlay: &UnderlayID) -> Option<HidingSource> {
        let loaded = self.underlays.iter().find(|loaded| &loaded.id == underlay && loaded.is_ocad())?;
        let choice = self.state.event().underlays.iter().find(|each| &each.id == underlay)?.north_line_symbols.clone();
        Some(HidingSource { underlay: underlay.clone(), symbols: loaded.symbols.clone(), north_line_codes: north_line_codes(&choice, loaded) })
    }

    fn chosen_hiding_underlay(&self) -> Option<UnderlayID> {
        self.state.hiding_underlay(self.hiding_underlay.as_ref())
    }

    fn chosen_hiding_source(&self) -> Option<HidingSource> {
        self.hiding_source(&self.chosen_hiding_underlay()?)
    }

    fn has_white(&self) -> bool {
        self.state.course().is_some_and(|course| course.mask.is_some())
    }

    fn white_has_effect(&self) -> bool {
        self.state.course().is_some_and(|course| course.white_content() == WhiteContent::MapWithoutHiddenSymbols)
    }

    fn hiding_columns(&self) -> Vec<HidingColumn> {
        if self.has_white() {
            vec![HidingColumn::Everywhere, HidingColumn::InWhite]
        } else {
            vec![HidingColumn::Everywhere]
        }
    }

    fn hiding_list(&self, source: &HidingSource, input: &TreeInput) -> Option<SymbolHidingList> {
        self.state.symbol_hiding_list(&source.borrowed(), &input.search, input.shows_unused)
    }

    fn omitted_north_line_codes(&self, source: &HidingSource) -> HashSet<String> {
        if self.state.course().is_some_and(|course| course.omits_north_lines) {
            source.north_line_codes.clone()
        } else {
            HashSet::new()
        }
    }

    pub(crate) fn hidden_symbols_badge_view(&self) -> Option<HiddenSymbolsBadgeView> {
        let event = self.state.event();
        let sources: Vec<HidingSource> = self.underlays.iter().filter(|loaded| loaded.is_ocad()).filter_map(|loaded| self.hiding_source(&loaded.id)).collect();
        let borrowed: Vec<UnderlaySymbols> = sources.iter().map(HidingSource::borrowed).collect();
        let codes: HashMap<UnderlayID, HashSet<String>> = sources.iter().map(|source| (source.underlay.clone(), source.north_line_codes.clone())).collect();
        let remaining = !NorthLineOmission::remaining_underlays(&event.underlays, &codes).is_empty();
        let badge = self.state.hidden_symbols_badge(&borrowed, self.cache.is_building_hidden_symbols(), remaining)?;
        Some(HiddenSymbolsBadgeView { text: badge.text(), help: badge.help(), redrawing: badge == omstr_edit::document_state::symbol_hiding::HiddenSymbolsBadge::Redrawing })
    }

    fn check_view(&self, tree: &SymbolTree, row: &SymbolHidingRow, column: HidingColumn) -> HidingCheckView {
        let check = row.check(column);
        HidingCheckView {
            column: column_name(column),
            look: row_look(check),
            enabled: tree.can_press_row(row, column),
            faded: column == HidingColumn::InWhite && !tree.white_has_effect && check == HidingCheck::Chosen,
            label: row.spoken_name(column, tree.white_has_effect),
        }
    }

    fn group_view(&self, tree: &SymbolTree, group: &SymbolHidingGroup, omitted: &HashSet<String>) -> SymbolGroupView {
        let open = tree.is_open(group);
        let checks = tree
            .columns
            .iter()
            .map(|column| HidingCheckView {
                column: column_name(*column),
                look: group_look(group.check(*column)),
                enabled: tree.can_press_group(group, *column),
                faded: *column == HidingColumn::InWhite && !tree.white_has_effect,
                label: format!("{} {}", group.title(), column.title()),
            })
            .collect();
        let rows = if open {
            group
                .rows
                .iter()
                .map(|row| SymbolRowView {
                    code: row.symbol.code.clone(),
                    name: row.symbol.name.clone(),
                    safety: row.is_safety_related,
                    muted: row.symbol.is_hidden_in_ocad || !row.symbol.is_used,
                    shape: shape_name(row.symbol.shape),
                    color: css_color(&row.symbol),
                    checks: tree.columns.iter().map(|column| self.check_view(tree, row, *column)).collect(),
                    omitted_north_line: omitted.contains(&row.symbol.code),
                })
                .collect()
        } else {
            Vec::new()
        };
        let keeps_only = match group.kind {
            SymbolGroupKind::Hundreds(_) => {
                let mut choices = vec![ChoiceView { value: "everywhere".to_owned(), title: "全体で: このまとめだけ残す".to_owned() }];
                if tree.columns.contains(&HidingColumn::InWhite) && tree.white_has_effect {
                    choices.push(ChoiceView { value: "inWhite".to_owned(), title: "白で: このまとめだけ残す".to_owned() });
                }
                choices
            }
            SymbolGroupKind::OutsideCategories | SymbolGroupKind::MissingFromMap => Vec::new(),
        };
        SymbolGroupView { key: group_key(group.kind), title: group.title(), count: group.symbol_count, open, checks, rows, keeps_only }
    }

    fn map_symbols_view(&self, input: &TreeInput) -> Option<MapSymbolsPageView> {
        let course = self.state.course()?;
        let choices = self.state.hiding_underlay_choices();
        let chosen = self.chosen_hiding_underlay();
        let source = self.chosen_hiding_source();
        let notices = source
            .as_ref()
            .map(|source| {
                self.state
                    .symbol_hiding_notices(&source.borrowed())
                    .into_iter()
                    .map(|notice| PageNoticeView { text: notice.message(), warning: notice.kind != SymbolHidingNoticeKind::HidesNorthLineSymbols })
                    .collect()
            })
            .unwrap_or_default();
        let has_white = self.has_white();
        let white_has_effect = self.white_has_effect();
        let columns = self.hiding_columns();
        let tree = source.as_ref().and_then(|source| {
            let list = self.hiding_list(source, input)?;
            let tree = SymbolTree { list: &list, columns: &columns, white_has_effect, opened: &input.opened, search: &input.search };
            let omitted = self.omitted_north_line_codes(source);
            let hiding = course.symbol_hiding_for(&source.underlay);
            Some(SymbolHidingTreeView {
                columns: columns.iter().map(|column| ChoiceView { value: column_name(*column).to_owned(), title: column.title().to_owned() }).collect(),
                white_has_effect,
                white_column_note: has_white && !white_has_effect,
                groups: list.groups.iter().map(|group| self.group_view(&tree, group, &omitted)).collect(),
                copy_target: SymbolHidingSummary::copy_target(course, &source.underlay),
                footer: SymbolHidingSummary::underlay_footer(&hiding, &source.symbols, course.white_content(), has_white),
                menu: vec![
                    HidingActionView { action: "copy", title: "ほかのコースへ写す…", destructive: false, enabled: true },
                    HidingActionView { action: "clear", title: "隠すのをすべてやめる", destructive: true, enabled: !hiding.is_empty() },
                ],
                copy_explanation: COPY_EXPLANATION,
            })
        });
        let underlay_missing = tree.is_none() && chosen.is_some() && source.is_none();
        Some(MapSymbolsPageView {
            drawing_hidden_notice: self.state.shows_drawing_hidden_notice().then(|| self.state.drawing_hidden_notice()),
            notices,
            not_in_ocad: !choices.is_empty() && !self.state.hiding_underlay_is_reference(self.hiding_underlay.as_ref()),
            underlays: choices.iter().map(|underlay| ChoiceView { value: underlay.id.raw_value().to_owned(), title: underlay_file_name(&underlay.relative_path) }).collect(),
            underlay: chosen.as_ref().map(|id| id.raw_value().to_owned()),
            ocad_only: if choices.is_empty() {
                Some(NO_OCAD)
            } else if choices.len() < self.state.event().underlays.len() {
                Some(OCAD_ONLY)
            } else {
                None
            },
            white: has_white.then_some(if white_has_effect { "記号を減らした地図" } else { "白で塗る" }),
            circles: tree.as_ref().map(|_| WholeMapCirclesView { on: course.draws_whole_map_in_circles, explanation: WholeMapInCirclesText::explanation(course) }),
            tree,
            underlay_missing,
            copy_targets: chosen
                .as_ref()
                .map(|underlay| {
                    self.state
                        .event()
                        .courses
                        .iter()
                        .filter(|other| other.id != course.id)
                        .map(|other| CopyTargetView { id: other.id.raw_value().to_owned(), name: other.name.clone(), now: SymbolHidingSummary::copy_target(other, underlay) })
                        .collect()
                })
                .unwrap_or_default(),
        })
    }

    fn tree_input(search: &str, shows_unused: bool, opened: &str) -> Result<TreeInput, JsError> {
        Ok(TreeInput { search: search.to_owned(), shows_unused, opened: opened_kinds(opened)? })
    }

    fn press_row(&mut self, source: &HidingSource, row: &SymbolHidingRow, column: HidingColumn) {
        self.state.set_symbols_hidden(std::slice::from_ref(&row.symbol.code), row.check(column) == HidingCheck::Off, column, &source.borrowed());
    }
}

fn underlay_file_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_owned()
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn map_symbols_page(&self, search: &str, shows_unused: bool, opened: &str) -> Result<String, JsError> {
        if self.pages.page != SidebarPage::MapSymbols {
            return Ok(serde_json::Value::Null.to_string());
        }
        let input = Self::tree_input(search, shows_unused, opened)?;
        Ok(to_json(&self.map_symbols_view(&input)))
    }

    pub fn can_search_symbols(&self) -> bool {
        self.pages.page == SidebarPage::MapSymbols
            && self.chosen_hiding_source().is_some_and(|source| self.hiding_list(&source, &TreeInput { search: String::new(), shows_unused: false, opened: BTreeSet::new() }).is_some())
    }

    pub fn choose_hiding_underlay(&mut self, id: &str) {
        self.hiding_underlay = Some(UnderlayID::new(id));
        self.after_change();
    }

    pub fn set_symbol_hidden(&mut self, code: &str, column: &str, search: &str, shows_unused: bool, opened: &str) -> Result<(), JsError> {
        let column = column_named(column)?;
        let input = Self::tree_input(search, shows_unused, opened)?;
        let Some(source) = self.chosen_hiding_source() else { return Ok(()) };
        let Some(list) = self.hiding_list(&source, &input) else { return Ok(()) };
        let columns = self.hiding_columns();
        let tree = SymbolTree { list: &list, columns: &columns, white_has_effect: self.white_has_effect(), opened: &input.opened, search: &input.search };
        let Some(row) = tree.row(code).filter(|row| tree.can_press_row(row, column)).cloned() else { return Ok(()) };
        self.press_row(&source, &row, column);
        self.after_change();
        Ok(())
    }

    pub fn toggle_symbol_group(&mut self, key: &str, column: &str, search: &str, shows_unused: bool) -> Result<(), JsError> {
        let kind = group_kind(key)?;
        let column = column_named(column)?;
        let input = TreeInput { search: search.to_owned(), shows_unused, opened: BTreeSet::new() };
        let Some(source) = self.chosen_hiding_source() else { return Ok(()) };
        let Some(list) = self.hiding_list(&source, &input) else { return Ok(()) };
        let columns = self.hiding_columns();
        let tree = SymbolTree { list: &list, columns: &columns, white_has_effect: self.white_has_effect(), opened: &input.opened, search: &input.search };
        let Some(group) = list.group(kind).filter(|group| tree.can_press_group(group, column)).cloned() else { return Ok(()) };
        self.state.toggle_symbol_group(&group, column, &source.borrowed());
        self.after_change();
        Ok(())
    }

    pub fn keep_only_symbol_group(&mut self, key: &str, column: &str) -> Result<(), JsError> {
        let kind = group_kind(key)?;
        let column = column_named(column)?;
        let Some(source) = self.chosen_hiding_source() else { return Ok(()) };
        self.state.keep_only_symbol_group(kind, column, &source.borrowed());
        self.after_change();
        Ok(())
    }

    pub fn symbol_tree_key(&mut self, key: &str, cursor_item: Option<String>, cursor_column: &str, search: &str, shows_unused: bool, opened: &str) -> Result<String, JsError> {
        let key = key_named(key)?;
        let cursor = SymbolTreeCursor { item: cursor_item.as_deref().map(item_named).transpose()?, column: column_named(cursor_column)? };
        let input = Self::tree_input(search, shows_unused, opened)?;
        let unhandled = to_json(&outcome_view(&cursor, &input.opened, false));
        let Some(source) = self.chosen_hiding_source() else { return Ok(unhandled) };
        let Some(list) = self.hiding_list(&source, &input) else { return Ok(unhandled) };
        let columns = self.hiding_columns();
        let tree = SymbolTree { list: &list, columns: &columns, white_has_effect: self.white_has_effect(), opened: &input.opened, search: &input.search };
        let outcome = tree.press(key, &cursor);
        let press = outcome.press.clone().map(|pressed| match &pressed.item {
            Some(SymbolTreeItem::Group(kind)) => (list.group(*kind).cloned(), None, pressed.column),
            Some(SymbolTreeItem::Symbol(code)) => (None, tree.row(code).cloned(), pressed.column),
            None => (None, None, pressed.column),
        });
        let view = to_json(&outcome_view(&outcome.cursor, &outcome.opened, outcome.handled));
        match press {
            Some((Some(group), _, column)) => self.state.toggle_symbol_group(&group, column, &source.borrowed()),
            Some((None, Some(row), column)) => self.press_row(&source, &row, column),
            Some((None, None, _)) | None => {}
        }
        self.after_change();
        Ok(view)
    }

    pub fn copy_symbol_hiding(&mut self, targets: &str) -> Result<(), JsError> {
        let ids: Vec<String> = serde_json::from_str(targets).map_err(|_| JsError::new("写す先のコースの一覧が読めない"))?;
        let Some(underlay) = self.chosen_hiding_underlay() else { return Ok(()) };
        let targets: Vec<CourseID> = ids.iter().map(CourseID::new).collect();
        self.state.copy_symbol_hiding(&underlay, &targets);
        self.after_change();
        Ok(())
    }

    pub fn clear_symbol_hiding(&mut self) {
        if let Some(underlay) = self.chosen_hiding_underlay() {
            self.state.clear_symbol_hiding(&underlay);
            self.after_change();
        }
    }

    pub fn set_draws_whole_map_in_circles(&mut self, draws: bool) {
        self.state.set_draws_whole_map_in_circles(draws);
        self.after_change();
    }
}
