#[path = "support/synthetic_map.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod synthetic_map;

use std::collections::{BTreeSet, HashSet};

use omstr_export::composer::{above_purple_positions, below_purple_positions, purple_mode, PurpleMode};
use omstr_export::japanese_text::needs_japanese_text;
use omstr_export::loaded_underlay::{swatch_color, LoadedUnderlay};
use omstr_export::mask_painting::MaskPainting;
use omstr_export::north_line_choice::{north_line_codes, north_line_options, north_line_symbols};
use omstr_model::event::{PurpleBlend, Underlay, UnderlayID, UnderlayKind};
use omstr_model::north_lines::{NorthLineSymbols, RGBColor};
use omstr_model::symbol_hiding_rules::MapSymbolShape;
use omstr_ocad::{OcadAreaSymbol, OcadLineSymbol, OcadSymbol, OcadSymbolKind};
use omstr_path::{Path, Rect};
use synthetic_map::*;

const HIDDEN: i64 = 701_000;
const UNUSED: i64 = 702_000;

fn underlay(kind: UnderlayKind, blend: PurpleBlend, split: Option<i64>) -> Underlay {
    let mut underlay = Underlay::new(UnderlayID::new("map"), kind, "map.ocd");
    underlay.purple_blend = blend;
    underlay.lower_purple_position = split;
    underlay
}

fn loaded() -> LoadedUnderlay {
    let mut symbols = symbols();
    let mut hidden = OcadSymbol::new(HIDDEN, "隠れた線", OcadSymbolKind::Line(OcadLineSymbol::plain(1, 20)));
    hidden.status = 2;
    symbols.push(hidden);
    symbols.push(OcadSymbol::new(UNUSED, "使わない面", OcadSymbolKind::Area(OcadAreaSymbol::filled(2))));
    let mut objects = objects();
    objects.push(omstr_ocad::OcadObject::new(HIDDEN, omstr_ocad::OcadObjectType::Line, vec![point(1.0, -1.0), point(2.0, -1.0)]));
    let file = ocad_file_with(symbols, objects);
    LoadedUnderlay::ocad(&underlay(UnderlayKind::Ocad, PurpleBlend::Insert, Some(3)), &file, Rect::new(0.0, -SIZE, SIZE, SIZE), 1)
}

#[test]
fn a_swatch_colour_rounds_each_component_to_a_byte_with_halves_away_from_zero() {
    assert_eq!(swatch_color([0.5 / 255.0, 0.49 / 255.0, 1.0]), RGBColor { red: 1.0 / 255.0, green: 0.0, blue: 1.0 });
    assert_eq!(swatch_color([0.73, 0.21, 0.0]), RGBColor { red: 186.0 / 255.0, green: 54.0 / 255.0, blue: 0.0 });
}

#[test]
fn the_symbol_list_carries_every_field_including_hidden_and_unused_symbols() {
    let underlay = loaded();
    assert_eq!(underlay.symbols.len(), symbols().len() + 2);
    let entry = |number: i64| underlay.symbols.iter().find(|symbol| symbol.number == number).expect("an entry");

    let hidden = entry(HIDDEN);
    assert_eq!((hidden.code.as_str(), hidden.name.as_str(), hidden.is_hidden_in_ocad, hidden.is_used, hidden.shape), ("701.0", "隠れた線", true, true, MapSymbolShape::Line));
    assert_eq!(hidden.color, Some(RGBColor { red: 0.0, green: 0.0, blue: 0.0 }));

    let unused = entry(UNUSED);
    assert_eq!((unused.is_hidden_in_ocad, unused.is_used, unused.shape), (false, false, MapSymbolShape::Area));
    assert_eq!(unused.color, Some(RGBColor { red: 1.0, green: 186.0 / 255.0, blue: 54.0 / 255.0 }));

    let road = entry(BLACK_ROAD);
    assert_eq!((road.code.as_str(), road.is_hidden_in_ocad, road.is_used), ("505.0", false, true));
    assert_eq!(underlay.color_table_count, colors().len() as i64);
    assert!(underlay.supports_purple_insertion());
}

#[test]
fn north_line_choices_pick_the_detected_or_the_named_symbols_and_nothing_on_an_image() {
    let map = loaded();
    let detected: BTreeSet<i64> = [BLACK_NORTH_LINE, BLUE_NORTH_LINE].into();
    assert_eq!(north_line_symbols(&NorthLineSymbols::Automatic, &map), detected);
    assert_eq!(north_line_symbols(&NorthLineSymbols::Chosen(vec!["505.0".into(), "999.0".into()]), &map), [BLACK_ROAD].into());
    assert_eq!(north_line_symbols(&NorthLineSymbols::Chosen(vec!["701.0".into()]), &map), [HIDDEN].into(), "a choice is looked up among every symbol");
    assert_eq!(north_line_symbols(&NorthLineSymbols::None, &map), BTreeSet::new());
    assert_eq!(north_line_codes(&NorthLineSymbols::Automatic, &map), HashSet::from(["601.0".to_owned(), "601.1".to_owned()]));

    let image = LoadedUnderlay::raster(&underlay(UnderlayKind::Image, PurpleBlend::Insert, None), Rect::new(0.0, 0.0, 1.0, 1.0), 1);
    assert_eq!(north_line_symbols(&NorthLineSymbols::Automatic, &image), BTreeSet::new());
    assert!(north_line_options(&image).is_empty());

    let options = north_line_options(&map);
    assert!(!options.is_empty());
    assert!(options.iter().all(|option| option.code != "701.0"), "a symbol hidden in OCAD is not offered");
    assert_eq!(options.iter().filter(|option| option.detected).map(|option| option.code.as_str()).collect::<Vec<_>>(), vec!["601.0", "601.1"]);
}

#[test]
fn purple_is_inserted_only_into_an_ocad_map_set_to_insert() {
    let ocad = loaded();
    assert_eq!(purple_mode(std::slice::from_ref(&ocad)), PurpleMode::Insert { split: 3 });
    let multiplied = LoadedUnderlay { purple_blend: PurpleBlend::Multiply, ..ocad.clone() };
    assert_eq!(purple_mode(&[multiplied]), PurpleMode::MultiplyOnTop);
    let image = LoadedUnderlay::raster(&underlay(UnderlayKind::Image, PurpleBlend::Insert, Some(3)), Rect::new(0.0, 0.0, 1.0, 1.0), 1);
    assert_eq!(purple_mode(std::slice::from_ref(&image)), PurpleMode::MultiplyOnTop);
    assert_eq!(purple_mode(&[image, ocad]), PurpleMode::Insert { split: 3 });
}

#[test]
fn the_colour_table_splits_below_first_then_above_even_past_its_end() {
    assert_eq!((below_purple_positions(3, 7), above_purple_positions(3, 7)), (3..7, 0..3));
    assert_eq!((below_purple_positions(9, 7), above_purple_positions(9, 7)), (7..7, 0..7));
    assert_eq!((below_purple_positions(0, 7), above_purple_positions(0, 7)), (0..7, 0..0));
}

#[test]
fn white_hides_only_with_some_opacity_and_a_white_area_and_leaves_one_minus_the_opacity() {
    let mut square = Path::new();
    square.add_rect(Rect::new(0.0, 0.0, 10.0, 10.0));
    let mask = |white: Path, opacity: f64| MaskPainting { white, opacity, north_lines: BTreeSet::new(), reduced_maps: BTreeSet::new() };
    assert!(mask(square.clone(), 0.6).hides());
    assert!(!mask(Path::new(), 0.6).hides());
    assert!(!mask(square.clone(), 0.0).hides());
    assert!((mask(square.clone(), 0.6).underlay_opacity_in_white().expect("partial white") - 0.4).abs() < 1e-12);
    assert_eq!(mask(square.clone(), 1.0).underlay_opacity_in_white(), None);
    assert_eq!(mask(Path::new(), 0.6).underlay_opacity_in_white(), None);
}

#[test]
fn text_needs_the_japanese_face_only_for_characters_arimo_lacks() {
    assert!(needs_japanese_text("給水所"));
    assert!(needs_japanese_text("A 給"));
    assert!(!needs_japanese_text("Water café"));
    assert!(!needs_japanese_text("a\r\nb\u{2028}c"));
}
