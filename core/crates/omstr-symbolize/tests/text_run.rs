use omstr_ocad::{Cmyk, OcadColor, OcadCoordinate, OcadFile, OcadLineTextSymbol, OcadMapWriter, OcadObject, OcadObjectType, OcadSymbol, OcadSymbolKind, OcadTextSymbol};
use omstr_symbolize::text_run::{map_text, text_runs, ObjectText, TextSetting, COLOR_NOT_IN_TABLE, FRAMING_NOT_DRAWN, LINE_TEXT_DRAWN_STRAIGHT};
use omstr_text::{FontLibrary, FontResolver};

const BLACK: i64 = 0;
const BLUE: i64 = 1;
const UNKNOWN_COLOR: i64 = 99;

fn at(x: i32, y: i32) -> OcadCoordinate {
    OcadCoordinate::from_hundredths(x * 100, y * 100, 0, 0)
}

fn text_symbol(style: OcadTextSymbol) -> OcadSymbol {
    OcadSymbol::new(900_000, "text", OcadSymbolKind::Text(style))
}

fn object(symbol: &OcadSymbol, object_type: OcadObjectType, coordinates: Vec<OcadCoordinate>, text: &str) -> OcadObject {
    let mut object = OcadObject::new(symbol.number, object_type, coordinates);
    object.text = text.to_owned();
    object
}

fn runs_of(symbol: &OcadSymbol, object: &OcadObject, fonts: &mut FontResolver) -> ObjectText {
    text_runs(object, symbol, fonts, &TextSetting::bundled(FontLibrary::shared_latin()))
}

fn point_text(style: OcadTextSymbol, text: &str) -> (ObjectText, FontResolver) {
    let symbol = text_symbol(style);
    let mut fonts = FontResolver::new();
    let runs = runs_of(&symbol, &object(&symbol, OcadObjectType::UnformattedText, vec![at(10, 10)], text), &mut fonts);
    (runs, fonts)
}

#[test]
fn an_empty_text_still_resolves_its_font_and_records_the_substitution() {
    let (text, fonts) = point_text(OcadTextSymbol::new("Omstr Missing Font", BLACK, 100), "");
    assert_eq!(text, ObjectText::default());
    assert_eq!(fonts.substitutions().get("Omstr Missing Font").map(String::as_str), Some("Arial"));
}

#[test]
fn only_the_first_empty_line_is_dropped() {
    let (text, _) = point_text(OcadTextSymbol::new("Arial", BLACK, 100), "\n\nMiddle\r\n\n");
    assert_eq!(text.runs.len(), 1);
    assert_eq!(text.runs[0].lines, ["", "Middle", "", ""]);
    let (only_breaks, _) = point_text(OcadTextSymbol::new("Arial", BLACK, 100), "\n");
    assert_eq!(only_breaks.runs[0].lines, [""]);
}

#[test]
fn line_text_keeps_its_breaks_and_carriage_returns_on_one_line() {
    let style = OcadLineTextSymbol { font_name: "Arial".to_owned(), font_color: BLUE, font_size_tenths_point: 100, weight: 400, italic: false, alignment: 0 };
    let symbol = OcadSymbol::new(971_000, "line text", OcadSymbolKind::LineText(style));
    let mut fonts = FontResolver::new();
    let text = runs_of(&symbol, &object(&symbol, OcadObjectType::LineText, vec![at(5, 35), at(40, 20)], "Along\r\nthe\npath"), &mut fonts);
    assert_eq!(text.notes, [LINE_TEXT_DRAWN_STRAIGHT]);
    assert_eq!(text.runs.len(), 1);
    assert_eq!(text.runs[0].lines, ["Along\r\nthe\npath"]);
    assert_eq!(text.runs[0].color, BLUE);
}

#[test]
fn a_weight_of_500_and_above_is_bold() {
    let weighted = |weight: i64| {
        let (text, _) = point_text(OcadTextSymbol { weight, ..OcadTextSymbol::new("Arial", BLACK, 100) }, "Weight");
        text.runs[0].style().bold
    };
    assert!(!weighted(499));
    assert!(weighted(500));
}

#[test]
fn framing_mode_two_without_a_width_adds_no_run_and_no_note() {
    let (text, _) = point_text(OcadTextSymbol { framing_mode: 2, framing_color: BLUE, framing_width: 0, ..OcadTextSymbol::new("Arial", BLACK, 100) }, "Framed");
    assert_eq!(text.notes, Vec::<&str>::new());
    assert_eq!(text.runs.iter().map(|run| (run.color, run.outline_width)).collect::<Vec<_>>(), [(BLACK, 0.0)]);
}

#[test]
fn a_framed_text_returns_the_framing_run_before_the_body() {
    let (text, _) = point_text(OcadTextSymbol { framing_mode: 2, framing_color: BLUE, framing_width: 30, ..OcadTextSymbol::new("Arial", BLACK, 100) }, "Framed");
    assert_eq!(text.notes, Vec::<&str>::new());
    assert_eq!(text.runs.iter().map(|run| (run.color, run.outline_width)).collect::<Vec<_>>(), [(BLUE, 0.3), (BLACK, 0.0)]);
    let (shadow, _) = point_text(OcadTextSymbol { framing_mode: 1, framing_color: BLUE, framing_width: 30, ..OcadTextSymbol::new("Arial", BLACK, 100) }, "Shadow");
    assert_eq!(shadow.notes, [FRAMING_NOT_DRAWN]);
    assert_eq!(shadow.runs.len(), 1);
}

#[test]
fn the_map_drops_a_run_whose_color_is_not_in_the_table_and_keeps_the_other() {
    let mut writer = OcadMapWriter::new();
    writer.colors = vec![OcadColor::new(BLACK, "Black", Cmyk::new(0.0, 0.0, 0.0, 100.0))];
    let symbol = text_symbol(OcadTextSymbol { framing_mode: 2, framing_color: UNKNOWN_COLOR, framing_width: 30, ..OcadTextSymbol::new("Arial", BLACK, 100) });
    writer.symbols = vec![symbol.clone()];
    writer.add(object(&symbol, OcadObjectType::UnformattedText, vec![at(10, 10)], "Framed"), None);
    let file = OcadFile::parse(&writer.bytes().expect("a written map")).expect("a readable map");
    let map = map_text(&file, &TextSetting::bundled(FontLibrary::shared_latin()));
    assert_eq!(map.objects.len(), 1);
    assert_eq!(map.objects[0].runs.iter().map(|run| run.color).collect::<Vec<_>>(), [BLACK]);
    assert_eq!(map.notes.iter().map(|(key, count)| (key.as_str(), *count)).collect::<Vec<_>>(), [(COLOR_NOT_IN_TABLE, 1)]);
}
