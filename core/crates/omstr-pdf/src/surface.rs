use std::sync::Arc;

use omstr_path::{AffineTransform, Path, Rect};

use crate::pdf_import::ImportedPage;
use crate::writer::{Blend, Canvas, FillRule, GlyphRun, Rgb, RgbImage, Stroke};

pub trait Surface {
    fn save(&mut self);
    fn restore(&mut self);
    fn concat(&mut self, transform: &AffineTransform);
    fn clip(&mut self, path: &Path, rule: FillRule);
    fn clip_rect(&mut self, rect: Rect);
    fn set_state(&mut self, blend: Blend, alpha: f64);
    fn fill(&mut self, path: &Path, color: Rgb, rule: FillRule);
    fn fill_rect(&mut self, rect: Rect, color: Rgb);
    fn stroke(&mut self, path: &Path, color: Rgb, stroke: &Stroke);
    fn image(&mut self, image: &Arc<RgbImage>, bounds: Rect);
    fn group(&mut self, bounds: Rect, alpha: f64, body: &mut dyn FnMut(&mut dyn Surface));
    fn text(&mut self, run: &GlyphRun, placement: &AffineTransform, color: Rgb);
    fn imported_page(&mut self, page: &Arc<ImportedPage>) {
        crate::pdf_replay::replay(page, self);
    }
}

impl Surface for Canvas<'_> {
    fn imported_page(&mut self, page: &Arc<ImportedPage>) {
        Canvas::imported_page(self, page);
    }

    fn save(&mut self) {
        Canvas::save(self);
    }

    fn restore(&mut self) {
        Canvas::restore(self);
    }

    fn concat(&mut self, transform: &AffineTransform) {
        Canvas::concat(self, transform);
    }

    fn clip(&mut self, path: &Path, rule: FillRule) {
        Canvas::clip(self, path, rule);
    }

    fn clip_rect(&mut self, rect: Rect) {
        Canvas::clip_rect(self, rect);
    }

    fn set_state(&mut self, blend: Blend, alpha: f64) {
        Canvas::set_state(self, blend, alpha);
    }

    fn fill(&mut self, path: &Path, color: Rgb, rule: FillRule) {
        Canvas::fill(self, path, color, rule);
    }

    fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        Canvas::fill_rect(self, rect, color);
    }

    fn stroke(&mut self, path: &Path, color: Rgb, stroke: &Stroke) {
        Canvas::stroke(self, path, color, stroke);
    }

    fn image(&mut self, image: &Arc<RgbImage>, bounds: Rect) {
        Canvas::image(self, image, bounds);
    }

    fn group(&mut self, bounds: Rect, alpha: f64, body: &mut dyn FnMut(&mut dyn Surface)) {
        Canvas::group(self, bounds, alpha, |inner| body(inner));
    }

    fn text(&mut self, run: &GlyphRun, placement: &AffineTransform, color: Rgb) {
        Canvas::text(self, run, placement, color, None);
    }
}
