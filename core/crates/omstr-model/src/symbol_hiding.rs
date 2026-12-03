use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::event::{Course, Event, UnderlayID};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnderlaySymbolHiding {
    pub underlay: UnderlayID,
    pub hidden_everywhere: Vec<String>,
    pub hidden_in_white: Vec<String>,
}

impl UnderlaySymbolHiding {
    pub fn new(underlay: UnderlayID) -> Self {
        UnderlaySymbolHiding { underlay, hidden_everywhere: Vec::new(), hidden_in_white: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.hidden_everywhere.is_empty() && self.hidden_in_white.is_empty()
    }

    pub fn normalized(&self) -> UnderlaySymbolHiding {
        let everywhere = CanonicalSet::from(&self.hidden_everywhere);
        let everywhere_keys: HashSet<&String> = everywhere.0.iter().map(|(key, _)| key).collect();
        let in_white = CanonicalSet::from(&self.hidden_in_white).subtracting(&everywhere_keys);
        UnderlaySymbolHiding {
            underlay: self.underlay.clone(),
            hidden_everywhere: everywhere.sorted(),
            hidden_in_white: in_white.sorted(),
        }
    }
}

struct CanonicalSet(Vec<(String, String)>);

impl CanonicalSet {
    fn from(values: &[String]) -> CanonicalSet {
        let mut seen = HashSet::new();
        let mut kept = Vec::new();
        for value in values {
            let key: String = value.nfc().collect();
            if seen.insert(key.clone()) {
                kept.push((key, value.clone()));
            }
        }
        CanonicalSet(kept)
    }

    fn subtracting(self, keys: &HashSet<&String>) -> CanonicalSet {
        CanonicalSet(self.0.into_iter().filter(|(key, _)| !keys.contains(key)).collect())
    }

    fn sorted(mut self) -> Vec<String> {
        self.0.sort_by(|a, b| a.0.cmp(&b.0));
        self.0.into_iter().map(|(_, value)| value).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WhiteContent {
    #[default]
    White,
    MapWithoutHiddenSymbols,
}

impl Course {
    pub fn symbol_hiding_for(&self, underlay: &UnderlayID) -> UnderlaySymbolHiding {
        self.symbol_hiding
            .iter()
            .find(|entry| &entry.underlay == underlay)
            .cloned()
            .unwrap_or_else(|| UnderlaySymbolHiding::new(underlay.clone()))
    }

    pub fn white_content(&self) -> WhiteContent {
        self.mask.as_ref().map_or(WhiteContent::White, |mask| mask.white_content)
    }

    pub fn hides_nothing(&self) -> bool {
        self.symbol_hiding.is_empty() && self.white_content() == WhiteContent::White
    }

    pub fn normalized_symbol_hiding(entries: &[UnderlaySymbolHiding], underlay_order: &[UnderlayID]) -> Vec<UnderlaySymbolHiding> {
        let mut merged: Vec<UnderlaySymbolHiding> = Vec::new();
        for entry in entries {
            match merged.iter_mut().find(|combined| combined.underlay == entry.underlay) {
                Some(combined) => {
                    combined.hidden_everywhere.extend(entry.hidden_everywhere.iter().cloned());
                    combined.hidden_in_white.extend(entry.hidden_in_white.iter().cloned());
                }
                None => merged.push(entry.clone()),
            }
        }
        let mut rank: HashMap<&UnderlayID, usize> = HashMap::new();
        for (offset, id) in underlay_order.iter().enumerate() {
            rank.entry(id).or_insert(offset);
        }
        let mut kept: Vec<UnderlaySymbolHiding> =
            merged.iter().map(UnderlaySymbolHiding::normalized).filter(|entry| !entry.is_empty()).collect();
        kept.sort_by(|a, b| match (rank.get(&a.underlay), rank.get(&b.underlay)) {
            (Some(x), Some(y)) => x.cmp(y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => a.underlay.raw_value().cmp(b.underlay.raw_value()),
        });
        kept
    }

    pub fn set_symbol_hiding(&mut self, hiding: UnderlaySymbolHiding, underlay_order: &[UnderlayID]) {
        let mut entries: Vec<UnderlaySymbolHiding> =
            self.symbol_hiding.iter().filter(|entry| entry.underlay != hiding.underlay).cloned().collect();
        entries.push(hiding);
        self.symbol_hiding = Course::normalized_symbol_hiding(&entries, underlay_order);
    }
}

impl Event {
    pub fn underlay_order(&self) -> Vec<UnderlayID> {
        self.underlays.iter().map(|underlay| underlay.id.clone()).collect()
    }

    pub fn normalize_symbol_hiding(&mut self) {
        let order = self.underlay_order();
        for course in &mut self.courses {
            course.symbol_hiding = Course::normalized_symbol_hiding(&course.symbol_hiding, &order);
        }
    }

    pub fn remove_underlay(&mut self, id: &UnderlayID) {
        self.underlays.retain(|underlay| &underlay.id != id);
        if self.reference_underlay_id.as_ref() == Some(id) {
            self.reference_underlay_id = self.underlays.first().map(|underlay| underlay.id.clone());
        }
        for course in &mut self.courses {
            course.symbol_hiding.retain(|entry| &entry.underlay != id);
        }
    }
}
