use std::collections::HashSet;

use omstr_edit::press_rules::Stage;
use omstr_edit::symbol_hiding_editing::{
    clear_symbol_hiding, copy_symbol_hiding, keep_only_group, plan, set_draws_whole_map_in_circles, set_symbols_hidden, set_white_content, toggle_group, update_symbol_hiding,
    HidingTarget, StagePlanInput, SymbolHidingError, SymbolHidingNotice,
};
use omstr_edit::symbol_hiding_list::{GroupCheck, HidingCheck, HidingColumn, SymbolGroupKind, SymbolHidingList, SymbolHidingSummary};
use omstr_model::course_mask::CourseMask;
use omstr_model::event::{Course, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::symbol_hiding::{UnderlaySymbolHiding, WhiteContent};
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, MapSymbolShape};

fn map() -> UnderlayID {
    UnderlayID::new("map")
}

fn entry(number: i64, code: &str, name: &str, shape: MapSymbolShape) -> MapSymbolEntry {
    MapSymbolEntry::new(number, code, name, shape)
}

fn symbols() -> Vec<MapSymbolEntry> {
    let mut unused = entry(403_000, "403.0", "荒れた開けた土地", MapSymbolShape::Area);
    unused.is_used = false;
    let mut hidden = entry(999_000, "999.0", "作業用の線", MapSymbolShape::Line);
    hidden.is_hidden_in_ocad = true;
    vec![
        entry(101_000, "101.0", "等高線", MapSymbolShape::Line),
        entry(401_000, "401.0", "開けた土地", MapSymbolShape::Area),
        unused,
        entry(505_000, "505.0", "小径", MapSymbolShape::Line),
        entry(505_001, "505.1", "小径 細", MapSymbolShape::Line),
        entry(520_000, "520.0", "立入禁止の区域", MapSymbolShape::Area),
        entry(601_000, "601.0", "磁北線", MapSymbolShape::Line),
        entry(601_001, "601.1", "磁北線 青", MapSymbolShape::Line),
        entry(709_000, "709.0", "立入禁止区域", MapSymbolShape::Area),
        entry(902_000, "902.0", "枠", MapSymbolShape::Line),
        hidden,
    ]
}

fn event_with(white: Option<WhiteContent>) -> Event {
    let mut event = Event::new("E", 10000);
    event.underlays = vec![Underlay::new(map(), UnderlayKind::Ocad, "m.ocd")];
    for name in ["A", "B", "C"] {
        let mut course = Course::new(CourseID::new(name), name, 10000);
        if name != "C" {
            if let Some(white) = white {
                course.mask = Some(CourseMask { white_content: white, ..CourseMask::default() });
            }
        }
        event.courses.push(course);
    }
    event
}

fn event() -> Event {
    event_with(Some(WhiteContent::MapWithoutHiddenSymbols))
}

fn list_of(event: &Event, course: &str, search: &str, unused: bool) -> SymbolHidingList {
    SymbolHidingList::new(&symbols(), &event.course(&CourseID::new(course)).unwrap().symbol_hiding_for(&map()), search, unused)
}

fn list(event: &Event) -> SymbolHidingList {
    list_of(event, "A", "", false)
}

fn course(name: &str) -> CourseID {
    CourseID::new(name)
}

fn hiding(event: &Event, name: &str) -> UnderlaySymbolHiding {
    event.course(&course(name)).unwrap().symbol_hiding_for(&map())
}

fn codes(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn set(event: &mut Event, values: &[&str], hidden: bool, column: HidingColumn, name: &str) -> Result<(), SymbolHidingError> {
    let symbols = symbols();
    let id = course(name);
    let underlay = map();
    set_symbols_hidden(event, &codes(values), hidden, column, &HidingTarget { course: &id, underlay: &underlay, symbols: &symbols })
}

fn toggle(event: &mut Event, group: &omstr_edit::symbol_hiding_list::SymbolHidingGroup, column: HidingColumn) {
    let symbols = symbols();
    let id = course("A");
    let underlay = map();
    toggle_group(event, group, column, &HidingTarget { course: &id, underlay: &underlay, symbols: &symbols }).unwrap();
}

fn keep_only(event: &mut Event, kind: SymbolGroupKind, column: HidingColumn, north: &[&str]) {
    let symbols = symbols();
    let id = course("A");
    let underlay = map();
    let north: HashSet<String> = north.iter().map(|code| code.to_string()).collect();
    keep_only_group(event, kind, column, &HidingTarget { course: &id, underlay: &underlay, symbols: &symbols }, &north).unwrap();
}

#[test]
fn groups_by_hundreds_with_names_and_outside_the_categories() {
    let groups = list_of(&event(), "A", "", true).groups;
    assert_eq!(groups.iter().map(|group| group.title()).collect::<Vec<_>>(), ["地形 1xx", "植生 4xx", "人工物 5xx", "技術記号 6xx", "コースの記号 7xx", "区分の外"]);
    assert_eq!(groups.iter().find(|group| group.kind == SymbolGroupKind::Hundreds(4)).unwrap().symbol_count, 2);
    assert_eq!(groups.last().unwrap().symbol_count, 2);
}

#[test]
fn unused_symbols_are_hidden_unless_asked_but_still_counted() {
    let list = list(&event());
    let vegetation = list.group(SymbolGroupKind::Hundreds(4)).unwrap();
    assert_eq!(vegetation.rows.iter().map(|row| row.symbol.code.as_str()).collect::<Vec<_>>(), ["401.0"]);
    assert_eq!(vegetation.symbol_count, 2);
}

#[test]
fn a_group_check_hides_every_symbol_including_unused_ones() {
    let mut e = event();
    let group = list(&e).group(SymbolGroupKind::Hundreds(4)).unwrap().clone();
    toggle(&mut e, &group, HidingColumn::Everywhere);
    assert_eq!(hiding(&e, "A").hidden_everywhere, codes(&["401.0", "403.0"]));
    let after = list(&e);
    let vegetation = after.group(SymbolGroupKind::Hundreds(4)).unwrap();
    assert_eq!(vegetation.everywhere, GroupCheck::All);
    assert_eq!(vegetation.in_white, GroupCheck::ImpliedByEverywhere);
    assert!(!vegetation.in_white.is_editable());
    let group = vegetation.clone();
    toggle(&mut e, &group, HidingColumn::Everywhere);
    assert!(e.course(&course("A")).unwrap().symbol_hiding.is_empty());
}

#[test]
fn a_partly_checked_group_shows_some_and_its_check_hides_the_rest() {
    let mut e = event();
    set(&mut e, &["505.0"], true, HidingColumn::Everywhere, "A").unwrap();
    assert_eq!(list(&e).group(SymbolGroupKind::Hundreds(5)).unwrap().everywhere, GroupCheck::Some);
    let group = list(&e).group(SymbolGroupKind::Hundreds(5)).unwrap().clone();
    toggle(&mut e, &group, HidingColumn::Everywhere);
    assert_eq!(list(&e).group(SymbolGroupKind::Hundreds(5)).unwrap().everywhere, GroupCheck::All);
}

#[test]
fn an_ocad_hidden_symbol_is_counted_but_neither_chosen_nor_part_of_the_state() {
    let mut e = event();
    let outside = list_of(&e, "A", "", true).group(SymbolGroupKind::OutsideCategories).unwrap().clone();
    assert_eq!(outside.rows.iter().find(|row| row.symbol.code == "999.0").unwrap().everywhere, HidingCheck::HiddenInOcad);
    assert_eq!(set(&mut e, &["999.0"], true, HidingColumn::Everywhere, "A"), Err(SymbolHidingError::HiddenInOcad("999.0".to_string())));
    toggle(&mut e, &outside, HidingColumn::Everywhere);
    assert_eq!(hiding(&e, "A").hidden_everywhere, codes(&["902.0"]));
    assert_eq!(list(&e).group(SymbolGroupKind::OutsideCategories).unwrap().everywhere, GroupCheck::All);
}

#[test]
fn a_stored_code_missing_from_the_map_gets_its_own_row() {
    let mut e = event();
    update_symbol_hiding(&mut e, &course("A"), &map(), |hiding| hiding.hidden_everywhere = codes(&["777.7"])).unwrap();
    let list = list(&e);
    let missing = list.group(SymbolGroupKind::MissingFromMap).unwrap();
    assert_eq!(missing.rows.iter().map(|row| row.symbol.code.as_str()).collect::<Vec<_>>(), ["777.7"]);
    assert_eq!(missing.title(), "地図に無い記号");
}

#[test]
fn search_matches_code_prefix_and_name_and_the_group_check_only_touches_visible_rows() {
    let mut e = event();
    let found = list_of(&e, "A", "505", false).groups;
    assert_eq!(found.iter().map(|group| group.kind).collect::<Vec<_>>(), [SymbolGroupKind::Hundreds(5)]);
    assert_eq!(found[0].rows.iter().map(|row| row.symbol.code.as_str()).collect::<Vec<_>>(), ["505.0", "505.1"]);
    let north: Vec<String> = list_of(&e, "A", "磁北", false).groups.iter().flat_map(|group| group.rows.iter().map(|row| row.symbol.code.clone())).collect();
    assert_eq!(north, codes(&["601.0", "601.1"]));
    let group = list_of(&e, "A", "505.1", false).groups[0].clone();
    toggle(&mut e, &group, HidingColumn::Everywhere);
    assert_eq!(hiding(&e, "A").hidden_everywhere, codes(&["505.1"]));
}

#[test]
fn keep_only_a_group_hides_the_other_categories_but_keeps_north_lines_and_outside_the_categories() {
    let mut e = event();
    keep_only(&mut e, SymbolGroupKind::Hundreds(1), HidingColumn::InWhite, &["601.1"]);
    let hiding = hiding(&e, "A");
    assert_eq!(hiding.hidden_in_white, codes(&["401.0", "403.0", "505.0", "505.1", "520.0", "601.0", "709.0"]));
    assert!(hiding.hidden_everywhere.is_empty());
}

#[test]
fn keep_only_falls_back_to_the601_symbols_when_no_north_lines_are_chosen() {
    let mut e = event();
    keep_only(&mut e, SymbolGroupKind::Hundreds(1), HidingColumn::Everywhere, &[]);
    let everywhere = hiding(&e, "A").hidden_everywhere;
    assert!(!everywhere.contains(&"601.0".to_string()));
    assert!(!everywhere.contains(&"601.1".to_string()));
    assert!(everywhere.contains(&"401.0".to_string()));
}

#[test]
fn hiding_north_lines_or_safety_symbols_gives_notices() {
    let mut e = event();
    set(&mut e, &["601.0"], true, HidingColumn::InWhite, "A").unwrap();
    set(&mut e, &["520.0"], true, HidingColumn::Everywhere, "A").unwrap();
    let north: HashSet<String> = ["601.0".to_string()].into_iter().collect();
    let notices = SymbolHidingNotice::notices(&hiding(&e, "A"), &north);
    assert_eq!(notices.iter().map(SymbolHidingNotice::message).collect::<Vec<_>>(), ["磁北線の記号も隠しています", "⚠ 安全にかかわる記号を隠しています（520.0）"]);
    assert!(list(&e).group(SymbolGroupKind::Hundreds(5)).unwrap().rows.iter().find(|row| row.symbol.code == "520.0").unwrap().is_safety_related);
}

#[test]
fn copying_overwrites_the_chosen_underlay_and_leaves_the_white_content_alone() {
    let mut e = event();
    set(&mut e, &["401.0"], true, HidingColumn::Everywhere, "A").unwrap();
    set(&mut e, &["505.0"], true, HidingColumn::InWhite, "A").unwrap();
    set_white_content(&mut e, WhiteContent::White, &course("B")).unwrap();
    set(&mut e, &["101.0"], true, HidingColumn::Everywhere, "B").unwrap();
    copy_symbol_hiding(&mut e, &course("A"), &map(), &[course("B"), course("C")]).unwrap();
    assert_eq!(
        e.course(&course("B")).unwrap().symbol_hiding,
        vec![UnderlaySymbolHiding { underlay: map(), hidden_everywhere: codes(&["401.0"]), hidden_in_white: codes(&["505.0"]) }]
    );
    assert_eq!(e.course(&course("B")).unwrap().white_content(), WhiteContent::White);
    assert_eq!(e.course(&course("C")).unwrap().symbol_hiding, vec![UnderlaySymbolHiding { underlay: map(), hidden_everywhere: codes(&["401.0"]), hidden_in_white: Vec::new() }]);
    assert_eq!(SymbolHidingSummary::copy_target(e.course(&course("B")).unwrap(), &map()), "全体 1・白 1");
}

#[test]
fn copying_carries_whether_the_circles_draw_the_whole_map() {
    let mut e = event();
    set(&mut e, &["401.0"], true, HidingColumn::Everywhere, "A").unwrap();
    set_draws_whole_map_in_circles(&mut e, true, &course("A")).unwrap();
    set_draws_whole_map_in_circles(&mut e, true, &course("C")).unwrap();
    copy_symbol_hiding(&mut e, &course("A"), &map(), &[course("B")]).unwrap();
    assert!(e.course(&course("B")).unwrap().draws_whole_map_in_circles);
    set_draws_whole_map_in_circles(&mut e, false, &course("A")).unwrap();
    copy_symbol_hiding(&mut e, &course("A"), &map(), &[course("B"), course("C")]).unwrap();
    assert!(!e.course(&course("B")).unwrap().draws_whole_map_in_circles);
    assert!(!e.course(&course("C")).unwrap().draws_whole_map_in_circles);
}

#[test]
fn rows_speak_their_state_and_the_white_column_says_when_it_has_no_effect() {
    let mut e = event_with(Some(WhiteContent::White));
    set(&mut e, &["401.0"], true, HidingColumn::Everywhere, "A").unwrap();
    let row = list(&e).group(SymbolGroupKind::Hundreds(4)).unwrap().rows[0].clone();
    assert_eq!(row.spoken_name(HidingColumn::InWhite, false), "401.0 開けた土地 全体で隠しているので白でも隠れる 白で塗るので効きません");
    assert_eq!(row.spoken_name(HidingColumn::Everywhere, false), "401.0 開けた土地 隠す");
}

#[test]
fn the_stage_wrapper_draws_everything_on_stage_one_and_with_the_toggle() {
    let mut e = event();
    set(&mut e, &["401.0"], true, HidingColumn::Everywhere, "A").unwrap();
    let found = e.course(&course("A")).unwrap().clone();
    let symbols = symbols();
    let north = HashSet::new();
    let cases = [(Stage::Map, false, false), (Stage::Course, false, true), (Stage::WhiteAndSpecial, true, false), (Stage::Output, false, true)];
    for (stage, toggle, hidden) in cases {
        let underlay = map();
        let plan = plan(StagePlanInput {
            stage,
            draws_hidden_symbols: toggle,
            course: &found,
            underlay: &underlay,
            symbols: &symbols,
            north_line_codes: &north,
            is_overview: false,
        });
        assert_eq!(plan.outside_white.contains("401.0"), hidden, "{stage:?} {toggle}");
    }
}

#[test]
fn summaries() {
    let mut e = event();
    assert_eq!(SymbolHidingSummary::text(e.course(&course("A")).unwrap()), "なし");
    set(&mut e, &["401.0", "403.0"], true, HidingColumn::Everywhere, "A").unwrap();
    set(&mut e, &["505.0"], true, HidingColumn::InWhite, "A").unwrap();
    assert_eq!(SymbolHidingSummary::text(e.course(&course("A")).unwrap()), "全体 2・白 1");
    set_white_content(&mut e, WhiteContent::White, &course("A")).unwrap();
    assert_eq!(SymbolHidingSummary::text(e.course(&course("A")).unwrap()), "全体 2");
    let stored = hiding(&e, "A");
    assert_eq!(
        SymbolHidingSummary::underlay_footer(&stored, &symbols(), WhiteContent::White, true),
        "この下絵: 全体で隠す 2 個・白で隠す 1 個（地図で使っているのは 2 個）（白で塗るので今は効いていません）"
    );
    clear_symbol_hiding(&mut e, &course("A"), &map()).unwrap();
    assert!(e.course(&course("A")).unwrap().symbol_hiding.is_empty());
}

#[test]
fn the_white_column_refuses_a_course_without_white() {
    let mut e = event();
    assert_eq!(set(&mut e, &["401.0"], true, HidingColumn::InWhite, "C"), Err(SymbolHidingError::NoWhite));
    assert_eq!(set_white_content(&mut e, WhiteContent::MapWithoutHiddenSymbols, &course("C")), Err(SymbolHidingError::NoWhite));
    assert!(set(&mut e, &["401.0"], true, HidingColumn::InWhite, "A").is_ok());
    assert!(set_white_content(&mut e, WhiteContent::White, &course("A")).is_ok());
}

#[test]
fn copying_to_a_course_without_white_leaves_its_white_column_empty() {
    let mut e = event();
    set(&mut e, &["505.0"], true, HidingColumn::InWhite, "A").unwrap();
    copy_symbol_hiding(&mut e, &course("A"), &map(), &[course("C")]).unwrap();
    assert!(e.course(&course("C")).unwrap().symbol_hiding.is_empty());
    copy_symbol_hiding(&mut e, &course("A"), &map(), &[course("B")]).unwrap();
    assert_eq!(hiding(&e, "B").hidden_in_white, codes(&["505.0"]));
}

#[test]
fn the_white_column_shows_codes_hidden_everywhere_as_implied_not_chosen() {
    let mut e = event();
    set(&mut e, &["401.0"], true, HidingColumn::Everywhere, "A").unwrap();
    set(&mut e, &["505.0"], true, HidingColumn::InWhite, "A").unwrap();
    let list = list(&e);
    let row = |code: &str| list.groups.iter().flat_map(|group| group.rows.iter()).find(|row| row.symbol.code == code).unwrap().clone();
    assert_eq!((row("401.0").everywhere, row("401.0").in_white), (HidingCheck::Chosen, HidingCheck::ImpliedByEverywhere));
    assert_eq!((row("505.0").everywhere, row("505.0").in_white), (HidingCheck::Off, HidingCheck::Chosen));
}

#[test]
fn search_and_codes_match_under_canonical_equivalence_and_ignore_case_in_names() {
    let mut nfd = entry(301_000, "3o\u{301}1.0", "Cafe\u{301} Pond", MapSymbolShape::Area);
    nfd.is_used = true;
    let all = vec![nfd, entry(302_000, "302.0", "Lake", MapSymbolShape::Area)];
    let hiding = UnderlaySymbolHiding::new(map());
    let found = |query: &str| -> Vec<String> {
        SymbolHidingList::new(&all, &hiding, query, false).groups.iter().flat_map(|group| group.rows.iter().map(|row| row.symbol.name.clone())).collect()
    };
    assert_eq!(found("café"), ["Cafe\u{301} Pond"]);
    assert_eq!(found("CAFÉ"), ["Cafe\u{301} Pond"]);
    assert_eq!(found("3\u{f3}"), ["Cafe\u{301} Pond"]);
    assert_eq!(found(" lake\u{3000}"), ["Lake"]);
    assert!(found("ｌａｋｅ").is_empty());
    let japanese = vec![entry(401_000, "401.0", "開けた土地", MapSymbolShape::Area)];
    assert_eq!(SymbolHidingList::new(&japanese, &hiding, "開けた", false).groups.len(), 1);

    let mut e = event();
    set(&mut e, &["e\u{301}.1"], true, HidingColumn::Everywhere, "A").unwrap();
    set(&mut e, &["\u{e9}.1"], false, HidingColumn::Everywhere, "A").unwrap();
    assert!(hiding_of(&e).is_empty());
}

fn hiding_of(event: &Event) -> UnderlaySymbolHiding {
    hiding(event, "A")
}
