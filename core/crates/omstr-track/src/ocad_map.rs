use std::collections::BTreeSet;

use omstr_model::geodesy::{CoordinateSystemCatalog, GeographicCoordinate, GridReference, Georeferencer};
use omstr_model::primitives::AffineTransform2D;
use omstr_ocad::{
    Cmyk, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadFile, OcadLineSymbol, OcadMapWriter, OcadObject, OcadObjectType,
    OcadParameterString, OcadParameterType, OcadSymbol, OcadSymbolKind,
};
use omstr_path::Point;
use omstr_rules::{FeatureOrigin, FeatureShape, UnderlayFeatures};

use crate::course::{ControlRole, CourseControl, CourseDefinition};
use crate::geo::{LatLon, LocalFrame, Xy};
use crate::terrain::{Terrain, Vegetation};

const CONTOUR_ISOMS: [i64; 2] = [101, 102];
const VEGETATION_ISOMS: [i64; 9] = [401, 402, 403, 404, 406, 407, 408, 409, 410];
const PATH_ISOMS: [i64; 7] = [502, 503, 504, 505, 506, 507, 508];
const BARRIER_ISOMS: [i64; 1] = [201];
const IMPASSABLE_ISOMS: [i64; 2] = [301, 307];

/// OCAD の縮尺の設定（実座標）から位置合わせを作る。下絵として使うときと同じ式
pub fn georeferencer(file: &OcadFile) -> Result<Georeferencer, String> {
    let parameters = file.real_world_scale_parameters().ok_or("OCAD に実座標（縮尺の設定）がありません")?;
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
    Georeferencer::from_reference(&reference, CoordinateSystemCatalog::bundled()).map_err(|problem| problem.explanation())
}

/// 等高線（計曲線を含む、補助曲線は除く）・植生・道・崖・入れない水域を取り出し、軌跡と同じ平面座標に移す
pub fn terrain_from_ocad(bytes: &[u8], frame: &LocalFrame, contour_interval_m: f64) -> Result<Terrain, String> {
    let file = OcadFile::parse(bytes).map_err(|error| format!("OCAD を読めません: {error:?}"))?;
    let georeferencer = georeferencer(&file)?;
    let to_local = |p: &Point| {
        let geo = georeferencer.geographic(*p);
        frame.to_xy(LatLon::new(geo.latitude, geo.longitude))
    };
    let isoms: BTreeSet<i64> =
        CONTOUR_ISOMS.into_iter().chain(VEGETATION_ISOMS).chain(PATH_ISOMS).chain(BARRIER_ISOMS).chain(IMPASSABLE_ISOMS).collect();
    let mut terrain = Terrain::new(contour_interval_m);
    for feature in UnderlayFeatures::extract(&file, &isoms, &AffineTransform2D::IDENTITY) {
        let FeatureOrigin::Underlay { isom, .. } = feature.origin else { continue };
        let line = || match &feature.shape {
            FeatureShape::Line(line) => Some(line.points.iter().map(to_local).collect::<Vec<_>>()),
            _ => None,
        };
        let rings = || match &feature.shape {
            FeatureShape::Area { rings } => Some(rings.iter().map(|ring| ring.points.iter().map(to_local).collect()).collect::<Vec<_>>()),
            _ => None,
        };
        if CONTOUR_ISOMS.contains(&isom) {
            if let Some(points) = line() {
                terrain.add_contour(points);
            }
        } else if PATH_ISOMS.contains(&isom) {
            if let Some(points) = line() {
                terrain.add_path(points);
            }
        } else if BARRIER_ISOMS.contains(&isom) {
            if let Some(points) = line() {
                terrain.add_barrier(points);
            }
        } else if IMPASSABLE_ISOMS.contains(&isom) {
            if let Some(rings) = rings() {
                terrain.add_impassable(rings);
            }
        } else if let Some(class) = Vegetation::from_isom(isom) {
            if let Some(rings) = rings() {
                terrain.add_area(class, rings);
            }
        }
    }
    Ok(terrain)
}

/// 合成の地物を、平面直角座標系 VI 系（EPSG:6674）・1:10000 の OCAD として書き出す
pub fn write_synthetic_map(frame: &LocalFrame, contours: &[Vec<Xy>], areas: &[(Vegetation, Vec<Xy>)]) -> Result<Vec<u8>, String> {
    const EPSG: i64 = 6674;
    const SCALE: f64 = 10_000.0;
    let catalog = CoordinateSystemCatalog::bundled();
    let projection = catalog.projection(catalog.system(EPSG).ok_or("座標系の表に EPSG:6674 がありません")?);
    let centre = frame.to_lat_lon(Xy::default());
    let origin = projection.grid(GeographicCoordinate::new(centre.lat, centre.lon));
    let reference = GridReference {
        epsg: Some(EPSG),
        ..GridReference::new(origin.easting.round(), origin.northing.round(), 0.0, SCALE)
    };
    let georeferencer = Georeferencer::from_reference(&reference, catalog).map_err(|problem| problem.explanation())?;
    let to_paper = |p: &Xy| {
        let geo = frame.to_lat_lon(*p);
        let paper = georeferencer.paper(GeographicCoordinate::new(geo.lat, geo.lon)).expect("invertible");
        OcadCoordinate::from_hundredths((paper.x * 100.0).round() as i32, (paper.y * 100.0).round() as i32, 0, 0)
    };

    let mut writer = OcadMapWriter::new();
    writer.colors.push(OcadColor::new(0, "Brown", Cmyk::new(0.0, 56.0, 100.0, 18.0)));
    writer.colors.push(OcadColor::new(1, "Green", Cmyk::new(76.0, 0.0, 91.0, 0.0)));
    writer.symbols.push(OcadSymbol::new(101_000, "Contour", OcadSymbolKind::Line(OcadLineSymbol::plain(0, 14))));
    let mut area_isoms = BTreeSet::new();
    for (class, _) in areas {
        let isom = isom_of(*class);
        if area_isoms.insert(isom) {
            writer.symbols.push(OcadSymbol::new(isom * 1000, class.name(), OcadSymbolKind::Area(OcadAreaSymbol::filled(1))));
        }
    }
    for contour in contours {
        writer.add(OcadObject::new(101_000, OcadObjectType::Line, contour.iter().map(to_paper).collect()), None);
    }
    for (class, ring) in areas {
        let mut coordinates: Vec<OcadCoordinate> = ring.iter().map(to_paper).collect();
        coordinates.push(coordinates[0]);
        writer.add(OcadObject::new(isom_of(*class) * 1000, OcadObjectType::Area, coordinates), None);
    }
    writer.parameter_strings.push(OcadParameterString::new(
        OcadParameterType::SCALE_PARAMETERS,
        "",
        vec![
            ("m".into(), format!("{SCALE}")),
            ("r".into(), "1".into()),
            ("x".into(), format!("{}", reference.origin_easting)),
            ("y".into(), format!("{}", reference.origin_northing)),
            ("a".into(), "0".into()),
            ("e".into(), format!("{EPSG}")),
        ],
    ));
    writer.bytes().map_err(|error| format!("OCAD を書けません: {error:?}"))
}

fn isom_of(class: Vegetation) -> i64 {
    match class {
        Vegetation::Open => 401,
        Vegetation::Forest => 405,
        Vegetation::Slow => 406,
        Vegetation::Walk => 408,
        Vegetation::Fight => 410,
    }
}

/// OCAD のコース設定ファイル（.ocd）に置かれたコントロールと、そこに定義されたコース
pub struct CourseSetting {
    pub controls: Vec<CourseControl>,
    pub courses: Vec<(String, Vec<String>)>,
}

impl CourseSetting {
    pub fn parse(bytes: &[u8]) -> Result<CourseSetting, String> {
        let file = OcadFile::parse(bytes).map_err(|error| format!("OCAD を読めません: {error:?}"))?;
        let georeferencer = georeferencer(&file)?;
        let controls = file
            .objects
            .iter()
            .filter_map(|object| {
                let fields: Vec<(char, &str)> = object.object_string.split('\t').skip(1).filter_map(|f| Some((f.chars().next()?, &f[1..]))).collect();
                let field = |code: char| fields.iter().find(|(c, _)| *c == code).map(|(_, v)| *v);
                let role = match field('Y')? {
                    "s" => ControlRole::Start,
                    "c" => ControlRole::Control,
                    "f" => ControlRole::Finish,
                    _ => return None,
                };
                let at = object.coordinates.first()?;
                let geo = georeferencer.geographic(Point::new(at.x_mm(), at.y_mm()));
                Some(CourseControl { code: field('a')?.to_string(), role, position: LatLon::new(geo.latitude, geo.longitude) })
            })
            .collect();
        let courses = file
            .parameter_strings_of_type(OcadParameterType::COURSE)
            .into_iter()
            .map(|course| {
                let codes = course.fields.iter().filter(|(code, _)| matches!(code.as_str(), "s" | "c" | "f")).map(|(_, v)| v.clone()).collect();
                (course.first_field.clone(), codes)
            })
            .collect();
        Ok(CourseSetting { controls, courses })
    }

    pub fn course(&self, name: &str) -> Result<CourseDefinition, String> {
        let (_, codes) = self.courses.iter().find(|(n, _)| n == name).ok_or_else(|| format!("コース {name} がありません"))?;
        let controls = codes
            .iter()
            .map(|code| self.controls.iter().find(|c| &c.code == code).cloned().ok_or_else(|| format!("コントロール {code} の位置がありません")))
            .collect::<Result<_, _>>()?;
        Ok(CourseDefinition::with_ends(name, controls))
    }
}
