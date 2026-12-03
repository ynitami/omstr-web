use std::collections::HashSet;

use omstr_model::course_mask::CourseMask;
use omstr_model::event::{Course, CourseID, UnderlayID};
use omstr_model::symbol_hiding::{UnderlaySymbolHiding, WhiteContent};
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, MapSymbolShape, SymbolCode, SymbolHidingInput, SymbolHidingPlan, SymbolHidingRules};

fn map() -> UnderlayID {
    UnderlayID::new("map")
}

fn symbols() -> Vec<MapSymbolEntry> {
    let mut work = MapSymbolEntry::new(999_000, "999.0", "Work", MapSymbolShape::Line);
    work.is_hidden_in_ocad = true;
    vec![
        MapSymbolEntry::new(401_000, "401.0", "Open land", MapSymbolShape::Area),
        MapSymbolEntry::new(505_000, "505.0", "Path", MapSymbolShape::Line),
        MapSymbolEntry::new(601_000, "601.0", "North line", MapSymbolShape::Line),
        work,
    ]
}

fn codes(list: &[&str]) -> HashSet<String> {
    list.iter().map(|code| code.to_string()).collect()
}

fn north() -> HashSet<String> {
    codes(&["601.0"])
}

fn course(white: Option<WhiteContent>) -> Course {
    let mut course = Course::new(CourseID::new("c"), "C", 10000);
    if let Some(white) = white {
        course.mask = Some(CourseMask { white_content: white, ..CourseMask::default() });
    }
    course.symbol_hiding = vec![UnderlaySymbolHiding {
        underlay: map(),
        hidden_everywhere: vec!["401.0".into(), "999.0".into()],
        hidden_in_white: vec!["505.0".into(), "601.0".into()],
    }];
    course
}

fn plan(course: &Course, symbols: &[MapSymbolEntry], draws_everything: bool, is_overview: bool) -> SymbolHidingPlan {
    SymbolHidingRules::plan(SymbolHidingInput {
        course,
        underlay: &map(),
        symbols,
        north_line_codes: &north(),
        draws_everything,
        is_overview,
    })
}

struct Row {
    name: &'static str,
    white: Option<WhiteContent>,
    draws_everything: bool,
    overview: bool,
    outside: &'static [&'static str],
    inside: &'static [&'static str],
    content: WhiteContent,
    redrawn: &'static [&'static str],
}

#[test]
fn the_plan_for_each_case() {
    let rows = [
        Row {
            name: "draw everything (stage 1 or the toggle)",
            white: Some(WhiteContent::MapWithoutHiddenSymbols),
            draws_everything: true,
            overview: false,
            outside: &[],
            inside: &[],
            content: WhiteContent::White,
            redrawn: &["601.0"],
        },
        Row {
            name: "white painted white removes hidden-everywhere from the north-line redraw",
            white: Some(WhiteContent::White),
            draws_everything: false,
            overview: false,
            outside: &["401.0"],
            inside: &["401.0"],
            content: WhiteContent::White,
            redrawn: &["601.0"],
        },
        Row {
            name: "reduced map hides the union in the white and redraws nothing",
            white: Some(WhiteContent::MapWithoutHiddenSymbols),
            draws_everything: false,
            overview: false,
            outside: &["401.0"],
            inside: &["401.0", "505.0", "601.0"],
            content: WhiteContent::MapWithoutHiddenSymbols,
            redrawn: &[],
        },
        Row {
            name: "forked overview has no white",
            white: Some(WhiteContent::MapWithoutHiddenSymbols),
            draws_everything: false,
            overview: true,
            outside: &["401.0"],
            inside: &["401.0"],
            content: WhiteContent::White,
            redrawn: &["601.0"],
        },
        Row {
            name: "a course without white",
            white: None,
            draws_everything: false,
            overview: false,
            outside: &["401.0"],
            inside: &["401.0"],
            content: WhiteContent::White,
            redrawn: &["601.0"],
        },
    ];
    for row in rows {
        let found = plan(&course(row.white), &symbols(), row.draws_everything, row.overview);
        assert_eq!(found.outside_white, codes(row.outside), "{}", row.name);
        assert_eq!(found.inside_white, codes(row.inside), "{}", row.name);
        assert_eq!(found.white_content, row.content, "{}", row.name);
        assert_eq!(found.redrawn_north_lines, codes(row.redrawn), "{}", row.name);
        assert!(found.underlay_has_north_lines, "{}", row.name);
    }
}

#[test]
fn hiding_the_north_line_symbol_still_counts_as_an_underlay_with_north_lines() {
    let mut hiding = course(Some(WhiteContent::White));
    hiding.symbol_hiding = vec![UnderlaySymbolHiding { hidden_everywhere: vec!["601.0".into()], ..UnderlaySymbolHiding::new(map()) }];
    let found = plan(&hiding, &symbols(), false, false);
    assert!(found.redrawn_north_lines.is_empty());
    assert!(found.underlay_has_north_lines);
}

#[test]
fn a_variation_keeps_the_course_hiding_so_its_white_is_reduced() {
    let variation = course(Some(WhiteContent::MapWithoutHiddenSymbols));
    let found = plan(&variation, &symbols(), false, false);
    assert_eq!(found.inside_white, codes(&["401.0", "505.0", "601.0"]));
}

#[test]
fn the_shown_count_only_counts_used_symbols_and_ignores_the_white_list_when_painted_white() {
    let mut used = symbols();
    used[1].is_used = false;
    let reduced = plan(&course(Some(WhiteContent::MapWithoutHiddenSymbols)), &used, false, false);
    assert_eq!(reduced.shown_hidden_count(&used), 2);
    let painted = plan(&course(Some(WhiteContent::White)), &used, false, false);
    assert_eq!(painted.shown_hidden_count(&used), 1);
}

#[test]
fn safety_related_symbols_are_520_and_709() {
    assert!(SymbolCode::is_safety_related("520.0"));
    assert!(SymbolCode::is_safety_related("709.1"));
    assert!(!SymbolCode::is_safety_related("521.0"));
    assert_eq!(SymbolCode::safety_related_numbers(), [520, 709].into_iter().collect());
}
