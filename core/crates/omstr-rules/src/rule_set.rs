use std::collections::{BTreeMap, BTreeSet};

use omstr_model::event::{ControlKind, RuleSetReference};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    Warning,
    Notice,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Severity::Warning => "warning",
            Severity::Notice => "notice",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleSource {
    pub clause: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForbiddenCrossingRule {
    pub id: String,
    pub severity: Severity,
    pub sources: Vec<RuleSource>,
    pub underlay_symbols: Vec<i64>,
    pub course_symbols: Vec<String>,
    pub crossable_at_right_angle: Vec<String>,
    pub minimum_crossing_angle_degrees: f64,
    pub along_tolerance_millimetres: f64,
    pub along_minimum_millimetres: f64,
    pub endpoint_tolerance_millimetres: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpassableCrossingRule {
    pub id: String,
    pub severity: Severity,
    pub sources: Vec<RuleSource>,
    pub underlay_symbols: Vec<i64>,
    pub endpoint_tolerance_millimetres: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MissingDescriptionRule {
    pub id: String,
    pub severity: Severity,
    pub sources: Vec<RuleSource>,
    pub kinds: Vec<ControlKind>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlCodeRule {
    pub id: String,
    pub severity: Severity,
    pub upside_down_severity: Severity,
    pub sources: Vec<RuleSource>,
    pub kinds: Vec<ControlKind>,
    pub minimum_code: i64,
    pub upside_down_digits: BTreeMap<String, String>,
}

impl ControlCodeRule {
    pub fn upside_down_reading(&self, code: &str) -> Option<String> {
        let mut reading = String::new();
        for character in code.chars().rev() {
            let mut key = [0; 4];
            reading.push_str(self.upside_down_digits.get(&*character.encode_utf8(&mut key))?);
        }
        if code.is_empty() || canonically_equal(&reading, code) || reading.starts_with('0') {
            return None;
        }
        Some(reading)
    }
}

pub fn canonically_equal(a: &str, b: &str) -> bool {
    a.nfc().eq(b.nfc())
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ForkingRow {
    pub id: String,
    pub severity: Severity,
    pub sources: Vec<RuleSource>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchLengthRow {
    pub id: String,
    pub severity: Severity,
    pub sources: Vec<RuleSource>,
    pub difference_ratio: f64,
    pub minimum_difference_metres: f64,
}

impl BranchLengthRow {
    pub fn reports(&self, shortest: f64, longest: f64) -> bool {
        let difference = longest - shortest;
        difference >= self.minimum_difference_metres && difference > shortest * self.difference_ratio
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommonFinishRow {
    pub id: String,
    pub severity: Severity,
    pub sources: Vec<RuleSource>,
    pub common_controls: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForkingRules {
    pub relay_fairness: ForkingRow,
    pub relay_leg_order: ForkingRow,
    pub branch_length: BranchLengthRow,
    pub common_finish: CommonFinishRow,
    pub individual_fork: ForkingRow,
}

impl ForkingRules {
    pub fn sources(&self) -> Vec<RuleSource> {
        [
            &self.relay_fairness.sources,
            &self.relay_leg_order.sources,
            &self.branch_length.sources,
            &self.common_finish.sources,
            &self.individual_fork.sources,
        ]
        .into_iter()
        .flatten()
        .cloned()
        .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleSetError {
    Missing(RuleSetReference),
}

impl RuleSetError {
    pub fn message(&self) -> String {
        match self {
            RuleSetError::Missing(reference) => {
                format!("規則セット {} v{} はこのアプリに入っていないため、検査をしていません", reference.id, reference.version)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleSet {
    pub id: String,
    pub version: i64,
    pub title: String,
    pub checked: String,
    pub forbidden_crossing: ForbiddenCrossingRule,
    pub impassable_crossing: ImpassableCrossingRule,
    pub missing_description: MissingDescriptionRule,
    pub control_code: ControlCodeRule,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forking: Option<ForkingRules>,
}

const BUNDLED_RESOURCES: [(&str, &str); 2] = [
    ("omstr.course-checks-1", include_str!("../resources/omstr.course-checks-1.json")),
    ("omstr.course-checks-2", include_str!("../resources/omstr.course-checks-2.json")),
];

impl RuleSet {
    pub fn reference(&self) -> RuleSetReference {
        RuleSetReference::new(self.id.clone(), self.version)
    }

    pub fn underlay_symbols(&self) -> BTreeSet<i64> {
        self.forbidden_crossing.underlay_symbols.iter().chain(&self.impassable_crossing.underlay_symbols).copied().collect()
    }

    pub fn bundled_references() -> Vec<RuleSetReference> {
        vec![RuleSetReference::course_checks_version_one(), RuleSetReference::current()]
    }

    pub fn newest_bundled(replacing: &RuleSetReference) -> Option<RuleSetReference> {
        Self::bundled_references()
            .into_iter()
            .filter(|reference| reference.id == replacing.id && reference.version > replacing.version)
            .max_by_key(|reference| reference.version)
    }

    pub fn bundled(reference: &RuleSetReference) -> Result<RuleSet, RuleSetError> {
        let name = format!("{}-{}", reference.id, reference.version);
        BUNDLED_RESOURCES
            .iter()
            .find(|(resource, _)| *resource == name)
            .and_then(|(_, text)| serde_json::from_str(text).ok())
            .ok_or_else(|| RuleSetError::Missing(reference.clone()))
    }
}
