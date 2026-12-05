use omstr_model::event::UnderlayDisplay;

use crate::map_scene::MapScene;

pub const LUMINANCE_WEIGHTS: [f64; 3] = [0.2126, 0.7152, 0.0722];

pub struct DisplayAdjustment;

impl DisplayAdjustment {
    pub fn apply(display: &UnderlayDisplay, rgb: [f64; 3]) -> [f64; 3] {
        let [mut r, mut g, mut b] = rgb;
        if display.grayscale {
            let luma = LUMINANCE_WEIGHTS[0] * r + LUMINANCE_WEIGHTS[1] * g + LUMINANCE_WEIGHTS[2] * b;
            (r, g, b) = (luma, luma, luma);
        }
        let k = (display.dim_percent / 100.0).clamp(0.0, 1.0);
        [r + (1.0 - r) * k, g + (1.0 - g) * k, b + (1.0 - b) * k]
    }
}

impl MapScene {
    pub fn adjusted(&self, display: &UnderlayDisplay) -> MapScene {
        let mut copy = self.clone();
        if display.grayscale || display.dim_percent > 0.0 {
            for layer in &mut copy.layers {
                layer.rgb = DisplayAdjustment::apply(display, layer.rgb);
            }
        }
        copy
    }
}
