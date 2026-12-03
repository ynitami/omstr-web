use std::fmt::Write;

use omstr_path::Point;

use crate::map_scene::{Ink, MapScene};
use crate::raster_frame::RasterFrame;
use crate::scene_mesh::rings;

impl MapScene {
    pub fn svg(&self, frame: &RasterFrame, include_layer: impl Fn(usize) -> bool) -> String {
        let (width, height) = (frame.pixel_width(), frame.pixel_height());
        let mut out = String::new();
        let _ = write!(
            out,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">"
        );
        let _ = write!(out, "<rect width=\"{width}\" height=\"{height}\" fill=\"#ffffff\"/>");
        for position in self.draw_all_order() {
            if !include_layer(position) {
                continue;
            }
            let layer = &self.layers[position];
            let fill = hex(layer.rgb);
            let _ = write!(out, "<g opacity=\"{}\" fill=\"{fill}\" fill-rule=\"evenodd\">", layer.opacity());
            for op in layer.visible_ops(frame.region) {
                let Ink { shapes, opacity } = op.ink();
                let mut d = String::new();
                for shape in &shapes {
                    for ring in rings(shape) {
                        write_ring(&mut d, frame, &ring);
                    }
                }
                if d.is_empty() {
                    continue;
                }
                if opacity < 1.0 {
                    let _ = write!(out, "<path opacity=\"{opacity}\" d=\"{d}\"/>");
                } else {
                    let _ = write!(out, "<path d=\"{d}\"/>");
                }
            }
            out.push_str("</g>");
        }
        out.push_str("</svg>");
        out
    }
}

fn write_ring(d: &mut String, frame: &RasterFrame, ring: &[Point]) {
    for (i, &p) in ring.iter().enumerate() {
        let q = frame.pixel(p);
        let _ = write!(d, "{}{:.3} {:.3}", if i == 0 { 'M' } else { 'L' }, q.x, q.y);
    }
    d.push('Z');
}

fn hex(rgb: [f64; 3]) -> String {
    let byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(rgb[0]), byte(rgb[1]), byte(rgb[2]))
}
