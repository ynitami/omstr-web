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
#[path = "support/mask_compare.rs"]
mod mask_compare;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use golden_shapes::{number_difference, swift_path};
use mask_cases::{cases, SwiftMaskCase, RANDOM_CORRIDORS, RANDOM_COURSES, RANDOM_EDITS};
use mask_compare::{layout_summary_differences, mask_edge_differences, region_differences, white_at_random_points};
use mask_ideal::{region_ideal_differences, SwiftDeparture, SwiftSide, EDGE_ENDS, EDGE_OFF};
use mask_oracle::MaskOracle;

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

fn departure(file: &str, index: usize, part: &str) -> Option<&'static SwiftDeparture> {
    SWIFT_OFF_THE_IDEAL.iter().find(|(f, i, p, _)| *f == file && *i == index && *p == part).map(|(_, _, _, departure)| *departure)
}

fn summary_differences(case: &SwiftMaskCase) -> Vec<String> {
    let course = case.course();
    let layout = case.event.mask_layout(course, None);
    let swift_edge_sections: Vec<String> = case.record["corridorEdgeSections"]
        .as_array()
        .expect("corridorEdgeSections")
        .iter()
        .map(|id| id.as_str().expect("a section id").to_owned())
        .collect();
    let mut differences = layout_summary_differences(layout.as_ref(), &case.record["layout"], &swift_edge_sections);
    let geometry = case.event.mask_geometry(course, case.frame, None);
    if geometry.is_some() != case.record["hasGeometry"].as_bool().expect("hasGeometry") {
        differences.push(format!("mask geometry present {}", geometry.is_some()));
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
    let swift_edges = case.record["corridorEdges"].as_array().expect("corridorEdges");
    differences.extend(mask_edge_differences(&oracle, &layout, swift_edges, |part| departure(file, index, part)));
    differences.extend(white_at_random_points(case.seed, &oracle, &geometry));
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
