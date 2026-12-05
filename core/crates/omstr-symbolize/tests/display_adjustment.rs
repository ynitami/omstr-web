use std::collections::BTreeMap;

use omstr_model::event::UnderlayDisplay;
use omstr_ocad::{Cmyk, OcadColor};
use omstr_symbolize::display_adjustment::DisplayAdjustment;
use omstr_symbolize::map_scene::{MapScene, SceneLayer};
use omstr_symbolize::omstr_path::Rect;

#[test]
fn grayscale_keeps_luminance_in_every_channel() {
    let [r, g, b] = DisplayAdjustment::apply(&UnderlayDisplay { dim_percent: 0.0, grayscale: true }, [1.0, 0.0, 0.0]);
    assert!((r - 0.2126).abs() < 1e-3);
    assert!((g - r).abs() < 1e-6);
    assert!((b - r).abs() < 1e-6);
}

#[test]
fn dimming_blends_towards_white() {
    let dimmed = DisplayAdjustment::apply(&UnderlayDisplay { dim_percent: 40.0, grayscale: false }, [0.0, 0.0, 0.0]);
    assert_eq!(dimmed, [0.4, 0.4, 0.4]);
    let beyond = DisplayAdjustment::apply(&UnderlayDisplay { dim_percent: 150.0, grayscale: false }, [0.2, 0.5, 0.9]);
    assert_eq!(beyond, [1.0, 1.0, 1.0]);
}

fn scene() -> MapScene {
    let color = |number: i64| OcadColor {
        number,
        name: format!("colour {number}"),
        cmyk: Cmyk { c: 0.0, m: 0.0, y: 0.0, k: 0.0 },
        overprint: false,
        opacity_percent: 100.0,
        blend: None,
        table_position: number,
    };
    MapScene {
        layers: vec![SceneLayer::new(color(1), [0.0, 0.5, 1.0]), SceneLayer::new(color(2), [1.0, 0.0, 0.0])],
        extent: Rect::new(0.0, 0.0, 10.0, 10.0),
        notes: BTreeMap::new(),
        substituted_fonts: BTreeMap::new(),
    }
}

#[test]
fn an_adjusted_scene_changes_every_layer_colour_and_nothing_else() {
    let display = UnderlayDisplay { dim_percent: 50.0, grayscale: true };
    let original = scene();
    let adjusted = original.adjusted(&display);
    for (before, after) in original.layers.iter().zip(&adjusted.layers) {
        assert_eq!(after.rgb, DisplayAdjustment::apply(&display, before.rgb));
        assert_eq!(after.color, before.color);
    }
    assert_eq!(adjusted.extent, original.extent);
    assert_eq!(original.adjusted(&UnderlayDisplay::default()), original);
}
