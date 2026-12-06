use std::collections::HashSet;

use omstr_model::event::{Course, CourseElement, Event};
use omstr_rules::{ControlChecker, CrossingChecker, ForkingChecker, MapFeature, RuleFinding, RuleSet, RuleSetError};

pub struct CourseChecks {
    pub rule_set: Option<RuleSet>,
    pub rule_set_error: Option<RuleSetError>,
    pub crossing: Option<CrossingChecker>,
    pub controls: Option<ControlChecker>,
    pub forking: Option<ForkingChecker>,
}

impl CourseChecks {
    pub fn new(event: &Event, underlay_features: Vec<MapFeature>) -> CourseChecks {
        let (rule_set, rule_set_error) = match RuleSet::bundled(&event.rule_set) {
            Ok(found) => (Some(found), None),
            Err(error) => (None, Some(error)),
        };
        let crossing = rule_set.clone().map(|found| CrossingChecker::new(found, underlay_features));
        let controls = rule_set.clone().map(ControlChecker::new);
        let forking = rule_set.as_ref().and_then(ForkingChecker::new);
        CourseChecks { rule_set, rule_set_error, crossing, controls, forking }
    }

    pub fn findings(&self, event: &Event, course: &Course) -> Vec<RuleFinding> {
        let mut found = self.controls.as_ref().map(|checker| checker.check(event, course)).unwrap_or_default();
        found.extend(self.crossing_findings(event, course));
        found.extend(self.forking.as_ref().map(|checker| checker.check(event, course)).unwrap_or_default());
        found
    }

    pub fn crossing_findings(&self, event: &Event, course: &Course) -> Vec<RuleFinding> {
        let Some(crossing) = &self.crossing else { return Vec::new() };
        if !course.has_forking_elements() {
            return crossing.check(event, course);
        }
        let variations = event.output_variations(course).map(|found| found.variations).unwrap_or_default();
        let mut seen: HashSet<String> = HashSet::new();
        let mut findings = Vec::new();
        for variation in variations {
            let Some(flat) = event.flattened(course, &variation) else { continue };
            for (from, to) in event.legs_in_order(&flat) {
                let key = format!("{}>{}", from.control_id.raw_value(), to.control_id.raw_value());
                if !seen.insert(key) {
                    continue;
                }
                let mut leg = flat.clone();
                leg.elements = vec![CourseElement::Control(from.clone()), CourseElement::Control(to.clone())];
                findings.extend(crossing.check(event, &leg));
            }
        }
        findings
    }
}
