use omstr_model::geodesy::DecimalCoordinateParser;
use omstr_model::georeferencing::{GeoreferenceMode, GeoreferencePoint, GeoreferencePointID};
use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::event_editing::new_id;
use crate::map_press::PageMessage;
use crate::tool::Tool;

pub const COORDINATE_REFUSAL: &str = "緯度と経度を「35.6812, 139.7671」の形で入れてください";
pub const NO_PENDING_POINT: &str = "先に地図の上で、緯度経度が分かる点をクリックしてください";

#[derive(Clone, Debug, PartialEq)]
pub struct GeoreferenceRow {
    pub id: GeoreferencePointID,
    pub map: MapPoint,
    pub latitude: f64,
    pub longitude: f64,
    pub residual_metres: Option<f64>,
}

impl DocumentState {
    pub fn set_georeference_mode(&mut self, mode: GeoreferenceMode) {
        let name = match mode {
            GeoreferenceMode::Manual => "手動の位置合わせを使う",
            GeoreferenceMode::Automatic => "自動の位置合わせを使う",
        };
        self.perform(name, |event, _| {
            event.georeferencing.mode = mode;
            Ok(())
        });
    }

    pub fn start_georeference_point(&mut self) {
        self.set_tool(Tool::GeoreferencePoint);
    }

    pub fn add_pending_georeference_point(&mut self, text: &str) -> Result<GeoreferencePointID, &'static str> {
        let refused = |state: &mut DocumentState, reason: &'static str| {
            state.show_message(PageMessage::Failure(reason.to_string()));
            Err(reason)
        };
        let Some(map) = self.pending_georeference_point else { return refused(self, NO_PENDING_POINT) };
        let Some(coordinate) = DecimalCoordinateParser::parse(text) else { return refused(self, COORDINATE_REFUSAL) };
        let id: GeoreferencePointID = new_id(&mut self.random_bytes);
        let point = GeoreferencePoint { id: id.clone(), map, latitude: coordinate.latitude, longitude: coordinate.longitude };
        self.perform("位置合わせの点を足す", move |event, _| {
            event.georeferencing.manual_points.push(point);
            Ok(())
        });
        self.pending_georeference_point = None;
        Ok(id)
    }

    pub fn remove_georeference_point(&mut self, id: &GeoreferencePointID) {
        self.perform("位置合わせの点を消す", |event, _| {
            event.georeferencing.manual_points.retain(|point| &point.id != id);
            Ok(())
        });
    }

    pub fn georeference_rows(&self) -> Vec<GeoreferenceRow> {
        let points = &self.event.georeferencing.manual_points;
        let residuals = if points.len() >= 3 { self.event.manual_georeference().ok().map(|fit| fit.residuals_metres) } else { None };
        points
            .iter()
            .enumerate()
            .map(|(index, point)| GeoreferenceRow {
                id: point.id.clone(),
                map: point.map,
                latitude: point.latitude,
                longitude: point.longitude,
                residual_metres: residuals.as_ref().and_then(|residuals| residuals.get(index).copied()),
            })
            .collect()
    }

    pub fn georeference_status(&self) -> String {
        let event = &self.event;
        match event.georeferencing.mode {
            GeoreferenceMode::Automatic => match event.automatic_georeferencer() {
                Ok(_) => {
                    let epsg = event.underlays.iter().find_map(|underlay| underlay.grid_reference.as_ref().and_then(|reference| reference.epsg));
                    format!("下絵の実座標から計算します（{}）", epsg.map_or_else(|| "座標系あり".to_string(), |epsg| format!("EPSG:{epsg}")))
                }
                Err(problem) => problem.explanation(),
            },
            GeoreferenceMode::Manual => match event.manual_georeference() {
                Ok(fit) => {
                    let points = event.georeferencing.manual_points.len();
                    if points >= 3 {
                        format!("{points} 点で合わせています。残差 RMS {:.1} m", fit.root_mean_square_metres())
                    } else {
                        format!("{points} 点で合わせています。3 点以上で残差を出します")
                    }
                }
                Err(problem) => problem.explanation(),
            },
        }
    }
}
