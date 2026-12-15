use omstr_edit::document_state::underlays::NewUnderlay;
use omstr_edit::map_press::PageMessage;
use omstr_model::event::{PurpleBlend, UnderlayID, UnderlayKind};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_underlay::{FileChange, UnderlayFileState, UnderlayLoadError, UnderlayStatus};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use omstr_symbolize::text_run::{map_text, missing_characters, needs_japanese_font, TextSetting};

use super::editor::to_json;
use super::views::{PurpleBlendName, RegistrationBandView, RegistrationPairView, UnderlayKindName, UnderlayRowView, UnderlayStatusView};
use super::CanvasSession;

fn rect_of(values: &[f64]) -> Result<MapRect, JsError> {
    let [min_x, min_y, max_x, max_y] = <[f64; 4]>::try_from(values).map_err(|_| JsError::new("範囲は 4 つの数"))?;
    Ok(MapRect { min_x, min_y, max_x, max_y })
}

fn kind_named(name: &str) -> Result<UnderlayKind, JsError> {
    match name {
        "ocad" => Ok(UnderlayKind::Ocad),
        "pdf" => Ok(UnderlayKind::Pdf),
        "image" => Ok(UnderlayKind::Image),
        other => Err(JsError::new(&format!("下絵の種類 {other} は無い"))),
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

impl CanvasSession {
    pub(crate) fn refresh_loaded_underlays(&mut self) {
        let event = self.state.event();
        let gone: Vec<UnderlayID> = self.underlays.iter().filter(|loaded| event.underlay(&loaded.id).is_none()).map(|loaded| loaded.id.clone()).collect();
        let stale: Vec<String> = self
            .underlays
            .iter()
            .filter_map(|loaded| {
                let underlay = event.underlay(&loaded.id)?;
                let moved = self.placements.get(&loaded.id) != Some(&underlay.to_reference);
                (moved || underlay.purple_blend != loaded.purple_blend || underlay.lower_purple_position != loaded.lower_purple_position).then(|| loaded.id.raw_value().to_string())
            })
            .collect();
        for id in gone {
            self.underlays.retain(|loaded| loaded.id != id);
            self.files.remove(&id);
            self.native_bounds.remove(&id);
            self.placements.remove(&id);
        }
        for id in stale {
            let _ = self.load(&id);
        }
    }

    fn underlay_status(&self, id: &UnderlayID) -> Option<UnderlayStatus> {
        let underlay = self.state.event().underlay(id)?;
        Some(UnderlayStatus::after_load(underlay, self.underlay_files.get(id)?).status)
    }

    pub(crate) fn underlay_rows(&self) -> Vec<UnderlayRowView> {
        let event = self.state.event();
        let registering = self.state.registration().map(|session| session.underlay.clone());
        event
            .underlays
            .iter()
            .map(|underlay| {
                let status = match self.underlay_status(&underlay.id) {
                    Some(UnderlayStatus::Loaded) => UnderlayStatusView::Loaded,
                    Some(UnderlayStatus::Missing(path)) => UnderlayStatusView::Missing { text: format!("見つかりません: {path}") },
                    Some(UnderlayStatus::Unreadable(reason)) => UnderlayStatusView::Unreadable { text: format!("読めません: {reason}") },
                    Some(UnderlayStatus::ChangedExtent) => UnderlayStatusView::ChangedExtent { text: "ファイルが変わり、範囲か原点が前と違います。".to_string() },
                    None => UnderlayStatusView::Loading,
                };
                UnderlayRowView {
                    id: underlay.id.raw_value().to_owned(),
                    name: file_name(&underlay.relative_path).to_string(),
                    kind: match underlay.kind {
                        UnderlayKind::Ocad => UnderlayKindName::Ocad,
                        UnderlayKind::Pdf => UnderlayKindName::Pdf,
                        UnderlayKind::Image => UnderlayKindName::Image,
                    },
                    reference: event.reference_underlay_id.as_ref() == Some(&underlay.id),
                    status,
                    dim_percent: underlay.display.dim_percent,
                    grayscale: underlay.display.grayscale,
                    purple_blend: match underlay.purple_blend {
                        PurpleBlend::Multiply => PurpleBlendName::Multiply,
                        PurpleBlend::Insert => PurpleBlendName::Insert,
                    },
                    lower_purple_position: underlay.lower_purple_position.unwrap_or(0),
                    colors: self.files.get(&underlay.id).map(|file| file.colors.iter().map(|color| color.name.clone()).collect()).unwrap_or_default(),
                    registering: registering.as_ref() == Some(&underlay.id),
                }
            })
            .collect()
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn add_underlay(&mut self, request: &str) -> Result<(), JsError> {
        let value: Value = serde_json::from_str(request).map_err(|error| JsError::new(&error.to_string()))?;
        let text = |key: &str| value[key].as_str().map(str::to_string).ok_or_else(|| JsError::new(&format!("下絵の {key} が無い")));
        let bounds: Vec<f64> = value["nativeBounds"].as_array().map(|items| items.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
        let new = NewUnderlay {
            id: UnderlayID::new(text("id")?),
            kind: kind_named(&text("kind")?)?,
            relative_path: text("relativePath")?,
            pixels_per_millimetre: value["pixelsPerMillimetre"].as_f64(),
            native_bounds: rect_of(&bounds)?,
            content_hash: value["contentHash"].as_str().map(str::to_string),
            lower_purple_position: value["lowerPurplePosition"].as_i64(),
            map_scale: value["mapScale"].as_f64().map(|scale| scale.round() as i64),
            grid_reference: match &value["gridReference"] {
                Value::Null => None,
                found => Some(serde_json::from_value(found.clone()).map_err(|error| JsError::new(&format!("下絵の gridReference を読めない: {error}")))?),
            },
        };
        let centre = match value["centre"].as_array().map(Vec::as_slice) {
            Some([x, y]) => Some(MapPoint::new(x.as_f64().unwrap_or_default(), y.as_f64().unwrap_or_default())),
            _ => None,
        };
        self.state.add_underlay(new, centre);
        self.after_change();
        Ok(())
    }

    pub fn underlay_file_read(&mut self, id: &str, native_bounds: Vec<f64>, hash: &str) -> Result<(), JsError> {
        let underlay = self.underlay_id(id)?;
        let file = UnderlayFileState::Read { native_bounds: rect_of(&native_bounds)?, hash: hash.to_string() };
        let change = self.state.event().underlay(&underlay).and_then(|stored| UnderlayStatus::file_change(stored, &file));
        self.underlay_files.insert(underlay.clone(), file);
        if let Some(change) = change {
            if change == FileChange::Reloaded {
                self.state.remember_reloaded_file(&underlay, hash);
            }
            self.state.show_message(PageMessage::Info(change.notice().to_string()));
            self.after_change();
        }
        Ok(())
    }

    pub fn underlay_needs_reload(&self, id: &str, hash: &str) -> bool {
        match self.underlay_files.get(&UnderlayID::new(id)) {
            Some(UnderlayFileState::Read { hash: loaded, .. }) => UnderlayStatus::needs_reload(loaded, Some(hash)),
            _ => true,
        }
    }

    pub fn underlay_file_missing(&mut self, id: &str) -> Result<(), JsError> {
        let underlay = self.underlay_id(id)?;
        self.underlay_files.insert(underlay, UnderlayFileState::Missing);
        Ok(())
    }

    pub fn underlay_file_unreadable(&mut self, id: &str, reason: &str) -> Result<(), JsError> {
        let underlay = self.underlay_id(id)?;
        self.underlay_files.insert(underlay, UnderlayFileState::Failed(UnderlayLoadError::Unreadable(reason.to_string())));
        Ok(())
    }

    pub fn remove_underlay(&mut self, id: &str) -> Result<(), JsError> {
        let underlay = self.underlay_id(id)?;
        self.remove_underlay_adopting_scale(&underlay);
        self.after_change();
        Ok(())
    }

    pub fn relink_underlay(&mut self, id: &str, relative_path: &str) -> Result<(), JsError> {
        let underlay = self.underlay_id(id)?;
        self.state.relink_underlay(&underlay, relative_path);
        self.after_change();
        Ok(())
    }

    pub fn accept_changed_extent(&mut self, id: &str) -> Result<(), JsError> {
        let underlay = self.underlay_id(id)?;
        let Some(UnderlayFileState::Read { native_bounds, hash }) = self.underlay_files.get(&underlay).cloned() else { return Ok(()) };
        self.state.accept_changed_extent(&underlay, native_bounds, &hash);
        self.after_change();
        Ok(())
    }

    pub fn start_registration(&mut self, id: &str) -> Result<(), JsError> {
        let underlay = self.underlay_id(id)?;
        self.state.start_registration_of(&underlay);
        Ok(())
    }

    pub fn undo_registration_pair(&mut self) {
        self.state.undo_registration_pair();
    }

    pub fn cancel_registration(&mut self) {
        self.state.cancel_registration();
    }

    pub fn apply_registration(&mut self) {
        let Some(id) = self.state.registration().map(|session| session.underlay.clone()) else { return };
        let loaded = match self.underlay_files.get(&id) {
            Some(UnderlayFileState::Read { native_bounds, hash }) => Some((*native_bounds, hash.clone())),
            _ => None,
        };
        self.state.apply_registration(loaded);
        self.after_change();
    }

    pub fn registration_band(&self) -> String {
        let Some(session) = self.state.registration() else { return Value::Null.to_string() };
        let name = self.state.event().underlay(&session.underlay).map(|underlay| file_name(&underlay.relative_path).to_string()).unwrap_or_default();
        let mut parts = vec![name, format!("対応点 {} 組", session.pairs.len())];
        if let Some(fit) = self.state.registration_fit() {
            parts.push(format!("残差 RMS {:.2} mm・倍率 {:.4}・回転 {:.2}°", fit.root_mean_square(), fit.scale(), fit.rotation_degrees()));
        }
        let next = if session.pending_underlay_point.is_none() { "次: 下絵の点を押し、基準の地図の同じ点を押す" } else { "次: 基準の地図の同じ点を押す" };
        to_json(&RegistrationBandView {
            text: format!("{}　{}", parts.join("・"), next),
            can_apply: session.pairs.len() >= omstr_symbolize::omstr_path::registration::MINIMUM_POINTS,
            pairs: session.pairs.iter().map(|pair| RegistrationPairView { underlay: [pair.underlay.x, pair.underlay.y], reference: [pair.reference.x, pair.reference.y] }).collect(),
            pending: session.pending_underlay_point.map(|point| [point.x, point.y]),
        })
    }

    pub fn underlay_text(&self) -> String {
        let setting = TextSetting::bundled(&self.fonts);
        let mut glyphs = 0;
        let mut missing = 0;
        let mut needs_japanese = false;
        for file in self.files.values() {
            let text = map_text(file, &setting);
            glyphs += text
                .objects
                .iter()
                .flat_map(|object| &object.runs)
                .map(|run| run.lines.iter().flat_map(|line| line.chars()).filter(|character| !character.is_whitespace() && self.fonts.glyph_for(*character, run.font.face).is_some()).count())
                .sum::<usize>();
            missing += missing_characters(file, &setting);
            needs_japanese |= needs_japanese_font(file);
        }
        json!({ "glyphs": glyphs, "missing": missing, "needsJapanese": needs_japanese, "japaneseFonts": self.fonts.has_japanese() }).to_string()
    }
}
