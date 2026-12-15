use std::collections::BTreeSet;

use crate::symbol_hiding_list::{HidingCheck, HidingColumn, SymbolGroupKind, SymbolHidingGroup, SymbolHidingList, SymbolHidingRow};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SymbolTreeItem {
    Group(SymbolGroupKind),
    Symbol(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolTreeCursor {
    pub item: Option<SymbolTreeItem>,
    pub column: HidingColumn,
}

impl Default for SymbolTreeCursor {
    fn default() -> Self {
        SymbolTreeCursor { item: None, column: HidingColumn::Everywhere }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolTreeKey {
    Up,
    Down,
    Left,
    Right,
    Tab,
    BackTab,
    Space,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolTreeOutcome {
    pub cursor: SymbolTreeCursor,
    pub opened: BTreeSet<SymbolGroupKind>,
    pub press: Option<SymbolTreeCursor>,
    pub handled: bool,
}

pub struct SymbolTree<'a> {
    pub list: &'a SymbolHidingList,
    pub columns: &'a [HidingColumn],
    pub white_has_effect: bool,
    pub opened: &'a BTreeSet<SymbolGroupKind>,
    pub search: &'a str,
}

impl SymbolTree<'_> {
    pub fn is_open(&self, group: &SymbolHidingGroup) -> bool {
        self.opened.contains(&group.kind) || (!self.search.is_empty() && group.matched_search)
    }

    pub fn visible(&self) -> Vec<SymbolTreeItem> {
        self.list
            .groups
            .iter()
            .flat_map(|group| {
                let rows: Vec<SymbolTreeItem> = if self.is_open(group) { group.rows.iter().map(|row| SymbolTreeItem::Symbol(row.symbol.code.clone())).collect() } else { Vec::new() };
                std::iter::once(SymbolTreeItem::Group(group.kind)).chain(rows)
            })
            .collect()
    }

    pub fn group_of(&self, item: &SymbolTreeItem) -> Option<&SymbolHidingGroup> {
        match item {
            SymbolTreeItem::Group(kind) => self.list.groups.iter().find(|group| group.kind == *kind),
            SymbolTreeItem::Symbol(code) => self.list.groups.iter().find(|group| self.is_open(group) && group.rows.iter().any(|row| &row.symbol.code == code)),
        }
    }

    pub fn row(&self, code: &str) -> Option<&SymbolHidingRow> {
        self.group_of(&SymbolTreeItem::Symbol(code.to_owned()))?.rows.iter().find(|row| row.symbol.code == code)
    }

    fn white_blocks(&self, column: HidingColumn) -> bool {
        column == HidingColumn::InWhite && !self.white_has_effect
    }

    pub fn can_press_group(&self, group: &SymbolHidingGroup, column: HidingColumn) -> bool {
        group.check(column).is_editable() && group.kind != SymbolGroupKind::MissingFromMap && !self.white_blocks(column)
    }

    pub fn can_press_row(&self, row: &SymbolHidingRow, column: HidingColumn) -> bool {
        let check = row.check(column);
        check.is_editable() && !(row.is_missing_from_map && check == HidingCheck::Off) && !self.white_blocks(column)
    }

    pub fn can_press(&self, cursor: &SymbolTreeCursor) -> bool {
        match &cursor.item {
            Some(SymbolTreeItem::Group(kind)) => self.list.groups.iter().find(|group| group.kind == *kind).is_some_and(|group| self.can_press_group(group, cursor.column)),
            Some(SymbolTreeItem::Symbol(code)) => self.row(code).is_some_and(|row| self.can_press_row(row, cursor.column)),
            None => false,
        }
    }

    pub fn press(&self, key: SymbolTreeKey, cursor: &SymbolTreeCursor) -> SymbolTreeOutcome {
        let items = self.visible();
        let mut cursor = cursor.clone();
        if !self.columns.contains(&cursor.column) {
            cursor.column = self.columns.first().copied().unwrap_or(HidingColumn::Everywhere);
        }
        let mut outcome = SymbolTreeOutcome { cursor: cursor.clone(), opened: self.opened.clone(), press: None, handled: true };
        let Some(first) = items.first() else {
            outcome.handled = false;
            return outcome;
        };
        let Some((index, current)) = cursor.item.as_ref().and_then(|item| items.iter().position(|each| each == item).map(|index| (index, item.clone()))) else {
            outcome.cursor.item = Some(first.clone());
            return outcome;
        };
        match key {
            SymbolTreeKey::Up => outcome.cursor.item = Some(items[index.saturating_sub(1)].clone()),
            SymbolTreeKey::Down => outcome.cursor.item = Some(items[(index + 1).min(items.len() - 1)].clone()),
            SymbolTreeKey::Left => match &current {
                SymbolTreeItem::Group(kind) => {
                    outcome.opened.remove(kind);
                }
                SymbolTreeItem::Symbol(_) => {
                    if let Some(group) = self.group_of(&current) {
                        outcome.cursor.item = Some(SymbolTreeItem::Group(group.kind));
                    }
                }
            },
            SymbolTreeKey::Right => {
                if let (SymbolTreeItem::Group(kind), Some(group)) = (&current, self.group_of(&current)) {
                    match group.rows.first().filter(|_| self.is_open(group)) {
                        Some(row) => outcome.cursor.item = Some(SymbolTreeItem::Symbol(row.symbol.code.clone())),
                        None => {
                            outcome.opened.insert(*kind);
                        }
                    }
                }
            }
            SymbolTreeKey::Tab | SymbolTreeKey::BackTab => {
                let next = self.columns.iter().position(|column| *column == cursor.column).and_then(|position| if key == SymbolTreeKey::Tab { position.checked_add(1) } else { position.checked_sub(1) });
                match next.and_then(|position| self.columns.get(position)) {
                    Some(column) => outcome.cursor.column = *column,
                    None => outcome.handled = false,
                }
            }
            SymbolTreeKey::Space => {
                if self.can_press(&cursor) {
                    outcome.press = Some(cursor);
                }
            }
        }
        outcome
    }
}
