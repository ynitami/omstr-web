#[path = "support/golden_shapes.rs"]
mod golden_shapes;
#[path = "support/mask_cases.rs"]
mod mask_cases;
#[path = "support/mask_ideal.rs"]
mod mask_ideal;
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

use golden_shapes::{
    area_difference, closed_loops, line_hausdorff, number_difference, rust_outline_off_swift, swift_path, widest_difference, BOOLEAN_HAUSDORFF,
};
use mask_cases::{cases, SwiftMaskCase, RANDOM_CORRIDORS, RANDOM_COURSES, RANDOM_EDITS};
use mask_ideal::{
    departure_differences, edge_ends_off_the_neighbours, edge_ideal_differences, edge_off_its_section, region_ideal_differences,
    region_off_the_ideal, SwiftDeparture, SwiftSide, EDGE_ENDS, EDGE_OFF,
};
use mask_oracle::{MaskOracle, SplitMix64};
use omstr_model::mask_generation::{MaskGeometry, MaskLayout};
use omstr_path::{Fill, Path};
use serde_json::Value;

const OUTLINE_OFF: SwiftDeparture = SwiftDeparture {
    limit: 0.08,
    swift_off_the_ideal: (0.061, 0.136),
    measured_on: SwiftSide::Outline,
    reason: "a stretch of Swift's outline runs 0.061 to 0.136 mm off the ideal boundary, where Rust's stays within the ideal tolerance; the pieces of the difference are up to 0.078 mm wide on average; cause not confirmed",
};
const OUTLINE_TAIL: SwiftDeparture = SwiftDeparture {
    limit: 0.08,
    swift_off_the_ideal: (0.54, 5.99),
    measured_on: SwiftSide::Outline,
    reason: "Swift's outline has a tail reaching 0.54 to 5.99 mm off the ideal boundary (the W0b tail kind), which Rust does not have; the pieces of the difference are up to 0.078 mm wide on average",
};
const EDGE_STOPS_EARLIER: SwiftDeparture = SwiftDeparture {
    limit: 0.2,
    swift_off_the_ideal: (0.0, 0.0),
    measured_on: SwiftSide::NotMeasured,
    reason: "both corridor edges end on a neighbour's ideal boundary within 0.005 mm, but Swift's stops 0.194 mm earlier along it; cause not confirmed",
};

const SWIFT_OFF_THE_IDEAL: &[(&str, usize, &str, &SwiftDeparture)] = &[
    (RANDOM_COURSES, 1, "keptClear", &OUTLINE_TAIL),
    (RANDOM_COURSES, 1, "white", &OUTLINE_OFF),
    (RANDOM_COURSES, 4, "section-0", &EDGE_ENDS),
    (RANDOM_COURSES, 22, "white", &OUTLINE_OFF),
    (RANDOM_COURSES, 22, "section-1", &EDGE_ENDS),
    (RANDOM_COURSES, 30, "section-1", &EDGE_OFF),
    (RANDOM_COURSES, 32, "section-0", &EDGE_OFF),
    (RANDOM_COURSES, 36, "section-0", &EDGE_OFF),
    (RANDOM_COURSES, 38, "section-0", &EDGE_OFF),
    (RANDOM_EDITS, 3, "section-0", &EDGE_OFF),
    (RANDOM_EDITS, 8, "section-0", &EDGE_OFF),
    (RANDOM_EDITS, 10, "section-0", &EDGE_OFF),
    (RANDOM_EDITS, 21, "keptClear", &OUTLINE_OFF),
    (RANDOM_EDITS, 26, "visibleArea", &OUTLINE_OFF),
    (RANDOM_EDITS, 26, "white", &OUTLINE_OFF),
    (RANDOM_EDITS, 26, "section-1", &EDGE_OFF),
    (RANDOM_EDITS, 31, "section-0", &EDGE_ENDS),
    (RANDOM_EDITS, 31, "section-1", &EDGE_OFF),
    (RANDOM_EDITS, 33, "visibleArea", &OUTLINE_TAIL),
    (RANDOM_EDITS, 33, "section-0", &EDGE_OFF),
    (RANDOM_EDITS, 35, "section-0", &EDGE_STOPS_EARLIER),
    (RANDOM_CORRIDORS, 15, "section-0", &EDGE_OFF),
    (RANDOM_CORRIDORS, 20, "section-2", &EDGE_OFF),
    (RANDOM_CORRIDORS, 34, "keptClear", &OUTLINE_OFF),
    (RANDOM_CORRIDORS, 38, "visibleArea", &OUTLINE_TAIL),
    (RANDOM_CORRIDORS, 38, "white", &OUTLINE_TAIL),
    (RANDOM_CORRIDORS, 38, "section-0", &EDGE_OFF),
];

const RUST_OUTLINE_OFF_SWIFT: f64 = 0.35;
const ORACLE_TOLERANCE: f64 = 0.1;

fn departure(file: &str, index: usize, part: &str) -> Option<&'static SwiftDeparture> {
    SWIFT_OFF_THE_IDEAL.iter().find(|(f, i, p, _)| *f == file && *i == index && *p == part).map(|(_, _, _, departure)| *departure)
}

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

fn region_differences(oracle: &MaskOracle, part: &str, departure: Option<&SwiftDeparture>, swift: &Path, rust: &Path) -> Vec<String> {
    let mut differences: Vec<String> = area_difference(swift, rust).into_iter().map(|d| format!("{part}: {d}")).collect();
    let off = rust_outline_off_swift(swift, rust);
    if off > RUST_OUTLINE_OFF_SWIFT {
        differences.push(format!("{part}: Rust's outline reaches {off} from Swift's, over {RUST_OUTLINE_OFF_SWIFT}"));
    }
    let width = widest_difference(swift, rust);
    match departure {
        None if width > BOOLEAN_HAUSDORFF => {
            differences.push(format!("{part}: a piece of the difference is {width} wide on average, over {BOOLEAN_HAUSDORFF}"))
        }
        None => {}
        Some(departure) => differences.extend(departure_differences(
            part,
            departure,
            width > BOOLEAN_HAUSDORFF,
            width,
            region_off_the_ideal(oracle, part, swift),
        )),
    }
    differences
}

fn edge_differences(oracle: &MaskOracle, layout: &MaskLayout, file: &str, index: usize, swift_edges: &[Value]) -> Vec<String> {
    let edges = layout.corridor_edges();
    if edges.len() != swift_edges.len() {
        return vec![format!("{} corridor edges against Swift {}", edges.len(), swift_edges.len())];
    }
    let mut differences = Vec::new();
    for ((id, edge), swift_edge) in edges.iter().zip(swift_edges) {
        let part = id.raw_value();
        let section = layout.sections.iter().position(|s| &s.section.id == id).expect("the edge's section");
        let swift = swift_path(&swift_edge["edge"]);
        differences.extend(edge_ideal_differences(oracle, section, part, edge));
        if closed_loops(edge) != closed_loops(&swift) {
            differences.push(format!("{part}: {} closed loops against Swift {}", closed_loops(edge), closed_loops(&swift)));
        }
        let distance = line_hausdorff(&swift, edge);
        match departure(file, index, part) {
            None if distance > BOOLEAN_HAUSDORFF => {
                differences.push(format!("corridor edge {part}: Hausdorff distance {distance} over {BOOLEAN_HAUSDORFF}"))
            }
            None => {}
            Some(departure) => {
                let swift_off = match departure.measured_on {
                    SwiftSide::EdgeEnds => edge_ends_off_the_neighbours(oracle, section, &swift),
                    _ => edge_off_its_section(oracle, section, &swift),
                };
                differences.extend(departure_differences(part, departure, distance > BOOLEAN_HAUSDORFF, distance, swift_off));
            }
        }
    }
    differences
}

fn white_at_random_points(case: &SwiftMaskCase, oracle: &MaskOracle, geometry: &MaskGeometry) -> Vec<String> {
    let mut differences = Vec::new();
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

fn shape_differences(file: &str, index: usize, case: &SwiftMaskCase) -> Vec<String> {
    let course = case.course();
    let swift = &case.record["geometry"];
    let (geometry, layout) = match (case.event.mask_geometry(course, case.frame, None), case.event.mask_layout(course, None)) {
        (None, _) if swift.is_null() => return Vec::new(),
        (Some(geometry), Some(layout)) if !swift.is_null() => (geometry, layout),
        _ => return vec!["mask geometry presence differs".to_owned()],
    };
    let oracle = MaskOracle::new(&case.event, course, case.frame);
    let mut differences = region_ideal_differences(&oracle, &geometry);
    for (key, rust) in [
        ("whiteRange", &geometry.white_range),
        ("visibleArea", &geometry.visible_area),
        ("keptClear", &geometry.kept_clear),
        ("white", &geometry.white),
    ] {
        differences.extend(region_differences(&oracle, key, departure(file, index, key), &swift_path(&swift[key]), rust));
    }
    differences.extend(number_difference("opacity", swift["opacity"].as_f64().expect("opacity"), geometry.opacity));
    differences.extend(edge_differences(&oracle, &layout, file, index, case.record["corridorEdges"].as_array().expect("corridorEdges")));
    differences.extend(white_at_random_points(case, &oracle, &geometry));
    differences
}

#[test]
fn every_swift_mask_case_matches_within_the_area_and_hausdorff_tolerance() {
    let mut failures = Vec::new();
    let mut shaped = 0;
    for (file, expected) in [(RANDOM_COURSES, 160), (RANDOM_EDITS, 80), (RANDOM_CORRIDORS, 60)] {
        let all = cases(file);
        assert_eq!(all.len(), expected, "{file}");
        for (index, case) in all.iter().enumerate() {
            let mut differences = summary_differences(case);
            if case.record["writesShapes"].as_bool().expect("writesShapes") {
                shaped += 1;
                differences.extend(shape_differences(file, index, case));
            } else {
                assert!(SWIFT_OFF_THE_IDEAL.iter().all(|(f, i, _, _)| *f != file || *i != index), "{file} #{index} has no shapes to except");
            }
            if !differences.is_empty() {
                failures.push(format!("{file} #{index}: {}", differences.join("; ")));
            }
        }
    }
    assert_eq!(shaped, 120);
    assert!(failures.is_empty(), "{} cases differ:\n{}", failures.len(), failures.join("\n"));
}
