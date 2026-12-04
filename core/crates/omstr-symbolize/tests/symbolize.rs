mod support;

use std::collections::BTreeMap;

use omstr_ocad::{Cmyk, OcadColor, OcadFile};
use omstr_path::{Path, Point, Rect};
use omstr_symbolize::map_scene::{plain_stroke, winding, DrawOp, GlyphShape, MapScene, PatternCell, SceneLayer};
use omstr_symbolize::scene_mesh::{rings, triangles};
use omstr_symbolize::symbolizer::Symbolizer;
use support::json::Json;
use support::maps::{fixture, fixture_path, signed_area, triangle_area};

#[test]
fn file_without_objects_yields_no_vertices_or_layers() {
    let mut bytes = vec![0u8; 36];
    bytes[0..2].copy_from_slice(&0x0CADu16.to_le_bytes());
    bytes[4..6].copy_from_slice(&12i16.to_le_bytes());
    let file = OcadFile::parse(&bytes).expect("header-only file parses");

    let mesh = Symbolizer::scene(&file).triangulate();

    assert!(mesh.vertices.is_empty());
    assert!(mesh.layers.is_empty());
}

#[test]
fn origin_plus_relative_extent_is_the_swift_extent_including_text_anchors() {
    let json = Json::parse(&std::fs::read_to_string(fixture_path("ocad-read/synthetic-with-text.json")).expect("json"));
    let extent = json.get("derived").get("extent");
    let expected = ["minX", "minY", "maxX", "maxY"].map(|k| extent.get(k).number());

    let mesh = Symbolizer::scene(&fixture("ocad/synthetic-with-text.ocd")).triangulate();
    let (o, e) = (mesh.origin, mesh.relative_extent);
    let absolute = [e[0] as f64 + o.x, e[1] as f64 + o.y, e[2] as f64 + o.x, e[3] as f64 + o.y];

    assert_eq!(absolute, expected);
    assert_eq!(o, Point::new((expected[0] + expected[2]) / 2.0, (expected[1] + expected[3]) / 2.0));
}

#[test]
fn layers_follow_the_color_table_including_colors_without_objects() {
    let file = fixture("ocad-read/fixture-rich-symbols.ocd");
    let scene = Symbolizer::scene(&file);
    let numbers: Vec<i64> = scene.layers.iter().map(|l| l.color.number).collect();
    assert_eq!(numbers, file.colors.iter().map(|c| c.number).collect::<Vec<_>>());
    assert!(scene.layers.iter().any(|l| l.ops.is_empty()));
    assert_eq!(scene.triangulate().layers.len(), file.colors.len());
}

#[test]
fn synthetic_maps_leave_no_notes_and_only_the_text_map_adds_text_ops() {
    let without = Symbolizer::scene(&fixture("ocad/synthetic-without-text.ocd"));
    let with = Symbolizer::scene(&fixture("ocad/synthetic-with-text.ocd"));
    assert!(without.notes.is_empty() && with.notes.is_empty());
    let is_text = |op: &&DrawOp| matches!(op, DrawOp::Text(_));
    let text_ops = |s: &MapScene| s.layers.iter().map(|l| l.ops.iter().filter(is_text).count()).sum::<usize>();
    assert_eq!(text_ops(&without), 0);
    assert!(text_ops(&with) > 0);
    let other_ops = |s: &MapScene| s.layers.iter().map(|l| l.ops.iter().filter(|op| !is_text(op)).cloned().collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(other_ops(&with), other_ops(&without));
}

#[test]
fn triangle_area_of_every_op_matches_its_even_odd_fill_area_within_one_millionth() {
    for map in ["ocad/synthetic-without-text.ocd", "ocad-read/fixture-rich-symbols.ocd"] {
        let scene = Symbolizer::scene(&fixture(map));
        for (position, layer) in scene.layers.iter().enumerate() {
            for (index, op) in layer.ops.iter().enumerate() {
                let ink = op.ink();
                let fill: f64 = ink.shapes.iter().map(|s| rings(s).iter().map(|r| signed_area(r)).sum::<f64>().abs()).sum();
                let triangulated: f64 = triangles(&ink.shapes).iter().map(triangle_area).sum();
                assert!(
                    (triangulated - fill).abs() <= fill * 1e-6 + 1e-9,
                    "{map} layer {position} op {index}: triangles {triangulated} fill {fill}"
                );
            }
        }
    }
}

#[test]
fn rectangle_symbol_becomes_a_closed_outline_beside_the_line_text_and_both_are_noted() {
    let scene = Symbolizer::scene(&fixture("ocad-read/fixture-line-text-and-rectangle.ocd"));
    let ops: Vec<&DrawOp> = scene.layers.iter().flat_map(|l| &l.ops).collect();
    assert_eq!(ops.len(), 2);
    assert_eq!(scene.layers[0].ops.len(), 1);
    assert_eq!(ops.iter().filter(|op| matches!(op, DrawOp::Text(text) if !text.glyphs.is_empty())).count(), 1);
    let DrawOp::Shape(GlyphShape::Stroke(path, style)) = ops[0] else { panic!("rectangle is a stroke") };
    assert_eq!(*style, plain_stroke(0.3));
    let outline = path.flatten(0.01);
    assert_eq!(outline.len(), 1);
    assert!(outline[0].closed);
    assert_eq!(outline[0].points[..4], [Point::new(0.0, 0.0), Point::new(30.0, 0.0), Point::new(30.0, 20.0), Point::new(0.0, 20.0)]);
    assert_eq!(
        scene.notes,
        BTreeMap::from([("line text drawn straight from its first segment".to_string(), 1), ("rectangle corner radius drawn square".to_string(), 1)])
    );
}

fn layer_with(op: DrawOp) -> MapScene {
    let mut layer = SceneLayer::new(OcadColor::new(0, "0", Cmyk::new(0.0, 0.0, 0.0, 100.0)), [0.0; 3]);
    layer.append(op);
    MapScene { layers: vec![layer], extent: Rect::new(0.0, 0.0, 30.0, 30.0), notes: BTreeMap::new(), substituted_fonts: BTreeMap::new() }
}

fn square(x: f64, y: f64, size: f64) -> Path {
    let mut path = Path::new();
    path.add_rect(Rect::new(x, y, size, size));
    path
}

#[test]
fn overlapping_pattern_elements_leave_no_hole_where_they_overlap() {
    let mut cross = Path::new();
    cross.move_to(Point::new(0.0, 2.0)).line_to(Point::new(4.0, 2.0));
    let cell = PatternCell {
        width: 10.0,
        height: 10.0,
        angle_degrees: 0.0,
        shapes: vec![GlyphShape::Fill(square(1.0, 1.0, 2.0)), GlyphShape::Fill(square(2.0, 1.5, 2.0)), GlyphShape::Stroke(cross, plain_stroke(0.5))],
    };
    let scene = layer_with(DrawOp::Pattern { area: square(0.0, 0.0, 30.0), cell });
    let ink = scene.layers[0].ops[0].ink();
    let mut inked = Path::new();
    for shape in &ink.shapes {
        inked.add_path(shape);
    }
    for (x, y) in [(2.5, 2.8), (12.5, 12.8), (1.5, 2.0), (21.5, 22.0), (3.8, 2.0)] {
        assert!(inked.contains(Point::new(x, y), winding()), "({x}, {y}) is inked");
    }
    assert_eq!(ink.opacity, 1.0);
}

#[test]
fn pattern_with_more_than_400000_cells_becomes_a_tint_with_swift_coverage() {
    let mut dot = Path::new();
    dot.add_ellipse(Rect::new(0.0, 0.0, 0.02, 0.02));
    let cell = PatternCell { width: 0.04, height: 0.04, angle_degrees: 30.0, shapes: vec![GlyphShape::Fill(dot)] };
    let scene = layer_with(DrawOp::Pattern { area: square(0.0, 0.0, 30.0), cell });

    let ink = scene.layers[0].ops[0].ink();
    let expected = 0.02 * 0.02 * 0.785 / (0.04 * 0.04);
    assert!((ink.opacity - expected).abs() < 1e-12);
    let area: f64 = ink.shapes.iter().map(|s| rings(s).iter().map(|r| signed_area(r)).sum::<f64>().abs()).sum();
    assert!((area - 900.0).abs() < 1e-6);

    let mesh = scene.triangulate();
    assert!(!mesh.chunks.is_empty());
    assert!(mesh.chunks.iter().all(|c| (c.opacity as f64 - expected).abs() < 1e-6));
    assert_eq!(mesh.layers[0].opacity, 1.0);
}

#[test]
fn hatch_lines_are_clipped_by_the_even_odd_area_with_its_hole() {
    let mut area = square(0.0, 0.0, 30.0);
    area.add_path(&square(10.0, 10.0, 10.0));
    let mut line = Path::new();
    line.move_to(Point::new(0.0, 0.0)).line_to(Point::new(50.0, 0.0));
    let cell = PatternCell { width: 50.0, height: 1.0, angle_degrees: 0.0, shapes: vec![GlyphShape::Stroke(line, plain_stroke(0.5))] };
    let ink = layer_with(DrawOp::Pattern { area, cell }).layers[0].ops[0].ink();
    let mut inked = Path::new();
    for shape in &ink.shapes {
        inked.add_path(shape);
    }
    assert!(inked.contains(Point::new(5.0, 5.0), winding()));
    assert!(!inked.contains(Point::new(15.0, 15.0), winding()));
    assert!(!inked.contains(Point::new(31.0, 5.0), winding()));
}
