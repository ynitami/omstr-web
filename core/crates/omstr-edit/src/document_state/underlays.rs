use omstr_model::event::{Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::{AffineTransform2D, MapPoint, MapRect};

use super::DocumentState;
use crate::event_editing::update_underlay;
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
}

impl DocumentState {
    pub fn add_underlay(&mut self, new: NewUnderlay, centre: Option<MapPoint>) {
        let mut underlay = Underlay::new(new.id.clone(), new.kind, new.relative_path);
        underlay.pixels_per_millimetre = new.pixels_per_millimetre;
        underlay.extent = Some(new.native_bounds);
        underlay.content_hash = new.content_hash;
        underlay.lower_purple_position = new.lower_purple_position;
        let is_reference = self.event.reference_underlay_id.is_none();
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
                if let Some(scale) = new.map_scale {
                    event.map_scale = scale;
                }
            }
            Ok(())
        });
        if !is_reference && self.event.underlay(&id).is_some() {
            self.start_registration(RegistrationSession::new(id));
        }
    }

    pub fn remove_underlay(&mut self, id: &UnderlayID) {
        if self.registration().is_some_and(|session| &session.underlay == id) {
            self.cancel_registration();
        }
        self.perform("下絵を外す", |event, _| {
            event.remove_underlay(id);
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
}
