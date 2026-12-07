#[path = "support/synthetic_map.rs"]
mod synthetic_map;

use std::collections::HashMap;

use omstr_export::north_line_detector::{NorthLineDetector, StraightPiece};
use omstr_ocad::OcadFile;
use omstr_path::Point;
use synthetic_map::{BEARING_LINES, BLACK_NORTH_LINE, BLACK_ROAD, BLUE_NORTH_LINE, BLUE_SHORT_LINES, UNEVEN_PARALLELS};

#[test]
fn picks_the_evenly_spaced_long_lines_and_ignores_short_or_uneven_ones() {
    let file = synthetic_map::ocad_file();
    let detector = NorthLineDetector::default();
    assert_eq!(detector.north_line_symbols(&file), vec![BLACK_NORTH_LINE, BLUE_NORTH_LINE]);
    let candidates: HashMap<i64, _> = detector.candidates(&file).into_iter().map(|candidate| (candidate.symbol_number, candidate)).collect();
    assert_eq!(candidates[&BLACK_NORTH_LINE].tracks, 4);
    assert!((candidates[&BLACK_NORTH_LINE].spacing_millimetres.expect("spaced") - 30.0).abs() <= 0.01);
    assert_eq!(candidates[&BLUE_NORTH_LINE].tracks, 4);
    assert!(!candidates[&BLUE_SHORT_LINES].is_north_line);
    assert!(!candidates[&BEARING_LINES].is_north_line);
    let uneven = &candidates[&UNEVEN_PARALLELS];
    assert_eq!(uneven.tracks, 4);
    assert!(!uneven.is_north_line);
    assert!(!candidates[&BLACK_ROAD].is_north_line);
}

#[test]
#[ignore = "needs OMSTR_MAP pointing at the subject map"]
fn the_subject_map_gives_the_black_and_blue_north_lines_only() {
    let path = std::env::var("OMSTR_MAP").expect("OMSTR_MAP is set");
    let file = OcadFile::parse(&std::fs::read(path).expect("the map reads")).expect("the map parses");
    let detector = NorthLineDetector::default();
    let codes: std::collections::BTreeSet<String> = detector.candidates(&file).into_iter().filter(|candidate| candidate.is_north_line).map(|candidate| candidate.code).collect();
    assert_eq!(codes, ["601.0", "601.1"].map(String::from).into_iter().collect());
    for ignored in ["601.2", "601.5", "601.9", "601.10"] {
        assert!(!codes.contains(ignored));
    }
}

#[test]
fn the_detector_keeps_the_nine_defaults_of_the_swift_version() {
    let detector = NorthLineDetector::default();
    assert_eq!(detector.minimum_piece_length, 5.0);
    assert_eq!(detector.straightness, 0.98);
    assert_eq!(detector.direction_tolerance, 2.0);
    assert_eq!(detector.track_tolerance, 0.5);
    assert_eq!(detector.minimum_tracks, 3);
    assert_eq!(detector.minimum_spacing, 5.0);
    assert_eq!(detector.spacing_tolerance, 0.15);
    assert_eq!(detector.aligned_share, 0.8);
    assert_eq!(detector.maximum_tilt_from_map_up, 20.0);
}

#[test]
fn of_two_equally_heavy_directions_the_dominant_one_is_the_first() {
    let detector = NorthLineDetector::default();
    let piece = |direction: f64| StraightPiece { length: 10.0, direction, midpoint: Point::ZERO };
    assert_eq!(detector.dominant_direction(&[piece(80.0), piece(100.0)]), Some(80.0));
    assert_eq!(detector.dominant_direction(&[piece(100.0), piece(80.0)]), Some(100.0));
    assert_eq!(detector.dominant_direction(&[piece(80.0), piece(100.0), piece(101.0)]), Some(100.0));
    assert_eq!(detector.dominant_direction(&[]), None);
}
