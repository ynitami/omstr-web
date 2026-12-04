use omstr_path::{Path, Point};

use crate::face::FontData;

struct Builder {
    path: Path,
    scale: f64,
    origin: Point,
}

impl Builder {
    fn point(&self, x: f32, y: f32) -> Point {
        Point::new(self.origin.x + f64::from(x) * self.scale, self.origin.y + f64::from(y) * self.scale)
    }
}

impl ttf_parser::OutlineBuilder for Builder {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.point(x, y);
        self.path.move_to(p);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.point(x, y);
        self.path.line_to(p);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (control, to) = (self.point(x1, y1), self.point(x, y));
        self.path.quad_to(control, to);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (first, second, to) = (self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        self.path.cubic_to(first, second, to);
    }

    fn close(&mut self) {
        self.path.close();
    }
}

pub fn glyph_outline(font: &FontData, glyph: u16, size: f64, origin: Point) -> Path {
    let mut builder = Builder { path: Path::new(), scale: size / font.units_per_em(), origin };
    font.face().outline_glyph(ttf_parser::GlyphId(glyph), &mut builder);
    builder.path
}
