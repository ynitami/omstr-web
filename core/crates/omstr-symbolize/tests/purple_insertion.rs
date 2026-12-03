use omstr_ocad::{Cmyk, OcadColor};
use omstr_symbolize::purple_insertion::{PurpleInsertion, Rule};

const PURPLE: Cmyk = Cmyk { c: 35.0, m: 85.0, y: 0.0, k: 0.0 };
const BLACK: Cmyk = Cmyk { c: 0.0, m: 0.0, y: 0.0, k: 100.0 };
const GREEN: Cmyk = Cmyk { c: 76.0, m: 0.0, y: 91.0, k: 0.0 };

fn table(entries: &[Cmyk]) -> Vec<OcadColor> {
    entries
        .iter()
        .enumerate()
        .map(|(position, &cmyk)| OcadColor {
            number: position as i64,
            name: position.to_string(),
            cmyk,
            overprint: false,
            opacity_percent: 100.0,
            blend: None,
            table_position: position as i64,
        })
        .collect()
}

fn two_purple_pairs() -> Vec<OcadColor> {
    table(&[PURPLE, BLACK, PURPLE, GREEN, BLACK, PURPLE, GREEN])
}

#[test]
fn finds_lower_purple_below_a_black_that_has_an_upper_purple_above_it() {
    let colors = table(&[PURPLE, BLACK, PURPLE, GREEN]);
    assert_eq!(PurpleInsertion::lower_purple_candidates(&colors), vec![2]);
}

#[test]
fn ignores_a_purple_without_a_black_between_it_and_the_upper_purple() {
    let colors = table(&[PURPLE, PURPLE, BLACK, GREEN]);
    assert!(PurpleInsertion::lower_purple_candidates(&colors).is_empty());
}

#[test]
fn picks_the_candidate_that_keeps_line_colours_above_and_fills_below() {
    let estimate = PurpleInsertion::estimate_from(&two_purple_pairs(), vec![1, 4], vec![6]);
    assert_eq!(estimate.candidates, vec![2, 5]);
    assert_eq!(estimate.split_position, 5);
    assert_eq!(estimate.rule, Rule::LowerPurpleInTable);
    assert!(estimate.satisfies_rev4_order());
}

#[test]
fn prefers_the_lower_candidate_when_costs_tie() {
    let estimate = PurpleInsertion::estimate_from(&two_purple_pairs(), vec![1], vec![]);
    assert_eq!(estimate.split_position, 5);
}

#[test]
fn inserts_just_below_the_lowest_line_colour_when_no_lower_purple_exists() {
    let colors = table(&[BLACK, GREEN, BLACK, GREEN]);
    let estimate = PurpleInsertion::estimate_from(&colors, vec![0, 2], vec![3]);
    assert_eq!(estimate.split_position, 3);
    assert_eq!(estimate.rule, Rule::BelowSolidLineColors);
}

#[test]
fn draws_on_top_when_no_reference_colour_exists() {
    let colors = table(&[GREEN]);
    let estimate = PurpleInsertion::estimate_from(&colors, vec![], vec![0]);
    assert_eq!(estimate.split_position, 0);
    assert_eq!(estimate.rule, Rule::Top);
    assert!(!estimate.satisfies_rev4_order());
}

#[test]
fn reports_line_colours_left_below_the_split() {
    let colors = table(&[PURPLE, BLACK, PURPLE, BLACK]);
    let estimate = PurpleInsertion::estimate_from(&colors, vec![1, 3], vec![]);
    assert_eq!(estimate.protected_below_split(), vec![3]);
    assert!(!estimate.satisfies_rev4_order());
}

#[test]
fn cost_counts_line_colours_below_and_fills_above_a_split() {
    let estimate = PurpleInsertion::estimate_from(&two_purple_pairs(), vec![1, 4], vec![3, 6]);
    assert_eq!(estimate.cost(0), 2);
    assert_eq!(estimate.cost(2), 1);
    assert_eq!(estimate.cost(5), 1);
    assert_eq!(estimate.cost(7), 2);
}
