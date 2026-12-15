use std::collections::{BTreeMap, BTreeSet};

use omstr_model::symbology::{CourseSymbolCatalog, CourseSymbolID, PurpleLayer, UnsupportedPrintScale, Verification};

fn catalog() -> &'static CourseSymbolCatalog {
    CourseSymbolCatalog::isom2017_2()
}

fn dimensions(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(name, value)| (name.to_string(), *value)).collect()
}

#[test]
fn every_course_symbol_has_data_with_a_source() {
    for id in CourseSymbolID::ALL {
        let spec = catalog().spec(id).unwrap_or_else(|| panic!("{id:?}"));
        assert!(!spec.dimensions.is_empty(), "{id:?}");
        assert!(spec.source.starts_with("https://"), "{id:?}");
    }
    let ids: BTreeSet<CourseSymbolID> = catalog().symbols.iter().map(|spec| spec.id).collect();
    assert_eq!(ids.len(), catalog().symbols.len());
}

#[test]
fn print_scale_factors_are_one_at_fifteen_thousand_and_one_and_a_half_at_ten_thousand() {
    assert_eq!(catalog().factor(15_000), Ok(1.0));
    assert_eq!(catalog().factor(10_000), Ok(1.5));
    assert_eq!(catalog().factor(7_500), Err(UnsupportedPrintScale { print_scale: 7_500 }));
}

#[test]
fn control_circle_is_five_millimetres_at_fifteen_thousand_and_seven_and_a_half_at_ten_thousand() {
    assert_eq!(catalog().sizing(15_000, 15_000, 100).unwrap().print_size(CourseSymbolID::Control, "circleDiameter"), Some(5.0));
    assert_eq!(catalog().sizing(10_000, 10_000, 100).unwrap().print_size(CourseSymbolID::Control, "circleDiameter"), Some(7.5));
}

#[test]
fn canonical_size_keeps_the_printed_size_whatever_the_map_scale() {
    let drawn_at_10k_printed_at_15k = catalog().sizing(10_000, 15_000, 100).unwrap();
    assert_eq!(drawn_at_10k_printed_at_15k.print_size(CourseSymbolID::Control, "circleDiameter"), Some(5.0));
    assert!((drawn_at_10k_printed_at_15k.canonical_size(CourseSymbolID::Control, "circleDiameter").unwrap() - 7.5).abs() <= 1e-9);

    let drawn_at_15k_printed_at_10k = catalog().sizing(15_000, 10_000, 100).unwrap();
    assert_eq!(drawn_at_15k_printed_at_10k.print_size(CourseSymbolID::Control, "circleDiameter"), Some(7.5));
    assert!((drawn_at_15k_printed_at_10k.canonical_size(CourseSymbolID::Control, "circleDiameter").unwrap() - 5.0).abs() <= 1e-9);
}

#[test]
fn upper_and_lower_purple_follow_the_isom_table() {
    let upper: BTreeSet<&str> = catalog().symbols.iter().filter(|spec| spec.layer == PurpleLayer::Upper).map(|spec| spec.code.as_str()).collect();
    assert_eq!(upper, BTreeSet::from(["702", "707", "709", "711", "714"]));
}

#[test]
fn isom_course_symbol_dimensions_match_the_checked_source() {
    let of = |id| &catalog().spec(id).unwrap().dimensions;
    assert_eq!(of(CourseSymbolID::Start), &dimensions(&[("triangleSide", 6.0), ("lineWidth", 0.35)]));
    assert_eq!(of(CourseSymbolID::Finish), &dimensions(&[("innerDiameter", 4.0), ("outerDiameter", 6.0), ("lineWidth", 0.35)]));
    assert_eq!(of(CourseSymbolID::ControlNumber), &dimensions(&[("digitHeight", 4.0)]));
    assert_eq!(of(CourseSymbolID::MarkedRoute), &dimensions(&[("lineWidth", 0.35), ("dashLength", 2.0), ("gapLength", 0.5)]));
    assert_eq!(of(CourseSymbolID::OutOfBoundsBoundary), &dimensions(&[("lineWidth", 0.7)]));
    assert_eq!(of(CourseSymbolID::FirstAidPost), &dimensions(&[("crossSize", 4.0), ("armWidth", 1.33)]));
}

#[test]
fn symbols_whose_source_leaves_a_value_open_are_marked_so() {
    let verification = |id| catalog().spec(id).unwrap().verification;
    assert_eq!(verification(CourseSymbolID::CrossingPoint), Verification::Unverified);
    assert_eq!(verification(CourseSymbolID::TemporaryConstruction), Verification::Unverified);
    assert_eq!(verification(CourseSymbolID::MapIssuePoint), Verification::Interpreted);
}

#[test]
fn sprint_scales_print_the_control_circle_at_six_millimetres() {
    assert_eq!(catalog().supported_print_scales(), [15000, 10000, 4000, 2500]);
    for print_scale in [4000, 2500] {
        let diameter = catalog().sizing(10_000, print_scale, 100).unwrap().print_size(CourseSymbolID::Control, "circleDiameter").unwrap();
        assert!((diameter - 6.0).abs() <= 1e-9, "{print_scale}: {diameter}");
    }
}

#[test]
fn the_control_footprint_is_seventy_five_metres_for_forest_scales_and_shrinks_for_sprint_scales() {
    for (print_scale, metres) in [(15000, 75.0), (10000, 75.0), (4000, 24.0), (2500, 15.0)] {
        let footprint = catalog().control_footprint_metres(print_scale).unwrap();
        assert!((footprint - metres).abs() <= 1e-9, "{print_scale}: {footprint}");
    }
}

#[test]
fn the_symbol_size_percent_scales_every_symbol_on_top_of_the_scale_factor() {
    let smaller = catalog().sizing(10_000, 4000, 80).unwrap();
    assert!((smaller.print_size(CourseSymbolID::Control, "circleDiameter").unwrap() - 4.8).abs() <= 1e-9);
    assert!((smaller.print_size(CourseSymbolID::CourseLine, "lineWidth").unwrap() - 0.35 * 1.2 * 0.8).abs() <= 1e-9);
}
