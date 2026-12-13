use omstr_edit::tool::Tool;
use omstr_model::georeferencing::{GeoreferenceMode, GeoreferencePointID};
use wasm_bindgen::prelude::*;

use super::views::{GeoreferencePageView, GeoreferenceRowView};
use super::CanvasSession;

impl CanvasSession {
    pub(crate) fn georeference_page_view(&self) -> GeoreferencePageView {
        let state = &self.state;
        GeoreferencePageView {
            manual: state.event().georeferencing.mode == GeoreferenceMode::Manual,
            status: state.georeference_status(),
            rows: state
                .georeference_rows()
                .into_iter()
                .map(|row| GeoreferenceRowView {
                    id: row.id.raw_value().to_string(),
                    map: [row.map.x, row.map.y],
                    coordinate: format!("{:.6}, {:.6}", row.latitude, row.longitude),
                    residual: row.residual_metres.map(|metres| format!("残差 {metres:.1} m")),
                })
                .collect(),
            placing: *state.tool() == Tool::GeoreferencePoint,
            pending: state.pending_georeference_point().map(|point| [point.x, point.y]),
        }
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn set_georeference_manual(&mut self, manual: bool) {
        self.state.set_georeference_mode(if manual { GeoreferenceMode::Manual } else { GeoreferenceMode::Automatic });
        self.after_change();
    }

    pub fn start_georeference_point(&mut self) {
        self.state.start_georeference_point();
        self.after_change();
    }

    pub fn add_pending_georeference_point(&mut self, text: &str) -> Option<String> {
        let refusal = self.state.add_pending_georeference_point(text).err().map(str::to_string);
        self.after_change();
        refusal
    }

    pub fn remove_georeference_point(&mut self, id: &str) {
        self.state.remove_georeference_point(&GeoreferencePointID::new(id));
        self.after_change();
    }

    pub fn geographic_position(&self, code: &str) -> Vec<f64> {
        let event = self.state.event();
        event
            .controls
            .iter()
            .find(|control| control.code == code)
            .and_then(|control| event.geographic_position(control))
            .map_or_else(Vec::new, |position| vec![position.latitude, position.longitude])
    }
}
