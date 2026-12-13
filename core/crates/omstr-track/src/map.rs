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

pub const CONTOUR_ISOMS: [i64; 1] = [101];
pub const INDEX_CONTOUR_ISOMS: [i64; 1] = [102];
pub const FORM_LINE_ISOMS: [i64; 1] = [103];
pub const SLOPE_LINE_ISOMS: [i64; 1] = [104];
pub const HEIGHT_TEXT_ISOMS: [i64; 1] = [105];
pub const KNOLL_ISOMS: [i64; 2] = [111, 112];
pub const HOLLOW_ISOMS: [i64; 3] = [113, 114, 303];
pub const WATER_ISOMS: [i64; 2] = [301, 302];
pub const CONTROL_ISOMS: [i64; 1] = [703];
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Relief {
    Knoll,
    Hollow,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReliefContour {
    pub relief: Relief,
    pub line: MapLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotHeight {
    pub at: MapPoint,
    pub height_m: f64,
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
    #[serde(default)]
    pub index_contours: Vec<MapLine>,
    #[serde(default)]
    pub relief_contours: Vec<ReliefContour>,
    #[serde(default)]
    pub form_lines: Vec<MapLine>,
    #[serde(default)]
    pub slope_lines: Vec<MapLine>,
    #[serde(default)]
    pub knolls: Vec<MapPoint>,
    #[serde(default)]
    pub hollows: Vec<MapPoint>,
    #[serde(default)]
    pub water: Vec<MapRings>,
    #[serde(default)]
    pub spot_heights: Vec<SpotHeight>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<MapPoint>,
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
            index_contours: Vec::new(),
            relief_contours: Vec::new(),
            form_lines: Vec::new(),
            slope_lines: Vec::new(),
            knolls: Vec::new(),
            hollows: Vec::new(),
            water: Vec::new(),
            spot_heights: Vec::new(),
            controls: Vec::new(),
        }
    }

    pub fn check(&self) -> Result<(), UnusableContourInterval> {
        check_contour_interval(self.contour_interval_m)
    }

    pub fn isom_numbers() -> impl Iterator<Item = i64> {
        CONTOUR_ISOMS
            .into_iter()
            .chain(INDEX_CONTOUR_ISOMS)
            .chain(FORM_LINE_ISOMS)
            .chain(SLOPE_LINE_ISOMS)
            .chain(VEGETATION_ISOMS)
            .chain(PATH_ISOMS)
            .chain(BARRIER_ISOMS)
            .chain(IMPASSABLE_ISOMS)
            .chain(WATER_ISOMS)
    }

    pub fn point_isoms() -> impl Iterator<Item = i64> {
        KNOLL_ISOMS.into_iter().chain(HOLLOW_ISOMS).chain(CONTROL_ISOMS)
    }

    pub fn add_line(&mut self, isom: i64, line: MapLine) {
        if CONTOUR_ISOMS.contains(&isom) {
            self.contours.push(line);
        } else if INDEX_CONTOUR_ISOMS.contains(&isom) {
            self.index_contours.push(line);
        } else if FORM_LINE_ISOMS.contains(&isom) {
            self.form_lines.push(line);
        } else if SLOPE_LINE_ISOMS.contains(&isom) {
            self.slope_lines.push(line);
        } else if PATH_ISOMS.contains(&isom) {
            self.paths.push(line);
        } else if BARRIER_ISOMS.contains(&isom) {
            self.barriers.push(line);
        }
    }

    pub fn add_area(&mut self, isom: i64, rings: MapRings) {
        if WATER_ISOMS.contains(&isom) {
            self.water.push(rings.clone());
        }
        if IMPASSABLE_ISOMS.contains(&isom) {
            self.impassable.push(rings);
        } else if let Some(class) = Vegetation::from_isom(isom) {
            self.vegetation.push(VegetationArea { class, rings });
        }
    }

    pub fn add_point(&mut self, isom: i64, at: MapPoint) {
        if KNOLL_ISOMS.contains(&isom) {
            self.knolls.push(at);
        } else if HOLLOW_ISOMS.contains(&isom) {
            self.hollows.push(at);
        } else if CONTROL_ISOMS.contains(&isom) {
            self.controls.push(at);
        }
    }

    pub fn add_text(&mut self, isom: i64, at: MapPoint, text: &str) {
        let height_m = text.trim().replace(',', ".").parse::<f64>();
        if let (true, Ok(height_m)) = (HEIGHT_TEXT_ISOMS.contains(&isom), height_m) {
            if height_m.is_finite() {
                self.spot_heights.push(SpotHeight { at, height_m });
            }
        }
    }

    pub fn all_contours(&self) -> impl Iterator<Item = &MapLine> {
        self.contours.iter().chain(&self.index_contours).chain(self.relief_contours.iter().map(|contour| &contour.line))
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

    #[test]
    fn each_kind_of_height_line_and_mark_has_its_own_place() {
        let mut features = MapFeatures::new(5.0);
        let line = vec![MapPoint::new(0.0, 0.0), MapPoint::new(1.0, 0.0)];
        for isom in [101, 102, 103, 104] {
            features.add_line(isom, line.clone());
        }
        let ring = vec![MapPoint::new(0.0, 0.0), MapPoint::new(1.0, 0.0), MapPoint::new(1.0, 1.0)];
        features.add_area(301, vec![ring.clone()]);
        features.add_area(302, vec![ring]);
        for isom in [111, 113, 114, 303, 115] {
            features.add_point(isom, MapPoint::new(0.5, 0.5));
        }
        features.add_text(105, MapPoint::new(0.0, 0.0), " 125,5 ");
        features.add_text(105, MapPoint::new(0.0, 0.0), "N");
        features.add_text(999, MapPoint::new(0.0, 0.0), "80");
        assert_eq!((features.contours.len(), features.index_contours.len(), features.form_lines.len(), features.slope_lines.len()), (1, 1, 1, 1));
        assert_eq!((features.water.len(), features.impassable.len()), (2, 1));
        assert_eq!((features.knolls.len(), features.hollows.len()), (1, 3));
        assert_eq!(features.spot_heights, [SpotHeight { at: MapPoint::new(0.0, 0.0), height_m: 125.5 }]);
        assert_eq!(features.all_contours().count(), 2);
    }

    #[test]
    fn printed_control_circles_are_kept_and_written_only_when_present() {
        let mut features = MapFeatures::new(5.0);
        let without = serde_json::to_string(&features).unwrap();
        assert!(!without.contains("controls"), "{without}");
        features.add_point(703, MapPoint::new(12.0, -4.0));
        assert_eq!(features.controls, [MapPoint::new(12.0, -4.0)]);
        assert!(MapFeatures::point_isoms().any(|isom| isom == 703));
        let back: MapFeatures = serde_json::from_str(&serde_json::to_string(&features).unwrap()).unwrap();
        assert_eq!(back, features);
        let old: MapFeatures = serde_json::from_str(&without).unwrap();
        assert!(old.controls.is_empty());
    }
}
