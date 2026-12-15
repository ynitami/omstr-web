use omstr_model::event::{Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::geodesy::GridReference;
use omstr_model::primitives::{AffineTransform2D, MapPoint, MapRect};
use omstr_model::project_format::ProjectFormat;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_ocad::{
    Cmyk, OcadColor, OcadCoordinate, OcadFile, OcadLineSymbol, OcadMapWriter, OcadObject, OcadObjectType, OcadParameterString, OcadParameterType,
    OcadSymbol, OcadSymbolKind,
};
use omstr_symbolize::scene_mesh::SceneMesh;
use omstr_symbolize::symbolizer::Symbolizer;
use omstr_wasm::{build_underlay_scene, counting_ids, ArchiveBuilder, ArchiveContents, CanvasProbe, CanvasSession, MapDocument, ProjectFile};
use omstr_underlay::reference_bounds;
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
    let [min_x, min_y, max_x, max_y] = <[f64; 4]>::try_from(scene.native_bounds()).unwrap();
    let placed = reference_bounds(MapRect { min_x, min_y, max_x, max_y }, &event.underlays[0].to_reference);
    (scene.take_mesh().unwrap().scene_mesh().clone(), [placed.min_x, placed.min_y, placed.max_x, placed.max_y])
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
    added_ocad_hashed(session, id, ocad, Some("sha256:00"));
}

fn added_ocad_hashed(session: &mut CanvasSession, id: &str, ocad: &[u8], hash: Option<&str>) {
    let facts: Value = serde_json::from_str(&MapDocument::parse(ocad).unwrap().underlay_facts()).unwrap();
    let mut request = json!({ "id": id, "kind": "ocad", "relativePath": "map.ocd", "pixelsPerMillimetre": null, "contentHash": hash, "centre": [0.0, 0.0] });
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
    assert_eq!(CourseSymbolCatalog::isom2017_2().sizing(event.map_scale, course.print_scale, 100).unwrap().map_to_print, 1.0);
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

const TOLERANCE: f64 = 4.0 / 3.0;

fn loaded_session(event: Event) -> CanvasSession {
    let mut session = CanvasSession::open(event, counting_ids());
    let ocad = repository("fixtures/rules/rules-map.ocd");
    let built = build_underlay_scene(&session.project().unwrap(), MAP, &ocad, &whole().to_string()).unwrap();
    session.load_ocad_underlay(MAP, &ocad, built.native_bounds()).unwrap();
    session
}

fn whole_layer(session: &mut CanvasSession) -> (String, [f64; 4]) {
    let layers: Value = serde_json::from_str(&session.layers()).unwrap();
    let layer = layers.as_array().unwrap().iter().find(|layer| layer["content"]["kind"] == "underlay" && layer["content"]["scene"]["request"]["kind"] == "whole").unwrap();
    let extent = <[f64; 4]>::try_from(layer["extent"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>()).unwrap();
    (layer["content"]["scene"]["name"].as_str().unwrap().to_string(), extent)
}

fn click(session: &mut CanvasSession, x: f64, y: f64) {
    session.press_with(x, y, TOLERANCE, 1, 0).unwrap();
    session.release();
}

fn registered_by(session: &mut CanvasSession, dx: f64, dy: f64) {
    session.enter_stage(1).unwrap();
    session.start_registration(MAP).unwrap();
    for (x, y) in [(0.0, 0.0), (100.0, 0.0)] {
        click(session, x, y);
        click(session, x + dx, y + dy);
    }
    session.apply_registration();
}

fn shifted(rect: [f64; 4], dx: f64, dy: f64) -> [f64; 4] {
    [rect[0] + dx, rect[1] + dy, rect[2] + dx, rect[3] + dy]
}

fn freshly_built(session: &CanvasSession) -> (String, [f64; 4]) {
    let mut built = build_underlay_scene(&session.project().unwrap(), MAP, &repository("fixtures/rules/rules-map.ocd"), &whole().to_string()).unwrap();
    let name = built.whole_name().unwrap();
    (name, mesh_extent(built.take_mesh().unwrap().scene_mesh()))
}

#[test]
fn registering_an_ocad_underlay_names_a_new_whole_scene_and_moves_its_bounds() {
    let mut session = loaded_session(event_with_ocad(AffineTransform2D::IDENTITY, false));
    let (before_name, before_extent) = whole_layer(&mut session);
    let before_generation = session.underlay_generation(MAP).unwrap();
    registered_by(&mut session, 10.0, 5.0);
    let (after_name, after_extent) = whole_layer(&mut session);
    assert_ne!(after_name, before_name);
    assert_rect_near(after_extent, shifted(before_extent, 10.0, 5.0), 1e-6);
    assert!(session.underlay_generation(MAP).unwrap() > before_generation);
    let (built_name, built_extent) = freshly_built(&session);
    assert_eq!(built_name, after_name);
    assert_rect_near(built_extent, after_extent, 1e-3);
    assert_rect_near(<[f64; 4]>::try_from(session.fit_rect()).unwrap(), after_extent, 1e-6);
}

#[test]
fn undoing_and_redoing_a_registration_bring_back_the_scene_and_bounds_of_each_placement() {
    let mut session = loaded_session(event_with_ocad(AffineTransform2D::IDENTITY, false));
    let before = whole_layer(&mut session);
    registered_by(&mut session, 10.0, 5.0);
    let after = whole_layer(&mut session);
    let generation = session.underlay_generation(MAP).unwrap();
    assert!(session.undo());
    assert_eq!(whole_layer(&mut session), before);
    assert_eq!(freshly_built(&session).0, before.0);
    assert!(session.underlay_generation(MAP).unwrap() > generation);
    assert!(session.redo());
    assert_eq!(whole_layer(&mut session), after);
    assert_eq!(freshly_built(&session).0, after.0);
}

#[test]
fn the_canvas_probe_moves_an_ocad_underlay_like_a_registration_does() {
    let mut session = loaded_session(event_with_ocad(AffineTransform2D::IDENTITY, false));
    let (before_name, before_extent) = whole_layer(&mut session);
    let generation = session.underlay_generation(MAP).unwrap();
    CanvasProbe::move_underlay(&mut session, MAP, 10.0, 5.0).unwrap();
    let (after_name, after_extent) = whole_layer(&mut session);
    assert_ne!(after_name, before_name);
    assert_rect_near(after_extent, shifted(before_extent, 10.0, 5.0), 1e-6);
    assert!(session.underlay_generation(MAP).unwrap() > generation);
    assert_eq!(freshly_built(&session).0, after_name);
    CanvasProbe::move_underlay(&mut session, MAP, -10.0, -5.0).unwrap();
    assert_eq!(whole_layer(&mut session), (before_name, before_extent));
}

#[test]
fn changing_only_the_purple_blend_keeps_the_whole_scene_name() {
    let mut session = loaded_session(event_with_ocad(turned_scaled_and_moved(), true));
    let before = whole_layer(&mut session);
    let generation = session.underlay_generation(MAP).unwrap();
    session.set_purple_blend(MAP, true).unwrap();
    assert!(session.underlay_generation(MAP).unwrap() > generation);
    assert_eq!(whole_layer(&mut session), before);
}

#[test]
fn adding_the_reference_map_after_an_import_without_it_takes_its_scale_once() {
    let mut file = ProjectFile::from_project_json(&sample_with_map_scale(15000, AffineTransform2D::IDENTITY)).unwrap();
    assert!(file.relink_underlay("underlay-map", "added.ocd"));
    assert_eq!(file.align_map_scale("underlay-map", &synthetic_map()), Some(vec![15000.0, 10000.0]));
    assert_eq!(file.align_map_scale("underlay-map", &synthetic_map()), None);
    assert_eq!(ProjectFormat::decode(&file.project_json().unwrap()).unwrap().map_scale, 10000);
}

const READDED: &str = "READDED";
const HASH: &str = "sha256:5a86";

fn placed_reference_session(hash: Option<&str>) -> (CanvasSession, Vec<u8>) {
    let ocad = georeferenced_ocad(10000.0);
    let mut event = event_with_ocad(turned_scaled_and_moved(), true);
    event.underlays[0].content_hash = hash.map(str::to_string);
    event.map_scale = 6667;
    let mut session = CanvasSession::open(event, counting_ids());
    let built = build_underlay_scene(&session.project().unwrap(), MAP, &ocad, &whole().to_string()).unwrap();
    session.load_ocad_underlay(MAP, &ocad, built.native_bounds()).unwrap();
    (session, ocad)
}

fn readded(session: &mut CanvasSession, ocad: &[u8], hash: Option<&str>) -> Event {
    session.remove_underlay(MAP).unwrap();
    added_ocad_hashed(session, READDED, ocad, hash);
    ProjectFormat::decode(&session.project().unwrap()).unwrap()
}

fn readded_underlay(event: &Event) -> &Underlay {
    event.underlay(&UnderlayID::new(READDED)).unwrap()
}

fn layer_of_readded(session: &mut CanvasSession, ocad: &[u8]) -> (String, [f64; 4]) {
    let mut built = build_underlay_scene(&session.project().unwrap(), READDED, ocad, &whole().to_string()).unwrap();
    let native = built.native_bounds();
    let name = built.whole_name().unwrap();
    let extent = mesh_extent(built.take_mesh().unwrap().scene_mesh());
    session.load_ocad_underlay(READDED, ocad, native.clone()).unwrap();
    let [min_x, min_y, max_x, max_y] = <[f64; 4]>::try_from(native).unwrap();
    let placed = reference_bounds(MapRect { min_x, min_y, max_x, max_y }, &readded_underlay(&ProjectFormat::decode(&session.project().unwrap()).unwrap()).to_reference);
    assert_rect_near(extent, [placed.min_x, placed.min_y, placed.max_x, placed.max_y], 1e-3);
    let layer = whole_layer(session);
    assert_eq!(layer.0, name);
    assert_rect_near(layer.1, extent, 1e-3);
    layer
}

#[test]
fn re_adding_the_removed_reference_ocad_with_the_same_hash_keeps_its_placement() {
    let (mut session, ocad) = placed_reference_session(Some(HASH));
    let (_, before_extent) = whole_layer(&mut session);
    let event = readded(&mut session, &ocad, Some(HASH));
    assert_eq!(event.reference_underlay_id, Some(UnderlayID::new(READDED)));
    let underlay = readded_underlay(&event);
    assert_eq!(underlay.to_reference, turned_scaled_and_moved());
    let expected = GridReference { epsg: Some(2446), ocad_grid: Some(11023), ..GridReference::new(1200.0, 3400.0, -4.5, 10000.0) };
    assert_eq!(underlay.grid_reference, Some(expected));
    assert_eq!(event.map_scale, 6667);
    let (_, after_extent) = layer_of_readded(&mut session, &ocad);
    assert_rect_near(after_extent, before_extent, 1e-3);
}

#[test]
fn re_adding_a_reference_ocad_with_another_or_no_hash_starts_from_the_identity() {
    for (removed, added) in [(Some(HASH), Some("sha256:other")), (Some(HASH), None), (None, Some(HASH)), (None, None)] {
        let (mut session, ocad) = placed_reference_session(removed);
        let event = readded(&mut session, &ocad, added);
        assert_eq!(event.reference_underlay_id, Some(UnderlayID::new(READDED)));
        assert_eq!(readded_underlay(&event).to_reference, AffineTransform2D::IDENTITY, "消した {removed:?}・足した {added:?}");
        assert_eq!(event.map_scale, 10000);
    }
}

#[test]
fn a_removed_underlay_that_was_not_the_reference_lends_no_placement() {
    let ocad = georeferenced_ocad(10000.0);
    let mut event = event_with_ocad(turned_scaled_and_moved(), false);
    event.underlays[0].content_hash = Some(HASH.to_string());
    let mut session = CanvasSession::open(event, counting_ids());
    session.remove_underlay(MAP).unwrap();
    added_ocad_hashed(&mut session, READDED, &ocad, Some(HASH));
    let event = ProjectFormat::decode(&session.project().unwrap()).unwrap();
    assert_eq!(event.reference_underlay_id, Some(UnderlayID::new(READDED)));
    assert_eq!(readded_underlay(&event).to_reference, AffineTransform2D::IDENTITY);
}

#[test]
fn undoing_and_redoing_a_re_added_reference_bring_back_each_placement() {
    let (mut session, ocad) = placed_reference_session(Some(HASH));
    let (_, before_extent) = whole_layer(&mut session);
    readded(&mut session, &ocad, Some(HASH));
    let placed = layer_of_readded(&mut session, &ocad);
    assert!(session.undo());
    assert!(ProjectFormat::decode(&session.project().unwrap()).unwrap().underlays.is_empty());
    assert!(session.redo());
    let event = ProjectFormat::decode(&session.project().unwrap()).unwrap();
    assert_eq!(readded_underlay(&event).to_reference, turned_scaled_and_moved());
    assert_eq!(event.map_scale, 6667);
    assert_eq!(layer_of_readded(&mut session, &ocad), placed);
    assert!(session.undo());
    assert!(session.undo());
    let event = ProjectFormat::decode(&session.project().unwrap()).unwrap();
    assert_eq!(event.reference_underlay_id, Some(UnderlayID::new(MAP)));
    assert_eq!(event.underlays[0].to_reference, turned_scaled_and_moved());
    assert_eq!(event.map_scale, 6667);
    let built = build_underlay_scene(&session.project().unwrap(), MAP, &ocad, &whole().to_string()).unwrap();
    session.load_ocad_underlay(MAP, &ocad, built.native_bounds()).unwrap();
    assert_rect_near(whole_layer(&mut session).1, before_extent, 1e-3);
}
