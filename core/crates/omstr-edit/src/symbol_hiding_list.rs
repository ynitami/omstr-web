use std::collections::{BTreeMap, HashSet};

use omstr_model::event::{Course, UnderlayID};
use omstr_model::symbol_hiding::{UnderlaySymbolHiding, WhiteContent};
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, MapSymbolShape, SymbolCode};
use omstr_model::text::{lowercased, trimming_whitespaces};

use crate::swift_text::{canonical, canonical_order};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HidingColumn {
    Everywhere,
    InWhite,
}

impl HidingColumn {
    pub const ALL: [HidingColumn; 2] = [HidingColumn::Everywhere, HidingColumn::InWhite];

    pub fn title(self) -> &'static str {
        match self {
            HidingColumn::Everywhere => "全体で隠す",
            HidingColumn::InWhite => "白で隠す",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HidingCheck {
    Off,
    Chosen,
    ImpliedByEverywhere,
    HiddenInOcad,
}

impl HidingCheck {
    pub fn is_hidden(self) -> bool {
        matches!(self, HidingCheck::Chosen | HidingCheck::ImpliedByEverywhere | HidingCheck::HiddenInOcad)
    }

    pub fn is_editable(self) -> bool {
        matches!(self, HidingCheck::Off | HidingCheck::Chosen)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupCheck {
    Off,
    Some,
    All,
    ImpliedByEverywhere,
}

impl GroupCheck {
    pub fn is_editable(self) -> bool {
        self != GroupCheck::ImpliedByEverywhere
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SymbolGroupKind {
    Hundreds(i64),
    OutsideCategories,
    MissingFromMap,
}

impl SymbolGroupKind {
    pub fn from_code_number(code_number: i64) -> SymbolGroupKind {
        let hundreds = code_number / 100;
        if code_number >= 100 && (1..=7).contains(&hundreds) {
            SymbolGroupKind::Hundreds(hundreds)
        } else {
            SymbolGroupKind::OutsideCategories
        }
    }

    pub fn title(self) -> String {
        match self {
            SymbolGroupKind::Hundreds(1) => "地形 1xx".to_string(),
            SymbolGroupKind::Hundreds(2) => "岩と石 2xx".to_string(),
            SymbolGroupKind::Hundreds(3) => "水と湿地 3xx".to_string(),
            SymbolGroupKind::Hundreds(4) => "植生 4xx".to_string(),
            SymbolGroupKind::Hundreds(5) => "人工物 5xx".to_string(),
            SymbolGroupKind::Hundreds(6) => "技術記号 6xx".to_string(),
            SymbolGroupKind::Hundreds(7) => "コースの記号 7xx".to_string(),
            SymbolGroupKind::Hundreds(other) => format!("{other}xx"),
            SymbolGroupKind::OutsideCategories => "区分の外".to_string(),
            SymbolGroupKind::MissingFromMap => "地図に無い記号".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SymbolHidingRow {
    pub symbol: MapSymbolEntry,
    pub everywhere: HidingCheck,
    pub in_white: HidingCheck,
    pub is_safety_related: bool,
    pub is_missing_from_map: bool,
}

impl SymbolHidingRow {
    pub fn check(&self, column: HidingColumn) -> HidingCheck {
        match column {
            HidingColumn::Everywhere => self.everywhere,
            HidingColumn::InWhite => self.in_white,
        }
    }

    pub fn spoken_name(&self, column: HidingColumn, white_has_effect: bool) -> String {
        let mut words = vec![self.symbol.code.clone(), self.symbol.name.clone()];
        match self.check(column) {
            HidingCheck::Chosen => words.push("隠す".to_string()),
            HidingCheck::ImpliedByEverywhere => words.push("全体で隠しているので白でも隠れる".to_string()),
            HidingCheck::HiddenInOcad => words.push("OCAD で非表示".to_string()),
            HidingCheck::Off => {}
        }
        if column == HidingColumn::InWhite && !white_has_effect {
            words.push("白で塗るので効きません".to_string());
        }
        words.join(" ")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SymbolHidingGroup {
    pub kind: SymbolGroupKind,
    pub rows: Vec<SymbolHidingRow>,
    pub targets: Vec<SymbolHidingRow>,
    pub symbol_count: usize,
    pub matched_search: bool,
    pub everywhere: GroupCheck,
    pub in_white: GroupCheck,
}

impl SymbolHidingGroup {
    pub fn title(&self) -> String {
        self.kind.title()
    }

    pub fn check(&self, column: HidingColumn) -> GroupCheck {
        match column {
            HidingColumn::Everywhere => self.everywhere,
            HidingColumn::InWhite => self.in_white,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SymbolHidingList {
    pub groups: Vec<SymbolHidingGroup>,
    pub hiding: UnderlaySymbolHiding,
}

pub(crate) fn canonical_set(codes: &[String]) -> HashSet<String> {
    codes.iter().map(|code| canonical(code)).collect()
}

impl SymbolHidingList {
    pub fn new(symbols: &[MapSymbolEntry], hiding: &UnderlaySymbolHiding, search: &str, shows_unused: bool) -> SymbolHidingList {
        let hiding = hiding.normalized();
        let everywhere = canonical_set(&hiding.hidden_everywhere);
        let in_white = canonical_set(&hiding.hidden_in_white);
        let row = |symbol: MapSymbolEntry, missing: bool| {
            let key = canonical(&symbol.code);
            let (e, w) = if symbol.is_hidden_in_ocad {
                (HidingCheck::HiddenInOcad, HidingCheck::HiddenInOcad)
            } else if everywhere.contains(&key) {
                (HidingCheck::Chosen, HidingCheck::ImpliedByEverywhere)
            } else if in_white.contains(&key) {
                (HidingCheck::Off, HidingCheck::Chosen)
            } else {
                (HidingCheck::Off, HidingCheck::Off)
            };
            let is_safety_related = SymbolCode::is_safety_related(&symbol.code);
            SymbolHidingRow { symbol, everywhere: e, in_white: w, is_safety_related, is_missing_from_map: missing }
        };
        let query = trimming_whitespaces(search);
        let known: HashSet<String> = symbols.iter().map(|symbol| canonical(&symbol.code)).collect();
        let mut seen = HashSet::new();
        let mut missing: Vec<String> = hiding
            .hidden_everywhere
            .iter()
            .chain(hiding.hidden_in_white.iter())
            .filter(|code| !known.contains(&canonical(code)) && seen.insert(canonical(code)))
            .cloned()
            .collect();
        missing.sort_by(|a, b| canonical_order(a, b));
        let mut by_kind: BTreeMap<SymbolGroupKind, Vec<SymbolHidingRow>> = BTreeMap::new();
        let mut ordered: Vec<&MapSymbolEntry> = symbols.iter().collect();
        ordered.sort_by(|a, b| code_order(a, b));
        for symbol in ordered {
            by_kind.entry(SymbolGroupKind::from_code_number(symbol.code_number())).or_default().push(row(symbol.clone(), false));
        }
        if !missing.is_empty() {
            let rows = missing
                .into_iter()
                .map(|code| {
                    let mut entry = MapSymbolEntry::new(-1, code, "", MapSymbolShape::Point);
                    entry.is_used = false;
                    row(entry, true)
                })
                .collect();
            by_kind.insert(SymbolGroupKind::MissingFromMap, rows);
        }
        let groups = by_kind
            .into_iter()
            .map(|(kind, all)| {
                let matching: Vec<SymbolHidingRow> =
                    if query.is_empty() { all.clone() } else { all.iter().filter(|row| matches(&row.symbol, query)).cloned().collect() };
                let shown: Vec<SymbolHidingRow> =
                    matching.into_iter().filter(|row| shows_unused || row.symbol.is_used || row.is_missing_from_map).collect();
                let targets = if query.is_empty() { all.clone() } else { shown.clone() };
                SymbolHidingGroup {
                    kind,
                    symbol_count: all.len(),
                    matched_search: !query.is_empty() && !shown.is_empty(),
                    everywhere: group_check(&targets, HidingColumn::Everywhere),
                    in_white: group_check(&targets, HidingColumn::InWhite),
                    rows: shown,
                    targets,
                }
            })
            .filter(|group| query.is_empty() || group.matched_search)
            .collect();
        SymbolHidingList { groups, hiding }
    }

    pub fn group(&self, kind: SymbolGroupKind) -> Option<&SymbolHidingGroup> {
        self.groups.iter().find(|group| group.kind == kind)
    }
}

pub fn code_order(a: &MapSymbolEntry, b: &MapSymbolEntry) -> std::cmp::Ordering {
    a.number.cmp(&b.number).then_with(|| canonical_order(&a.code, &b.code))
}

pub fn matches(symbol: &MapSymbolEntry, query: &str) -> bool {
    canonical(&symbol.code).starts_with(&canonical(query)) || lowercased(&canonical(&symbol.name)).contains(&lowercased(&canonical(query)))
}

pub fn group_check(rows: &[SymbolHidingRow], column: HidingColumn) -> GroupCheck {
    let checks: Vec<HidingCheck> = rows.iter().map(|row| row.check(column)).filter(|check| *check != HidingCheck::HiddenInOcad).collect();
    if checks.is_empty() {
        return GroupCheck::Off;
    }
    if checks.iter().all(|check| *check == HidingCheck::ImpliedByEverywhere) {
        return GroupCheck::ImpliedByEverywhere;
    }
    let editable: Vec<HidingCheck> = checks.into_iter().filter(|check| *check != HidingCheck::ImpliedByEverywhere).collect();
    if editable.iter().all(|check| *check == HidingCheck::Chosen) {
        return GroupCheck::All;
    }
    if editable.contains(&HidingCheck::Chosen) {
        GroupCheck::Some
    } else {
        GroupCheck::Off
    }
}

pub struct SymbolHidingSummary;

impl SymbolHidingSummary {
    pub fn text(course: &Course) -> String {
        let everywhere: usize = course.symbol_hiding.iter().map(|hiding| hiding.hidden_everywhere.len()).sum();
        let in_white: usize = course.symbol_hiding.iter().map(|hiding| hiding.hidden_in_white.len()).sum();
        if everywhere == 0 && (course.white_content() == WhiteContent::White || in_white == 0) {
            return "なし".to_string();
        }
        if course.white_content() == WhiteContent::MapWithoutHiddenSymbols {
            return format!("全体 {everywhere}・白 {in_white}");
        }
        format!("全体 {everywhere}")
    }

    pub fn copy_target(course: &Course, underlay: &UnderlayID) -> String {
        let hiding = course.symbol_hiding_for(underlay);
        if hiding.is_empty() {
            return "なし".to_string();
        }
        if hiding.hidden_in_white.is_empty() {
            format!("全体 {}", hiding.hidden_everywhere.len())
        } else {
            format!("全体 {}・白 {}", hiding.hidden_everywhere.len(), hiding.hidden_in_white.len())
        }
    }

    pub fn underlay_footer(hiding: &UnderlaySymbolHiding, symbols: &[MapSymbolEntry], white_content: WhiteContent, has_white: bool) -> String {
        let used: HashSet<String> = symbols.iter().filter(|symbol| symbol.is_used).map(|symbol| canonical(&symbol.code)).collect();
        let e = hiding.hidden_everywhere.len();
        let w = hiding.hidden_in_white.len();
        let used_e = hiding.hidden_everywhere.iter().filter(|code| used.contains(&canonical(code))).count();
        let used_w = hiding.hidden_in_white.iter().filter(|code| used.contains(&canonical(code))).count();
        let mut text = if has_white { format!("この下絵: 全体で隠す {e} 個・白で隠す {w} 個") } else { format!("この下絵: 全体で隠す {e} 個") };
        let used_count = if has_white { used_e + used_w } else { used_e };
        if used_count != if has_white { e + w } else { e } {
            text += &format!("（地図で使っているのは {used_count} 個）");
        }
        if has_white && white_content == WhiteContent::White && w > 0 {
            text += "（白で塗るので今は効いていません）";
        }
        text
    }
}
