use omstr_symbolize::line_layout::{DashSpec, Interval, LineLayout};

#[test]
fn stretches_dashes_so_both_ends_carry_a_full_end_dash() {
    let spec = DashSpec::new(4.0, 2.0, 1.0);
    let dashes = LineLayout::dashes(20.0, &spec);
    assert_eq!(dashes.len(), 5);
    assert_eq!(dashes[0].start, 0.0);
    assert!((dashes[4].end - 20.0).abs() < 1e-9);
    assert!((dashes[0].length() - dashes[4].length()).abs() < 1e-9);
    assert!((dashes[1].length() / dashes[0].length() - 2.0).abs() < 1e-9);
}

#[test]
fn draws_solid_when_the_line_is_too_short_for_the_minimum_gaps() {
    let spec = DashSpec { minimum_gaps: 3, ..DashSpec::new(4.0, 2.0, 1.0) };
    assert_eq!(LineLayout::dashes(6.0, &spec), vec![Interval::new(0.0, 6.0)]);
}

#[test]
fn splits_each_main_dash_at_its_middle_by_secondary_gap() {
    let spec = DashSpec { secondary_gap: 0.5, ..DashSpec::new(4.0, 4.0, 1.0) };
    let dashes = LineLayout::dashes(14.0, &spec);
    assert_eq!(dashes.len(), 4);
    assert!((dashes[1].start - dashes[0].end - 1.0).abs() < 1e-9);
    assert!((dashes[2].start - dashes[1].end - 0.5).abs() < 1e-9);
    assert!(((dashes[1].end + dashes[2].start) / 2.0 - 7.0).abs() < 1e-9);
}

#[test]
fn places_symbols_at_gap_centres() {
    let spec = DashSpec::new(4.0, 4.0, 2.0);
    assert_eq!(LineLayout::gap_centers(10.0, &spec), vec![5.0]);
}

#[test]
fn spaces_symbols_evenly_between_the_first_position_at_each_end() {
    assert_eq!(LineLayout::spaced(10.0, 1.0, 4.0, 1), vec![1.0, 5.0, 9.0]);
}

#[test]
fn groups_symbols_around_each_centre() {
    assert_eq!(LineLayout::grouped(&[10.0], 3, 1.0), vec![9.0, 10.0, 11.0]);
}
