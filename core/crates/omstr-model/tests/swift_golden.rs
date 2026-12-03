mod support;

use std::collections::BTreeSet;
use std::path::Path;

use omstr_model::geodesy::{CoordinateSystemCatalog, Ellipsoid, GeographicCoordinate, GridCoordinate, TransverseMercator};
use omstr_model::project_format::{ProjectFormat, ProjectFormatError};
use serde_json::Value;
use support::*;

fn swift_description(error: &ProjectFormatError) -> String {
    match error {
        ProjectFormatError::NotAProject => "notAProject".to_string(),
        ProjectFormatError::MissingVersion => "missingVersion".to_string(),
        ProjectFormatError::NewerVersion { found, supported } => format!("newerVersion(found: {found}, supported: {supported})"),
        ProjectFormatError::MissingMigration { from } => format!("missingMigration(from: {from})"),
        other => format!("no Swift notation for {other:?}"),
    }
}

fn file_stems(folder: &Path, extension: &str) -> BTreeSet<String> {
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .map(|entry| entry.expect("readable folder entry").path())
                .filter(|path| path.extension().and_then(|found| found.to_str()) == Some(extension))
                .map(|path| path.file_stem().expect("a file name").to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn every_swift_format_sample_reads_to_the_same_normalized_json() {
    let decoded_folder = project_format_fixtures().join("decoded");
    let refused_folder = project_format_fixtures().join("refused");
    let decoded = file_stems(&decoded_folder, "json");
    let refused = file_stems(&refused_folder, "txt");
    let compared: BTreeSet<String> = decoded.union(&refused).cloned().collect();
    assert_eq!(compared, input_folders().into_iter().collect::<BTreeSet<_>>());
    assert!(decoded.is_disjoint(&refused));

    for folder in input_folders() {
        match ProjectFormat::decode(&sample_bytes(&folder)) {
            Ok(event) => {
                assert!(decoded.contains(&folder), "{folder} reads in Rust but Swift refused it");
                let rust: Value = serde_json::from_slice(&ProjectFormat::encode(&event).expect("encodable event")).expect("valid JSON");
                let swift: Value =
                    serde_json::from_slice(&std::fs::read(decoded_folder.join(format!("{folder}.json"))).expect("a decoded golden"))
                        .expect("valid JSON");
                if let Some(difference) = first_difference(&rust, &swift, "") {
                    panic!("{folder}: {difference}");
                }
            }
            Err(error) => {
                assert!(refused.contains(&folder), "{folder} is refused in Rust with {error:?} but Swift read it");
                let swift = std::fs::read_to_string(refused_folder.join(format!("{folder}.txt"))).expect("a refused golden");
                assert_eq!(swift_description(&error), swift.trim_end_matches('\n'), "{folder}");
            }
        }
    }
}

fn number(object: &Value, key: &str) -> f64 {
    object[key].as_f64().unwrap_or_else(|| panic!("a number at {key}"))
}

fn projection_of(point: &Value) -> TransverseMercator {
    let projection = &point["projection"];
    let built = TransverseMercator {
        ellipsoid: Ellipsoid {
            semi_major_axis: number(projection, "semiMajorAxis"),
            inverse_flattening: number(projection, "inverseFlattening"),
        },
        latitude_of_origin: number(projection, "latitudeOfOrigin"),
        central_meridian: number(projection, "centralMeridian"),
        scale_factor: number(projection, "scaleFactor"),
        false_easting: number(projection, "falseEasting"),
        false_northing: number(projection, "falseNorthing"),
    };
    if let Some(epsg) = projection["epsg"].as_i64() {
        let catalog = CoordinateSystemCatalog::bundled();
        let system = catalog.system(epsg).unwrap_or_else(|| panic!("EPSG:{epsg} in the catalog"));
        assert_eq!(catalog.projection(system), built, "EPSG:{epsg}");
    }
    built
}

fn ulps(a: f64, b: f64) -> u64 {
    let ordered = |value: f64| {
        let bits = value.to_bits() as i64;
        if bits < 0 { i64::MIN - bits } else { bits }
    };
    ordered(a).abs_diff(ordered(b))
}

#[derive(Default)]
struct LargestDifference {
    degrees: f64,
    degree_ulps: u64,
    metres: f64,
    metre_ulps: u64,
}

#[test]
fn agency_check_points_project_the_same_as_swift() {
    let path = repository().join("fixtures/geodesy/agency-check-points.json");
    let golden: Value = serde_json::from_slice(&std::fs::read(&path).expect("the geodesy golden")).expect("valid JSON");
    let points = golden["points"].as_array().expect("a points array");
    assert_eq!(points.len(), 11);
    let mut largest = LargestDifference::default();
    for (index, point) in points.iter().enumerate() {
        let projection = projection_of(point);
        match point["direction"].as_str() {
            Some("forward") => {
                let grid = projection.grid(GeographicCoordinate::new(number(point, "latitude"), number(point, "longitude")));
                for (rust, key) in [(grid.easting, "easting"), (grid.northing, "northing")] {
                    let swift = number(point, key);
                    let difference = (rust - swift).abs();
                    assert!(difference <= 2e-15 * swift.abs().max(1.0), "point {index} {key}: {rust} != {swift}");
                    largest.metres = largest.metres.max(difference);
                    largest.metre_ulps = largest.metre_ulps.max(ulps(rust, swift));
                }
            }
            Some("inverse") => {
                let geographic = projection.geographic(GridCoordinate::new(number(point, "easting"), number(point, "northing")));
                for (rust, key) in [(geographic.latitude, "latitude"), (geographic.longitude, "longitude")] {
                    let swift = number(point, key);
                    let difference = (rust - swift).abs();
                    assert!(difference <= 1e-12, "point {index} {key}: {rust} != {swift}");
                    largest.degrees = largest.degrees.max(difference);
                    largest.degree_ulps = largest.degree_ulps.max(ulps(rust, swift));
                }
            }
            other => panic!("point {index} has direction {other:?}"),
        }
    }
    println!(
        "largest difference: {:e} degrees ({} ulps), {:e} metres ({} ulps)",
        largest.degrees, largest.degree_ulps, largest.metres, largest.metre_ulps
    );
}

#[path = "support/relay_cases.rs"]
mod relay_cases;

fn compared_relay_cases() -> Vec<relay_cases::RelayCase> {
    let loaded = relay_cases::relay_cases();
    assert_eq!(loaded.limit, omstr_model::forking::ForkingLimits::VARIATIONS_PER_COURSE);
    assert_eq!(loaded.cases.iter().map(|case| case.seed).collect::<Vec<_>>(), (1..=400).collect::<Vec<u64>>());
    let (kept, skipped): (Vec<_>, Vec<_>) = loaded.cases.into_iter().partition(|case| case.round_trips);
    for case in &skipped {
        eprintln!("seed {} does not round-trip in Swift and is left out of the comparison", case.seed);
    }
    kept
}

#[test]
fn every_relay_case_enumerates_the_same_variations_as_swift() {
    for case in compared_relay_cases() {
        let rust = relay_cases::course_records(&case.event);
        if let Some(difference) = first_difference(&rust, &case.golden["courses"], "/courses") {
            panic!("seed {}: {difference}", case.seed);
        }
    }
}

#[test]
fn every_relay_case_gives_the_same_outcomes_as_swift() {
    for case in compared_relay_cases() {
        for (key, rust) in relay_cases::outcomes(&case) {
            if let Some(difference) = first_difference(&rust, &case.golden[&key], &format!("/{key}")) {
                panic!("seed {}: {difference}", case.seed);
            }
        }
    }
}

#[path = "support/forking_scenes.rs"]
mod forking_scenes;

#[test]
fn forking_scenes_enumerate_and_summarize_the_same_as_swift() {
    let scenes = forking_scenes::scenes();
    assert_eq!(scenes.iter().map(|scene| scene.name.as_str()).collect::<Vec<_>>(), ["sample", "long", "butterfly", "nested", "many"]);
    let mut lengths = forking_scenes::LengthComparison::default();
    for scene in &scenes {
        assert!(scene.round_trips, "{} does not round-trip in Swift", scene.name);
        let golden_courses = scene.golden["courses"].as_array().expect("courses");
        assert_eq!(golden_courses.len(), scene.event.courses.len(), "{}", scene.name);
        for (course, golden) in scene.event.courses.iter().zip(golden_courses) {
            let place = format!("{}/{}", scene.name, course.id.raw_value());
            let measured = forking_scenes::measured_course(&scene.event, course);
            if let Some(difference) = first_difference(&measured.record, &forking_scenes::golden_without_lengths(golden), "") {
                panic!("{place}: {difference}");
            }
            let golden_summaries = golden["summaries"].as_array().expect("summaries");
            assert_eq!(measured.summaries.len(), golden_summaries.len(), "{place}");
            for (index, (summary, expected)) in measured.summaries.iter().zip(golden_summaries).enumerate() {
                let at = format!("{place}/summaries/{index}");
                if let Some(difference) = first_difference(&summary.record, &forking_scenes::golden_summary_without_lengths(expected), "") {
                    panic!("{at}: {difference}");
                }
                for (leg, (measured_leg, expected_leg)) in summary.legs.iter().zip(expected["legs"].as_array().expect("legs")).enumerate() {
                    lengths.compare(measured_leg, &expected_leg["length"], &format!("{at}/legs/{leg}/length")).unwrap_or_else(|message| panic!("{message}"));
                }
                lengths.compare(&summary.total, &expected["length"], &format!("{at}/length")).unwrap_or_else(|message| panic!("{message}"));
            }
        }
    }
    assert!(lengths.within_tolerance > 0);
    eprintln!("lengths compared bit for bit: {}, within a relative 1e-9 along a path: {}", lengths.exact, lengths.within_tolerance);
}
