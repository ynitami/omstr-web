use std::collections::BTreeMap;

use omstr_ocad::{Cmyk, OcadColor};
use omstr_path::{Path, Point, Rect};
use omstr_symbolize::map_scene::{DrawOp, GlyphShape, MapScene, SceneLayer};
use omstr_symbolize::raster_frame::RasterFrame;

const RED: [f64; 3] = [1.0, 0.0, 0.0];
const BLUE: [f64; 3] = [0.0, 0.0, 1.0];

fn full() -> Rect {
    Rect::new(0.0, 0.0, 10.0, 10.0)
}

fn color(position: i64, opacity: f64) -> OcadColor {
    OcadColor { opacity_percent: opacity, table_position: position, ..OcadColor::new(position, position.to_string(), Cmyk::new(0.0, 0.0, 0.0, 0.0)) }
}

fn square(color: OcadColor, rgb: [f64; 3]) -> SceneLayer {
    let mut path = Path::new();
    path.add_rect(full());
    let mut layer = SceneLayer::new(color, rgb);
    layer.append(DrawOp::Shape(GlyphShape::Fill(path)));
    layer
}

fn scene(top_opacity: f64) -> MapScene {
    MapScene {
        layers: vec![square(color(0, top_opacity), RED), square(color(1, 100.0), BLUE)],
        extent: full(),
        notes: BTreeMap::new(),
        substituted_fonts: BTreeMap::new(),
    }
}

fn composite(scene: &MapScene, order: &[usize], below: [f64; 3]) -> [i64; 3] {
    let mut pixel = below;
    for &position in order {
        let layer = &scene.layers[position];
        let a = layer.opacity();
        for c in 0..3 {
            pixel[c] = layer.rgb[c] * a + pixel[c] * (1.0 - a);
        }
    }
    pixel.map(|c| (c * 255.0).round() as i64)
}

#[test]
fn draws_the_first_table_entry_on_top() {
    let scene = scene(100.0);
    assert_eq!(scene.draw_all_order(), vec![1, 0]);
    assert_eq!(composite(&scene, &scene.draw_all_order(), [1.0; 3]), [255, 0, 0]);
}

#[test]
fn inserts_the_overlay_between_the_colours_around_the_split() {
    let scene = scene(100.0);
    let drawn_with_overlay = |split: usize| {
        let order = scene.draw_inserting(split);
        (scene.draw_order(order.below), scene.draw_order(order.above))
    };
    assert_eq!(drawn_with_overlay(1), (vec![1], vec![0]));
    assert_eq!(drawn_with_overlay(2), (vec![], vec![1, 0]));
    assert_eq!(drawn_with_overlay(0), (vec![1, 0], vec![]));
}

#[test]
fn blends_a_translucent_colour_with_what_is_below() {
    let scene = scene(50.0);
    assert_eq!(scene.layers[0].opacity(), 0.5);
    assert_eq!(scene.triangulate().layers[0].opacity, 0.5);
    let [r, g, b] = composite(&scene, &scene.draw_all_order(), [1.0; 3]);
    assert!((r - 128).abs() <= 2 && g == 0 && (b - 127).abs() <= 2);
}

#[test]
fn maps_map_millimetres_to_pixels_with_y_down() {
    let frame = RasterFrame::new(full(), 4.0);
    assert_eq!(frame.pixel(Point::new(2.0, 9.0)), Point::new(8.0, 4.0));
}

#[test]
fn keeps_a_layer_without_opacity_but_does_not_draw_it() {
    let scene = scene(0.0);
    assert_eq!(scene.color_count(), 2);
    assert_eq!(scene.triangulate().layers.len(), 2);
    assert_eq!(scene.draw_all_order(), vec![1]);
}
