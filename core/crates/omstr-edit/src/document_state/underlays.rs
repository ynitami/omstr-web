use omstr_model::event::{Correspondence, Underlay, UnderlayID, UnderlayKind};
use omstr_model::geodesy::GridReference;
use omstr_model::primitives::{AffineTransform2D, MapPoint, MapRect};

use super::DocumentState;
use crate::event_editing::{register, update_underlay};
use omstr_path::registration::{similarity, PointCorrespondence, RegistrationFit, MINIMUM_POINTS};
use crate::later_stage::RegistrationSession;

#[derive(Clone, Debug, PartialEq)]
pub struct NewUnderlay {
    pub id: UnderlayID,
    pub kind: UnderlayKind,
    pub relative_path: String,
    pub pixels_per_millimetre: Option<f64>,
    pub native_bounds: MapRect,
    pub content_hash: Option<String>,
    pub lower_purple_position: Option<i64>,
    pub map_scale: Option<i64>,
    pub grid_reference: Option<GridReference>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RemovedReference {
    content_hash: String,
    to_reference: AffineTransform2D,
}

fn scale_through(map_scale: i64, to_reference: &AffineTransform2D) -> i64 {
    let stretch = to_reference.affine_transform().determinant().abs().sqrt();
    Some(map_scale as f64 / stretch).filter(|scale| scale.is_finite() && *scale >= 1.0).map_or(map_scale, |scale| scale.round() as i64)
}

impl DocumentState {
    pub fn add_underlay(&mut self, new: NewUnderlay, centre: Option<MapPoint>) {
        let mut underlay = Underlay::new(new.id.clone(), new.kind, new.relative_path);
        underlay.pixels_per_millimetre = new.pixels_per_millimetre;
        underlay.extent = Some(new.native_bounds);
        underlay.content_hash = new.content_hash;
        underlay.lower_purple_position = new.lower_purple_position;
        underlay.grid_reference = new.grid_reference;
        let is_reference = self.event.reference_underlay_id.is_none();
        let kept_placement = if is_reference { self.placement_of_removed_reference(&underlay) } else { None };
        if let Some(placement) = kept_placement {
            underlay.to_reference = placement;
        }
        let map_scale = new.map_scale.map(|scale| kept_placement.map_or(scale, |placement| scale_through(scale, &placement)));
        if let (false, Some(centre)) = (is_reference, centre) {
            let bounds = new.native_bounds;
            underlay.to_reference = AffineTransform2D { tx: centre.x - (bounds.min_x + bounds.max_x) / 2.0, ty: centre.y - (bounds.min_y + bounds.max_y) / 2.0, ..AffineTransform2D::IDENTITY };
        }
        let id = new.id;
        let added = id.clone();
        self.perform("下絵を置く", move |event, _| {
            event.underlays.push(underlay);
            if is_reference {
                event.reference_underlay_id = Some(added);
                if let Some(scale) = map_scale {
                    event.map_scale = scale;
                }
            }
            Ok(())
        });
        if !is_reference && self.event.underlay(&id).is_some() {
            self.start_registration(RegistrationSession::new(id));
        }
    }

    fn placement_of_removed_reference(&self, added: &Underlay) -> Option<AffineTransform2D> {
        let hash = added.content_hash.as_ref().filter(|_| added.kind == UnderlayKind::Ocad)?;
        self.removed_references.iter().rev().find(|removed| &removed.content_hash == hash).map(|removed| removed.to_reference)
    }

    fn remember_removed_reference(&mut self, id: &UnderlayID) {
        let Some(reference) = self.event.reference_underlay().filter(|reference| &reference.id == id && reference.kind == UnderlayKind::Ocad) else { return };
        let Some(content_hash) = reference.content_hash.clone() else { return };
        let to_reference = reference.to_reference;
        self.removed_references.retain(|removed| removed.content_hash != content_hash);
        self.removed_references.push(RemovedReference { content_hash, to_reference });
    }

    pub fn remove_underlay(&mut self, id: &UnderlayID, own_map_scale: impl Fn(&UnderlayID) -> Option<i64>) {
        self.remember_removed_reference(id);
        if self.registration().is_some_and(|session| &session.underlay == id) {
            self.cancel_registration();
        }
        let promotes_another = self.event.reference_underlay_id.as_ref() == Some(id);
        self.perform("下絵を外す", |event, _| {
            event.remove_underlay(id);
            if let Some(scale) = event.reference_underlay_id.as_ref().filter(|_| promotes_another).and_then(own_map_scale) {
                event.map_scale = scale;
            }
            Ok(())
        });
    }

    pub fn relink_underlay(&mut self, id: &UnderlayID, relative_path: &str) {
        self.perform("下絵の場所を指定し直す", |event, _| {
            update_underlay(event, id, |underlay| {
                underlay.bookmark = None;
                underlay.relative_path = relative_path.to_string();
                Ok(())
            })
        });
    }

    pub fn accept_changed_extent(&mut self, id: &UnderlayID, extent: MapRect, hash: &str) {
        self.perform("下絵の範囲を受け入れる", |event, _| {
            update_underlay(event, id, |underlay| {
                underlay.extent = Some(extent);
                underlay.content_hash = Some(hash.to_string());
                Ok(())
            })
        });
    }

    pub fn remember_reloaded_file(&mut self, id: &UnderlayID, hash: &str) {
        let mut edited = self.event.clone();
        if update_underlay(&mut edited, id, |underlay| {
            underlay.content_hash = Some(hash.to_string());
            Ok(())
        })
        .is_ok()
        {
            self.replace_without_undo(edited);
        }
    }

    pub fn start_registration_of(&mut self, id: &UnderlayID) {
        if self.event.underlay(id).is_some() {
            self.start_registration(RegistrationSession::new(id.clone()));
        }
    }

    pub fn registration_click(&mut self, point: MapPoint) {
        let Some(session) = self.registration.as_mut() else { return };
        let Some(underlay) = self.event.underlay(&session.underlay) else { return };
        match session.pending_underlay_point.take() {
            None => {
                let Some(inverse) = underlay.to_reference.affine_transform().inverted() else { return };
                session.pending_underlay_point = Some(MapPoint::from(inverse.apply(point.point())));
            }
            Some(source) => session.pairs.push(Correspondence { underlay: source, reference: point }),
        }
    }

    pub fn undo_registration_pair(&mut self) {
        if let Some(session) = self.registration.as_mut() {
            session.pending_underlay_point = None;
            session.pairs.pop();
        }
    }

    pub fn registration_fit(&self) -> Option<RegistrationFit> {
        let session = self.registration.as_ref()?;
        similarity(&session.pairs.iter().map(|pair| PointCorrespondence::new(pair.underlay.point(), pair.reference.point())).collect::<Vec<_>>())
    }

    pub fn apply_registration(&mut self, loaded: Option<(MapRect, String)>) {
        let Some(session) = self.registration.clone() else { return };
        if session.pairs.len() < MINIMUM_POINTS {
            return;
        }
        self.perform("下絵の位置を合わせる", move |event, _| {
            register(event, &session.underlay, session.pairs)?;
            if let Some((extent, hash)) = loaded {
                update_underlay(event, &session.underlay, |underlay| {
                    underlay.extent = Some(extent);
                    underlay.content_hash = Some(hash);
                    Ok(())
                })?;
            }
            Ok(())
        });
        self.cancel_registration();
    }
}
