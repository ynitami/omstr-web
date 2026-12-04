use std::collections::BTreeMap;
use std::path::PathBuf;

use omstr_path::Point;
use omstr_text::{millimetres, BundledFace, FontLibrary, FontMetrics, TableMeasures};

fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

#[test]
fn the_latin_face_keeps_the_arial_widths_and_the_kerning_of_eleven() {
    let library = FontLibrary::shared_latin();
    let line = library.layout_line("11", BundledFace::LatinRegular, 2048.0);
    let positions: Vec<f64> = line.glyphs.iter().map(|g| g.x).collect();
    assert_eq!(positions, [0.0, 987.0]);
    assert_eq!(line.width, 987.0 + 1139.0);
    assert_eq!(library.layout_line("Omstr", BundledFace::LatinBold, 2048.0).width, 1593.0 + 1821.0 + 1139.0 + 682.0 + 797.0);
}

#[test]
fn table_measures_replace_the_font_advances_kerning_and_metrics() {
    let library = FontLibrary::shared_latin();
    let metrics = FontMetrics { ascent: 0.9, descent: 0.2, leading: 0.03, cap_height: 0.7, x_height: 0.5 };
    let table = TableMeasures {
        advances: BTreeMap::from([('1', 0.5), ('2', 0.25)]),
        kerning: BTreeMap::from([(('1', '2'), -0.125)]),
        metrics: Some(metrics),
    };
    let line = library.layout_line_with("112A", BundledFace::LatinRegular, 2.0, &table);
    let positions: Vec<f64> = line.glyphs.iter().map(|g| g.x).collect();
    assert_eq!(positions, [0.0, 1.0, 1.75, 2.25]);
    assert_eq!(line.width, 2.25 + 2.0 * 1366.0 / 2048.0);
    assert_eq!(library.metrics_with(BundledFace::LatinRegular, 2.0, &table), Some(metrics.scaled(2.0)));
}

#[test]
fn characters_the_latin_face_lacks_come_from_the_japanese_face() {
    let library = japanese_library();
    let line = library.layout_line("Aの（", BundledFace::LatinRegular, 1.0);
    let faces: Vec<BundledFace> = line.glyphs.iter().map(|g| g.face).collect();
    assert_eq!(faces, [BundledFace::LatinRegular, BundledFace::JapaneseRegular, BundledFace::JapaneseRegular]);
    assert_eq!(line.glyphs[1].advance, 1.0);
    assert!(line.missing.is_empty());
    let bold = library.layout_line("A池", BundledFace::JapaneseBold, 1.0);
    assert_eq!(bold.glyphs.iter().map(|g| g.face).collect::<Vec<_>>(), [BundledFace::LatinBold, BundledFace::JapaneseBold]);
}

#[test]
fn without_the_japanese_face_japanese_characters_are_left_out_and_reported() {
    let library = FontLibrary::shared_latin();
    let line = library.layout_line("A池B", BundledFace::JapaneseRegular, 1.0);
    assert_eq!(line.glyphs.iter().map(|g| (g.character, g.utf16_index)).collect::<Vec<_>>(), [('A', 0), ('B', 2)]);
    assert_eq!(line.missing, ['池']);
    assert!(!library.has_japanese());
    assert_eq!(library.metrics(BundledFace::JapaneseRegular, 1.0), None);
}

#[test]
fn string_indices_count_utf16_units() {
    let library = japanese_library();
    let line = library.layout_line("𠮷A", BundledFace::JapaneseRegular, 1.0);
    assert_eq!(line.missing, ['𠮷']);
    assert_eq!(line.glyphs[0].utf16_index, 2);
}

#[test]
fn metrics_come_from_the_hhea_table() {
    let library = japanese_library();
    let latin = library.metrics(BundledFace::LatinRegular, 2048.0).expect("metrics");
    assert_eq!((latin.ascent, latin.descent, latin.leading, latin.cap_height), (1854.0, 434.0, 67.0, 1409.0));
    let japanese = library.metrics(BundledFace::JapaneseRegular, 2048.0).expect("metrics");
    assert_eq!((japanese.ascent, japanese.descent, japanese.leading), (1802.0, 246.0, 0.0));
}

#[test]
fn outlines_are_in_millimetres_with_y_up_from_the_baseline_origin() {
    let library = FontLibrary::shared_latin();
    let size = millimetres(100);
    let line = library.layout_line("1", BundledFace::LatinRegular, size);
    let outline = library.line_outline(&line, Point::new(10.0, 20.0));
    let bounds = outline.bounding_box().expect("ink");
    let unit = size / 2048.0;
    assert!((bounds.min_x() - (10.0 + 156.0 * unit)).abs() < 1e-9);
    assert!((bounds.max_y() - (20.0 + 1409.0 * unit)).abs() < 1e-9);
    assert!((bounds.min_y() - 20.0).abs() < 1e-9);
}
