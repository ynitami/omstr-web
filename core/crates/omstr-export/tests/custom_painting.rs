use std::path::PathBuf;

use omstr_export::custom_painting::{lay_out_lines, CustomObjectPainting, PieceShape};
use omstr_export::mark::{MarkShape, PaintColor};
use omstr_export::text_lines::text_lines;
use omstr_model::custom_objects::{
    CustomColor, CustomColorID, CustomGeometry, CustomLayers, CustomObject, CustomObjectID, CustomSymbol, CustomSymbolID, CustomSymbolKind, CustomText, LayerOrder, LayerTier,
    LineDash, TextAlignment,
};
use omstr_model::event::CourseID;
use omstr_model::north_lines::RGBColor;
use omstr_model::primitives::MapPoint;
use omstr_path::{LineCap, LineJoin, Point, Rect};
use omstr_text::{BundledFace, FontLibrary};

const MISSING_FONT: &str = "OmstrNoSuchFont";
const JAPANESE: &str = "給水所はこちら";

fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

fn color(id: &str, tier: LayerTier, position: i64) -> CustomColor {
    CustomColor { id: CustomColorID::new(id), name: id.to_owned(), rgb: RGBColor::BLACK, layer: LayerOrder { tier, position } }
}

fn symbol(id: &str, kind: CustomSymbolKind) -> CustomSymbol {
    CustomSymbol { id: CustomSymbolID::new(id), name: id.to_owned(), kind }
}

fn point_symbol(id: &str, color: &str, diameter: f64) -> CustomSymbol {
    symbol(id, CustomSymbolKind::Point { color: CustomColorID::new(color), diameter })
}

fn object(id: &str, symbol: &str, geometry: CustomGeometry) -> CustomObject {
    CustomObject { id: CustomObjectID::new(id), symbol: CustomSymbolID::new(symbol), geometry, rotation_degrees: 0.0, text: None, courses: None }
}

fn at(x: f64, y: f64) -> CustomGeometry {
    CustomGeometry::Point(MapPoint { x, y })
}

fn line(points: &[(f64, f64)], closed: bool) -> CustomGeometry {
    CustomGeometry::Path { points: points.iter().map(|(x, y)| MapPoint { x: *x, y: *y }).collect(), closed }
}

fn text_object(id: &str, symbol: &str, anchor: (f64, f64), string: &str, alignment: TextAlignment, rotation: f64) -> CustomObject {
    CustomObject { rotation_degrees: rotation, text: Some(CustomText { string: string.to_owned(), alignment, size: None }), ..object(id, symbol, at(anchor.0, anchor.1)) }
}

fn text_symbol(id: &str, font: &str) -> CustomSymbol {
    symbol(id, CustomSymbolKind::Text { color: CustomColorID::new("c"), font_name: font.to_owned(), size: 4.0, bold: false, italic: false })
}

fn order(layers: &CustomLayers) -> Vec<String> {
    let painting = CustomObjectPainting::make(layers, None, 10000, 10000, FontLibrary::shared_latin());
    assert!(!painting.pieces.is_empty());
    painting.pieces.iter().map(|piece| piece.object.raw_value().to_owned()).collect()
}

#[test]
fn order_within_a_tier_follows_the_color_position_and_sizes_are_print_millimetres() {
    let custom = CustomLayers {
        colors: vec![color("second", LayerTier::Top, 1), color("first", LayerTier::Top, 0)],
        symbols: vec![point_symbol("a", "second", 2.0), point_symbol("b", "first", 2.0)],
        objects: vec![object("on-second", "a", at(0.0, 0.0)), object("on-first", "b", at(10.0, 0.0))],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 15000, FontLibrary::shared_latin());
    let objects: Vec<&str> = painting.pieces.iter().map(|piece| piece.object.raw_value()).collect();
    assert_eq!(objects, vec!["on-first", "on-second"]);
    assert!((painting.extent(LayerTier::Top).expect("an extent").width - (10.0 + 2.0 * 1.5)).abs() < 0.001);
    assert_eq!(painting.hit(Point::new(10.5, 0.0), 0.1), Some(&CustomObjectID::new("on-first")));
    assert_eq!(painting.hit(Point::new(5.0, 0.0), 0.1), None);
}

#[test]
fn pieces_sort_by_tier_then_position_then_colour_table_place_then_original_order() {
    let tier = CustomLayers {
        colors: vec![color("listed-first", LayerTier::Top, 0), color("listed-second", LayerTier::BelowUnderlay, 9)],
        symbols: vec![point_symbol("a", "listed-first", 1.0), point_symbol("b", "listed-second", 1.0)],
        objects: vec![object("top", "a", at(0.0, 0.0)), object("below", "b", at(0.0, 0.0))],
    };
    assert_eq!(order(&tier), vec!["below", "top"]);

    let position = CustomLayers {
        colors: vec![color("listed-first", LayerTier::Top, 3), color("listed-second", LayerTier::Top, 2)],
        symbols: vec![point_symbol("a", "listed-first", 1.0), point_symbol("b", "listed-second", 1.0)],
        objects: vec![object("three", "a", at(0.0, 0.0)), object("two", "b", at(0.0, 0.0))],
    };
    assert_eq!(order(&position), vec!["two", "three"]);

    let table = CustomLayers {
        colors: vec![color("listed-first", LayerTier::Top, 0), color("listed-second", LayerTier::Top, 0)],
        symbols: vec![point_symbol("a", "listed-first", 1.0), point_symbol("b", "listed-second", 1.0)],
        objects: vec![object("on-second", "b", at(0.0, 0.0)), object("on-first", "a", at(0.0, 0.0))],
    };
    assert_eq!(order(&table), vec!["on-first", "on-second"]);

    let original = CustomLayers {
        colors: vec![color("only", LayerTier::Top, 0)],
        symbols: vec![point_symbol("a", "only", 1.0)],
        objects: vec![object("later", "a", at(0.0, 0.0)), object("earlier", "a", at(5.0, 0.0))],
    };
    assert_eq!(order(&original), vec!["later", "earlier"]);
}

#[test]
fn a_line_widens_its_extent_by_its_width_and_strokes_with_butt_ends_and_round_corners() {
    let custom = CustomLayers {
        colors: vec![CustomColor { rgb: RGBColor { red: 0.2, green: 0.4, blue: 0.6 }, ..color("c", LayerTier::Top, 0) }],
        symbols: vec![symbol("line", CustomSymbolKind::Line { color: CustomColorID::new("c"), width: 1.0, dash: LineDash::Dashed { dash: 2.0, gap: 1.0 } })],
        objects: vec![object("road", "line", line(&[(0.0, 0.0), (10.0, 0.0)], false))],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 20000, FontLibrary::shared_latin());
    assert_eq!(painting.extent(LayerTier::Top), Some(Rect::new(-2.0, -2.0, 14.0, 4.0)));
    let marks = painting.marks(LayerTier::Top);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].color, PaintColor { red: 0.2, green: 0.4, blue: 0.6, alpha: 1.0 });
    let MarkShape::Stroke(stroke) = &marks[0].shape else { panic!("a stroke") };
    assert_eq!((stroke.cap, stroke.join, stroke.miter_limit, stroke.width), (LineCap::Butt, LineJoin::Round, 10.0, 2.0));
    assert_eq!(stroke.dash, vec![4.0, 2.0]);
}

#[test]
fn of_two_overlapping_objects_the_hit_is_the_one_drawn_on_top() {
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![point_symbol("a", "c", 4.0)],
        objects: vec![object("under", "a", at(0.0, 0.0)), object("over", "a", at(1.0, 0.0))],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 10000, FontLibrary::shared_latin());
    assert_eq!(painting.hit(Point::new(0.5, 0.0), 0.0), Some(&CustomObjectID::new("over")));
    assert_eq!(painting.hit(Point::new(-1.5, 0.0), 0.0), Some(&CustomObjectID::new("under")));
}

#[test]
fn a_line_is_hit_within_half_its_width_plus_the_tolerance_with_round_ends() {
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![symbol("line", CustomSymbolKind::Line { color: CustomColorID::new("c"), width: 1.0, dash: LineDash::Solid })],
        objects: vec![object("road", "line", line(&[(0.0, 0.0), (10.0, 0.0)], false))],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 10000, FontLibrary::shared_latin());
    let hit = |x: f64, y: f64| painting.hit(Point::new(x, y), 0.5).is_some();
    assert!(hit(5.0, 0.99));
    assert!(!hit(5.0, 1.01));
    assert!(hit(10.7, 0.7), "the band ends in a half circle of radius 1");
    assert!(!hit(10.8, 0.8));
}

#[test]
fn an_area_is_hit_inside_and_within_the_tolerance_of_its_edge() {
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![symbol("area", CustomSymbolKind::Area { fill: Some(CustomColorID::new("c")), border: None, border_width: 0.0 })],
        objects: vec![object("field", "area", line(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], false))],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 10000, FontLibrary::shared_latin());
    let hit = |x: f64, y: f64| painting.hit(Point::new(x, y), 0.5).is_some();
    assert!(hit(5.0, 5.0));
    assert!(hit(10.49, 5.0));
    assert!(!hit(10.51, 5.0));
}

#[test]
fn text_is_hit_in_the_box_of_each_line_lowered_by_a_quarter_of_the_line_spacing() {
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![text_symbol("text", "Arial")],
        objects: vec![text_object("label", "text", (0.0, 0.0), "AB", TextAlignment::Left, 0.0)],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 10000, FontLibrary::shared_latin());
    let PieceShape::Text(text) = &painting.pieces[0].shape else { panic!("text") };
    assert!((text.line_spacing - 4.8).abs() < 1e-12);
    let width = text.lines[0].width();
    let hit = |x: f64, y: f64| painting.hit(Point::new(x, y), 0.1).is_some();
    assert!(hit(1.0, -1.29) && !hit(1.0, -1.31));
    assert!(hit(1.0, 3.69) && !hit(1.0, 3.71));
    assert!(hit(-0.09, 0.0) && !hit(-0.11, 0.0));
    assert!(hit(width + 0.09, 0.0) && !hit(width + 0.11, 0.0));

    let turned = CustomLayers { objects: vec![text_object("label", "text", (0.0, 0.0), "AB", TextAlignment::Left, 90.0)], ..custom };
    let painting = CustomObjectPainting::make(&turned, None, 10000, 10000, FontLibrary::shared_latin());
    assert!(painting.hit(Point::new(0.0, 1.0), 0.0).is_some());
    assert!(painting.hit(Point::new(1.5, -1.0), 0.0).is_none());
}

#[test]
fn text_lines_go_down_and_turn_with_the_object_about_its_anchor() {
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![text_symbol("text", "Arial")],
        objects: vec![text_object("label", "text", (10.0, 20.0), "AB\nC", TextAlignment::Right, 90.0)],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 10000, FontLibrary::shared_latin());
    let PieceShape::Text(text) = &painting.pieces[0].shape else { panic!("text") };
    let glyphs = text.glyphs();
    assert_eq!(glyphs.len(), 3);
    let (first_width, second_width) = (text.lines[0].width(), text.lines[1].width());
    let c = &glyphs[2];
    assert_eq!(c.character, 'C');
    assert_eq!(c.utf16_index, 3);
    let local = Point::new(-second_width + text.lines[1].layout.glyphs[0].x, -4.8);
    assert!((c.origin.x - (10.0 - local.y)).abs() < 1e-9 && (c.origin.y - (20.0 + local.x)).abs() < 1e-9, "{:?}", c.origin);
    let a = &glyphs[0];
    assert!((a.origin.x - 10.0).abs() < 1e-9 && (a.origin.y - (20.0 - first_width + text.lines[0].layout.glyphs[0].x)).abs() < 1e-9, "{:?}", a.origin);
    assert!((c.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
}

#[test]
fn japanese_text_with_a_missing_font_is_drawn_as_real_text_and_the_substitution_names_the_drawing_fonts() {
    let fonts = japanese_library();
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![text_symbol("text", MISSING_FONT)],
        objects: vec![text_object("label", "text", (8.0, -78.0), JAPANESE, TextAlignment::Left, 0.0)],
    };
    let painting = CustomObjectPainting::make(&custom, Some(&CourseID::new("A")), 10000, 10000, &fonts);
    assert_eq!(painting.missing_glyphs, 0);
    let drawing = painting.substituted_fonts.get(MISSING_FONT).expect("a substitution");
    assert!(!drawing.is_empty());
    assert!(!drawing.iter().any(|name| name == MISSING_FONT));
    assert_eq!(drawing, &vec!["BIZUDGothic-Regular".to_owned()]);
    let PieceShape::Text(text) = &painting.pieces[0].shape else { panic!("text") };
    assert_eq!(text.glyphs().iter().map(|glyph| glyph.character).collect::<String>(), JAPANESE);
    assert!(text.glyphs().iter().all(|glyph| glyph.face == BundledFace::JapaneseRegular));
}

#[test]
fn a_font_the_bundled_face_stands_for_is_not_recorded_as_substituted() {
    let fonts = japanese_library();
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![text_symbol("arial", "Arial"), text_symbol("hiragino", "Hiragino Sans"), text_symbol("mixed", "Arial Narrow")],
        objects: vec![
            text_object("latin", "arial", (0.0, 0.0), "Water", TextAlignment::Left, 0.0),
            text_object("japanese", "hiragino", (0.0, 10.0), JAPANESE, TextAlignment::Left, 0.0),
            text_object("other", "mixed", (0.0, 20.0), "Water 給水", TextAlignment::Left, 0.0),
        ],
    };
    let painting = CustomObjectPainting::make(&custom, None, 10000, 10000, &fonts);
    assert_eq!(painting.pieces.len(), 3);
    assert!(!painting.substituted_fonts.contains_key("Arial"));
    assert!(!painting.substituted_fonts.contains_key("Hiragino Sans"));
    assert_eq!(painting.substituted_fonts.get("Arial Narrow"), Some(&vec!["Arimo-Regular".to_owned(), "BIZUDGothic-Regular".to_owned()]));
}

#[test]
fn an_object_named_for_a_course_in_another_normal_form_is_shown_on_it() {
    let custom = CustomLayers {
        colors: vec![color("c", LayerTier::Top, 0)],
        symbols: vec![point_symbol("a", "c", 1.0)],
        objects: vec![
            CustomObject { courses: Some(vec![CourseID::new("Caf\u{e9}")]), ..object("cafe", "a", at(0.0, 0.0)) },
            CustomObject { courses: Some(vec![CourseID::new("B")]), ..object("other", "a", at(0.0, 0.0)) },
        ],
    };
    let painting = CustomObjectPainting::make(&custom, Some(&CourseID::new("Cafe\u{301}")), 10000, 10000, FontLibrary::shared_latin());
    assert_eq!(painting.pieces.iter().map(|piece| piece.object.raw_value()).collect::<Vec<_>>(), vec!["cafe"]);
    let all = CustomObjectPainting::make(&custom, None, 10000, 10000, FontLibrary::shared_latin());
    assert_eq!(all.pieces.len(), 2);
}

#[test]
fn text_splits_on_every_newline_character_like_foundation() {
    assert_eq!(text_lines("a\r\nb"), vec!["a", "", "b"]);
    assert_eq!(text_lines("a\u{2028}b"), vec!["a", "b"]);
    assert_eq!(text_lines("a\u{85}b"), vec!["a", "b"]);
    assert_eq!(text_lines("ab"), vec!["ab"]);
    let laid = lay_out_lines(FontLibrary::shared_latin(), "a\r\nb", BundledFace::LatinRegular, 4.0);
    assert_eq!(laid.iter().map(|line| line.utf16_start).collect::<Vec<_>>(), vec![0, 2, 3]);
}
