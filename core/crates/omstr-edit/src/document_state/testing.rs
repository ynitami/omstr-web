use omstr_model::custom_objects::CustomObjectID;
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::DescriptionColumn;

use super::DocumentState;
use crate::later_stage::{TraceDraft, TracedLeg};
use crate::map_press::MapCard;

impl DocumentState {
    pub fn set_pending_points_for_test(&mut self, points: Vec<MapPoint>) {
        self.pending_points = points;
    }

    pub fn set_card_for_test(&mut self, card: Option<MapCard>) {
        self.set_card(card);
    }

    pub fn set_traced_for_test(&mut self, traced: Option<TracedLeg>) {
        self.traced = traced;
    }

    pub fn set_tracing_for_test(&mut self, tracing: Option<TraceDraft>) {
        self.tracing = tracing;
    }

    pub fn set_kept_trace_for_test(&mut self, kept: Option<TraceDraft>) {
        self.kept_trace = kept;
    }

    pub fn set_description_field_for_test(&mut self, field: Option<DescriptionColumn>) {
        self.description_field = field;
    }

    pub fn set_selected_custom_object_for_test(&mut self, object: Option<CustomObjectID>) {
        self.selected_custom_object = object;
    }

    pub fn set_pending_georeference_point_for_test(&mut self, point: Option<MapPoint>) {
        self.pending_georeference_point = point;
    }
}
