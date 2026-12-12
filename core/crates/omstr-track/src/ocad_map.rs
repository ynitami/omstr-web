use std::collections::BTreeSet;

use omstr_model::geodesy::{CoordinateSystemCatalog, Georeferencer, GridReference};
use omstr_model::primitives::{AffineTransform2D, MapPoint};
use omstr_ocad::{
    Cmyk, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadFile, OcadLineSymbol, OcadMapWriter, OcadObject, OcadObjectType,
    OcadParameterString, OcadParameterType, OcadSymbol, OcadSymbolKind,
};
use omstr_model::event::RuleSetReference;
use omstr_rules::{FeatureOrigin, FeatureShape, RuleSet, UnderlayFeatures};

use crate::frame::MapGeoreference;
use crate::map::{check_contour_interval, MapFeatures, Vegetation, BARRIER_ISOMS, CONTOUR_ISOMS, IMPASSABLE_ISOMS, PATH_ISOMS};

const HOLE_FLAG: i32 = 2;

impl MapFeatures {
    pub fn from_ocad(bytes: &[u8], to_reference: &AffineTransform2D, contour_interval_m: f64) -> Result<MapFeatures, String> {
        check_contour_interval(contour_interval_m).map_err(|problem| problem.to_string())?;
        MapFeatures::from_file(&parse(bytes)?, to_reference, contour_interval_m)
    }

    pub fn from_ocad_for_course(bytes: &[u8], course: &MapGeoreference, contour_interval_m: f64) -> Result<MapFeatures, String> {
        check_contour_interval(contour_interval_m).map_err(|problem| problem.to_string())?;
        let file = parse(bytes)?;
        let parameters = file.real_world_scale_parameters().ok_or("地図の OCAD に実座標（縮尺の設定）がありません")?;
        let reference = GridReference {
            origin_easting: parameters.real_world_offset_x,
            origin_northing: parameters.real_world_offset_y,
            rotation_degrees: parameters.angle_degrees,
            map_scale: parameters.map_scale,
            epsg: parameters.epsg,
            ocad_grid: parameters.grid_and_zone,
            local_offset_easting: parameters.local_easting_offset.unwrap_or(0.0),
            local_offset_northing: parameters.local_northing_offset.unwrap_or(0.0),
        };
        let map = Georeferencer::from_reference(&reference, CoordinateSystemCatalog::bundled()).map_err(|problem| problem.explanation())?;
        let course = course.georeferencer();
        if map.projection != course.projection {
            return Err("地図とコースの座標系が違います".to_string());
        }
        let grid_to_course = course.paper_to_grid.inverted().ok_or("コースの座標設定が縮退しています")?;
        let to_course = map.paper_to_grid.concatenating(&grid_to_course);
        MapFeatures::from_file(&file, &to_course.into(), contour_interval_m)
    }

    pub fn obstacle_isoms() -> Result<BTreeSet<i64>, String> {
        let rules = RuleSet::bundled(&RuleSetReference::current()).map_err(|error| error.message())?;
        Ok(rules.impassable_crossing.underlay_symbols.iter().chain(&rules.forbidden_crossing.underlay_symbols).copied().collect())
    }

    fn from_file(file: &OcadFile, to_reference: &AffineTransform2D, contour_interval_m: f64) -> Result<MapFeatures, String> {
        let obstacles = MapFeatures::obstacle_isoms()?;
        let isoms: BTreeSet<i64> = MapFeatures::isom_numbers().chain(obstacles.iter().copied()).collect();
        let mut features = MapFeatures::new(contour_interval_m);
        for feature in UnderlayFeatures::extract(file, &isoms, to_reference) {
            let FeatureOrigin::Underlay { isom, .. } = feature.origin else { continue };
            let points = |line: &omstr_rules::FeaturePolyline| line.points.iter().map(|p| MapPoint::new(p.x, p.y)).collect::<Vec<_>>();
            match (&feature.shape, obstacles.contains(&isom)) {
                (FeatureShape::Line(line), true) => features.barriers.push(points(line)),
                (FeatureShape::Area { rings }, true) => features.impassable.push(rings.iter().map(points).collect()),
                (FeatureShape::Line(line), false) => features.add_line(isom, points(line)),
                (FeatureShape::Area { rings }, false) => features.add_area(isom, rings.iter().map(points).collect()),
            }
        }
        Ok(features)
    }

    pub fn to_ocad(&self, reference: &GridReference) -> Result<Vec<u8>, String> {
        self.to_ocad_with_obstacle_isoms(reference, &[], &[])
    }

    pub fn to_ocad_with_obstacle_isoms(&self, reference: &GridReference, barrier_isoms: &[i64], impassable_isoms: &[i64]) -> Result<Vec<u8>, String> {
        let barrier_isom = |index: usize| barrier_isoms.get(index).copied().unwrap_or(BARRIER_ISOMS[0]);
        let impassable_isom = |index: usize| impassable_isoms.get(index).copied().unwrap_or(IMPASSABLE_ISOMS[0]);
        let mut writer = OcadMapWriter::new();
        writer.colors.push(OcadColor::new(0, "Brown", Cmyk::new(0.0, 56.0, 100.0, 18.0)));
        writer.colors.push(OcadColor::new(1, "Green", Cmyk::new(76.0, 0.0, 91.0, 0.0)));
        writer.colors.push(OcadColor::new(2, "Black", Cmyk::new(0.0, 0.0, 0.0, 100.0)));
        writer.colors.push(OcadColor::new(3, "Blue", Cmyk::new(100.0, 0.0, 0.0, 0.0)));
        let line_symbol = |isom: i64, name: &str, color: i64| OcadSymbol::new(isom * 1000, name, OcadSymbolKind::Line(OcadLineSymbol::plain(color, 14)));
        let area_symbol = |isom: i64, name: &str, color: i64| OcadSymbol::new(isom * 1000, name, OcadSymbolKind::Area(OcadAreaSymbol::filled(color)));
        writer.symbols.push(line_symbol(CONTOUR_ISOMS[0], "Contour", 0));
        writer.symbols.push(line_symbol(PATH_ISOMS[3], "Path", 2));
        let barrier_symbols: BTreeSet<i64> = (0..self.barriers.len()).map(barrier_isom).chain([BARRIER_ISOMS[0]]).collect();
        for isom in barrier_symbols {
            writer.symbols.push(line_symbol(isom, &format!("Barrier {isom}"), 2));
        }
        let impassable_symbols: BTreeSet<i64> = (0..self.impassable.len()).map(impassable_isom).chain([IMPASSABLE_ISOMS[0]]).collect();
        for isom in impassable_symbols {
            writer.symbols.push(area_symbol(isom, &format!("Impassable {isom}"), 3));
        }
        let classes: BTreeSet<Vegetation> = self.vegetation.iter().map(|area| area.class).collect();
        for class in classes {
            writer.symbols.push(area_symbol(class.isom(), &format!("{class:?}"), 1));
        }

        let mut line = |symbol: i64, points: &[MapPoint]| {
            writer.add(OcadObject::new(symbol * 1000, OcadObjectType::Line, points.iter().map(|p| coordinate(*p, 0)).collect()), None);
        };
        self.contours.iter().for_each(|points| line(CONTOUR_ISOMS[0], points));
        self.paths.iter().for_each(|points| line(PATH_ISOMS[3], points));
        self.barriers.iter().enumerate().for_each(|(index, points)| line(barrier_isom(index), points));
        let areas = self
            .impassable
            .iter()
            .enumerate()
            .map(|(index, rings)| (impassable_isom(index), rings))
            .chain(self.vegetation.iter().map(|area| (area.class.isom(), &area.rings)));
        for (isom, rings) in areas {
            let coordinates = rings
                .iter()
                .enumerate()
                .flat_map(|(index, ring)| {
                    let closing = ring.first().filter(|first| ring.last() != Some(first)).copied();
                    ring.iter()
                        .copied()
                        .chain(closing)
                        .enumerate()
                        .map(move |(at, p)| coordinate(p, if index > 0 && at == 0 { HOLE_FLAG } else { 0 }))
                })
                .collect();
            writer.add(OcadObject::new(isom * 1000, OcadObjectType::Area, coordinates), None);
        }

        let mut fields = vec![
            ("m".to_string(), format!("{}", reference.map_scale)),
            ("r".to_string(), "1".to_string()),
            ("x".to_string(), format!("{}", reference.origin_easting)),
            ("y".to_string(), format!("{}", reference.origin_northing)),
            ("a".to_string(), format!("{}", reference.rotation_degrees)),
        ];
        if let Some(epsg) = reference.epsg {
            fields.push(("e".to_string(), format!("{epsg}")));
        }
        writer.parameter_strings.push(OcadParameterString::new(OcadParameterType::SCALE_PARAMETERS, "", fields));
        writer.bytes().map_err(|error| format!("OCAD を書けません: {error:?}"))
    }
}

fn parse(bytes: &[u8]) -> Result<OcadFile, String> {
    OcadFile::parse(bytes).map_err(|error| format!("OCAD を読めません: {error:?}"))
}

fn coordinate(p: MapPoint, y_flags: i32) -> OcadCoordinate {
    OcadCoordinate::from_hundredths((p.x * 100.0).round() as i32, (p.y * 100.0).round() as i32, 0, y_flags)
}
