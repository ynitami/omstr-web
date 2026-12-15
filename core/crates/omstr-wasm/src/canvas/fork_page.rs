use omstr_edit::fork_editing::BranchOwner;
use omstr_edit::fork_tree::{ForkTreeChip, ForkTreeCommand, ForkTreeItem, ForkTreeNode};
use omstr_edit::picking::{CourseDisplay, Selection};
use omstr_model::forking::{BranchID, ForkID};
use wasm_bindgen::prelude::*;

use super::editor::{outcome_view, to_json};
use super::views::{
    ForkAddChoiceView, ForkTreeBranchView, ForkTreeChipView, ForkTreeItemView, ForkTreeNodeView, ForksPageView, TreeControlMenuItemView, VariationRowView,
};
use super::CanvasSession;

#[derive(Default)]
struct TreeEntries {
    commands: Vec<ForkTreeCommand>,
    chips: Vec<ForkTreeChip>,
}

pub fn grouped_metres(metres: f64) -> String {
    let digits = format!("{}", metres.round().abs() as i64);
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{}{grouped} m", if metres.round() < 0.0 { "-" } else { "" })
}

impl CanvasSession {
    fn item_view(entries: &mut TreeEntries, item: &ForkTreeItem) -> ForkTreeItemView {
        entries.commands.push(item.command.clone());
        ForkTreeItemView { index: entries.commands.len() - 1, title: item.title.clone(), enabled: item.is_enabled, destructive: item.is_destructive }
    }

    fn tree_views(&self, nodes: &[ForkTreeNode], entries: &mut TreeEntries) -> Vec<ForkTreeNodeView> {
        let focused = self.state.focused_fork();
        nodes
            .iter()
            .map(|node| match node {
                ForkTreeNode::Controls(chips) => ForkTreeNodeView::Controls {
                    chips: chips
                        .iter()
                        .map(|chip| {
                            entries.chips.push(chip.clone());
                            ForkTreeChipView { index: entries.chips.len() - 1, id: chip.id.raw_value().to_owned(), code: chip.code.clone() }
                        })
                        .collect(),
                },
                ForkTreeNode::Box(found) => {
                    let add_branch = (!found.repeated).then(|| Self::item_view(entries, &found.add_branch()));
                    let menu = found.menu.iter().map(|item| Self::item_view(entries, item)).collect();
                    let branches = found
                        .branches
                        .iter()
                        .map(|branch| {
                            let menu = branch.menu.iter().map(|item| Self::item_view(entries, item)).collect();
                            ForkTreeBranchView {
                                id: branch.id.raw_value().to_owned(),
                                letter: branch.letter.clone(),
                                title: branch.title(),
                                shown: self.state.is_shown_branch(&branch.id),
                                placement: self.state.is_placement(&branch.id),
                                nodes: self.tree_views(&branch.nodes, entries),
                                length: branch.length.as_ref().map(|length| grouped_metres(length.metres)),
                                menu,
                            }
                        })
                        .collect();
                    ForkTreeNodeView::Box {
                        title: found.title.clone(),
                        repeated: found.repeated,
                        focused: matches!((&found.owner, focused), (BranchOwner::Fork(owner), Some(id)) if owner == id),
                        add_branch,
                        menu,
                        branches,
                    }
                }
            })
            .collect()
    }

    fn tree_entries(&self) -> TreeEntries {
        let mut entries = TreeEntries::default();
        self.tree_views(&self.state.fork_tree(), &mut entries);
        entries
    }

    fn tree_chip(&self, index: u32) -> Result<ForkTreeChip, JsError> {
        self.tree_entries().chips.into_iter().nth(index as usize).ok_or_else(|| JsError::new(&format!("木のコントロールの {index} 番は無い")))
    }

    pub(crate) fn forks_page_view(&self) -> Option<ForksPageView> {
        let state = &self.state;
        state.course()?;
        let mut entries = TreeEntries::default();
        let tree = self.tree_views(&state.fork_tree(), &mut entries);
        let refusal = state.fork_refusal_of_current_course();
        let enabled = refusal.is_none();
        let overview = state.course_display() == CourseDisplay::Overview;
        let shown_name = state.shown_variation_name();
        Some(ForksPageView {
            tree,
            branch_length_notices: self.branch_length_notices(),
            insertion_title: state.insertion_target_title(),
            inserting_at_end: state.is_inserting_at_end(),
            add_help: refusal.map_or("分岐を入れる", |found| found.reason()).to_string(),
            add_choices: vec![ForkAddChoiceView { id: None, title: "最後に分岐を入れる".to_string(), enabled }],
            other_forks: state.other_forks().into_iter().map(|fork| ForkAddChoiceView { id: Some(fork.id.raw_value().to_owned()), title: fork.title, enabled }).collect(),
            representative_title: state.representative_code().map_or("代表".to_string(), |code| format!("代表（{code}）")),
            overview,
            variations: state
                .variation_rows()
                .into_iter()
                .enumerate()
                .map(|(index, row)| VariationRowView {
                    index,
                    shown: !overview && shown_name.as_deref() == Some(row.name.as_str()),
                    length: format!("{:.1} km", row.length.metres / 1000.0),
                    name: row.name,
                })
                .collect(),
        })
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn run_tree_item(&mut self, index: u32) -> Result<(), JsError> {
        let command = self.tree_entries().commands.into_iter().nth(index as usize).ok_or_else(|| JsError::new(&format!("木の操作の {index} 番は無い")))?;
        self.state.run_fork_tree_command(command);
        self.after_change();
        Ok(())
    }

    pub fn open_tree_chip(&mut self, index: u32) -> Result<(), JsError> {
        let chip = self.tree_chip(index)?;
        self.state.open_from_tree(&chip);
        self.after_change();
        Ok(())
    }

    pub fn tree_chip_menu(&self, index: u32) -> Result<String, JsError> {
        let chip = self.tree_chip(index)?;
        let items: Vec<TreeControlMenuItemView> = self
            .state
            .tree_control_menu(&chip)
            .into_iter()
            .enumerate()
            .map(|(index, item)| TreeControlMenuItemView { index, title: item.title, enabled: item.is_enabled, destructive: item.is_destructive, help: item.help })
            .collect();
        Ok(to_json(&items))
    }

    pub fn run_tree_chip_menu(&mut self, chip: u32, item: u32) -> Result<String, JsError> {
        let chip = self.tree_chip(chip)?;
        let command = self.state.tree_control_menu(&chip).into_iter().nth(item as usize).ok_or_else(|| JsError::new(&format!("木のメニューの {item} 番は無い")))?.command;
        let outcome = self.state.run_menu(command, &Selection::Control(chip.id.clone()));
        self.after_change();
        Ok(to_json(&outcome_view(&outcome)))
    }

    pub fn place_into_branch(&mut self, branch: &str) {
        self.state.place_into(&BranchID::new(branch));
        self.after_change();
    }

    pub fn place_into_course(&mut self) {
        self.state.place_into_course();
        self.after_change();
    }

    pub fn append_fork(&mut self) {
        self.state.append_fork();
        self.after_change();
    }

    pub fn insert_other_fork(&mut self, fork: &str) {
        self.state.insert_existing_fork_at_placement(&ForkID::new(fork));
        self.after_change();
    }

    pub fn show_variation_row(&mut self, index: Option<u32>) -> Result<(), JsError> {
        let variation = match index {
            Some(index) => Some(self.state.variation_rows().into_iter().nth(index as usize).ok_or_else(|| JsError::new(&format!("バリエーションの {index} 番は無い")))?.variation),
            None => None,
        };
        self.state.show_variation(variation);
        self.after_change();
        Ok(())
    }

    pub fn set_course_display(&mut self, overview: bool) {
        self.state.set_course_display(if overview { CourseDisplay::Overview } else { CourseDisplay::Variation });
        self.after_change();
    }
}
