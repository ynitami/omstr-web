use omstr_model::primitives::MapPoint;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Vegetation {
    Open,
    Forest,
    Slow,
    Walk,
    Fight,
}

impl Vegetation {
    pub const ALL: [Vegetation; 5] = [Vegetation::Open, Vegetation::Forest, Vegetation::Slow, Vegetation::Walk, Vegetation::Fight];

    pub fn from_isom(isom: i64) -> Option<Vegetation> {
        match isom {
            401..=404 => Some(Vegetation::Open),
            406 | 407 => Some(Vegetation::Slow),
            408 | 409 => Some(Vegetation::Walk),
            410 => Some(Vegetation::Fight),
            _ => None,
        }
    }

    pub fn isom(self) -> i64 {
        match self {
            Vegetation::Open => 401,
            Vegetation::Forest => 405,
            Vegetation::Slow => 406,
            Vegetation::Walk => 408,
            Vegetation::Fight => 410,
        }
    }

    pub fn is_rough(self) -> bool {
        matches!(self, Vegetation::Slow | Vegetation::Walk | Vegetation::Fight)
    }

    pub(crate) fn priority(self) -> u8 {
        match self {
            Vegetation::Forest => 0,
            Vegetation::Open => 1,
            Vegetation::Slow => 2,
            Vegetation::Walk => 3,
            Vegetation::Fight => 4,
        }
    }
}

pub const CONTOUR_ISOMS: [i64; 2] = [101, 102];
pub const VEGETATION_ISOMS: [i64; 9] = [401, 402, 403, 404, 406, 407, 408, 409, 410];
pub const PATH_ISOMS: [i64; 7] = [502, 503, 504, 505, 506, 507, 508];
pub const BARRIER_ISOMS: [i64; 1] = [201];
pub const IMPASSABLE_ISOMS: [i64; 3] = [301, 307, 411];

pub type MapLine = Vec<MapPoint>;

pub type MapRings = Vec<Vec<MapPoint>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnusableContourInterval(pub f64);

impl std::fmt::Display for UnusableContourInterval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "等高線の間隔 {} m は使えません（0 より大きい有限の数にします）", self.0)
    }
}

pub fn check_contour_interval(contour_interval_m: f64) -> Result<(), UnusableContourInterval> {
    if contour_interval_m.is_finite() && contour_interval_m > 0.0 {
        Ok(())
    } else {
        Err(UnusableContourInterval(contour_interval_m))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VegetationArea {
    pub class: Vegetation,
    pub rings: MapRings,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapFeatures {
    pub contour_interval_m: f64,
    #[serde(default)]
    pub contours: Vec<MapLine>,
    #[serde(default)]
    pub vegetation: Vec<VegetationArea>,
    #[serde(default)]
    pub paths: Vec<MapLine>,
    #[serde(default)]
    pub barriers: Vec<MapLine>,
    #[serde(default)]
    pub impassable: Vec<MapRings>,
}

impl MapFeatures {
    pub fn new(contour_interval_m: f64) -> MapFeatures {
        MapFeatures {
            contour_interval_m,
            contours: Vec::new(),
            vegetation: Vec::new(),
            paths: Vec::new(),
            barriers: Vec::new(),
            impassable: Vec::new(),
        }
    }

    pub fn check(&self) -> Result<(), UnusableContourInterval> {
        check_contour_interval(self.contour_interval_m)
    }

    pub fn isom_numbers() -> impl Iterator<Item = i64> {
        CONTOUR_ISOMS.into_iter().chain(VEGETATION_ISOMS).chain(PATH_ISOMS).chain(BARRIER_ISOMS).chain(IMPASSABLE_ISOMS)
    }

    pub fn add_line(&mut self, isom: i64, line: MapLine) {
        if CONTOUR_ISOMS.contains(&isom) {
            self.contours.push(line);
        } else if PATH_ISOMS.contains(&isom) {
            self.paths.push(line);
        } else if BARRIER_ISOMS.contains(&isom) {
            self.barriers.push(line);
        }
    }

    pub fn add_area(&mut self, isom: i64, rings: MapRings) {
        if IMPASSABLE_ISOMS.contains(&isom) {
            self.impassable.push(rings);
        } else if let Some(class) = Vegetation::from_isom(isom) {
            self.vegetation.push(VegetationArea { class, rings });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impassable_vegetation_is_an_impassable_area() {
        let mut features = MapFeatures::new(5.0);
        let ring = vec![MapPoint::new(0.0, 0.0), MapPoint::new(1.0, 0.0), MapPoint::new(1.0, 1.0)];
        features.add_area(411, vec![ring.clone()]);
        features.add_area(410, vec![ring]);
        assert_eq!(features.impassable.len(), 1);
        assert_eq!(features.vegetation.iter().map(|area| area.class).collect::<Vec<_>>(), [Vegetation::Fight]);
        assert!(MapFeatures::isom_numbers().any(|isom| isom == 411));
    }
}
