use std::collections::HashSet;

use omstr_model::event::{Course, Event};
use omstr_model::text::trimming_whitespaces;

use crate::crossing_checker::{FindingSubject, RuleFinding};
use crate::rule_set::{canonically_equal, RuleSet, Severity};

#[derive(Clone, Debug, PartialEq)]
pub struct ControlChecker {
    pub rule_set: RuleSet,
}

impl ControlChecker {
    pub fn new(rule_set: RuleSet) -> Self {
        ControlChecker { rule_set }
    }

    pub fn check(&self, event: &Event, course: &Course) -> Vec<RuleFinding> {
        let mut seen = HashSet::new();
        let mut findings = Vec::new();
        for course_control in event.course_controls_in_tree(course) {
            if !seen.insert(course_control.control_id.clone()) {
                continue;
            }
            let Some(control) = event.control(&course_control.control_id) else { continue };
            let finding = |id: &str, severity: Severity, message: String| RuleFinding {
                rule_id: id.to_string(),
                severity,
                course: course.id.clone(),
                subject: FindingSubject::Control(course_control.id.clone()),
                location: control.position,
                message,
            };
            let missing = &self.rule_set.missing_description;
            if missing.kinds.contains(&control.kind) && !control.description.has_feature() {
                let message = if control.description.is_empty() { "定義が入っていません" } else { "定義の D 欄（地物）が入っていません" };
                findings.push(finding(&missing.id, missing.severity, message.to_string()));
            }
            let rule = &self.rule_set.control_code;
            if !rule.kinds.contains(&control.kind) {
                continue;
            }
            let code = trimming_whitespaces(&control.code);
            match code.parse::<i64>() {
                Ok(number) if code.is_ascii() => {
                    if number < rule.minimum_code {
                        findings.push(finding(&rule.id, rule.severity, format!("コード {code} は {} より小さい番号です", rule.minimum_code)));
                    }
                }
                _ => {
                    let message = if code.is_empty() { "コードがありません".to_string() } else { format!("コード {code} が番号ではありません") };
                    findings.push(finding(&rule.id, rule.severity, message));
                }
            }
            let shared = event
                .controls
                .iter()
                .any(|other| other.id != control.id && canonically_equal(trimming_whitespaces(&other.code), code));
            if !code.is_empty() && shared {
                findings.push(finding(&rule.id, rule.severity, format!("コード {code} がほかのコントロールにも付いています")));
            }
            if let Some(reading) = rule.upside_down_reading(code) {
                findings.push(finding(
                    &rule.id,
                    rule.upside_down_severity,
                    format!("コード {code} は逆さまにすると {reading} と読めます。フラッグの番号に下線を引きます"),
                ));
            }
        }
        findings
    }
}
