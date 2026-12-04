use omstr_model::competition_class::CompetitionClass;
use omstr_model::event::{Course, Event};
use omstr_model::forking::{loops, referenced_forks, ForkID};
use omstr_model::primitives::MapPoint;
use omstr_model::relay::{FairnessProblem, TeamLegAssignment};
use omstr_model::variations::BranchLetters;

use crate::crossing_checker::{FindingSubject, RuleFinding};
use crate::rule_set::{ForkingRow, ForkingRules, RuleSet};

#[derive(Clone, Debug, PartialEq)]
pub struct ForkingChecker {
    pub rules: ForkingRules,
}

pub trait LegOrder {
    fn breaks_leg_order(&self) -> bool;
}

impl LegOrder for FairnessProblem {
    fn breaks_leg_order(&self) -> bool {
        match self {
            FairnessProblem::MissingLeg { .. } | FairnessProblem::DuplicateLeg { .. } | FairnessProblem::WrongCourse { .. } => true,
            FairnessProblem::UnknownVariation { .. } | FairnessProblem::DifferentLegs { .. } => false,
        }
    }
}

pub fn format_whole(value: f64) -> String {
    format!("{value:.0}")
}

impl ForkingChecker {
    pub fn new(rule_set: &RuleSet) -> Option<ForkingChecker> {
        rule_set.forking.clone().map(|rules| ForkingChecker { rules })
    }

    pub fn check(&self, event: &Event, course: &Course) -> Vec<RuleFinding> {
        let location = Self::location_of_course(course, event);
        let mut findings = Vec::new();
        for relay_class in event.relay_classes(&course.id) {
            findings.extend(self.relay_findings(event, relay_class, course, location));
        }
        findings.extend(self.branch_length_findings(event, course));
        if !event.is_relay_leg_course(&course.id) {
            let row = &self.rules.individual_fork;
            let in_loops = loops(&course.elements).into_iter().flat_map(|found| &found.branches).flat_map(|branch| referenced_forks(&branch.elements));
            for fork in referenced_forks(&course.elements).into_iter().chain(in_loops) {
                findings.push(RuleFinding {
                    rule_id: row.id.clone(),
                    severity: row.severity,
                    course: course.id.clone(),
                    subject: FindingSubject::Fork(fork.clone()),
                    location: Self::location_of_fork(&fork, event).unwrap_or(location),
                    message: format!(
                        "個人戦のコース {} に分岐 {} があります。個人戦では全員が全体として同じコースを走るので、周回だけを使ってください",
                        course.name,
                        event.fork_label(&fork)
                    ),
                });
            }
        }
        findings
    }

    pub fn relay_findings(&self, event: &Event, relay_class: &CompetitionClass, course: &Course, location: MapPoint) -> Vec<RuleFinding> {
        let finding = |row: &ForkingRow, message: String| RuleFinding {
            rule_id: row.id.clone(),
            severity: row.severity,
            course: course.id.clone(),
            subject: FindingSubject::RelayClass(relay_class.id.clone()),
            location,
            message: format!("リレー {}: {message}", relay_class.name),
        };
        let mut findings = Vec::new();
        if let Err(refusal) = event.relay_plan(&relay_class.id) {
            findings.extend(refusal.problems.iter().map(|problem| finding(&self.rules.relay_fairness, problem.message(event))));
        }
        let assigned: Vec<TeamLegAssignment> = event.team_leg_assignments_of(&relay_class.id).into_iter().cloned().collect();
        if !event.teams_of(&relay_class.id).is_empty() {
            if assigned.is_empty() {
                findings.push(finding(&self.rules.relay_fairness, "チームはありますが、割り当てがまだ作られていません".to_string()));
            } else {
                let problems = event.check_relay_fairness(&relay_class.id, &assigned).problems;
                let leg_order_broken = problems.iter().any(LegOrder::breaks_leg_order);
                for problem in &problems {
                    if problem.breaks_leg_order() {
                        findings.push(finding(&self.rules.relay_leg_order, problem.message(event) + "。割り当てを作り直してください"));
                    } else if matches!(problem, FairnessProblem::DifferentLegs { .. }) && leg_order_broken {
                        continue;
                    } else {
                        findings.push(finding(&self.rules.relay_fairness, problem.message(event) + "。割り当てを作り直してください"));
                    }
                }
            }
        }
        let last = relay_class.relay_legs.as_ref().and_then(|legs| legs.last()).and_then(|leg| leg.course_id.as_ref());
        if last == Some(&course.id) {
            let row = &self.rules.common_finish;
            if let Ok(wanted) = usize::try_from(row.common_controls) {
                let tail = &course.elements[course.elements.len().saturating_sub(wanted)..];
                if tail.len() < wanted || tail.iter().any(|element| element.control().is_none()) {
                    findings.push(RuleFinding {
                        rule_id: row.id.clone(),
                        severity: row.severity,
                        course: course.id.clone(),
                        subject: FindingSubject::RelayClass(relay_class.id.clone()),
                        location,
                        message: format!(
                            "リレー {}: 最終走のコース {} の最後の {} 個（ゴールを含む）が全員共通のコントロールになっていません",
                            relay_class.name, course.name, row.common_controls
                        ),
                    });
                }
            }
        }
        findings
    }

    pub fn branch_length_findings(&self, event: &Event, course: &Course) -> Vec<RuleFinding> {
        let row = &self.rules.branch_length;
        event
            .forks_in_tree(course)
            .into_iter()
            .filter_map(|fork| {
                let lengths = event.branch_lengths(&fork, course)?;
                if lengths.len() < 2 {
                    return None;
                }
                let metres: Vec<f64> = lengths.iter().map(|branch| branch.length.metres).collect();
                let shortest = metres.iter().copied().reduce(|best, x| if x < best { x } else { best })?;
                let longest = metres.iter().copied().reduce(|best, x| if best < x { x } else { best })?;
                if !row.reports(shortest, longest) {
                    return None;
                }
                let letters = BranchLetters::new(event).letters;
                let listed = lengths
                    .iter()
                    .map(|branch| {
                        format!("{} {} m", letters.get(&branch.branch).map_or("?", String::as_str), format_whole(branch.length.metres))
                    })
                    .collect::<Vec<_>>()
                    .join("、");
                let difference = longest - shortest;
                let percent = if shortest > 0.0 { format_whole(difference / shortest * 100.0) } else { "—".to_string() };
                Some(RuleFinding {
                    rule_id: row.id.clone(),
                    severity: row.severity,
                    course: course.id.clone(),
                    subject: FindingSubject::Fork(fork.clone()),
                    location: Self::location_of_fork(&fork, event).unwrap_or_else(|| Self::location_of_course(course, event)),
                    message: format!(
                        "分岐 {} の枝の長さが違います（{listed}、差 {} m・{percent}%）",
                        event.fork_label(&fork),
                        format_whole(difference)
                    ),
                })
            })
            .collect()
    }

    pub fn location_of_course(course: &Course, event: &Event) -> MapPoint {
        event
            .course_controls_in_tree(course)
            .first()
            .and_then(|first| event.control(&first.control_id))
            .map_or(MapPoint { x: 0.0, y: 0.0 }, |control| control.position)
    }

    pub fn location_of_fork(fork: &ForkID, event: &Event) -> Option<MapPoint> {
        let first = event.fork(fork)?.branches.iter().find_map(|branch| branch.elements.first().and_then(|element| element.control()))?;
        event.control(&first.control_id).map(|control| control.position)
    }
}
