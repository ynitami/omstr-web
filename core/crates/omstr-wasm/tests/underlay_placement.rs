use omstr_model::event::{Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::geodesy::GridReference;
use omstr_model::primitives::{AffineTransform2D, MapPoint};
use omstr_model::project_format::ProjectFormat;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_ocad::{
    Cmyk, OcadColor, OcadCoordinate, OcadFile, OcadLineSymbol, OcadMapWriter, OcadObject, OcadObjectType, OcadParameterString, OcadParameterType,
    OcadSymbol, OcadSymbolKind,
};
use omstr_symbolize::scene_mesh::SceneMesh;
use omstr_symbolize::symbolizer::Symbolizer;
use omstr_wasm::{build_underlay_scene, counting_ids, ArchiveBuilder, ArchiveContents, CanvasSession, MapDocument, ProjectFile};
use serde_json::{json, Value};

const MAP: &str = "MAP";

fn repository(path: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn turned_scaled_and_moved() -> AffineTransform2D {
    let (sin, cos) = 30f64.to_radians().sin_cos();
    AffineTransform2D { a: 1.5 * cos, b: 1.5 * sin, c: -1.5 * sin, d: 1.5 * cos, tx: 207.3, ty: -86.0 }
}

fn event_with_ocad(to_reference: AffineTransform2D, reference: bool) -> Event {
    let mut event = Event::new("Placed", 10000);
    let mut underlay = Underlay::new(UnderlayID::new(MAP), UnderlayKind::Ocad, "map.ocd");
    underlay.to_reference = to_reference;
    event.underlays.push(underlay);
    if reference {
        event.reference_underlay_id = Some(UnderlayID::new(MAP));
    }
    event
}

fn built(event: &Event, request: &Value) -> (SceneMesh, [f64; 4]) {
    let project = ProjectFormat::encode(event).unwrap();
    let mut scene = build_underlay_scene(&project, MAP, &repository("fixtures/rules/rules-map.ocd"), &request.to_string()).unwrap();
    let bounds = <[f64; 4]>::try_from(scene.bounds()).unwrap();
    (scene.take_mesh().unwrap().scene_mesh().clone(), bounds)
}

fn whole() -> Value {
    json!({ "kind": "whole" })
}

fn absolute_vertices(mesh: &SceneMesh) -> Vec<(f64, f64)> {
    mesh.vertices.as_chunks::<2>().0.iter().map(|v| (mesh.origin.x + f64::from(v[0]), mesh.origin.y + f64::from(v[1]))).collect()
}

fn mesh_extent(mesh: &SceneMesh) -> [f64; 4] {
    let e = mesh.relative_extent;
    [mesh.origin.x + f64::from(e[0]), mesh.origin.y + f64::from(e[1]), mesh.origin.x + f64::from(e[2]), mesh.origin.y + f64::from(e[3])]
}

fn assert_near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!((actual - expected).abs() <= tolerance, "{what}: {actual} と {expected} が {tolerance} より離れている");
}

fn assert_rect_near(actual: [f64; 4], expected: [f64; 4], tolerance: f64) {
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        assert_near(*a, e, tolerance, &format!("範囲の {index} 番目"));
    }
}

fn assert_placed_by(placed: &SceneMesh, unplaced: &SceneMesh, to_reference: &AffineTransform2D) {
    let moved: Vec<(f64, f64)> = absolute_vertices(unplaced).iter().map(|(x, y)| to_reference.apply(MapPoint::new(*x, *y))).map(|p| (p.x, p.y)).collect();
    let placed = absolute_vertices(placed);
    assert_eq!(placed.len(), moved.len());
    assert!(!placed.is_empty());
    for ((px, py), (mx, my)) in placed.iter().zip(&moved) {
        assert_near(*px, *mx, 1e-3, "頂点の x");
        assert_near(*py, *my, 1e-3, "頂点の y");
    }
}

#[test]
fn a_reference_ocad_underlay_with_the_identity_is_drawn_in_its_own_millimetres() {
    let (mesh, bounds) = built(&event_with_ocad(AffineTransform2D::IDENTITY, true), &whole());
    assert_rect_near(mesh_extent(&mesh), bounds, 1e-3);
    let unplaced = Symbolizer::scene(&OcadFile::parse(&repository("fixtures/rules/rules-map.ocd")).unwrap()).triangulate();
    assert_eq!(mesh.vertices, unplaced.vertices);
    assert_eq!(mesh.origin, unplaced.origin);
}

#[test]
fn an_ocad_underlay_scene_is_drawn_where_its_to_reference_puts_it() {
    let to_reference = turned_scaled_and_moved();
    let (unplaced, _) = built(&event_with_ocad(AffineTransform2D::IDENTITY, true), &whole());
    for reference in [true, false] {
        let (placed, bounds) = built(&event_with_ocad(to_reference, reference), &whole());
        assert_rect_near(mesh_extent(&placed), bounds, 1e-3);
        assert_placed_by(&placed, &unplaced, &to_reference);
        let chunk_bounds_hold_their_vertices = placed.chunks.iter().all(|chunk| {
            placed.vertices[chunk.first_vertex * 2..(chunk.first_vertex + chunk.vertex_count) * 2]
                .as_chunks::<2>()
                .0
                .iter()
                .all(|v| v[0] >= chunk.bounds[0] && v[1] >= chunk.bounds[1] && v[0] <= chunk.bounds[2] && v[1] <= chunk.bounds[3])
        });
        assert!(chunk_bounds_hold_their_vertices);
    }
}

#[test]
fn a_hidden_scene_of_a_registered_ocad_underlay_is_placed_like_the_whole_map() {
    let to_reference = turned_scaled_and_moved();
    let hidden_outside = json!({ "kind": "hidden", "hiddenKind": "outside", "generation": 0, "codes": [] });
    let (unplaced, _) = built(&event_with_ocad(AffineTransform2D::IDENTITY, true), &hidden_outside);
    let (placed, _) = built(&event_with_ocad(to_reference, false), &hidden_outside);
    assert_placed_by(&placed, &unplaced, &to_reference);
}

fn georeferenced_ocad(map_scale: f64) -> Vec<u8> {
    let mut writer = OcadMapWriter::new();
    writer.colors.push(OcadColor::new(0, "Black", Cmyk::new(0.0, 0.0, 0.0, 100.0)));
    writer.symbols.push(OcadSymbol::new(101_000, "Line", OcadSymbolKind::Line(OcadLineSymbol::plain(0, 25))));
    let coordinates = [(0, 0), (10_000, 0), (10_000, 5_000)].map(|(x, y)| OcadCoordinate::from_hundredths(x, y, 0, 0)).to_vec();
    writer.add(OcadObject::new(101_000, OcadObjectType::Line, coordinates), None);
    let fields = [("m", map_scale.to_string()), ("r", "1".to_string()), ("x", "1200".to_string()), ("y", "3400".to_string()), ("a", "-4.5".to_string()), ("e", "2446".to_string()), ("i", "11023".to_string())];
    writer.parameter_strings.push(OcadParameterString::new(OcadParameterType::SCALE_PARAMETERS, "", fields.map(|(code, value)| (code.to_string(), value)).to_vec()));
    writer.bytes().unwrap()
}

fn added_ocad(session: &mut CanvasSession, id: &str, ocad: &[u8]) {
    let facts: Value = serde_json::from_str(&MapDocument::parse(ocad).unwrap().underlay_facts()).unwrap();
    let mut request = json!({ "id": id, "kind": "ocad", "relativePath": "map.ocd", "pixelsPerMillimetre": null, "contentHash": "sha256:00", "centre": [0.0, 0.0] });
    for (key, value) in facts.as_object().unwrap() {
        request[key] = value.clone();
    }
    session.add_underlay(&request.to_string()).unwrap();
}

#[test]
fn an_ocad_underlay_added_from_a_file_with_real_coordinates_takes_its_grid_reference() {
    let mut session = CanvasSession::open(Event::new("Fresh", 15000), counting_ids());
    added_ocad(&mut session, MAP, &georeferenced_ocad(10000.0));
    let event = ProjectFormat::decode(&session.project().unwrap()).unwrap();
    let expected = GridReference { epsg: Some(2446), ocad_grid: Some(11023), ..GridReference::new(1200.0, 3400.0, -4.5, 10000.0) };
    assert_eq!(event.underlays[0].grid_reference, Some(expected));
    assert_eq!(event.reference_underlay_id, Some(UnderlayID::new(MAP)));
    assert_eq!(event.map_scale, 10000);
    let georeferencer = event.automatic_georeferencer().unwrap();
    let corner = georeferencer.grid(MapPoint::new(0.0, 0.0).point());
    assert_near(corner.easting, 1200.0, 1e-6, "原点の東");
    assert_near(corner.northing, 3400.0, 1e-6, "原点の北");
}

#[test]
fn an_ocad_underlay_without_real_coordinates_has_no_grid_reference() {
    let mut session = CanvasSession::open(Event::new("Fresh", 15000), counting_ids());
    added_ocad(&mut session, MAP, &repository("fixtures/rules/rules-map.ocd"));
    let event = ProjectFormat::decode(&session.project().unwrap()).unwrap();
    assert_eq!(event.underlays[0].grid_reference, None);
}

fn sample_with_map_scale(map_scale: i64, to_reference: AffineTransform2D) -> Vec<u8> {
    let mut event = ProjectFormat::decode(&repository("fixtures/project-format/input/format-v9/sample.omstr/project.json")).unwrap();
    event.map_scale = map_scale;
    let reference = event.reference_underlay_id.clone().unwrap();
    event.underlays.iter_mut().find(|underlay| underlay.id == reference).unwrap().to_reference = to_reference;
    ProjectFormat::encode(&event).unwrap()
}

fn archive_of(project_json: &[u8], maps: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut builder = ArchiveBuilder::new(project_json).unwrap();
    for (id, bytes) in maps {
        builder.add_map(id, bytes.clone());
    }
    builder.finish().unwrap()
}

fn synthetic_map() -> Vec<u8> {
    repository("fixtures/ocad/synthetic-without-text.ocd")
}

#[test]
fn importing_a_project_whose_map_scale_differs_from_its_reference_ocad_takes_the_ocad_scale() {
    let archive = archive_of(&sample_with_map_scale(15000, AffineTransform2D::IDENTITY), &[("underlay-map", synthetic_map())]);
    let read = ArchiveContents::read(&archive).unwrap();
    assert_eq!(read.map_scale_change(), Some(vec![15000.0, 10000.0]));
    let event = ProjectFormat::decode(&read.project_json().unwrap()).unwrap();
    assert_eq!(event.map_scale, 10000);
    let course = event.courses.iter().find(|course| course.print_scale == 10000).unwrap();
    assert_eq!(CourseSymbolCatalog::isom2017_2().sizing(event.map_scale, course.print_scale).unwrap().map_to_print, 1.0);
}

#[test]
fn importing_takes_the_ocad_scale_divided_by_the_stretch_of_the_reference_placement() {
    let doubled = AffineTransform2D { a: 2.0, d: 2.0, ..AffineTransform2D::IDENTITY };
    let archive = archive_of(&sample_with_map_scale(15000, doubled), &[("underlay-map", synthetic_map())]);
    let read = ArchiveContents::read(&archive).unwrap();
    assert_eq!(read.map_scale_change(), Some(vec![15000.0, 5000.0]));
}

#[test]
fn importing_a_project_that_already_agrees_or_has_no_reference_map_keeps_its_scale() {
    let agreeing = ArchiveContents::read(&archive_of(&sample_with_map_scale(10000, AffineTransform2D::IDENTITY), &[("underlay-map", synthetic_map())])).unwrap();
    assert_eq!(agreeing.map_scale_change(), None);
    let without_map = ArchiveContents::read(&archive_of(&sample_with_map_scale(15000, AffineTransform2D::IDENTITY), &[])).unwrap();
    assert_eq!(without_map.map_scale_change(), None);
    assert_eq!(ProjectFormat::decode(&without_map.project_json().unwrap()).unwrap().map_scale, 15000);
}

#[test]
fn a_swift_project_takes_the_scale_of_its_reference_map_only_from_that_map() {
    let mut file = ProjectFile::from_project_json(&sample_with_map_scale(15000, AffineTransform2D::IDENTITY)).unwrap();
    assert_eq!(file.align_map_scale("underlay-photo", &synthetic_map()), None);
    assert_eq!(file.align_map_scale("underlay-map", &synthetic_map()), Some(vec![15000.0, 10000.0]));
    assert_eq!(ProjectFormat::decode(&file.project_json().unwrap()).unwrap().map_scale, 10000);
}

#[test]
fn writing_an_archive_leaves_out_maps_of_underlays_the_project_no_longer_has() {
    let project = repository("fixtures/project-format/input/format-v9/sample.omstr/project.json");
    let archive = archive_of(&project, &[("underlay-map", synthetic_map()), ("6B28A753-REMOVED", synthetic_map())]);
    let read = ArchiveContents::read(&archive).unwrap();
    assert_eq!(read.map_ids(), ["underlay-map"]);
}

fn archived_map_ids(session: &CanvasSession, maps: &[(&str, Vec<u8>)]) -> Vec<String> {
    ArchiveContents::read(&archive_of(&session.project().unwrap(), maps)).unwrap().map_ids()
}

#[test]
fn a_removed_underlay_leaves_its_map_out_of_the_archive_and_undoing_the_removal_brings_it_back() {
    let mut session = CanvasSession::open(Event::new("Removed", 10000), counting_ids());
    added_ocad(&mut session, MAP, &synthetic_map());
    let maps = [(MAP, synthetic_map())];
    assert_eq!(archived_map_ids(&session, &maps), [MAP]);
    session.remove_underlay(MAP).unwrap();
    assert_eq!(archived_map_ids(&session, &maps), Vec::<String>::new());
    assert!(session.undo());
    assert_eq!(archived_map_ids(&session, &maps), [MAP]);
}
