#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_model::mask_generation::{MaskGeometry, MaskLayout};
use omstr_path::{Fill, Path};
use serde_json::Value;

use crate::golden_shapes::{area_difference, closed_loops, line_hausdorff, number_difference, rust_outline_off_swift, swift_path, widest_difference, BOOLEAN_HAUSDORFF};
use crate::mask_ideal::{departure_differences, edge_ends_off_the_neighbours, edge_ideal_differences, edge_off_its_section, region_off_the_ideal, SwiftDeparture, SwiftSide};
use crate::mask_oracle::{MaskOracle, SplitMix64};

pub const RUST_OUTLINE_OFF_SWIFT: f64 = 0.35;
pub const ORACLE_TOLERANCE: f64 = 0.1;

fn count(value: &Value) -> usize {
    value.as_u64().expect("a count") as usize
}

pub fn layout_summary_differences(layout: Option<&MaskLayout>, swift: &Value, swift_edge_sections: &[String]) -> Vec<String> {
    let mut differences = Vec::new();
    match (layout, swift.is_null()) {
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
            if edge_ids != swift_edge_sections {
                differences.push(format!("corridor edge sections {edge_ids:?} against Swift {swift_edge_sections:?}"));
            }
        }
    }
    differences
}

pub fn region_differences(oracle: &MaskOracle, part: &str, departure: Option<&SwiftDeparture>, swift: &Path, rust: &Path) -> Vec<String> {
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

pub fn mask_edge_differences<'d>(
    oracle: &MaskOracle,
    layout: &MaskLayout,
    swift_edges: &[Value],
    departure: impl Fn(&str) -> Option<&'d SwiftDeparture>,
) -> Vec<String> {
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
        match departure(part) {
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

pub fn white_at_random_points(seed: u64, oracle: &MaskOracle, geometry: &MaskGeometry) -> Vec<String> {
    let mut differences = Vec::new();
    let mut rng = SplitMix64::new(seed);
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
