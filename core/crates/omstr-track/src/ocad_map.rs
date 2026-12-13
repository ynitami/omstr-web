use std::collections::BTreeSet;

use omstr_model::geodesy::{CoordinateSystemCatalog, Georeferencer, GridReference};
use omstr_model::primitives::{AffineTransform2D, MapPoint};
use omstr_ocad::{
    Cmyk, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadElementKind, OcadFile, OcadLineSymbol, OcadMapWriter, OcadObject, OcadObjectStatus,
    OcadObjectType, OcadParameterString, OcadParameterType, OcadSymbol, OcadSymbolElement, OcadSymbolKind, OcadTextSymbol,
};
use omstr_model::event::RuleSetReference;
use omstr_rules::{FeatureOrigin, FeatureShape, RuleSet, UnderlayFeatures};

use crate::frame::MapGeoreference;
use crate::map::{
    check_contour_interval, MapFeatures, Relief, ReliefContour, Vegetation, BARRIER_ISOMS, CONTOUR_ISOMS, CONTROL_ISOMS, FORM_LINE_ISOMS,
    HEIGHT_TEXT_ISOMS, HOLLOW_ISOMS, IMPASSABLE_ISOMS, INDEX_CONTOUR_ISOMS, KNOLL_ISOMS, PATH_ISOMS, SLOPE_LINE_ISOMS, WATER_ISOMS,
};

const HOLE_FLAG: i32 = 2;
const HOLLOW_CONTOUR_SYMBOL: i64 = 101_001;
const KNOLL_CONTOUR_SYMBOL: i64 = 101_002;
const SHALLOW_WATER_ISOM: i64 = 302;

fn relief_of(description: &str) -> Option<Relief> {
    let lower = description.to_lowercase();
    if ["depression", "hollow", "凹"].iter().any(|word| lower.contains(word)) {
        Some(Relief::Hollow)
    } else if ["knoll", "hill", "凸"].iter().any(|word| lower.contains(word)) {
        Some(Relief::Knoll)
    } else {
        None
    }
}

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
        let symbols = file.symbols_by_number();
        let relief = |isom: i64, code: &str| -> Option<Relief> {
            let sub: i64 = code.split('.').nth(1)?.parse().ok()?;
            let symbol = symbols.get(&(isom * 1000 + sub))?;
            (sub != 0 && (CONTOUR_ISOMS.contains(&isom) || INDEX_CONTOUR_ISOMS.contains(&isom))).then(|| relief_of(&symbol.description)).flatten()
        };
        let mut features = MapFeatures::new(contour_interval_m);
        for feature in UnderlayFeatures::extract(file, &isoms, to_reference) {
            let FeatureOrigin::Underlay { isom, symbol } = feature.origin else { continue };
            let points = |line: &omstr_rules::FeaturePolyline| line.points.iter().map(|p| MapPoint::new(p.x, p.y)).collect::<Vec<_>>();
            match (&feature.shape, obstacles.contains(&isom)) {
                (FeatureShape::Line(line), true) => features.barriers.push(points(line)),
                (FeatureShape::Area { rings }, true) => {
                    let rings: Vec<Vec<MapPoint>> = rings.iter().map(points).collect();
                    if WATER_ISOMS.contains(&isom) {
                        features.water.push(rings.clone());
                    }
                    features.impassable.push(rings);
                }
                (FeatureShape::Line(line), false) => match relief(isom, &symbol) {
                    Some(relief) => features.relief_contours.push(ReliefContour { relief, line: points(line) }),
                    None => features.add_line(isom, points(line)),
                },
                (FeatureShape::Area { rings }, false) => features.add_area(isom, rings.iter().map(points).collect()),
            }
        }
        let transform = to_reference.affine_transform();
        let placed = |object: &OcadObject| {
            let c = object.coordinates.first()?;
            let p = transform.apply(omstr_path::Point::new(c.x_mm(), c.y_mm()));
            Some(MapPoint::new(p.x, p.y))
        };
        for object in file.objects.iter().filter(|object| object.status == OcadObjectStatus::Normal) {
            let isom = object.symbol / 1000;
            let Some(at) = placed(object) else { continue };
            if object.object_type == OcadObjectType::Point.raw() && MapFeatures::point_isoms().any(|point| point == isom) {
                features.add_point(isom, at);
            } else if HEIGHT_TEXT_ISOMS.contains(&isom) && !object.text.is_empty() {
                features.add_text(isom, at, &object.text);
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
        if !self.controls.is_empty() {
            writer.colors.push(OcadColor::new(4, "Purple", Cmyk::new(0.0, 100.0, 0.0, 0.0)));
        }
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
        let relief_symbol = |relief: Relief| match relief {
            Relief::Hollow => HOLLOW_CONTOUR_SYMBOL,
            Relief::Knoll => KNOLL_CONTOUR_SYMBOL,
        };
        let water_only: Vec<&Vec<Vec<MapPoint>>> = self.water.iter().filter(|rings| !self.impassable.contains(rings)).collect();
        let dot = |color: i64| OcadSymbolKind::Point(vec![OcadSymbolElement::new(OcadElementKind::Dot, color, vec![OcadCoordinate::from_hundredths(0, 0, 0, 0)])]);
        let optional = [
            (!self.index_contours.is_empty(), OcadSymbol::new(INDEX_CONTOUR_ISOMS[0] * 1000, "Index contour", OcadSymbolKind::Line(OcadLineSymbol::plain(0, 25)))),
            (!self.form_lines.is_empty(), OcadSymbol::new(FORM_LINE_ISOMS[0] * 1000, "Form line", OcadSymbolKind::Line(OcadLineSymbol::dashed(0, 10, 250, 25)))),
            (!self.slope_lines.is_empty(), OcadSymbol::new(SLOPE_LINE_ISOMS[0] * 1000, "Slope line", OcadSymbolKind::Line(OcadLineSymbol::plain(0, 14)))),
            (
                self.relief_contours.iter().any(|contour| contour.relief == Relief::Hollow),
                OcadSymbol::new(HOLLOW_CONTOUR_SYMBOL, "Contour, depression", OcadSymbolKind::Line(OcadLineSymbol::plain(0, 14))),
            ),
            (
                self.relief_contours.iter().any(|contour| contour.relief == Relief::Knoll),
                OcadSymbol::new(KNOLL_CONTOUR_SYMBOL, "Contour, knoll", OcadSymbolKind::Line(OcadLineSymbol::plain(0, 14))),
            ),
            (!self.knolls.is_empty(), OcadSymbol::new(KNOLL_ISOMS[0] * 1000, "Small knoll", dot(0))),
            (!self.hollows.is_empty(), OcadSymbol::new(HOLLOW_ISOMS[0] * 1000, "Small depression", dot(0))),
            (!self.controls.is_empty(), OcadSymbol::new(CONTROL_ISOMS[0] * 1000, "Control point", dot(4))),
            (!water_only.is_empty(), area_symbol(SHALLOW_WATER_ISOM, "Shallow water", 3)),
            (
                !self.spot_heights.is_empty(),
                OcadSymbol::new(HEIGHT_TEXT_ISOMS[0] * 1000, "Contour value", OcadSymbolKind::Text(OcadTextSymbol::new("Arial", 0, 60))),
            ),
        ];
        writer.symbols.extend(optional.into_iter().filter(|(used, _)| *used).map(|(_, symbol)| symbol));

        let mut line = |symbol: i64, points: &[MapPoint]| {
            writer.add(OcadObject::new(symbol, OcadObjectType::Line, points.iter().map(|p| coordinate(*p, 0)).collect()), None);
        };
        self.contours.iter().for_each(|points| line(CONTOUR_ISOMS[0] * 1000, points));
        self.index_contours.iter().for_each(|points| line(INDEX_CONTOUR_ISOMS[0] * 1000, points));
        self.form_lines.iter().for_each(|points| line(FORM_LINE_ISOMS[0] * 1000, points));
        self.slope_lines.iter().for_each(|points| line(SLOPE_LINE_ISOMS[0] * 1000, points));
        self.relief_contours.iter().for_each(|contour| line(relief_symbol(contour.relief), &contour.line));
        self.paths.iter().for_each(|points| line(PATH_ISOMS[3] * 1000, points));
        self.barriers.iter().enumerate().for_each(|(index, points)| line(barrier_isom(index) * 1000, points));
        let areas = self
            .impassable
            .iter()
            .enumerate()
            .map(|(index, rings)| (impassable_isom(index), rings))
            .chain(self.vegetation.iter().map(|area| (area.class.isom(), &area.rings)))
            .chain(water_only.iter().map(|rings| (SHALLOW_WATER_ISOM, *rings)));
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
        for (isom, points) in [(KNOLL_ISOMS[0], &self.knolls), (HOLLOW_ISOMS[0], &self.hollows), (CONTROL_ISOMS[0], &self.controls)] {
            for p in points {
                writer.add(OcadObject::new(isom * 1000, OcadObjectType::Point, vec![coordinate(*p, 0)]), None);
            }
        }
        for spot in &self.spot_heights {
            let mut text = OcadObject::new(HEIGHT_TEXT_ISOMS[0] * 1000, OcadObjectType::UnformattedText, vec![coordinate(spot.at, 0)]);
            text.text = format!("{}", spot.height_m);
            writer.add(text, None);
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
