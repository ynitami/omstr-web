use omstr_model::event::{CourseControlID, CourseElement};
use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::control_list::{all_controls_list, control_list, ControlListRow};
use crate::fork_editing::{elements_in, ElementContainer, ElementLocation};
use crate::insertion_anchor::location_of_anchor;
use crate::picking::Selection;
use crate::press_rules::Stage;

impl DocumentState {
    pub fn control_list(&self) -> Vec<ControlListRow> {
        if self.course().is_none() {
            return all_controls_list(&self.event);
        }
        self.view().shown_course.as_ref().map(|shown| control_list(&self.event, shown)).unwrap_or_default()
    }

    pub fn is_control_list_row_selected(&self, row: &ControlListRow) -> bool {
        let selected = match &self.selection {
            Some(Selection::Control(id) | Selection::Number(id)) => Some(id.clone()),
            Some(Selection::PoolControl(id)) => Some(CourseControlID::new(id.raw_value())),
            Some(Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } | Selection::Special(_)) | None => None,
        };
        selected.as_ref() == Some(&row.id)
    }

    pub fn select_control_list_row(&mut self, row: &ControlListRow) {
        let picked = if self.course().is_none() { Selection::PoolControl(row.control_id.clone()) } else { Selection::Control(row.id.clone()) };
        self.open_card_on(picked);
    }

    pub fn insertion_location(&self) -> Option<ElementLocation> {
        self.course().map(|course| location_of_anchor(&self.event, self.insertion_target.as_ref(), course))
    }

    pub fn insertion_anchor_point(&self) -> Option<MapPoint> {
        if self.stage != Stage::Course {
            return None;
        }
        let previous = self.element_before_insertion()?;
        match previous {
            CourseElement::Control(placed) => self.event.control(&placed.control_id).map(|control| control.position),
            CourseElement::Loop(found) => self.event.control(&found.center.control_id).map(|control| control.position),
            CourseElement::Fork(_) => None,
        }
    }

    pub fn inserts_before_first_row(&self) -> bool {
        let (Some(course), Some(location)) = (self.course(), self.insertion_location()) else { return false };
        location == ElementLocation::new(ElementContainer::Course(course.id.clone()), 0)
    }

    pub fn inserts_after_row(&self, row: &ControlListRow) -> bool {
        let Some(CourseElement::Control(placed)) = self.element_before_insertion() else { return false };
        row.id == placed.id || row.id.raw_value().starts_with(&format!("{}#", placed.id.raw_value()))
    }

    fn element_before_insertion(&self) -> Option<&CourseElement> {
        let location = self.insertion_location()?;
        let elements = elements_in(&self.event, &location.container)?;
        if location.index == 0 || location.index > elements.len() {
            return None;
        }
        elements.get(location.index - 1)
    }
}
