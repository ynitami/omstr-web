use std::sync::Arc;

use omstr_path::{AffineTransform, Path, Rect};
use omstr_pdf::pdf_import::{ImportedPage, PdfObject};
use omstr_pdf::pdf_replay::replay;
use omstr_pdf::surface::Surface;
use omstr_pdf::writer::{Blend, FillRule, GlyphRun, Rgb, RgbImage, Stroke};

#[derive(Default)]
struct Painted {
    fills: Vec<(Rect, Rgb, FillRule)>,
    strokes: Vec<(Rect, Rgb, f64)>,
    clips: usize,
    transforms: Vec<AffineTransform>,
    depth: i64,
}

impl Surface for Painted {
    fn save(&mut self) {
        self.depth += 1;
    }
    fn restore(&mut self) {
        self.depth -= 1;
    }
    fn concat(&mut self, transform: &AffineTransform) {
        self.transforms.push(*transform);
    }
    fn clip(&mut self, _path: &Path, _rule: FillRule) {
        self.clips += 1;
    }
    fn clip_rect(&mut self, _rect: Rect) {
        self.clips += 1;
    }
    fn set_state(&mut self, _blend: Blend, _alpha: f64) {}
    fn fill(&mut self, path: &Path, color: Rgb, rule: FillRule) {
        self.fills.push((path.bounding_box().expect("a filled box"), color, rule));
    }
    fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        self.fills.push((rect, color, FillRule::Winding));
    }
    fn stroke(&mut self, path: &Path, color: Rgb, stroke: &Stroke) {
        self.strokes.push((path.bounding_box().expect("a stroked box"), color, stroke.width));
    }
    fn image(&mut self, _image: &Arc<RgbImage>, _bounds: Rect) {}
    fn group(&mut self, _bounds: Rect, _alpha: f64, body: &mut dyn FnMut(&mut dyn Surface)) {
        body(self);
    }
    fn text(&mut self, _run: &GlyphRun, _placement: &AffineTransform, _color: Rgb) {}
}

fn page(content: &str) -> ImportedPage {
    ImportedPage {
        media_box: [20.0, 30.0, 360.0, 370.0],
        rotate: 90,
        content: content.as_bytes().to_vec(),
        resources: PdfObject::Dictionary(Vec::new()),
        objects: std::collections::BTreeMap::new(),
    }
}

fn replayed(content: &str) -> Painted {
    let mut painted = Painted::default();
    replay(&page(content), &mut painted);
    painted
}

fn near(a: Rect, b: Rect) -> bool {
    [a.x - b.x, a.y - b.y, a.width - b.width, a.height - b.height].iter().all(|difference| difference.abs() < 1e-9)
}

#[test]
fn rectangles_fill_in_the_colour_set_before_them() {
    let painted = replayed("q 1 0.92 0.8 rg 25 35 330 330 re f 0.85 0.1 0.15 rg 50 230 120 80 re f Q");
    assert_eq!(painted.fills.len(), 2);
    assert!(near(painted.fills[0].0, Rect::new(25.0, 35.0, 330.0, 330.0)));
    assert_eq!(painted.fills[0].1, Rgb::new(1.0, 0.92, 0.8));
    assert_eq!(painted.fills[1].1, Rgb::new(0.85, 0.1, 0.15));
}

#[test]
fn lines_and_curves_stroke_with_their_width_and_colour() {
    let painted = replayed("0 0 0 RG 1.2 w 40 50 m 340 350 l S 0.2 0.2 0.9 RG 3 w 60 330 m 140 360 240 280 320 340 c S");
    assert_eq!(painted.strokes.len(), 2);
    assert!(near(painted.strokes[0].0, Rect::new(40.0, 50.0, 300.0, 300.0)));
    assert_eq!((painted.strokes[0].1, painted.strokes[0].2), (Rgb::new(0.0, 0.0, 0.0), 1.2));
    assert_eq!((painted.strokes[1].1, painted.strokes[1].2), (Rgb::new(0.2, 0.2, 0.9), 3.0));
}

#[test]
fn a_restore_brings_back_the_colour_saved_before_it() {
    let painted = replayed("0 1 0 rg q 1 0 0 rg 0 0 1 1 re f Q 0 0 2 2 re f");
    assert_eq!(painted.fills.iter().map(|fill| fill.1).collect::<Vec<_>>(), vec![Rgb::new(1.0, 0.0, 0.0), Rgb::new(0.0, 1.0, 0.0)]);
}

#[test]
fn even_odd_fills_gray_and_cmyk_colours_and_the_concatenated_matrix_reach_the_surface() {
    let painted = replayed("0.5 g 2 0 0 2 10 20 cm 0 0 5 5 re f* 0 0 0 1 k 0 0 1 1 re f");
    assert_eq!(painted.fills[0].1, Rgb::new(0.5, 0.5, 0.5));
    assert_eq!(painted.fills[0].2, FillRule::EvenOdd);
    assert_eq!(painted.fills[1].1, Rgb::new(0.0, 0.0, 0.0));
    assert!(painted.transforms.contains(&AffineTransform::new(2.0, 0.0, 0.0, 2.0, 10.0, 20.0)));
}

#[test]
fn text_images_and_inline_images_are_passed_over_without_painting() {
    let painted = replayed("BT /F1 12 Tf (a (nested) string) Tj ET q /Im0 Do Q BI /W 1 /H 1 ID x EI 1 0 0 rg 0 0 1 1 re f");
    assert_eq!(painted.fills.len(), 1);
    assert_eq!(painted.fills[0].1, Rgb::new(1.0, 0.0, 0.0));
}

#[test]
fn the_page_is_clipped_to_its_media_box_and_unbalanced_saves_are_closed() {
    let painted = replayed("q q W n 0 0 1 1 re W n");
    assert_eq!(painted.depth, 0);
    assert!(painted.clips >= 2);
}
