#[path = "support/golden.rs"]
mod golden;

use golden::{
    feature_kind, feature_rings, finding_value, fixture, list, map_features, number, same_json, scene_event, text,
};
use omstr_model::event::{Course, Event, RuleSetReference};
use omstr_ocad::OcadCoordinate;
use omstr_path::{Point, SegmentedPath};
use omstr_rules::forking_checker::format_whole;
use omstr_rules::{ControlChecker, CrossingChecker, ForkingChecker, MapFeature, OcadOutline, RuleFinding, RuleSet};
use serde_json::{json, Value};

const POINT_TOLERANCE: f64 = 1e-9;
const LOCATION_TOLERANCE: f64 = 1e-6;
const LENGTH_TOLERANCE: f64 = 1e-6;

struct Unverified {
    scene: &'static str,
    item: &'static str,
    reason: &'static str,
}

const UNVERIFIED: &[Unverified] = &[];

fn outstanding(scene: &str, differences: Vec<String>) -> Vec<String> {
    differences
        .into_iter()
        .filter(|difference| !UNVERIFIED.iter().any(|entry| entry.scene == scene && difference.starts_with(entry.item) && !entry.reason.is_empty()))
        .map(|difference| format!("{scene}: {difference}"))
        .collect()
}

fn point_differences(label: &str, expected: &[Value], actual: &[Point], tolerance: f64) -> Vec<String> {
    if expected.len() != actual.len() {
        return vec![format!("{label}: {} points, Swift {}", actual.len(), expected.len())];
    }
    expected
        .iter()
        .zip(actual)
        .enumerate()
        .filter(|(_, (e, a))| (number(&e["x"]) - a.x).abs() > tolerance || (number(&e["y"]) - a.y).abs() > tolerance)
        .map(|(i, (e, a))| format!("{label}: point {i} ({}, {}), Swift ({}, {})", a.x, a.y, e["x"], e["y"]))
        .collect()
}

fn ring_differences(label: &str, expected: &[Value], actual: &[Vec<Point>]) -> Vec<String> {
    if expected.len() != actual.len() {
        return vec![format!("{label}: {} rings, Swift {}", actual.len(), expected.len())];
    }
    expected
        .iter()
        .zip(actual)
        .enumerate()
        .flat_map(|(i, (e, a))| point_differences(&format!("{label} ring {i}"), list(e), a, POINT_TOLERANCE))
        .collect()
}

fn feature_differences(expected: &[Value], actual: &[MapFeature]) -> Vec<String> {
    if expected.len() != actual.len() {
        return vec![format!("features: {} features, Swift {}", actual.len(), expected.len())];
    }
    let mut differences = Vec::new();
    for (i, (e, a)) in expected.iter().zip(actual).enumerate() {
        let origin = match &a.origin {
            omstr_rules::FeatureOrigin::Underlay { isom, symbol } => json!({"isom": isom, "symbol": symbol}),
            omstr_rules::FeatureOrigin::Special { .. } => Value::Null,
        };
        let swift = json!({"isom": e["isom"], "symbol": e["symbol"]});
        if origin != swift || feature_kind(a) != text(&e["kind"]) {
            differences.push(format!("features: feature {i} is {origin} {}, Swift {swift} {}", feature_kind(a), e["kind"]));
            continue;
        }
        differences.extend(ring_differences(&format!("features: feature {i}"), list(&e["rings"]), &feature_rings(a)));
    }
    differences
}

#[test]
fn every_swift_underlay_feature_matches() {
    let swift = fixture("features.json");
    let mut differences = Vec::new();
    for map in list(&swift["maps"]) {
        let name = text(&map["name"]);
        differences.extend(outstanding(name, feature_differences(list(&map["features"]), &map_features(map))));
    }
    for scene in list(&swift["rings"]) {
        let coordinates: Vec<OcadCoordinate> = list(&scene["coordinates"])
            .iter()
            .map(|c| {
                let field = |key: &str| c[key].as_i64().expect("an integer") as i32;
                OcadCoordinate::from_hundredths(field("x"), field("y"), field("xFlags"), field("yFlags"))
            })
            .collect();
        let name = text(&scene["name"]);
        differences.extend(outstanding(name, ring_differences("rings", list(&scene["rings"]), &OcadOutline::rings(&coordinates))));
    }
    assert!(list(&swift["maps"]).len() >= 5 && list(&swift["rings"]).len() >= 10);
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

fn finding_differences(label: &str, expected: &[Value], actual: &[RuleFinding]) -> Vec<String> {
    if expected.len() != actual.len() {
        let messages: Vec<&str> = actual.iter().map(|finding| finding.message.as_str()).collect();
        let swift: Vec<&str> = expected.iter().map(|finding| text(&finding["message"])).collect();
        return vec![format!("{label}: {} findings {messages:?}, Swift {} {swift:?}", actual.len(), expected.len())];
    }
    let mut differences = Vec::new();
    for (i, (e, a)) in expected.iter().zip(actual).enumerate() {
        let mut ours = finding_value(a);
        let location = ours["location"].take();
        let mut swift = e.clone();
        let swift_location = swift["location"].take();
        if !same_json(&ours, &swift) {
            differences.push(format!("{label}: finding {i} {ours}, Swift {swift}"));
        }
        differences.extend(point_differences(
            &format!("{label}: finding {i} location"),
            &[swift_location],
            &[Point::new(number(&location["x"]), number(&location["y"]))],
            LOCATION_TOLERANCE,
        ));
    }
    differences
}

fn length_difference(label: &str, expected: &Value, actual: Option<f64>) -> Option<String> {
    match (expected.as_f64(), actual) {
        (None, None) => None,
        (Some(e), Some(a)) if (e - a).abs() <= LENGTH_TOLERANCE => None,
        _ => Some(format!("{label}: {actual:?}, Swift {expected}")),
    }
}

fn leg_differences(event: &Event, course: &Course, expected: &[Value]) -> Vec<String> {
    let legs = event.legs_in_order(course);
    if legs.len() != expected.len() {
        return vec![format!("{} legs: {}, Swift {}", course.id.raw_value(), legs.len(), expected.len())];
    }
    let mut differences = Vec::new();
    for ((a, b), e) in legs.iter().zip(expected) {
        let label = format!("legs {}-{}", a.id.raw_value(), b.id.raw_value());
        if text(&e["from"]) != a.id.raw_value() || text(&e["to"]) != b.id.raw_value() {
            differences.push(format!("{label}: Swift {}-{}", e["from"], e["to"]));
            continue;
        }
        let ends = (event.control(&a.control_id), event.control(&b.control_id), event.leg_path(&a.control_id, &b.control_id, &course.id));
        let (drawn, measured) = match ends {
            (Some(from), Some(to), Some(path)) => {
                let along = event.leg(&a.control_id, &b.control_id, &course.id).is_some_and(|leg| leg.measures_along_path());
                let measured = if along { path.length() } else { SegmentedPath::straight(from.position.point(), to.position.point()).length() };
                (Some(path.length()), Some(measured))
            }
            _ => (None, None),
        };
        differences.extend(length_difference(&format!("{label} drawn"), &e["drawnLength"], drawn));
        differences.extend(length_difference(&format!("{label} measured"), &e["measuredLength"], measured));
    }
    differences
}

fn branch_length_differences(event: &Event, course: &Course, expected: &[Value]) -> Vec<String> {
    let forks = event.forks_in_tree(course);
    if forks.len() != expected.len() {
        return vec![format!("branch lengths of {}: {} forks, Swift {}", course.id.raw_value(), forks.len(), expected.len())];
    }
    let mut differences = Vec::new();
    for (fork, e) in forks.iter().zip(expected) {
        let label = format!("branch lengths of {} {}", course.id.raw_value(), fork.raw_value());
        if text(&e["fork"]) != fork.raw_value() {
            differences.push(format!("{label}: Swift {}", e["fork"]));
            continue;
        }
        match (event.branch_lengths(fork, course), e["branches"].as_array()) {
            (None, None) => {}
            (Some(lengths), Some(swift)) if lengths.len() == swift.len() => {
                for (length, s) in lengths.iter().zip(swift) {
                    if length.branch.raw_value() != text(&s["branch"]) {
                        differences.push(format!("{label}: branch {}, Swift {}", length.branch.raw_value(), s["branch"]));
                    }
                    differences.extend(length_difference(&format!("{label} millimetres"), &s["millimetres"], Some(length.length.millimetres)));
                    differences.extend(length_difference(&format!("{label} metres"), &s["metres"], Some(length.length.metres)));
                }
            }
            (lengths, swift) => differences.push(format!("{label}: {lengths:?}, Swift {swift:?}")),
        }
    }
    differences
}

fn scene_differences(scene: &Value) -> Vec<String> {
    let event = scene_event(scene);
    let mut differences = Vec::new();
    let reference = RuleSetReference::new(text(&scene["ruleSet"]["id"]), scene["ruleSet"]["version"].as_i64().expect("a version"));
    if reference != event.rule_set {
        differences.push(format!("rule set {:?}, Swift {reference:?}", event.rule_set));
    }
    let rule_set = RuleSet::bundled(&event.rule_set).expect("the scene's rule set is bundled");
    let features: Vec<MapFeature> = scene["features"].as_array().map(|maps| maps.iter().flat_map(golden::map_features).collect()).unwrap_or_default();
    let crossing = CrossingChecker::new(rule_set.clone(), features);
    let control = ControlChecker::new(rule_set.clone());
    let forking = ForkingChecker::new(&rule_set);
    if scene["hasForkingChecker"].as_bool() != Some(forking.is_some()) {
        differences.push(format!("forking checker {}, Swift {}", forking.is_some(), scene["hasForkingChecker"]));
    }
    let mut expected = list(&scene["courses"]).iter();
    for course in &event.courses {
        let mut runs: Vec<(&str, Vec<RuleFinding>)> =
            vec![("crossing", crossing.check(&event, course)), ("control", control.check(&event, course))];
        if let Some(forking) = &forking {
            runs.push(("forking", forking.check(&event, course)));
        }
        for (checker, findings) in runs {
            let Some(swift) = expected.next() else {
                differences.push(format!("{} {checker}: Swift has no entry", course.id.raw_value()));
                continue;
            };
            let label = format!("{} {checker}", course.id.raw_value());
            if text(&swift["course"]) != course.id.raw_value() || text(&swift["checker"]) != checker {
                differences.push(format!("{label}: Swift entry {} {}", swift["course"], swift["checker"]));
                continue;
            }
            differences.extend(finding_differences(&label, list(&swift["findings"]), &findings));
            if checker == "crossing" {
                differences.extend(leg_differences(&event, course, list(&swift["legs"])));
            }
            if checker == "forking" {
                differences.extend(branch_length_differences(&event, course, list(&swift["branchLengths"])));
            }
        }
    }
    if expected.next().is_some() {
        differences.push("Swift has more course entries".to_string());
    }
    differences
}

#[test]
fn every_swift_finding_matches() {
    let swift = fixture("findings.json");
    let scenes = list(&swift["scenes"]);
    let mut differences = Vec::new();
    for scene in scenes {
        assert_eq!(scene["roundTrips"], Value::Bool(true), "{}", scene["name"]);
        differences.extend(outstanding(text(&scene["name"]), scene_differences(scene)));
    }
    let groups: std::collections::BTreeSet<&str> = scenes.iter().map(|scene| text(&scene["group"])).collect();
    assert_eq!(groups.into_iter().collect::<Vec<_>>(), ["control", "crossing", "forking", "sample"]);
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn the_bundled_rule_sets_match_swift() {
    let swift = fixture("rule-sets.json");
    let bundled: Vec<Value> = RuleSet::bundled_references()
        .iter()
        .map(|reference| serde_json::to_value(RuleSet::bundled(reference).expect("bundled")).expect("serializable"))
        .collect();
    assert_eq!(bundled.len(), list(&swift["bundled"]).len());
    for (ours, theirs) in bundled.iter().zip(list(&swift["bundled"])) {
        assert!(same_json(ours, theirs), "{ours}\n{theirs}");
    }
    for missing in list(&swift["missing"]) {
        let reference = RuleSetReference::new(text(&missing["reference"]["id"]), missing["reference"]["version"].as_i64().expect("a version"));
        assert_eq!(RuleSet::bundled(&reference).expect_err("missing").message(), text(&missing["message"]));
    }
    for newest in list(&swift["newest"]) {
        let reference = RuleSetReference::new(text(&newest["replacing"]["id"]), newest["replacing"]["version"].as_i64().expect("a version"));
        let ours = RuleSet::newest_bundled(&reference).map_or(Value::Null, |found| json!({"id": found.id, "version": found.version}));
        assert_eq!(ours, newest["newest"], "{reference:?}");
    }

    let formats = list(&fixture("number-formats.json")["formats"]).to_vec();
    assert!(formats.len() >= 10);
    for format in formats {
        let value = number(&format["value"]);
        assert_eq!(format_whole(value), text(&format["percentZero"]), "{value}");
        assert_eq!(value.round() as i64, format["rounded"].as_i64().expect("an integer"), "{value}");
    }
}
