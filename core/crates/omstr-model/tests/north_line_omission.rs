use std::collections::{HashMap, HashSet};

use omstr_model::course_mask::{CourseMask, LengthUnit, MapLength};
use omstr_model::event::{Course, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::north_line_omission::{DrawnNorthLineRules, NorthLineOmission, NorthLineOmissionReason};
use omstr_model::north_lines::{DrawnNorthLineExtent, NorthAngleReference, NorthLineSymbols};
use omstr_model::sheet_title::SheetTitle;
use omstr_model::symbol_hiding::{UnderlaySymbolHiding, WhiteContent};
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, MapSymbolShape, SymbolHidingInput, SymbolHidingPlan, SymbolHidingRules};

const ALL_EXTENTS: [DrawnNorthLineExtent; 4] = [
    DrawnNorthLineExtent::Off,
    DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone,
    DrawnNorthLineExtent::WhiteArea,
    DrawnNorthLineExtent::WholeMap,
];

fn map() -> UnderlayID {
    UnderlayID::new("map")
}

fn symbols() -> Vec<MapSymbolEntry> {
    vec![
        MapSymbolEntry::new(401_000, "401.0", "Open land", MapSymbolShape::Area),
        MapSymbolEntry::new(505_000, "505.0", "Path", MapSymbolShape::Line),
        MapSymbolEntry::new(601_000, "601.0", "North line", MapSymbolShape::Line),
        MapSymbolEntry::new(601_001, "601.1", "North line, blue", MapSymbolShape::Line),
    ]
}

fn codes(list: &[&str]) -> HashSet<String> {
    list.iter().map(|code| code.to_string()).collect()
}

fn north() -> HashSet<String> {
    codes(&["601.0", "601.1"])
}

fn course_with(white: Option<WhiteContent>, omits: bool, everywhere: &[&str], in_white: &[&str]) -> Course {
    let mut course = Course::new(CourseID::new("c"), "C", 10000);
    if let Some(white) = white {
        course.mask = Some(CourseMask { white_content: white, ..CourseMask::default() });
    }
    course.symbol_hiding = vec![UnderlaySymbolHiding {
        underlay: map(),
        hidden_everywhere: everywhere.iter().map(|code| code.to_string()).collect(),
        hidden_in_white: in_white.iter().map(|code| code.to_string()).collect(),
    }];
    course.omits_north_lines = omits;
    course
}

fn course(white: Option<WhiteContent>, omits: bool) -> Course {
    course_with(white, omits, &["401.0"], &["505.0"])
}

fn plan_with(course: &Course, north_line_codes: &HashSet<String>, draws_everything: bool) -> SymbolHidingPlan {
    SymbolHidingRules::plan(SymbolHidingInput {
        course,
        underlay: &map(),
        symbols: &symbols(),
        north_line_codes,
        draws_everything,
        is_overview: false,
    })
}

fn plan(course: &Course) -> SymbolHidingPlan {
    plan_with(course, &north(), false)
}

#[test]
fn an_omitting_course_hides_the_north_line_symbols_inside_and_outside_the_white_and_redraws_none() {
    struct Row {
        name: &'static str,
        white: Option<WhiteContent>,
        draws_everything: bool,
        outside: &'static [&'static str],
        inside: &'static [&'static str],
        redrawn: &'static [&'static str],
    }
    let rows = [
        Row {
            name: "white painted white",
            white: Some(WhiteContent::White),
            draws_everything: false,
            outside: &["401.0", "601.0", "601.1"],
            inside: &["401.0", "601.0", "601.1"],
            redrawn: &[],
        },
        Row {
            name: "reduced map in the white",
            white: Some(WhiteContent::MapWithoutHiddenSymbols),
            draws_everything: false,
            outside: &["401.0", "601.0", "601.1"],
            inside: &["401.0", "505.0", "601.0", "601.1"],
            redrawn: &[],
        },
        Row { name: "no white", white: None, draws_everything: false, outside: &["401.0", "601.0", "601.1"], inside: &["401.0", "601.0", "601.1"], redrawn: &[] },
        Row {
            name: "stage 1 or drawing hidden symbols hides nothing",
            white: Some(WhiteContent::MapWithoutHiddenSymbols),
            draws_everything: true,
            outside: &[],
            inside: &[],
            redrawn: &["601.0", "601.1"],
        },
    ];
    for Row { name, white, draws_everything, outside, inside, redrawn } in rows {
        let made = plan_with(&course(white, true), &north(), draws_everything);
        assert_eq!(made.outside_white, codes(outside), "{name}");
        assert_eq!(made.inside_white, codes(inside), "{name}");
        assert_eq!(made.redrawn_north_lines, codes(redrawn), "{name}");
        assert!(made.underlay_has_north_lines, "{name}");
    }
}

#[test]
fn omitting_leaves_the_stored_hiding_list_alone() {
    let omitting = course(Some(WhiteContent::White), true);
    let _ = plan(&omitting);
    assert_eq!(omitting.symbol_hiding, course(Some(WhiteContent::White), false).symbol_hiding);
}

#[test]
fn drawing_again_gives_the_plan_of_today_for_every_white() {
    for white in [None, Some(WhiteContent::White), Some(WhiteContent::MapWithoutHiddenSymbols)] {
        let mut back = course(white, true);
        back.omits_north_lines = false;
        assert_eq!(plan(&back), plan(&course(white, false)), "{white:?}");
        let expected = if white == Some(WhiteContent::MapWithoutHiddenSymbols) { HashSet::new() } else { north() };
        assert_eq!(plan(&back).redrawn_north_lines, expected);
    }
}

#[test]
fn an_underlay_without_north_line_symbols_gets_nothing_added() {
    let omitting = plan_with(&course(Some(WhiteContent::White), true), &HashSet::new(), false);
    let drawing = plan_with(&course(Some(WhiteContent::White), false), &HashSet::new(), false);
    assert_eq!(omitting, drawing);
    assert!(!omitting.underlay_has_north_lines);
}

#[test]
fn symbols_hidden_only_to_omit_north_lines_are_not_counted() {
    let all = symbols();
    assert_eq!(plan(&course(Some(WhiteContent::White), true)).shown_hidden_count(&all), 1);
    assert_eq!(plan(&course_with(Some(WhiteContent::White), true, &["401.0", "601.0"], &["505.0"])).shown_hidden_count(&all), 2);
    assert_eq!(
        plan(&course_with(Some(WhiteContent::MapWithoutHiddenSymbols), true, &["401.0"], &["505.0", "601.1"])).shown_hidden_count(&all),
        3
    );
    assert_eq!(plan(&course(Some(WhiteContent::White), false)).shown_hidden_count(&all), 1);
}

fn event(extent: DrawnNorthLineExtent, spacing: f64, true_north: bool) -> Event {
    let mut event = Event::new("E", 10000);
    event.drawn_north_lines.extent = extent;
    event.drawn_north_lines.spacing = MapLength::new(spacing, LengthUnit::MapMillimetres);
    if true_north {
        event.drawn_north_lines.angle_reference = NorthAngleReference::TrueNorth;
    }
    event
}

#[test]
fn drawn_north_lines_appear_by_extent_white_and_underlay_lines() {
    let drawing = course(Some(WhiteContent::White), false);
    let rows = [
        (DrawnNorthLineExtent::Off, true, false, false),
        (DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, true, false, true),
        (DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, true, true, false),
        (DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, false, false, false),
        (DrawnNorthLineExtent::WhiteArea, true, true, true),
        (DrawnNorthLineExtent::WhiteArea, false, false, false),
        (DrawnNorthLineExtent::WholeMap, false, true, true),
        (DrawnNorthLineExtent::WholeMap, false, false, true),
    ];
    for row in rows {
        let (extent, whitens, underlay_lines, appear) = row;
        assert_eq!(DrawnNorthLineRules::appear(&event(extent, 30.0, false), &drawing, whitens, underlay_lines), appear, "{row:?}");
    }
}

#[test]
fn an_omitting_course_never_gets_drawn_north_lines_whatever_the_extent() {
    let omitting = course(Some(WhiteContent::White), true);
    for extent in ALL_EXTENTS {
        for underlay_lines in [false, true] {
            assert!(!DrawnNorthLineRules::appear(&event(extent, 30.0, false), &omitting, true, underlay_lines));
        }
    }
}

#[test]
fn no_spacing_or_true_north_without_georeferencing_draws_nothing() {
    let drawing = course(Some(WhiteContent::White), false);
    assert!(!DrawnNorthLineRules::appear(&event(DrawnNorthLineExtent::WholeMap, 0.0, false), &drawing, true, false));
    assert!(!DrawnNorthLineRules::appear(&event(DrawnNorthLineExtent::WholeMap, 30.0, true), &drawing, true, false));
}

fn underlay(id: &str, kind: UnderlayKind, path: &str, symbols: NorthLineSymbols) -> Underlay {
    let mut underlay = Underlay::new(UnderlayID::new(id), kind, path);
    underlay.north_line_symbols = symbols;
    underlay
}

#[test]
fn remaining_underlays_are_pdf_images_and_ocad_without_known_symbols() {
    let underlays = [
        underlay("known", UnderlayKind::Ocad, "../maps/known.ocd", NorthLineSymbols::Automatic),
        underlay("pdf", UnderlayKind::Pdf, "venue.pdf", NorthLineSymbols::Automatic),
        underlay("image", UnderlayKind::Image, "scan.png", NorthLineSymbols::Automatic),
        underlay("none", UnderlayKind::Ocad, "none.ocd", NorthLineSymbols::None),
        underlay("auto", UnderlayKind::Ocad, "auto.ocd", NorthLineSymbols::Automatic),
        underlay("chosen", UnderlayKind::Ocad, "chosen.ocd", NorthLineSymbols::Chosen(Vec::new())),
        underlay("unread", UnderlayKind::Ocad, "missing.ocd", NorthLineSymbols::Automatic),
    ];
    let known: HashMap<UnderlayID, HashSet<String>> = HashMap::from([
        (UnderlayID::new("known"), codes(&["601.0"])),
        (UnderlayID::new("none"), HashSet::new()),
        (UnderlayID::new("auto"), HashSet::new()),
        (UnderlayID::new("chosen"), HashSet::new()),
    ]);
    let remaining = NorthLineOmission::remaining_underlays(&underlays, &known);
    let names: Vec<&str> = remaining.iter().map(|underlay| underlay.name.as_str()).collect();
    assert_eq!(names, ["venue.pdf", "scan.png", "none.ocd", "auto.ocd", "chosen.ocd", "missing.ocd"]);
    let reasons: Vec<NorthLineOmissionReason> = remaining.iter().map(|underlay| underlay.reason).collect();
    assert_eq!(
        reasons,
        [
            NorthLineOmissionReason::NotOcad,
            NorthLineOmissionReason::NotOcad,
            NorthLineOmissionReason::SetToNone,
            NorthLineOmissionReason::NotFoundAutomatically,
            NorthLineOmissionReason::NothingChosen,
            NorthLineOmissionReason::Unreadable,
        ]
    );
    assert_eq!(NorthLineOmission::cannot_remove_text(&remaining[..1]), "venue.pdfの磁北線は消せません（あれば残ります）");
}

#[test]
fn the_export_notice_names_each_omitting_course_once() {
    let mut a = Course::new(CourseID::new("a"), "A", 10000);
    let b = Course::new(CourseID::new("b"), "B", 10000);
    assert_eq!(NorthLineOmission::export_notice(&NorthLineOmission::omitting_course_names(&[a.clone(), b.clone()])), None);
    a.omits_north_lines = true;
    assert_eq!(
        NorthLineOmission::export_notice(&NorthLineOmission::omitting_course_names(&[a.clone(), b, a])).as_deref(),
        Some("磁北線を描かないコース（A）を含めて書き出しました")
    );
}

#[test]
fn the_title_hides_the_angle_only_for_a_turned_window_of_an_omitting_course() {
    assert_eq!(SheetTitle::orientation_text(135.0, true), "回した地図");
    assert_eq!(SheetTitle::orientation_text(0.0, true), "北が上");
    assert_eq!(SheetTitle::orientation_text(359.6, true), "北が上");
    assert_eq!(SheetTitle::orientation_text(135.0, false), "135° 回した地図");
    assert_eq!(SheetTitle::orientation_text(0.0, false), "北が上");
}
