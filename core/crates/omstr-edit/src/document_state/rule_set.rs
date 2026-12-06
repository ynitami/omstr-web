use omstr_model::event::RuleSetReference;
use omstr_rules::{RuleSet, RuleSetError};

use super::DocumentState;

#[derive(Clone, Debug, PartialEq)]
pub enum RuleSetNotice {
    Missing(RuleSetReference),
    Newer(RuleSetReference),
}

impl RuleSetNotice {
    pub fn text(&self) -> String {
        match self {
            RuleSetNotice::Missing(reference) => RuleSetError::Missing(reference.clone()).message(),
            RuleSetNotice::Newer(reference) => format!(
                "新しい規則セット {} v{} があります（フォーキングの行が増えました）。このプロジェクトは古い版で検査しています",
                reference.id, reference.version
            ),
        }
    }

    pub fn dot_label(&self) -> &'static str {
        match self {
            RuleSetNotice::Missing(_) => "規則セットがアプリにありません",
            RuleSetNotice::Newer(_) => "新しい規則セットがあります",
        }
    }

    pub fn can_be_dismissed(&self) -> bool {
        matches!(self, RuleSetNotice::Newer(_))
    }
}

impl DocumentState {
    pub fn rule_set_notice(&self) -> Option<RuleSetNotice> {
        if RuleSet::bundled(&self.event.rule_set).is_err() {
            return Some(RuleSetNotice::Missing(self.event.rule_set.clone()));
        }
        RuleSet::newest_bundled(&self.event.rule_set).map(RuleSetNotice::Newer)
    }

    pub fn switch_rule_set(&mut self, reference: RuleSetReference) {
        let name = format!("規則セットを v{} に切り替える", reference.version);
        self.perform(&name, move |event, _| {
            event.rule_set = reference;
            Ok(())
        });
    }
}
