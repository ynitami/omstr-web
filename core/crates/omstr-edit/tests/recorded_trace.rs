use omstr_edit::leg_trace::{ControlCircle, TraceTolerance};
use omstr_edit::trace_record::{RecordedAt, TraceRecord};
use omstr_model::primitives::MapPoint;

fn folder() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/traces")
}

fn recorded_files() -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .collect();
    files.sort();
    files
}

#[test]
fn every_recorded_trace_fits_within_its_expected_bend_count() {
    let files = recorded_files();
    assert!(!files.is_empty());
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let record = TraceRecord::decode(&std::fs::read(&file).unwrap()).unwrap();
        let expected = record.expected_bends.unwrap_or_else(|| panic!("{name}"));
        let fits = record.trace().fitted().unwrap_or_else(|| panic!("{name}"));
        let count = fits[record.tolerance.unwrap_or(TraceTolerance::Normal)].bends.len() as i64;
        assert!(expected.contains(count), "{name}: {count} bends, expected {}...{}", expected.min, expected.max);
    }
}

#[test]
fn a_record_round_trips_through_json_and_moves_its_points_with_the_start_circle() {
    let record = TraceRecord::new(
        vec![MapPoint::new(0.0, 0.0), MapPoint::new(5.0, 1.0), MapPoint::new(10.0, 0.0)],
        0.35,
        100.0,
        RecordedAt::from_seconds_since_1970(1_800_000_000.0),
        ControlCircle::new(MapPoint::new(0.0, 0.0), 2.0),
        ControlCircle::new(MapPoint::new(10.0, 0.0), 2.0),
    );
    assert_eq!(TraceRecord::decode(&record.encoded().unwrap()).unwrap(), record);
    let moved = record.trace_between(
        ControlCircle::new(MapPoint::new(100.0, -50.0), 3.0),
        ControlCircle::new(MapPoint::new(120.0, -50.0), 3.0),
    );
    assert_eq!(moved.points, vec![MapPoint::new(100.0, -50.0), MapPoint::new(105.0, -49.0), MapPoint::new(110.0, -50.0)]);
    assert_eq!(moved.end.center, MapPoint::new(120.0, -50.0));
    assert!(record.file_name().starts_with("trace-"));
    assert!(record.file_name().ends_with(".json"));
    assert!(!record.file_name().contains(':'));
}

#[test]
fn a_record_names_its_file_by_the_utc_time() {
    let mut record = TraceRecord::new(
        vec![MapPoint::new(0.0, 0.0)],
        0.35,
        100.0,
        RecordedAt::from_seconds_since_1970(1_800_000_000.25),
        ControlCircle::new(MapPoint::new(0.0, 0.0), 2.0),
        ControlCircle::new(MapPoint::new(10.0, 0.0), 2.0),
    );
    assert_eq!(record.file_name(), "trace-2027-01-15T080000-250.json");
    record.recorded_at = RecordedAt::from_seconds_since_1970(1_764_547_200.5);
    assert_eq!(record.file_name(), "trace-2025-12-01T000000-500.json");
}

#[test]
fn the_synthetic_record_keeps_its_keys_and_reads_dates_with_an_offset() {
    let data = std::fs::read(folder().join("synthetic-s-curve.json")).unwrap();
    let record = TraceRecord::decode(&data).unwrap();
    assert_eq!(record.recorded_at, RecordedAt::from_seconds_since_1970(1_796_083_200.0));
    assert_eq!(record.tolerance, Some(TraceTolerance::Normal));
    assert_eq!(record.points.len(), 241);
    let text = String::from_utf8(data).unwrap().replace("2026-12-01T00:00:00Z", "2026-12-01T09:00:00+09:00");
    assert_eq!(TraceRecord::decode(text.as_bytes()).unwrap(), record);
    let without_options = String::from_utf8(record.encoded().unwrap()).unwrap();
    let mut bare = record.clone();
    bare.expected_bends = None;
    bare.tolerance = None;
    let bare_text = String::from_utf8(bare.encoded().unwrap()).unwrap();
    assert!(without_options.contains("\"expectedBends\" : {"));
    assert!(!bare_text.contains("expectedBends"));
    assert!(!bare_text.contains("tolerance"));
    assert_eq!(TraceRecord::decode(bare_text.as_bytes()).unwrap(), bare);
}
