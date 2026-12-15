use std::collections::HashMap;

use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::{Course, CourseControlID, CourseElement, CourseID, ControlID, Event};
use omstr_model::forking::ForkID;
use omstr_rules::{FeatureOrigin, FindingSubject, RuleFinding};

use crate::course_checks::CourseChecks;
use crate::fork_editing::{elements_in, location_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancelled;

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FindingObject {
    Control(ControlID),
    Leg { from: ControlID, to: ControlID, feature: FeatureOrigin },
    RelayClass(CompetitionClassID),
    Fork(ForkID),
    Unresolved(CourseID, CourseControlID),
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MergedFinding {
    pub findings: Vec<RuleFinding>,
    pub object: FindingObject,
}

impl MergedFinding {
    pub fn finding(&self) -> &RuleFinding {
        &self.findings[0]
    }

    pub fn courses(&self) -> Vec<CourseID> {
        let mut courses: Vec<CourseID> = Vec::new();
        for found in &self.findings {
            if !courses.contains(&found.course) {
                courses.push(found.course.clone());
            }
        }
        courses
    }

    pub fn finding_in(&self, course: Option<&CourseID>) -> &RuleFinding {
        self.findings.iter().find(|found| Some(&found.course) == course).unwrap_or_else(|| self.finding())
    }
}

pub fn control_id_of(event: &Event, course_control: &CourseControlID, course: &Course) -> Option<ControlID> {
    let location = location_of(event, course_control, &course.id)?;
    let elements = elements_in(event, &location.container)?;
    match elements.get(location.index)? {
        CourseElement::Control(control) => Some(control.control_id.clone()),
        CourseElement::Loop(found) => Some(found.center.control_id.clone()),
        CourseElement::Fork(_) => None,
    }
}

pub fn object_of(event: &Event, finding: &RuleFinding) -> FindingObject {
    let course = event.course(&finding.course);
    let control = |id: &CourseControlID| course.and_then(|course| control_id_of(event, id, course));
    match &finding.subject {
        FindingSubject::Control(id) => match control(id) {
            Some(found) => FindingObject::Control(found),
            None => FindingObject::Unresolved(finding.course.clone(), id.clone()),
        },
        FindingSubject::Leg { from, to, feature, .. } => match (control(from), control(to)) {
            (Some(a), Some(b)) => FindingObject::Leg { from: a, to: b, feature: feature.clone() },
            _ => FindingObject::Unresolved(finding.course.clone(), from.clone()),
        },
        FindingSubject::RelayClass(id) => FindingObject::RelayClass(id.clone()),
        FindingSubject::Fork(id) => FindingObject::Fork(id.clone()),
    }
}

pub fn merged(event: &Event, findings: &[RuleFinding]) -> Vec<MergedFinding> {
    let mut result: Vec<MergedFinding> = Vec::new();
    let mut index: HashMap<(String, FindingObject), usize> = HashMap::new();
    for finding in findings {
        let object = object_of(event, finding);
        let key = (finding.rule_id.clone(), object.clone());
        match index.get(&key) {
            Some(at) => result[*at].findings.push(finding.clone()),
            None => {
                index.insert(key, result.len());
                result.push(MergedFinding { findings: vec![finding.clone()], object });
            }
        }
    }
    result
}

pub fn findings_of_every_course(
    checks: &CourseChecks,
    event: &Event,
    should_stop: &mut impl FnMut() -> bool,
) -> Result<Vec<MergedFinding>, Cancelled> {
    let mut found = Vec::new();
    for course in &event.courses {
        if should_stop() {
            return Err(Cancelled);
        }
        found.extend(checks.findings(event, course));
    }
    Ok(merged(event, &found))
}
