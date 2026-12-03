use serde::{Deserialize, Serialize};

use crate::event::{Control, ControlID, Event};
use crate::geodesy::{
    CoordinateSystemCatalog, GeographicCoordinate, GeoreferencePair, GeoreferenceProblem, Georeferencer, ManualGeoreference,
    TransverseMercator,
};
use crate::primitives::{EntityID, MapPoint};

pub enum GeoreferencePointTag {}
pub type GeoreferencePointID = EntityID<GeoreferencePointTag>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GeoreferenceMode {
    #[default]
    Automatic,
    Manual,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeoreferencePoint {
    pub id: GeoreferencePointID,
    pub map: MapPoint,
    pub latitude: f64,
    pub longitude: f64,
}

impl GeoreferencePoint {
    pub fn geographic(&self) -> GeographicCoordinate {
        GeographicCoordinate::new(self.latitude, self.longitude)
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Georeferencing {
    pub mode: GeoreferenceMode,
    pub manual_points: Vec<GeoreferencePoint>,
}

impl Event {
    pub fn automatic_georeferencer(&self) -> Result<Georeferencer, GeoreferenceProblem> {
        let candidates = self
            .reference_underlay()
            .into_iter()
            .chain(self.underlays.iter().filter(|underlay| Some(&underlay.id) != self.reference_underlay_id.as_ref()));
        let (underlay, reference) = candidates
            .filter_map(|underlay| underlay.grid_reference.as_ref().map(|reference| (underlay, reference)))
            .next()
            .ok_or(GeoreferenceProblem::NoGridReference)?;
        let from_underlay = Georeferencer::from_reference(reference, CoordinateSystemCatalog::bundled())?;
        let to_reference = underlay.to_reference.affine_transform();
        let reference_to_underlay = to_reference.inverted().unwrap_or(to_reference);
        Ok(Georeferencer::new(reference_to_underlay.concatenating(&from_underlay.paper_to_grid), from_underlay.projection))
    }

    pub fn manual_georeference(&self) -> Result<ManualGeoreference, GeoreferenceProblem> {
        let pairs: Vec<GeoreferencePair> = self
            .georeferencing
            .manual_points
            .iter()
            .map(|point| GeoreferencePair::new(point.map.point(), point.geographic()))
            .collect();
        ManualGeoreference::fit(&pairs)
    }

    pub fn georeferencer(&self) -> Result<Georeferencer, GeoreferenceProblem> {
        match self.georeferencing.mode {
            GeoreferenceMode::Automatic => self.automatic_georeferencer(),
            GeoreferenceMode::Manual => self.manual_georeference().map(|fit| fit.georeferencer),
        }
    }

    pub fn geographic_position(&self, control: &Control) -> Option<GeographicCoordinate> {
        self.georeferencer().ok().map(|georeferencer| georeferencer.geographic(control.position.point()))
    }

    pub fn compare_automatic_with_manual(&self) -> Result<GeoreferenceComparison, GeoreferenceProblem> {
        let automatic = self.automatic_georeferencer()?;
        let manual = self.manual_georeference()?.georeferencer;
        let differences = self
            .controls
            .iter()
            .map(|control| {
                let a = automatic.geographic(control.position.point());
                let m = manual.geographic(control.position.point());
                let local = TransverseMercator::local(a);
                (control.id.clone(), local.grid(a).distance(&local.grid(m)))
            })
            .collect();
        Ok(GeoreferenceComparison { differences })
    }
}

impl GeoreferenceProblem {
    pub fn explanation(&self) -> String {
        match self {
            GeoreferenceProblem::NoGridReference => {
                "基準の OCAD の下絵に実座標（座標系）がありません。手動の位置合わせで 2 点以上に緯度経度を入れてください".to_string()
            }
            GeoreferenceProblem::UnknownCoordinateSystem { epsg, ocad_grid } => {
                let name = epsg
                    .map(|epsg| format!("EPSG:{epsg}"))
                    .or_else(|| ocad_grid.map(|grid| format!("OCAD のグリッド番号 {grid}")))
                    .unwrap_or_else(|| "不明".to_string());
                format!("下絵の座標系（{name}）は対応表にありません。手動の位置合わせで 2 点以上に緯度経度を入れてください")
            }
            GeoreferenceProblem::UnverifiedLocalOffset => {
                "下絵の座標系に追加のオフセットがあり、その意味を確かめられていません。手動の位置合わせを使ってください".to_string()
            }
            GeoreferenceProblem::TooFewPoints(count) => format!("手動の位置合わせには 2 点以上が要ります（いま {count} 点）"),
            GeoreferenceProblem::DegeneratePoints => "手動の位置合わせの点が重なっていて、位置を決められません".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeoreferenceComparison {
    pub differences: Vec<(ControlID, f64)>,
}

impl GeoreferenceComparison {
    pub fn maximum_metres(&self) -> f64 {
        self.differences.iter().map(|(_, metres)| *metres).fold(None, |max: Option<f64>, value| Some(max.map_or(value, |m| m.max(value)))).unwrap_or(0.0)
    }

    pub fn root_mean_square_metres(&self) -> f64 {
        if self.differences.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.differences.iter().map(|(_, metres)| metres * metres).fold(0.0, |total, value| total + value);
        (sum / self.differences.len() as f64).sqrt()
    }
}
