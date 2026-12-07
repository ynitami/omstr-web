use std::collections::{BTreeMap, BTreeSet};

use omstr_edit::swift_text::canonical;
use omstr_model::event::{Underlay, UnderlayID};
use omstr_model::print_page::PrintPage;

pub fn hidden_scene_key(kind: &str, underlay: &UnderlayID, codes: &BTreeSet<String>) -> String {
    let sorted: BTreeSet<String> = codes.iter().map(|code| canonical(code)).collect();
    format!("{kind}|{}|{}", underlay.raw_value(), sorted.into_iter().collect::<Vec<_>>().join(","))
}

pub fn map_key(page: &PrintPage, hidden: &BTreeMap<UnderlayID, BTreeSet<String>>) -> String {
    let mut hiding: Vec<(&UnderlayID, &BTreeSet<String>)> = hidden.iter().filter(|(_, codes)| !codes.is_empty()).collect();
    hiding.sort_by(|a, b| a.0.raw_value().cmp(b.0.raw_value()));
    let page_part = format!("{:?}|{:?}|{}", page.printed_area, page.paper, page.paper_per_canonical);
    std::iter::once(page_part).chain(hiding.into_iter().map(|(underlay, codes)| hidden_scene_key("hidden", underlay, codes))).collect::<Vec<_>>().join("#")
}

pub fn identity(underlays: &[&Underlay]) -> Vec<String> {
    underlays.iter().map(|underlay| format!("{}|{}|{:?}", underlay.id.raw_value(), underlay.content_hash.as_deref().unwrap_or(""), underlay.to_reference)).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelBackgroundKey {
    identity: Vec<String>,
}

impl LabelBackgroundKey {
    pub fn new(underlays: &[&Underlay]) -> LabelBackgroundKey {
        LabelBackgroundKey { identity: identity(underlays) }
    }

    pub fn serves(&self, underlays: &[&Underlay]) -> bool {
        self.identity == identity(underlays)
    }
}
