use omstr_model::primitives::MapPoint;
use omstr_path::Path;

use super::DocumentState;
use crate::picking::CourseView;
use crate::press_rules::Stage;

impl DocumentState {
    pub fn lightens_white(&self) -> bool {
        self.lightens_white
    }

    pub fn selected_mask_outline(&self) -> Option<Path> {
        if self.stage != Stage::WhiteAndSpecial {
            return None;
        }
        let id = self.selected_mask_section.as_ref()?;
        let event = self.drag_origin.as_ref().unwrap_or(&self.event);
        let view = CourseView::with(event, self.course_id.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls);
        if view.shows_overview {
            return None;
        }
        let course = view.shown_course?;
        event.mask_layout(&course, None)?.sections.into_iter().find(|section| &section.section.id == id).map(|section| section.visible_area())
    }

    pub fn mask_row_points(&self) -> Vec<MapPoint> {
        if self.stage != Stage::WhiteAndSpecial {
            return Vec::new();
        }
        let (Some(rows), Some(course)) = (self.mask_rows(), self.mask_list_course()) else { return Vec::new() };
        let (Some(first), Some(last)) = (course.top_level_index(&rows.first), course.top_level_index(&rows.last)) else { return Vec::new() };
        if first > last {
            return Vec::new();
        }
        course.elements[first..=last]
            .iter()
            .filter_map(|element| element.control())
            .filter_map(|placed| self.event.control(&placed.control_id))
            .map(|control| control.position)
            .collect()
    }
}
