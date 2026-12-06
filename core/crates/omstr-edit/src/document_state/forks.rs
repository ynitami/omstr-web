use omstr_model::event::Course;
use omstr_model::forking::{BranchID, ForkID, LoopID};
use omstr_model::variations::Variation;

use super::DocumentState;
use crate::fork_editing::{
    add_branch, insert_existing_fork, move_branch, remove_branch, remove_element, unmake_loop, BranchOwner, ElementContainer, ElementLocation,
};
use crate::fork_tree::{ForkTreeChip, ForkTreeCommand, ForkTreeNode};
use crate::insertion_anchor::{end_location, location_of_anchor};
use crate::picking::{CourseDisplay, Selection};

#[derive(Clone, Debug, PartialEq)]
pub struct VariationRow {
    pub variation: Variation,
    pub name: String,
    pub length: omstr_model::leg_geometry::CourseLength,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OtherFork {
    pub id: ForkID,
    pub title: String,
}

impl DocumentState {
    pub fn insert_existing_fork_at(&mut self, fork: &ForkID, location: ElementLocation) {
        let fork = fork.clone();
        self.edit_forks("同じ分岐をもう一度入れる", move |event, _| insert_existing_fork(event, &fork, &location));
    }

    pub fn unmake_loop(&mut self, id: &LoopID) {
        let id = id.clone();
        self.edit_forks("周回をやめる", move |event, _| unmake_loop(event, &id));
    }

    pub fn add_branch(&mut self, owner: BranchOwner) {
        self.edit_forks("枝を足す", move |event, random_bytes| add_branch(event, &owner, &mut || random_bytes()).map(|_| ()));
    }

    pub fn remove_branch(&mut self, branch: &BranchID) {
        if matches!(self.insertion_target.as_ref().map(|anchor| &anchor.container), Some(ElementContainer::Branch(found)) if found == branch) {
            self.insertion_target = None;
        }
        let branch = branch.clone();
        self.edit_forks("枝を消す", move |event, _| remove_branch(event, &branch));
    }

    pub fn move_branch(&mut self, branch: &BranchID, offset: i64) {
        let branch = branch.clone();
        self.edit_forks("枝の順番を変える", move |event, _| move_branch(event, &branch, offset));
    }

    pub fn remove_element_at(&mut self, location: ElementLocation) {
        self.edit_forks("コースから外す", move |event, _| remove_element(event, &location));
    }

    pub fn append_fork(&mut self) {
        let Some(course) = self.course() else { return };
        let location = end_location(&self.event, course);
        self.insert_fork(location);
    }

    pub fn insert_existing_fork_at_placement(&mut self, fork: &ForkID) {
        let Some(course) = self.course() else { return };
        let location = location_of_anchor(&self.event, self.insertion_target.as_ref(), course);
        self.insert_existing_fork_at(fork, location);
    }

    pub fn run_fork_tree_command(&mut self, command: ForkTreeCommand) {
        match command {
            ForkTreeCommand::AddBranch(owner) => self.add_branch(owner),
            ForkTreeCommand::RemoveElement(location) => self.remove_element_at(location),
            ForkTreeCommand::UnmakeLoop(id) => self.unmake_loop(&id),
            ForkTreeCommand::MoveBranch(branch, offset) => self.move_branch(&branch, offset),
            ForkTreeCommand::RemoveBranch(branch) => self.remove_branch(&branch),
        }
    }

    pub fn fork_tree(&self) -> Vec<ForkTreeNode> {
        self.course().map(|course| crate::fork_tree::fork_tree(&self.event, course)).unwrap_or_default()
    }

    pub fn show_variation(&mut self, variation: Option<Variation>) {
        self.course_display = if variation.is_none() { CourseDisplay::Overview } else { CourseDisplay::Variation };
        self.preferred_variation = variation;
    }

    pub fn other_forks(&self) -> Vec<OtherFork> {
        self.event
            .forks()
            .iter()
            .map(|fork| {
                let users: Vec<String> =
                    self.event.courses.iter().filter(|course| self.event.forks_in_tree(course).contains(&fork.id)).map(|course| course.name.clone()).collect();
                let place = if users.is_empty() { "どのコースにも無い".to_string() } else { users.join("・") };
                OtherFork { id: fork.id.clone(), title: format!("分岐 {}（{}）", self.event.fork_label(&fork.id), place) }
            })
            .collect()
    }

    pub fn open_from_tree(&mut self, chip: &ForkTreeChip) {
        if let ElementContainer::Branch(branch) = &chip.location.container {
            if !self.is_shown_branch(branch) {
                if let Some(course) = self.course().cloned() {
                    self.course_display = CourseDisplay::Variation;
                    self.preferred_variation = self.keeping_variation(&course, branch);
                }
            }
        }
        self.open_card_on(Selection::Control(chip.id.clone()));
    }

    fn keeping_variation(&self, course: &Course, branch: &BranchID) -> Option<Variation> {
        let base = self.view().shown_variation.unwrap_or_default();
        crate::other_branches::variation_keeping(&self.event, course, &base, branch)
    }

    pub fn is_shown_branch(&self, branch: &BranchID) -> bool {
        let view = self.view();
        if view.shows_overview {
            return false;
        }
        let Some(shown) = view.shown_variation else { return false };
        shown.choices.iter().any(|choice| &choice.branch == branch) || shown.loop_orders.iter().any(|order| order.branches.contains(branch))
    }

    pub fn is_placement(&self, branch: &BranchID) -> bool {
        let Some(course) = self.course() else { return false };
        location_of_anchor(&self.event, self.insertion_target.as_ref(), course).container == ElementContainer::Branch(branch.clone())
    }

    pub fn representative_code(&self) -> Option<String> {
        let course = self.course()?;
        if !course.has_forking_elements() {
            return None;
        }
        let shown = self.view().shown_variation?;
        let code = self.event.variation_code(course, &shown);
        (!code.is_empty()).then_some(code)
    }

    pub fn representative_label_text(&self) -> Option<String> {
        let course = self.course()?;
        if self.view().shows_overview {
            return None;
        }
        let code = self.representative_code()?;
        Some(format!("{}（代表 {}）", course.name, code))
    }

    pub fn branch_length_notices(&self, findings: &[omstr_rules::RuleFinding]) -> Vec<String> {
        let Ok(rules) = omstr_rules::RuleSet::bundled(&self.event.rule_set) else { return Vec::new() };
        let Some(forking) = rules.forking else { return Vec::new() };
        findings.iter().filter(|finding| finding.rule_id == forking.branch_length.id).map(|finding| finding.message.clone()).collect()
    }

    pub fn structure_rows(&self) -> Vec<crate::course_structure::StructureRow> {
        self.course().map(|course| crate::course_structure::structure_rows(&self.event, course)).unwrap_or_default()
    }

    pub fn variation_rows(&self) -> Vec<VariationRow> {
        let Some(course) = self.course() else { return Vec::new() };
        if !course.has_forking_elements() {
            return Vec::new();
        }
        let Ok(output) = self.event.output_variations(course) else { return Vec::new() };
        output
            .variations
            .iter()
            .filter_map(|variation| self.event.summary(course, variation).map(|summary| VariationRow { variation: variation.clone(), name: summary.name.clone(), length: summary.length }))
            .collect()
    }

    pub fn shown_variation_name(&self) -> Option<String> {
        let course = self.course()?;
        let shown = self.view().shown_variation?;
        Some(self.event.variation_name(course, &shown))
    }

    pub fn tree_control_menu(&self, chip: &ForkTreeChip) -> Vec<crate::map_menu::MapMenuItem> {
        use crate::map_menu::{map_menu, MapMenuCommand, MapMenuEntry, MapMenuState, MapMenuSubject};
        let Some(course) = self.course_id.clone() else { return Vec::new() };
        let entries = map_menu(&self.event, &MapMenuSubject::CourseControl(chip.id.clone()), &MapMenuState::new(Some(course)));
        let items = entries.into_iter().flat_map(|entry| match entry {
            MapMenuEntry::Item(item) => vec![item],
            MapMenuEntry::Submenu(_, items) => items,
            MapMenuEntry::Separator => Vec::new(),
        });
        items
            .filter(|item| matches!(item.command, MapMenuCommand::AddBranch(_) | MapMenuCommand::ForkAfter | MapMenuCommand::MakeLoop | MapMenuCommand::RemoveFromCourse))
            .collect()
    }
}
