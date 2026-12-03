#[path = "support/golden_shapes.rs"]
mod golden_shapes;
#[path = "support/mask_cases.rs"]
mod mask_cases;
#[path = "support/mask_oracle.rs"]
mod mask_oracle;
#[path = "support/swift_event.rs"]
mod swift_event;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code)]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use golden_shapes::{line_difference, number_difference, outline, region_difference, swift_path, BOOLEAN_HAUSDORFF};
use mask_cases::{cases, SwiftMaskCase, RANDOM_CORRIDORS, RANDOM_COURSES, RANDOM_EDITS};
use mask_oracle::{MaskOracle, SplitMix64};
use omstr_path::{Fill, Path, Point};
use serde_json::Value;

const ROUND_STROKES: &str = "Swift's outline of a round cap or join (CoreGraphics stroking) sits about 0.11 mm off the ideal boundary, where Rust's sits within 0.005 mm; not the W0b sliver or tail kind";
const EDGE_ENDS: &str = "Swift cuts the corridor edge with neighbours whose round caps and joins sit about 0.11 mm off the ideal boundary, so the edge ends move along it by up to 0.2 mm while both edges lie on the ideal boundary; not the W0b sliver or tail kind";

const SWIFT_OFF_THE_IDEAL: &[(&str, usize, &str)] = &[
    (RANDOM_COURSES, 1, ROUND_STROKES),
    (RANDOM_COURSES, 4, EDGE_ENDS),
    (RANDOM_COURSES, 22, ROUND_STROKES),
    (RANDOM_COURSES, 30, EDGE_ENDS),
    (RANDOM_COURSES, 32, EDGE_ENDS),
    (RANDOM_COURSES, 36, EDGE_ENDS),
    (RANDOM_COURSES, 38, EDGE_ENDS),
    (RANDOM_EDITS, 3, EDGE_ENDS),
    (RANDOM_EDITS, 8, ROUND_STROKES),
    (RANDOM_EDITS, 10, EDGE_ENDS),
    (RANDOM_EDITS, 21, ROUND_STROKES),
    (RANDOM_EDITS, 26, ROUND_STROKES),
    (RANDOM_EDITS, 31, EDGE_ENDS),
    (RANDOM_EDITS, 33, ROUND_STROKES),
    (RANDOM_EDITS, 35, EDGE_ENDS),
    (RANDOM_CORRIDORS, 15, EDGE_ENDS),
    (RANDOM_CORRIDORS, 20, EDGE_ENDS),
    (RANDOM_CORRIDORS, 34, ROUND_STROKES),
    (RANDOM_CORRIDORS, 38, ROUND_STROKES),
];

const IDEAL_BOUNDARY: f64 = 0.005;
const ORACLE_TOLERANCE: f64 = 0.1;

fn count(value: &Value) -> usize {
    value.as_u64().expect("a count") as usize
}

fn summary_differences(case: &SwiftMaskCase) -> Vec<String> {
    let mut differences = Vec::new();
    let course = case.course();
    let layout = case.event.mask_layout(course, None);
    let swift = &case.record["layout"];
    match (&layout, swift.is_null()) {
        (None, true) => {}
        (None, false) => differences.push("Rust gives no mask layout".to_owned()),
        (Some(_), true) => differences.push("Swift gives no mask layout".to_owned()),
        (Some(layout), false) => {
            if layout.covers_whole_course != swift["coversWholeCourse"].as_bool().expect("coversWholeCourse") {
                differences.push(format!("coversWholeCourse {}", layout.covers_whole_course));
            }
            if layout.normal_legs.len() != count(&swift["normalLegs"]) {
                differences.push(format!("normalLegs {}", layout.normal_legs.len()));
            }
            if layout.normal_controls.len() != count(&swift["normalControls"]) {
                differences.push(format!("normalControls {}", layout.normal_controls.len()));
            }
            differences.extend(number_difference("keepClear", swift["keepClear"].as_f64().expect("keepClear"), layout.keep_clear));
            let swift_sections = swift["sections"].as_array().expect("sections");
            let ids: Vec<&str> = layout.sections.iter().map(|s| s.section.id.raw_value()).collect();
            let swift_ids: Vec<&str> = swift_sections.iter().map(|s| s["section"].as_str().expect("a section id")).collect();
            if ids != swift_ids {
                differences.push(format!("sections {ids:?} against Swift {swift_ids:?}"));
            } else {
                for (section, swift_section) in layout.sections.iter().zip(swift_sections) {
                    differences.extend(number_difference(
                        &format!("reach of {}", section.section.id.raw_value()),
                        swift_section["reach"].as_f64().expect("reach"),
                        section.reach(),
                    ));
                }
            }
            let edge_ids: Vec<String> = layout.corridor_edges().iter().map(|(id, _)| id.raw_value().to_owned()).collect();
            let swift_edge_ids: Vec<String> = case.record["corridorEdgeSections"]
                .as_array()
                .expect("corridorEdgeSections")
                .iter()
                .map(|id| id.as_str().expect("a section id").to_owned())
                .collect();
            if edge_ids != swift_edge_ids {
                differences.push(format!("corridor edge sections {edge_ids:?} against Swift {swift_edge_ids:?}"));
            }
        }
    }
    let geometry = case.event.mask_geometry(course, case.frame, None);
    if geometry.is_some() != case.record["hasGeometry"].as_bool().expect("hasGeometry") {
        differences.push(format!("mask geometry present {}", geometry.is_some()));
    }
    differences
}

fn shape_differences(case: &SwiftMaskCase) -> Vec<String> {
    let mut differences = Vec::new();
    let course = case.course();
    let swift = &case.record["geometry"];
    match (case.event.mask_geometry(course, case.frame, None), swift.is_null()) {
        (None, true) => {}
        (None, false) | (Some(_), true) => differences.push("mask geometry presence differs".to_owned()),
        (Some(geometry), false) => {
            for (key, rust) in [
                ("whiteRange", &geometry.white_range),
                ("visibleArea", &geometry.visible_area),
                ("keptClear", &geometry.kept_clear),
                ("white", &geometry.white),
            ] {
                if let Some(difference) = region_difference(&swift_path(&swift[key]), rust, BOOLEAN_HAUSDORFF) {
                    differences.push(format!("{key}: {difference}"));
                }
            }
            differences.extend(number_difference("opacity", swift["opacity"].as_f64().expect("opacity"), geometry.opacity));
        }
    }
    if let Some(layout) = case.event.mask_layout(course, None) {
        let edges = layout.corridor_edges();
        let swift_edges = case.record["corridorEdges"].as_array().expect("corridorEdges");
        if edges.len() != swift_edges.len() {
            differences.push(format!("{} corridor edges against Swift {}", edges.len(), swift_edges.len()));
        } else {
            for ((id, edge), swift_edge) in edges.iter().zip(swift_edges) {
                if let Some(difference) = line_difference(&swift_path(&swift_edge["edge"]), edge, BOOLEAN_HAUSDORFF) {
                    differences.push(format!("corridor edge {}: {difference}", id.raw_value()));
                }
            }
        }
    }
    differences
}

fn farthest_from_the_ideal(path: &Path, margin: impl Fn(Point) -> f64) -> f64 {
    outline(path).iter().flat_map(|line| line.points.iter()).map(|p| margin(*p).abs()).fold(0.0, f64::max)
}

fn oracle_differences(case: &SwiftMaskCase) -> Vec<String> {
    let mut differences = Vec::new();
    let course = case.course();
    let (Some(geometry), Some(layout)) = (case.event.mask_geometry(course, case.frame, None), case.event.mask_layout(course, None)) else {
        return vec!["no mask to check against the oracle".to_owned()];
    };
    let oracle = MaskOracle::new(&case.event, course, case.frame);
    let kept = farthest_from_the_ideal(&geometry.kept_clear, |p| oracle.kept_margin(p));
    let visible = farthest_from_the_ideal(&geometry.visible_area, |p| oracle.visible_margin(p));
    for (name, distance) in [("keptClear", kept), ("visibleArea", visible)] {
        if distance > IDEAL_BOUNDARY {
            differences.push(format!("Rust's {name} is {distance} off the ideal boundary"));
        }
    }
    for (id, edge) in layout.corridor_edges() {
        let index = layout.sections.iter().position(|section| section.section.id == id).expect("the edge's section");
        let distance = farthest_from_the_ideal(&edge, |p| oracle.margin(p, &oracle.sections[index]));
        if distance > IDEAL_BOUNDARY {
            differences.push(format!("Rust's corridor edge {} is {distance} off the ideal boundary", id.raw_value()));
        }
    }
    let mut rng = SplitMix64::new(case.seed);
    for _ in 0..300 {
        let p = rng.point();
        if let Some(expected) = oracle.expected_white(p, ORACLE_TOLERANCE) {
            if geometry.white.contains(p, Fill::WINDING) != expected {
                differences.push(format!("white at {p:?} is not {expected}"));
            }
        }
    }
    differences
}

#[test]
fn every_swift_mask_case_matches_within_the_area_and_hausdorff_tolerance() {
    let mut failures = Vec::new();
    let mut excepted = Vec::new();
    let mut shaped = 0;
    for (file, expected) in [(RANDOM_COURSES, 160), (RANDOM_EDITS, 80), (RANDOM_CORRIDORS, 60)] {
        let all = cases(file);
        assert_eq!(all.len(), expected, "{file}");
        for (index, case) in all.iter().enumerate() {
            let mut differences = summary_differences(case);
            if case.record["writesShapes"].as_bool().expect("writesShapes") {
                shaped += 1;
                let shapes = shape_differences(case);
                if SWIFT_OFF_THE_IDEAL.iter().any(|(f, i, _)| *f == file && *i == index) {
                    assert!(!shapes.is_empty(), "{file} #{index} is listed as an exception but matches Swift");
                    excepted.push((file, index));
                    differences.extend(oracle_differences(case));
                } else {
                    differences.extend(shapes);
                }
            }
            if !differences.is_empty() {
                failures.push(format!("{file} #{index}: {}", differences.join("; ")));
            }
        }
    }
    assert_eq!(shaped, 120);
    assert_eq!(excepted.len(), SWIFT_OFF_THE_IDEAL.len());
    assert!(failures.is_empty(), "{} cases differ:\n{}", failures.len(), failures.join("\n"));
}
