use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::insertion_anchor::location_of_anchor;
use crate::map_press::{Gesture, MapCard, PendingPress};
use crate::picking::Selection;
use crate::selection_group::{DuplicateDraft, SelectionGroup};

impl DocumentState {
    pub fn selected_members(&self) -> SelectionGroup {
        if self.group.is_group() {
            self.group.clone()
        } else {
            SelectionGroup::new(self.selection.iter().cloned().collect())
        }
    }

    pub fn highlighted(&self) -> Vec<Selection> {
        if self.group.is_group() {
            self.group.members().to_vec()
        } else {
            self.selection.iter().cloned().collect()
        }
    }

    pub fn toggle_in_selection(&mut self, picked: Selection) {
        let members = self.selected_members().toggling(&picked);
        self.show_group(members);
    }

    pub fn add_to_selection(&mut self, found: &[Selection]) {
        if found.is_empty() {
            return;
        }
        let members = self.selected_members().adding(found);
        self.show_group(members);
    }

    pub fn show_group(&mut self, members: SelectionGroup) {
        if let Some(single) = members.single().cloned() {
            return self.open_card_on(single);
        }
        if !members.is_group() {
            return self.close_card();
        }
        self.selected_custom_object = None;
        self.description_field = None;
        self.set_selection(None);
        self.group = members;
        self.set_card(Some(MapCard::Group));
    }

    pub fn delete_group(&mut self) {
        let members = self.group.clone();
        let name = format!("{} 個を削除", members.count());
        let edited = self.view().deleting(&members);
        self.perform(&name, |event, _| {
            *event = edited?;
            Ok(())
        });
        self.close_card();
    }

    pub(super) fn start_duplicate(&mut self, pending: &PendingPress) -> Gesture {
        let Some(draft) = pending.picked.as_ref().and_then(|picked| self.duplicate_draft(picked)) else { return Gesture::Pan };
        self.set_card(None);
        self.selected_custom_object = None;
        self.set_selection(None);
        self.group = SelectionGroup::default();
        self.begin_preview();
        self.preview(draft.event.clone());
        Gesture::Duplicate { draft, start: pending.point }
    }

    pub fn duplicate_beside(&mut self, picked: &Selection) {
        let Some(draft) = self.duplicate_draft(picked) else { return };
        let gap = self.view().control_radius() * 3.0;
        let edited = draft.dragged(MapPoint::new(gap, 0.0));
        self.perform("複製", |event, _| {
            *event = edited;
            Ok(())
        });
        self.open_card_on(draft.copy);
    }

    pub fn duplicate_draft(&mut self, picked: &Selection) -> Option<DuplicateDraft> {
        let location = self.course().map(|course| location_of_anchor(&self.event, self.insertion_target.as_ref(), course));
        let event = self.event.clone();
        let view = crate::picking::CourseView::with(&event, self.course_id.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls);
        view.duplicate_draft(picked, location.as_ref(), &mut self.random_bytes).ok().flatten()
    }
}
