use omstr_wasm::MapDocument;

fn repository(path: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"))).expect("a file in the repository")
}

fn document(map: &str) -> MapDocument {
    MapDocument::parse(&repository(map)).expect("a readable map")
}

#[test]
fn a_map_with_japanese_text_draws_it_once_the_japanese_fonts_are_given() {
    let mut document = document("fixtures/text/text-points.ocd");
    assert!(document.needs_japanese_fonts());
    assert!(!document.has_japanese_fonts());
    let latin_glyphs = document.text_glyph_count();
    let latin_vertices = document.tessellate().vertex_count();
    assert!(document.missing_characters() > 0);

    document.with_japanese_fonts(repository("fonts/BIZUDGothic-Regular.ttf"), repository("fonts/BIZUDGothic-Bold.ttf")).expect("readable fonts");

    assert!(document.has_japanese_fonts());
    assert_eq!(document.missing_characters(), 0);
    assert!(document.text_glyph_count() > latin_glyphs);
    assert!(document.tessellate().vertex_count() > latin_vertices);
}

#[test]
fn unreadable_japanese_fonts_are_refused_and_the_latin_drawing_stays() {
    let mut document = document("fixtures/text/text-points.ocd");
    let glyphs = document.text_glyph_count();
    assert!(document.with_japanese_fonts(b"not a font".to_vec(), b"not a font".to_vec()).is_err());
    assert!(!document.has_japanese_fonts());
    assert_eq!(document.text_glyph_count(), glyphs);
}

#[test]
fn a_map_without_text_needs_no_japanese_fonts() {
    let document = document("fixtures/ocad/synthetic-without-text.ocd");
    assert!(!document.needs_japanese_fonts());
    assert_eq!(document.text_glyph_count(), 0);
    assert_eq!(document.missing_characters(), 0);
}

#[test]
fn text_glyphs_describe_every_drawn_glyph_of_the_scene() {
    let mut document = document("fixtures/text/text-points.ocd");
    document.with_japanese_fonts(repository("fonts/BIZUDGothic-Regular.ttf"), repository("fonts/BIZUDGothic-Bold.ttf")).expect("readable fonts");
    let fields = document.text_glyphs();
    let stride = document.text_glyph_fields();
    assert_eq!(fields.len() % stride, 0);
    assert_eq!(fields.len() / stride, document.text_glyph_count());
    let glyphs: Vec<&[f64]> = fields.chunks(stride).collect();
    assert!(glyphs.iter().any(|g| g[4] == 1.0) && glyphs.iter().any(|g| g[4] == 0.0));
    assert!(glyphs.iter().all(|g| g[12] > 0.0 || g[7] > 0.0));
    assert_eq!(glyphs.iter().map(|g| g[0] as usize).collect::<std::collections::BTreeSet<_>>().len(), 48);
}
