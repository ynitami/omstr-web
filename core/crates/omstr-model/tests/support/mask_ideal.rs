#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_path::{Path, Point};

use super::golden_shapes::outline;
use super::mask_oracle::MaskOracle;
use omstr_model::mask_generation::MaskGeometry;

pub const IDEAL_BOUNDARY: f64 = 0.005;
pub const CUBIC_CIRCLE_RADIAL_ERROR: f64 = 2.8e-4;

pub fn farthest_from_the_ideal(path: &Path, margin: impl Fn(Point) -> f64) -> f64 {
    outline(path).iter().flat_map(|line| line.points.iter()).map(|p| margin(*p).abs()).fold(0.0, f64::max)
}

pub fn open_ends(path: &Path) -> Vec<Point> {
    outline(path)
        .iter()
        .filter(|line| !line.closed)
        .flat_map(|line| [line.points[0], line.points[line.points.len() - 1]])
        .collect()
}

pub fn region_off_the_ideal(oracle: &MaskOracle, key: &str, path: &Path) -> f64 {
    match key {
        "whiteRange" => farthest_from_the_ideal(path, |p| oracle.range_boundary_distance(p)),
        "visibleArea" => farthest_from_the_ideal(path, |p| oracle.visible_margin(p)),
        "keptClear" => farthest_from_the_ideal(path, |p| oracle.kept_margin(p)),
        "white" => farthest_from_the_ideal(path, |p| oracle.white_boundary_distance(p)),
        other => panic!("no ideal boundary for {other}"),
    }
}

pub fn ideal_tolerance(oracle: &MaskOracle, key: &str) -> f64 {
    match key {
        "whiteRange" | "white" => IDEAL_BOUNDARY.max(CUBIC_CIRCLE_RADIAL_ERROR * oracle.largest_white_circle()),
        _ => IDEAL_BOUNDARY,
    }
}

pub fn region_ideal_differences(oracle: &MaskOracle, geometry: &MaskGeometry) -> Vec<String> {
    [
        ("whiteRange", &geometry.white_range),
        ("visibleArea", &geometry.visible_area),
        ("keptClear", &geometry.kept_clear),
        ("white", &geometry.white),
    ]
    .into_iter()
    .filter_map(|(key, path)| {
        let distance = region_off_the_ideal(oracle, key, path);
        let tolerance = ideal_tolerance(oracle, key);
        (distance > tolerance).then(|| format!("Rust's {key} is {distance} off the ideal boundary, over {tolerance}"))
    })
    .collect()
}

pub fn edge_off_its_section(oracle: &MaskOracle, section: usize, edge: &Path) -> f64 {
    farthest_from_the_ideal(edge, |p| oracle.margin(p, &oracle.sections[section]))
}

pub fn edge_ends_off_the_neighbours(oracle: &MaskOracle, section: usize, edge: &Path) -> f64 {
    open_ends(edge).into_iter().map(|p| oracle.neighbour_boundary_distance(p, section)).fold(0.0, f64::max)
}

pub fn edge_ideal_differences(oracle: &MaskOracle, section: usize, name: &str, edge: &Path) -> Vec<String> {
    let mut differences = Vec::new();
    let along = edge_off_its_section(oracle, section, edge);
    if along > IDEAL_BOUNDARY {
        differences.push(format!("Rust's corridor edge {name} is {along} off its section's ideal boundary"));
    }
    let ends = edge_ends_off_the_neighbours(oracle, section, edge);
    if ends > IDEAL_BOUNDARY {
        differences.push(format!("Rust's corridor edge {name} ends {ends} off a neighbour's ideal boundary"));
    }
    differences
}

pub enum SwiftSide {
    Outline,
    EdgeBody,
    EdgeEnds,
    NotMeasured,
}

pub struct SwiftDeparture {
    pub limit: f64,
    pub swift_off_the_ideal: (f64, f64),
    pub measured_on: SwiftSide,
    pub reason: &'static str,
}

pub const EDGE_OFF: SwiftDeparture = SwiftDeparture {
    limit: 0.15,
    swift_off_the_ideal: (0.058, 0.125),
    measured_on: SwiftSide::EdgeBody,
    reason: "Swift's corridor edge runs 0.058 to 0.125 mm off its section's ideal boundary along a stretch, where Rust's stays within 0.005 mm; Hausdorff distance up to 0.148 mm; cause not confirmed",
};

pub const EDGE_ENDS: SwiftDeparture = SwiftDeparture {
    limit: 0.11,
    swift_off_the_ideal: (0.036, 0.058),
    measured_on: SwiftSide::EdgeEnds,
    reason: "Swift's corridor edge ends 0.036 to 0.058 mm off the neighbour's ideal boundary, where Rust's ends within 0.005 mm, so the ends move along the edge by up to 0.109 mm; cause not confirmed",
};

pub fn departure_differences(part: &str, departure: &SwiftDeparture, normal_fails: bool, measured: f64, swift_off: f64) -> Vec<String> {
    let mut differences = Vec::new();
    if !normal_fails {
        differences.push(format!("{part} is listed as an exception but matches Swift"));
    }
    if measured > departure.limit {
        differences.push(format!("{part}: {measured} over the exception's limit {} ({})", departure.limit, departure.reason));
    }
    let (low, high) = departure.swift_off_the_ideal;
    if !matches!(departure.measured_on, SwiftSide::NotMeasured) && !(low..=high).contains(&swift_off) {
        differences.push(format!("{part}: Swift is {swift_off} off the ideal, outside {low} to {high} ({})", departure.reason));
    }
    differences
}
