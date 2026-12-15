use omstr_model::event::{Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::AffineTransform2D;
use omstr_model::project_format::ProjectFormat;
use omstr_rules::{FeatureOrigin, FeatureShape, MapFeature};
use omstr_text::FontLibrary;
use omstr_wasm::{every_course_report_with, CheckUnderlays};
use serde_json::Value;

const TOLERANCE: f64 = 1e-9;

fn repository(path: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn fixture(name: &str) -> Value {
    serde_json::from_slice(&repository(&format!("fixtures/rules/{name}"))).unwrap()
}

fn transform(value: &Value) -> AffineTransform2D {
    let number = |key: &str| value[key].as_f64().unwrap();
    AffineTransform2D { a: number("a"), b: number("b"), c: number("c"), d: number("d"), tx: number("tx"), ty: number("ty") }
}

fn scene(name: &str) -> Value {
    fixture("findings.json")["scenes"].as_array().unwrap().iter().find(|scene| scene["name"] == name).unwrap().clone()
}

fn event_with_map(scene: &Value, to_reference: AffineTransform2D) -> Event {
    let mut event = ProjectFormat::decode(&serde_json::to_vec(&scene["event"]).unwrap()).unwrap();
    let mut underlay = Underlay::new(UnderlayID::new("MAP"), UnderlayKind::Ocad, "map.ocd");
    underlay.to_reference = to_reference;
    event.underlays.push(underlay);
    event
}

fn underlays_reading(map: &str) -> CheckUnderlays {
    let mut underlays = CheckUnderlays::new();
    underlays.add_ocad("MAP", &repository(&format!("fixtures/rules/{map}"))).unwrap();
    underlays
}

fn rings(feature: &MapFeature) -> Vec<Vec<(f64, f64)>> {
    let points = |line: &omstr_rules::FeaturePolyline| line.points.iter().map(|point| (point.x, point.y)).collect();
    match &feature.shape {
        FeatureShape::Line(line) => vec![points(line)],
        FeatureShape::Area { rings } => rings.iter().map(points).collect(),
    }
}

fn swift_rings(feature: &Value) -> Vec<Vec<(f64, f64)>> {
    feature["rings"].as_array().unwrap().iter().map(|ring| ring.as_array().unwrap().iter().map(|point| (point["x"].as_f64().unwrap(), point["y"].as_f64().unwrap())).collect()).collect()
}

#[test]
fn the_check_takes_the_features_swift_took_from_a_registered_underlay() {
    let swift = fixture("features.json")["maps"].as_array().unwrap().iter().find(|map| map["name"] == "rules-map/turned").unwrap().clone();
    let event = event_with_map(&scene("crossing/shifted-map"), transform(&swift["toReference"]));
    let features = underlays_reading("rules-map.ocd").features(&event);
    let expected = swift["features"].as_array().unwrap();
    assert_eq!(features.len(), expected.len());
    for (feature, swift) in features.iter().zip(expected) {
        let FeatureOrigin::Underlay { isom, symbol } = &feature.origin else { panic!("an underlay feature") };
        assert_eq!((*isom, symbol.as_str()), (swift["isom"].as_i64().unwrap(), swift["symbol"].as_str().unwrap()));
        let (ours, theirs) = (rings(feature), swift_rings(swift));
        assert_eq!(ours.len(), theirs.len());
        for (ring, swift_ring) in ours.iter().zip(&theirs) {
            assert_eq!(ring.len(), swift_ring.len());
            for (a, b) in ring.iter().zip(swift_ring) {
                assert!((a.0 - b.0).abs() <= TOLERANCE && (a.1 - b.1).abs() <= TOLERANCE, "{a:?} vs Swift {b:?}");
            }
        }
    }
}

fn spot(text: &str, x: f64, y: f64) -> String {
    format!("{text} @ {:.3},{:.3}", x, y)
}

fn messages(report: &Value) -> Vec<String> {
    let mut found: Vec<String> = report["lists"]["every_course"]
        .as_array()
        .unwrap()
        .iter()
        .map(|merged| {
            let first = &merged["findings"][0];
            spot(first["message"].as_str().unwrap(), first["location"]["x"].as_f64().unwrap_or(f64::NAN), first["location"]["y"].as_f64().unwrap_or(f64::NAN))
        })
        .collect();
    found.sort();
    found
}

fn swift_messages(scene: &Value) -> Vec<String> {
    let mut found: Vec<String> = scene["courses"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|course| course["findings"].as_array().unwrap().iter())
        .map(|finding| spot(finding["message"].as_str().unwrap(), finding["location"]["x"].as_f64().unwrap(), finding["location"]["y"].as_f64().unwrap()))
        .collect();
    found.sort();
    found
}

#[test]
fn the_check_finds_what_swift_found_on_the_shifted_map() {
    let shifted = scene("crossing/shifted-map");
    let event = event_with_map(&shifted, transform(&shifted["features"][0]["toReference"]));
    let report = every_course_report_with(&event, &FontLibrary::latin_only(), &underlays_reading("crossing-map.ocd"));
    assert_eq!(messages(&report), swift_messages(&shifted));
    assert_eq!(report["lists"]["every_course"].as_array().map(Vec::len), Some(2));
}

#[test]
fn registering_the_underlay_changes_what_the_check_finds() {
    let shifted = scene("crossing/shifted-map");
    let identity = AffineTransform2D { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 };
    let fonts = FontLibrary::latin_only();
    let without = every_course_report_with(&event_with_map(&shifted, identity), &fonts, &CheckUnderlays::new());
    let unregistered = every_course_report_with(&event_with_map(&shifted, identity), &fonts, &underlays_reading("crossing-map.ocd"));
    let registered = every_course_report_with(&event_with_map(&shifted, transform(&shifted["features"][0]["toReference"])), &fonts, &underlays_reading("crossing-map.ocd"));
    assert_eq!(without["lists"]["every_course"].as_array().map(Vec::len), Some(0));
    assert_ne!(messages(&unregistered), messages(&registered));
    assert_eq!(messages(&registered), swift_messages(&shifted));
}

#[test]
fn the_sheet_notices_see_the_north_line_symbols_of_the_underlays() {
    let shifted = scene("crossing/shifted-map");
    let event = event_with_map(&shifted, transform(&shifted["features"][0]["toReference"]));
    let symbols = underlays_reading("crossing-map.ocd").north_line_symbols(&event);
    assert_eq!(symbols.codes.keys().collect::<Vec<_>>(), vec![&UnderlayID::new("MAP")]);
    let mut other = CheckUnderlays::new();
    other.add_other("MAP");
    let raster = other.north_line_symbols(&event);
    assert!(raster.codes[&UnderlayID::new("MAP")].is_empty());
    assert!(CheckUnderlays::new().north_line_symbols(&event).codes.is_empty());
}
