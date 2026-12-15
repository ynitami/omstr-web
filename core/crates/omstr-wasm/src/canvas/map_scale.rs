use omstr_edit::document_state::map_scale::{MapScaleText, PaperMapChoice, PaperMapText};
use omstr_model::event::UnderlayID;
use wasm_bindgen::prelude::*;

use super::editor::to_json;
use super::views::{MapScaleDisagreementView, MapScaleView, PaperMapChoiceView, PaperMapQuestionView};
use super::CanvasSession;

impl CanvasSession {
    fn own_map_scale(&self, id: &UnderlayID) -> Option<i64> {
        self.files.get(id)?.map_scale().filter(|scale| scale.is_finite()).map(|scale| scale.round() as i64)
    }

    fn reference_map_scale(&self) -> Option<i64> {
        self.own_map_scale(self.state.event().reference_underlay_id.as_ref()?)
    }

    pub(crate) fn map_scale_view(&self) -> MapScaleView {
        let map_scale = self.state.event().map_scale;
        MapScaleView {
            scale: map_scale,
            disagreement: self.state.disagreeing_reference_map_scale(self.reference_map_scale()).map(|scale| MapScaleDisagreementView {
                text: MapScaleText::disagreement(scale, map_scale),
                adopt: format!("1:{scale} に合わせる"),
            }),
        }
    }

    pub(crate) fn announce_map_scale_once(&mut self, loaded: &UnderlayID) {
        if self.map_scale_announced || self.state.event().reference_underlay_id.as_ref() != Some(loaded) {
            return;
        }
        self.map_scale_announced = true;
        let reference = self.reference_map_scale();
        self.state.announce_map_scale_disagreement(reference);
    }

    pub(crate) fn remove_underlay_adopting_scale(&mut self, id: &UnderlayID) {
        let scales: Vec<(UnderlayID, i64)> = self.files.keys().filter_map(|key| self.own_map_scale(key).map(|scale| (key.clone(), scale))).collect();
        self.state.remove_underlay(id, |promoted| scales.iter().find(|(key, _)| key == promoted).map(|(_, scale)| *scale));
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn set_map_scale(&mut self, text: &str) {
        if let Ok(scale) = text.trim().parse::<i64>() {
            self.state.set_map_scale(scale);
            self.after_change();
        }
    }

    pub fn adopt_reference_map_scale(&mut self) {
        let reference = self.reference_map_scale();
        self.state.adopt_reference_map_scale(reference);
        self.after_change();
    }

    pub fn needs_paper_map_scale(&self, kind: &str) -> bool {
        self.state.event().reference_underlay_id.is_none() && matches!(kind, "pdf" | "image")
    }

    pub fn paper_map_question(&self, kind: &str, file_name: &str, pixels_per_millimetre: Option<f64>) -> String {
        let is_image = kind == "image";
        to_json(&PaperMapQuestionView {
            title: PaperMapText::title(file_name),
            explanation: PaperMapText::explanation(is_image),
            refusal: PaperMapText::refusal(is_image),
            scale: self.state.event().map_scale.to_string(),
            dots_per_inch: is_image.then(|| PaperMapText::dots_per_inch(pixels_per_millimetre)),
        })
    }

    pub fn paper_map_choice(&self, kind: &str, scale: &str, dpi: &str) -> String {
        to_json(&PaperMapChoice::parse(kind == "image", scale, dpi).map(|choice| PaperMapChoiceView { map_scale: choice.map_scale, pixels_per_millimetre: choice.pixels_per_millimetre() }))
    }
}
