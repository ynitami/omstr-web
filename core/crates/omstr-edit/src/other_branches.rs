use std::collections::HashSet;
use std::hash::Hash;

use omstr_model::event::{ControlID, Course, Event};
use omstr_model::forking::BranchID;
use omstr_model::primitives::MapPoint;
use omstr_model::variations::{BranchLetters, ForkChoice, Variation};

use crate::fork_editing::{owner_of_branch, BranchOwner};
use crate::picking::CourseView;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OtherBranchLeg {
    pub from: ControlID,
    pub to: ControlID,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OtherBranch {
    pub branch: BranchID,
    pub letter: String,
    pub legs: Vec<OtherBranchLeg>,
    pub controls: Vec<ControlID>,
}

impl OtherBranch {
    pub fn title(&self) -> String {
        format!("枝 {}", self.letter)
    }
}

fn uniqued<T: Clone + Eq + Hash>(items: Vec<T>) -> Vec<T> {
    let mut seen = HashSet::new();
    items.into_iter().filter(|item| seen.insert(item.clone())).collect()
}

fn legs_of(event: &Event, course: &Course) -> Vec<OtherBranchLeg> {
    event
        .legs_in_order(course)
        .into_iter()
        .map(|(from, to)| OtherBranchLeg { from: from.control_id.clone(), to: to.control_id.clone() })
        .collect()
}

pub fn variation_keeping(event: &Event, course: &Course, base: &Variation, branch: &BranchID) -> Option<Variation> {
    let Some(BranchOwner::Fork(fork)) = owner_of_branch(event, branch) else { return event.variation_preferring(course, base) };
    let mut choices = vec![ForkChoice { fork: fork.clone(), branch: branch.clone() }];
    choices.extend(base.choices.iter().filter(|choice| choice.fork != fork).cloned());
    let preferred = Variation { choices, loop_orders: base.loop_orders.clone() };
    if let Some(found) = event.variation_preferring(course, &preferred).filter(|found| found.branch_of(&fork) == Some(branch)) {
        return Some(found);
    }
    event.variation_through(course, branch)
}

pub(crate) fn find_other_branches(view: &CourseView) -> Vec<OtherBranch> {
    let (false, Some(course), Some(shown), Some(shown_course)) = (view.shows_overview, &view.course, &view.shown_variation, &view.shown_course)
    else {
        return Vec::new();
    };
    let event = view.event;
    let letters = BranchLetters::new(event).letters;
    let shown_legs: HashSet<OtherBranchLeg> = legs_of(event, shown_course).into_iter().collect();
    let shown_controls: HashSet<ControlID> = shown_course.course_controls().iter().map(|placed| placed.control_id.clone()).collect();
    shown
        .choices
        .iter()
        .flat_map(|choice| {
            let branches = event.fork(&choice.fork).map(|fork| fork.branches.clone()).unwrap_or_default();
            branches.into_iter().filter(|branch| branch.id != choice.branch).filter_map(|branch| {
                let other = variation_keeping(event, course, shown, &branch.id)?;
                let flat = event.flattened(course, &other)?;
                let legs: Vec<OtherBranchLeg> = legs_of(event, &flat).into_iter().filter(|leg| !shown_legs.contains(leg)).collect();
                let controls: Vec<ControlID> =
                    flat.course_controls().iter().map(|placed| placed.control_id.clone()).filter(|id| !shown_controls.contains(id)).collect();
                if legs.is_empty() && controls.is_empty() {
                    return None;
                }
                let letter = letters.get(&branch.id).cloned().unwrap_or_else(|| "?".to_string());
                Some(OtherBranch { branch: branch.id, letter, legs: uniqued(legs), controls: uniqued(controls) })
            })
        })
        .collect()
}

impl CourseView<'_> {
    pub fn other_branch_at(&self, point: MapPoint, tolerance: f64) -> Option<BranchID> {
        let mut nearest: Option<(BranchID, f64)> = None;
        let mut consider = |branch: &BranchID, distance: f64| {
            if distance <= tolerance && distance < nearest.as_ref().map_or(f64::INFINITY, |found| found.1) {
                nearest = Some((branch.clone(), distance));
            }
        };
        let radius = self.control_radius();
        for other in &self.other_branches {
            for id in &other.controls {
                if let Some(control) = self.event.control(id) {
                    consider(&other.branch, (control.position.distance(&point) - radius).max(0.0));
                }
            }
            for leg in &other.legs {
                if let Some(path) = self.leg_path(&leg.from, &leg.to) {
                    consider(&other.branch, path.nearest(point.point()).distance);
                }
            }
        }
        nearest.map(|found| found.0)
    }

    pub fn other_branch_label_position(&self, other: &OtherBranch) -> Option<MapPoint> {
        if let Some(first) = other.controls.first().and_then(|id| self.event.control(id)) {
            return Some(first.position);
        }
        let leg = other.legs.first()?;
        let path = self.leg_path(&leg.from, &leg.to)?;
        Some(path.point_at_distance(path.length() / 2.0).into())
    }
}
