mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use omstr_ocad::{Cmyk, OcadColor, OcadCoordinate, OcadFile, OcadMapWriter, OcadObject, OcadObjectType, OcadSymbol, OcadSymbolKind, OcadTextSymbol};
use omstr_path::{AffineTransform, LineCap, LineJoin, Path, Point, Rect};
use omstr_symbolize::map_scene::{even_odd, stroke_style, winding, DrawOp, MapScene};
use omstr_symbolize::scene_mesh::{rings, triangles};
use omstr_symbolize::symbolizer::Symbolizer;
use omstr_symbolize::text_op::{GlyphKey, TextOp};
use omstr_symbolize::text_run::{map_text, missing_characters, needs_japanese_font, TextRun, TextSetting};
use omstr_text::{glyph_outline, BundledFace, FontLibrary, Script};
use serde_json::Value;
use support::maps::{fixture, fixture_path, signed_area, triangle_area};

const TEXT_MAPS: [&str; 2] = ["text/text-points.ocd", "text/text-lines.ocd"];
const AREA: f64 = 1e-6;
const PLACE: f64 = 1e-9;
const MESH_AREA: f64 = 1e-5;
const MESH_BOUNDS: f64 = 1e-3;

const OVERLAPPING_GLYPHS: &[(BundledFace, u16)] = &[
    (BundledFace::LatinRegular, 97), (BundledFace::LatinRegular, 98), (BundledFace::LatinRegular, 109), (BundledFace::LatinRegular, 229), (BundledFace::LatinRegular, 230), (BundledFace::LatinRegular, 240), (BundledFace::LatinRegular, 241), (BundledFace::LatinRegular, 246), (BundledFace::LatinRegular, 268), (BundledFace::LatinRegular, 339),
    (BundledFace::LatinBold, 97), (BundledFace::LatinBold, 98), (BundledFace::LatinBold, 109), (BundledFace::LatinBold, 229), (BundledFace::LatinBold, 230), (BundledFace::LatinBold, 240), (BundledFace::LatinBold, 241), (BundledFace::LatinBold, 245), (BundledFace::LatinBold, 246), (BundledFace::LatinBold, 268), (BundledFace::LatinBold, 310), (BundledFace::LatinBold, 311), (BundledFace::LatinBold, 339), (BundledFace::LatinBold, 340),
    (BundledFace::LatinItalic, 155), (BundledFace::LatinItalic, 159), (BundledFace::LatinItalic, 215), (BundledFace::LatinItalic, 228), (BundledFace::LatinItalic, 244), (BundledFace::LatinItalic, 249), (BundledFace::LatinItalic, 263), (BundledFace::LatinItalic, 303), (BundledFace::LatinItalic, 308),
    (BundledFace::LatinBoldItalic, 154), (BundledFace::LatinBoldItalic, 155), (BundledFace::LatinBoldItalic, 159), (BundledFace::LatinBoldItalic, 173), (BundledFace::LatinBoldItalic, 188), (BundledFace::LatinBoldItalic, 215), (BundledFace::LatinBoldItalic, 228), (BundledFace::LatinBoldItalic, 244), (BundledFace::LatinBoldItalic, 249), (BundledFace::LatinBoldItalic, 263), (BundledFace::LatinBoldItalic, 276), (BundledFace::LatinBoldItalic, 303), (BundledFace::LatinBoldItalic, 308), (BundledFace::LatinBoldItalic, 316),
];

fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

fn filled_area(shapes: &[Path]) -> f64 {
    shapes.iter().map(|shape| rings(shape).iter().map(|ring| signed_area(ring)).sum::<f64>().abs()).sum()
}

fn joined(shapes: &[Path]) -> Path {
    let mut path = Path::new();
    for shape in shapes {
        path.add_path(shape);
    }
    path
}

fn even_odd_area(path: &Path) -> f64 {
    filled_area(&path.components_separated(even_odd()))
}

fn nonzero_area(path: &Path) -> f64 {
    filled_area(&path.components_separated(winding()))
}

fn close(a: f64, b: f64, relative: f64) -> bool {
    (a - b).abs() <= relative * a.abs().max(b.abs()) + 1e-12
}

fn placement(run: &TextRun) -> AffineTransform {
    AffineTransform::rotation(run.angle_degrees.to_radians()).concatenating(&AffineTransform::translation(run.anchor.x, run.anchor.y))
}

fn line_origin(run: &TextRun, width: f64, index: usize) -> Point {
    Point::new(run.origin.x - width * run.alignment_factor(), run.origin.y - index as f64 * run.line_spacing)
}

fn run_outline(run: &TextRun, setting: &TextSetting) -> Path {
    let mut outline = Path::new();
    for (index, line) in run.layout_lines(setting).iter().enumerate() {
        let origin = line_origin(run, line.width, index);
        for placed in &line.glyphs {
            let single = omstr_text::LineLayout { glyphs: vec![*placed], width: line.width, size: line.size, missing: Vec::new() };
            let glyph = setting.library.line_outline(&single, origin).transformed(&placement(run));
            if run.outline_width > 0.0 {
                outline.add_path(&glyph.stroked(&stroke_style(run.outline_width, LineCap::Butt, LineJoin::Round)).expect("a valid stroke"));
            } else {
                outline.add_path(&glyph);
            }
        }
    }
    outline
}

fn text_symbol(number: i64, style: OcadTextSymbol) -> OcadSymbol {
    OcadSymbol::new(number, "text", OcadSymbolKind::Text(style))
}

fn written(symbols: Vec<OcadSymbol>, objects: Vec<(i64, i32, &str)>) -> OcadFile {
    let mut writer = OcadMapWriter::new();
    writer.colors = vec![OcadColor::new(0, "Black", Cmyk::new(0.0, 0.0, 0.0, 100.0)), OcadColor::new(1, "Blue", Cmyk::new(100.0, 0.0, 0.0, 0.0))];
    writer.symbols = symbols;
    for (symbol, row, text) in objects {
        let mut object = OcadObject::new(symbol, OcadObjectType::UnformattedText, vec![OcadCoordinate::from_hundredths(1000, row * 1500, 0, 0)]);
        object.text = text.to_owned();
        writer.add(object, None);
    }
    OcadFile::parse(&writer.bytes().expect("a written map")).expect("a readable map")
}

fn overlapping_text_map() -> OcadFile {
    let accented = glyph_char(FontLibrary::shared_latin(), BundledFace::LatinRegular, OVERLAPPING_GLYPHS[0].1).to_string();
    written(
        vec![
            text_symbol(900_000, OcadTextSymbol { weight: 700, italic: true, ..OcadTextSymbol::new("Arial", 0, 200) }),
            text_symbol(901_000, OcadTextSymbol { framing_mode: 2, framing_color: 1, framing_width: 100, ..OcadTextSymbol::new("Arial", 0, 100) }),
            text_symbol(902_000, OcadTextSymbol::new("Arial", 0, 200)),
            text_symbol(903_000, OcadTextSymbol { framing_mode: 2, framing_color: 1, framing_width: 30, ..OcadTextSymbol::new("Arial", 0, 100) }),
        ],
        vec![(900_000, 1, "ffjfff"), (901_000, 2, "Wall"), (902_000, 3, &accented), (903_000, 4, "W I D E")],
    )
}

fn runs_by_color(file: &OcadFile, setting: &TextSetting) -> BTreeMap<i64, Vec<TextRun>> {
    let mut runs: BTreeMap<i64, Vec<TextRun>> = BTreeMap::new();
    for object in map_text(file, setting).objects {
        for run in object.runs {
            runs.entry(run.color).or_default().push(run);
        }
    }
    runs
}

fn text_ops(scene: &MapScene, color: i64) -> Vec<&TextOp> {
    scene
        .layers
        .iter()
        .filter(|layer| layer.color.number == color)
        .flat_map(|layer| &layer.ops)
        .filter_map(|op| match op {
            DrawOp::Text(text) => Some(text),
            _ => None,
        })
        .collect()
}

fn paired<'a>(scene: &'a MapScene, file: &OcadFile, setting: &TextSetting) -> Vec<(&'a TextOp, TextRun)> {
    let mut pairs = Vec::new();
    for (color, runs) in runs_by_color(file, setting) {
        let ops = text_ops(scene, color);
        assert_eq!(ops.len(), runs.len(), "text ops of color {color}");
        pairs.extend(ops.into_iter().zip(runs));
    }
    pairs
}

#[test]
fn the_scene_substitutes_the_fonts_and_notes_the_text_as_swift_did() {
    let golden: Value = serde_json::from_slice(&std::fs::read(fixture_path("text/runs.json")).expect("runs.json")).expect("JSON");
    let library = japanese_library();
    for (name, map) in TEXT_MAPS.iter().zip(golden["maps"].as_array().expect("maps")) {
        let expected: BTreeMap<String, String> =
            map["substitutedFonts"].as_object().expect("a table").iter().map(|(k, v)| (k.clone(), v.as_str().expect("a name").to_owned())).collect();
        let notes: BTreeMap<String, i64> =
            map["notes"].as_object().expect("notes").iter().map(|(k, v)| (k.clone(), v.as_i64().expect("a count"))).collect();
        let file = fixture(name);
        let scene = Symbolizer::scene_with_fonts(&file, &library);
        assert_eq!(scene.substituted_fonts, expected, "{name}");
        assert_eq!(scene.notes, notes, "{name}");
        assert_eq!(Symbolizer::scene(&file).substituted_fonts, expected, "{name} without the Japanese font");
    }
}

#[test]
fn text_ops_stand_in_their_color_layer_where_the_runs_put_each_glyph() {
    let library = japanese_library();
    let setting = TextSetting::bundled(&library);
    let mut glyphs = 0;
    for name in TEXT_MAPS.iter().chain(&["ocad/synthetic-with-text.ocd"]) {
        let file = fixture(name);
        let scene = Symbolizer::scene_with_fonts(&file, &library);
        let pairs = paired(&scene, &file, &setting);
        let all_text_ops: usize = scene.layers.iter().map(|l| l.ops.iter().filter(|op| matches!(op, DrawOp::Text(_))).count()).sum();
        assert_eq!(all_text_ops, pairs.len(), "{name}");
        for (op, run) in pairs {
            let mut expected = Vec::new();
            for (index, line) in run.layout_lines(&setting).iter().enumerate() {
                let origin = line_origin(&run, line.width, index);
                for placed in &line.glyphs {
                    let at = placement(&run).apply(Point::new(origin.x + placed.x, origin.y));
                    expected.push((GlyphKey::new(placed.face, placed.glyph, line.size, run.outline_width), at));
                }
            }
            let actual: Vec<(GlyphKey, Point)> = op.glyphs.iter().map(|g| (g.key, g.transform.apply(Point::new(0.0, 0.0)))).collect();
            assert_eq!(actual.len(), expected.len(), "{name} {:?}", run.lines);
            for ((key, at), (expected_key, expected_at)) in actual.iter().zip(&expected) {
                assert_eq!(key, expected_key, "{name} {:?}", run.lines);
                assert!(at.distance(*expected_at) <= PLACE, "{name} {:?}: {at:?} {expected_at:?}", run.lines);
            }
            glyphs += expected.len();
        }
    }
    assert!(glyphs > 400);
}

#[test]
fn every_text_op_fills_the_nonzero_union_of_its_line_outlines() {
    let library = japanese_library();
    let setting = TextSetting::bundled(&library);
    let mut compared = 0;
    let mut objects = BTreeSet::new();
    let mut apart_without_union = Vec::new();
    for (name, file) in TEXT_MAPS.iter().map(|name| (*name, fixture(name))).chain([("overlapping", overlapping_text_map())]) {
        let scene = Symbolizer::scene_with_fonts(&file, &library);
        for (op, run) in paired(&scene, &file, &setting) {
            let outline = run_outline(&run, &setting);
            let expected = nonzero_area(&outline);
            let actual = even_odd_area(&joined(&op.ink().shapes));
            assert!(close(actual, expected, AREA), "{name} {:?}: op {actual} nonzero {expected}", run.lines);
            if !close(even_odd_area(&outline), expected, AREA) {
                apart_without_union.push(format!("{name} {:?}", run.lines));
            }
            if name == TEXT_MAPS[0] {
                objects.insert(run.lines.join("\n"));
            }
            compared += 1;
        }
    }
    assert_eq!(compared, 51 + 6);
    for text in ["Omstr Hill", "Välimäki Ñandú Øre", "Framed 2"] {
        assert!(objects.contains(text), "{text}");
    }
    for op in ["text/text-points.ocd [\"Framed 2\"]", "overlapping [\"ffjfff\"]", "overlapping [\"Wall\"]", "overlapping [\"Å\"]"] {
        assert!(apart_without_union.iter().any(|differing| differing == op), "even-odd filling of the bare outlines matches the union on {op}");
    }
}

fn glyph_char(library: &FontLibrary, face: BundledFace, glyph: u16) -> char {
    let font = library.font(face).expect("a Latin face");
    (0..=0x2FFFFu32).filter_map(char::from_u32).find(|&c| font.glyph(c) == Some(glyph)).unwrap_or_else(|| panic!("{face:?} glyph {glyph} has a character"))
}

fn latin_text_symbol(number: i64, face: BundledFace) -> OcadSymbol {
    let style = face.style();
    OcadSymbol::new(
        number,
        "text",
        OcadSymbolKind::Text(OcadTextSymbol { weight: if style.bold { 700 } else { 400 }, italic: style.italic, ..OcadTextSymbol::new("Arial", 0, 200) }),
    )
}

#[test]
fn bundled_glyphs_with_overlapping_contours_fill_their_nonzero_area() {
    let library = FontLibrary::shared_latin();
    let faces = [BundledFace::LatinRegular, BundledFace::LatinBold, BundledFace::LatinItalic, BundledFace::LatinBoldItalic];
    let mut writer = OcadMapWriter::new();
    writer.colors = vec![OcadColor::new(0, "Black", Cmyk::new(0.0, 0.0, 0.0, 100.0))];
    writer.symbols = faces.iter().enumerate().map(|(i, &face)| latin_text_symbol(900_000 + i as i64 * 1000, face)).collect();
    for (row, &(face, glyph)) in OVERLAPPING_GLYPHS.iter().enumerate() {
        let number = 900_000 + faces.iter().position(|&f| f == face).expect("a Latin face") as i64 * 1000;
        let mut object = OcadObject::new(number, OcadObjectType::UnformattedText, vec![OcadCoordinate::from_hundredths(1000, row as i32 * 1000, 0, 0)]);
        object.text = glyph_char(library, face, glyph).to_string();
        writer.add(object, None);
    }
    let file = OcadFile::parse(&writer.bytes().expect("a written map")).expect("a readable map");
    let scene = Symbolizer::scene(&file);
    let ops: Vec<&TextOp> = text_ops(&scene, 0);
    assert_eq!(ops.len(), OVERLAPPING_GLYPHS.len());
    let (mut nonzero_total, mut even_odd_total) = (0.0, 0.0);
    for (op, &(face, glyph)) in ops.iter().zip(OVERLAPPING_GLYPHS) {
        assert_eq!(op.glyphs.iter().map(|g| (g.key.face, g.key.glyph)).collect::<Vec<_>>(), [(face, glyph)]);
        let size = op.glyphs[0].key.size();
        let outline = glyph_outline(library.font(face).expect("a Latin face"), glyph, size, Point::new(0.0, 0.0)).transformed(&op.glyphs[0].transform);
        let nonzero = nonzero_area(&outline);
        let triangulated: f64 = triangles(&op.ink().shapes).iter().map(triangle_area).sum();
        assert!(close(triangulated, nonzero, AREA), "{face:?} glyph {glyph}: triangles {triangulated} nonzero {nonzero}");
        nonzero_total += nonzero;
        even_odd_total += even_odd_area(&outline);
    }
    assert!(!close(even_odd_total, nonzero_total, AREA), "even-odd {even_odd_total} nonzero {nonzero_total}");
}

struct LayerTriangles {
    area: f64,
    bounds: Option<Rect>,
}

fn summed(triangles: impl IntoIterator<Item = [Point; 3]>) -> LayerTriangles {
    let mut area = 0.0;
    let mut bounds: Option<Rect> = None;
    for t in triangles {
        area += triangle_area(&t);
        for p in t {
            bounds = Some(bounds.map_or(Rect::at_point(p), |b| b.including(p)));
        }
    }
    LayerTriangles { area, bounds }
}

fn same(a: &LayerTriangles, b: &LayerTriangles) -> bool {
    let bounds_match = match (a.bounds, b.bounds) {
        (None, None) => true,
        (Some(x), Some(y)) => [x.min_x() - y.min_x(), x.min_y() - y.min_y(), x.max_x() - y.max_x(), x.max_y() - y.max_y()].iter().all(|d| d.abs() <= MESH_BOUNDS),
        _ => false,
    };
    bounds_match && close(a.area, b.area, MESH_AREA)
}

fn mesh_matches_ops(scene: &MapScene) -> bool {
    let mesh = scene.triangulate();
    scene.layers.iter().zip(&mesh.layers).all(|(layer, mesh_layer)| {
        let start = mesh_layer.first_vertex * 2;
        let vertices = &mesh.vertices[start..start + mesh_layer.vertex_count * 2];
        let point = |i: usize| Point::new(f64::from(vertices[2 * i]) + mesh.origin.x, f64::from(vertices[2 * i + 1]) + mesh.origin.y);
        let from_mesh = summed((0..mesh_layer.vertex_count / 3).map(|t| [point(3 * t), point(3 * t + 1), point(3 * t + 2)]));
        let from_ops = summed(layer.ops.iter().flat_map(|op| triangles(&op.ink().shapes)));
        same(&from_mesh, &from_ops)
    })
}

fn with_glyphs(scene: &MapScene, mut change: impl FnMut(&mut omstr_symbolize::text_op::TextGlyph)) -> MapScene {
    let mut changed = scene.clone();
    for layer in &mut changed.layers {
        for op in &mut layer.ops {
            if let DrawOp::Text(text) = op {
                text.glyphs.iter_mut().for_each(&mut change);
            }
        }
    }
    changed
}

#[test]
fn triangulation_reuses_glyph_triangles_keyed_by_face_size_and_outline() {
    let library = japanese_library();
    for name in TEXT_MAPS {
        let scene = Symbolizer::scene_with_fonts(&fixture(name), &library);
        assert!(mesh_matches_ops(&scene), "{name}");
    }
    let overlapping = Symbolizer::scene_with_fonts(&overlapping_text_map(), &library);
    assert!(mesh_matches_ops(&overlapping));
    let mut scene = Symbolizer::scene_with_fonts(&fixture(TEXT_MAPS[0]), &library);
    for (layer, extra) in scene.layers.iter_mut().zip(overlapping.layers) {
        for op in extra.ops {
            layer.append(op);
        }
    }
    assert!(mesh_matches_ops(&scene));
    let one_face = with_glyphs(&scene, |g| g.key = GlyphKey::new(BundledFace::LatinRegular, g.key.glyph, g.key.size(), g.key.outline_width()));
    assert!(!mesh_matches_ops(&one_face), "a key without the face");
    let one_size = with_glyphs(&scene, |g| g.key = GlyphKey::new(g.key.face, g.key.glyph, 1.0, g.key.outline_width()));
    assert!(!mesh_matches_ops(&one_size), "a key without the size");
    let no_outline = with_glyphs(&scene, |g| g.key = GlyphKey::new(g.key.face, g.key.glyph, g.key.size(), 0.0));
    assert!(!mesh_matches_ops(&no_outline), "a key without the outline width");
    let placed_before_caching = with_glyphs(&scene, |g| {
        g.ink = Arc::new(g.placed_ink());
        g.transform = AffineTransform::translation(0.0, 0.0);
    });
    assert!(!mesh_matches_ops(&placed_before_caching), "triangles cached with the placement");
}

#[test]
fn without_the_japanese_font_the_japanese_characters_are_left_out() {
    let library = japanese_library();
    let with = TextSetting::bundled(&library);
    let without = TextSetting::bundled(FontLibrary::shared_latin());
    for name in TEXT_MAPS {
        let file = fixture(name);
        let latin = Symbolizer::scene(&file);
        let full = Symbolizer::scene_with_fonts(&file, &library);
        let latin_glyphs = |s: &MapScene| s.layers.iter().flat_map(|l| &l.ops).filter_map(|op| if let DrawOp::Text(t) = op { Some(t.glyphs.len()) } else { None }).collect::<Vec<_>>();
        let latin_in_full: Vec<usize> = full
            .layers
            .iter()
            .flat_map(|l| &l.ops)
            .filter_map(|op| if let DrawOp::Text(t) = op { Some(t.glyphs.iter().filter(|g| g.key.face.script() == Script::Latin).count()) } else { None })
            .collect();
        assert_eq!(latin_glyphs(&latin), latin_in_full, "{name}");
        assert!(latin.layers.iter().flat_map(|l| &l.ops).all(|op| !matches!(op, DrawOp::Text(t) if t.glyphs.iter().any(|g| g.key.face.script() == Script::Japanese))));
        assert!(missing_characters(&file, &without) > 0, "{name}");
        assert_eq!(missing_characters(&file, &with), 0, "{name}");
    }
}

fn keeping(name: &str, indices: &[usize]) -> OcadFile {
    let mut file = fixture(name);
    file.objects = file.objects.into_iter().enumerate().filter(|(i, _)| indices.contains(i)).map(|(_, object)| object).collect();
    file
}

#[test]
fn the_japanese_font_is_needed_by_the_characters_and_not_by_the_font_name() {
    for (indices, expected) in [(&[22usize][..], false), (&[11, 12, 17, 18][..], false), (&[24][..], true), (&[26][..], true), (&[27][..], true), (&[19][..], true)] {
        let file = keeping(TEXT_MAPS[0], indices);
        assert_eq!(file.objects.len(), indices.len());
        assert_eq!(needs_japanese_font(&file), expected, "objects {indices:?}");
    }
    assert!(needs_japanese_font(&fixture(TEXT_MAPS[1])));
    assert!(!needs_japanese_font(&keeping(TEXT_MAPS[1], &[0])));
    assert!(needs_japanese_font(&keeping(TEXT_MAPS[1], &[1])));

    let mut writer = OcadMapWriter::new();
    writer.colors = vec![OcadColor::new(0, "Black", Cmyk::new(0.0, 0.0, 0.0, 100.0))];
    let symbol = OcadSymbol::new(900_000, "text", OcadSymbolKind::Text(OcadTextSymbol::new("Hiragino Sans", 0, 100)));
    writer.symbols = vec![symbol];
    let mut object = OcadObject::new(900_000, OcadObjectType::UnformattedText, vec![OcadCoordinate::from_hundredths(0, 0, 0, 0)]);
    object.text = "Elite 2026".to_owned();
    writer.add(object, None);
    let ascii_in_a_japanese_font = OcadFile::parse(&writer.bytes().expect("a written map")).expect("a readable map");
    assert!(!needs_japanese_font(&ascii_in_a_japanese_font));
    assert!(needs_japanese_font(&fixture("ocad/synthetic-with-text.ocd")));
    assert!(!needs_japanese_font(&fixture("ocad/synthetic-without-text.ocd")));
}
