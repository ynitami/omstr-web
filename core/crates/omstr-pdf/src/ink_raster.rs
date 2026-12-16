use std::sync::Arc;

use omstr_export::class_label::InkGrid;
use omstr_export::dashing::dashed;
use omstr_path::{AffineTransform, Fill, Path, PathElement, Point, Rect, StrokeStyle};
use omstr_text::{glyph_outline, FontLibrary};

use crate::surface::Surface;
use crate::writer::{Blend, FillRule, GlyphRun, Rgb, RgbImage, Stroke};

const SAMPLES: usize = 4;
const CURVE_STEPS: usize = 8;

#[derive(Clone)]
struct State {
    transform: AffineTransform,
    clip: Option<Arc<Vec<f32>>>,
    blend: Blend,
    alpha: f64,
}

pub struct GrayRaster<'f> {
    width: usize,
    height: usize,
    pixels_per_millimetre: f64,
    gray: Vec<f64>,
    state: State,
    stack: Vec<State>,
    fonts: &'f FontLibrary,
}

fn luminance(color: Rgb) -> f64 {
    let linear = 0.2126 * srgb_to_linear(color.red) + 0.7152 * srgb_to_linear(color.green) + 0.0722 * srgb_to_linear(color.blue);
    linear_to_srgb(linear.clamp(0.0, 1.0))
}

fn srgb_to_linear(value: f64) -> f64 {
    if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
}

fn linear_to_srgb(value: f64) -> f64 {
    if value <= 0.003_130_8 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 }
}

fn flatten(path: &Path, transform: &AffineTransform) -> Vec<Vec<Point>> {
    let mut rings: Vec<Vec<Point>> = Vec::new();
    let mut current = Point::ZERO;
    for element in path.elements() {
        match *element {
            PathElement::MoveTo(p) => {
                rings.push(vec![transform.apply(p)]);
                current = p;
            }
            PathElement::LineTo(p) => {
                if let Some(ring) = rings.last_mut() {
                    ring.push(transform.apply(p));
                }
                current = p;
            }
            PathElement::QuadTo(control, p) => {
                if let Some(ring) = rings.last_mut() {
                    for step in 1..=CURVE_STEPS {
                        let t = step as f64 / CURVE_STEPS as f64;
                        let u = 1.0 - t;
                        let q = Point::new(u * u * current.x + 2.0 * u * t * control.x + t * t * p.x, u * u * current.y + 2.0 * u * t * control.y + t * t * p.y);
                        ring.push(transform.apply(q));
                    }
                }
                current = p;
            }
            PathElement::CubicTo(first, second, p) => {
                if let Some(ring) = rings.last_mut() {
                    for step in 1..=CURVE_STEPS {
                        let t = step as f64 / CURVE_STEPS as f64;
                        let u = 1.0 - t;
                        let q = Point::new(
                            u * u * u * current.x + 3.0 * u * u * t * first.x + 3.0 * u * t * t * second.x + t * t * t * p.x,
                            u * u * u * current.y + 3.0 * u * u * t * first.y + 3.0 * u * t * t * second.y + t * t * t * p.y,
                        );
                        ring.push(transform.apply(q));
                    }
                }
                current = p;
            }
            PathElement::Close => {
                if let Some(first) = rings.last().and_then(|ring| ring.first().copied()) {
                    current = first;
                }
            }
        }
    }
    rings
}

impl<'f> GrayRaster<'f> {
    pub fn new(paper_millimetres: (f64, f64), pixels_per_millimetre: f64, fonts: &'f FontLibrary) -> GrayRaster<'f> {
        let width = (paper_millimetres.0 * pixels_per_millimetre).ceil().max(0.0) as usize;
        let height = (paper_millimetres.1 * pixels_per_millimetre).ceil().max(0.0) as usize;
        GrayRaster {
            width,
            height,
            pixels_per_millimetre,
            gray: vec![1.0; width * height],
            state: State { transform: AffineTransform::new(pixels_per_millimetre, 0.0, 0.0, pixels_per_millimetre, 0.0, 0.0), clip: None, blend: Blend::Normal, alpha: 1.0 },
            stack: Vec::new(),
            fonts,
        }
    }

    pub fn gray_at(&self, column: usize, row: usize) -> f64 {
        self.gray[row * self.width + column]
    }

    pub fn ink_grid(&self) -> InkGrid {
        let ink: Vec<f64> = self.gray.iter().map(|gray| 1.0 - gray).collect();
        InkGrid::new(self.width, self.height, self.pixels_per_millimetre, &ink)
    }

    fn coverage(&self, path: &Path, rule: FillRule) -> Vec<f32> {
        let rings = flatten(path, &self.state.transform);
        let mut coverage = vec![0.0_f32; self.width * self.height];
        let mut edges: Vec<(Point, Point)> = Vec::new();
        for ring in &rings {
            for (index, &start) in ring.iter().enumerate() {
                let end = ring[(index + 1) % ring.len()];
                if start.y != end.y {
                    edges.push((start, end));
                }
            }
        }
        if edges.is_empty() {
            return coverage;
        }
        let min_y = edges.iter().map(|(a, b)| a.y.min(b.y)).fold(f64::INFINITY, f64::min).floor().max(0.0) as usize;
        let max_y = (edges.iter().map(|(a, b)| a.y.max(b.y)).fold(f64::NEG_INFINITY, f64::max).ceil().max(0.0) as usize).min(self.height);
        let weight = 1.0 / (SAMPLES * SAMPLES) as f32;
        let mut crossings: Vec<(f64, i32)> = Vec::new();
        for row in min_y..max_y {
            for sub_row in 0..SAMPLES {
                let y = row as f64 + (sub_row as f64 + 0.5) / SAMPLES as f64;
                crossings.clear();
                for (a, b) in &edges {
                    let (low, high, direction) = if a.y < b.y { (a, b, 1) } else { (b, a, -1) };
                    if y < low.y || y >= high.y {
                        continue;
                    }
                    let x = low.x + (y - low.y) * (high.x - low.x) / (high.y - low.y);
                    crossings.push((x, direction));
                }
                crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut winding = 0;
                for pair in crossings.windows(2) {
                    winding += pair[0].1;
                    let inside = match rule {
                        FillRule::Winding => winding != 0,
                        FillRule::EvenOdd => winding % 2 != 0,
                    };
                    if !inside {
                        continue;
                    }
                    let (left, right) = (pair[0].0, pair[1].0);
                    for sub_column in 0..SAMPLES {
                        let offset = (sub_column as f64 + 0.5) / SAMPLES as f64;
                        let first = (left - offset).ceil().max(0.0) as usize;
                        let last = ((right - offset).ceil().max(0.0) as usize).min(self.width);
                        for column in first..last {
                            coverage[row * self.width + column] += weight;
                        }
                    }
                }
            }
        }
        if let Some(clip) = &self.state.clip {
            for (value, limit) in coverage.iter_mut().zip(clip.iter()) {
                *value = value.min(*limit);
            }
        }
        coverage
    }

    fn paint(&mut self, coverage: &[f32], color: Rgb) {
        let source = luminance(color);
        let alpha = self.state.alpha;
        for (pixel, amount) in self.gray.iter_mut().zip(coverage) {
            let amount = f64::from(*amount).min(1.0) * alpha;
            if amount <= 0.0 {
                continue;
            }
            *pixel = match self.state.blend {
                Blend::Multiply => *pixel * (1.0 - amount * (1.0 - source)),
                Blend::Normal | Blend::Saturation => *pixel * (1.0 - amount) + source * amount,
            };
        }
    }
}

impl Surface for GrayRaster<'_> {
    fn save(&mut self) {
        self.stack.push(self.state.clone());
    }

    fn restore(&mut self) {
        if let Some(state) = self.stack.pop() {
            self.state = state;
        }
    }

    fn concat(&mut self, transform: &AffineTransform) {
        self.state.transform = transform.concatenating(&self.state.transform);
    }

    fn clip(&mut self, path: &Path, rule: FillRule) {
        let coverage = self.coverage(path, rule);
        self.state.clip = Some(Arc::new(coverage));
    }

    fn clip_rect(&mut self, rect: Rect) {
        let mut path = Path::new();
        path.add_rect(rect);
        self.clip(&path, FillRule::Winding);
    }

    fn set_state(&mut self, blend: Blend, alpha: f64) {
        self.state.blend = blend;
        self.state.alpha *= alpha;
    }

    fn fill(&mut self, path: &Path, color: Rgb, rule: FillRule) {
        if self.state.blend == Blend::Saturation {
            return;
        }
        let coverage = self.coverage(path, rule);
        self.paint(&coverage, color);
    }

    fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        let mut path = Path::new();
        path.add_rect(rect);
        self.fill(&path, color, FillRule::Winding);
    }

    fn stroke(&mut self, path: &Path, color: Rgb, stroke: &Stroke) {
        if !(stroke.width > 0.0) {
            return;
        }
        let style = StrokeStyle::new(stroke.width).cap(stroke.cap).join(stroke.join).miter_limit(stroke.miter_limit);
        let outline = dashed(path, &stroke.dash).stroked(&style).unwrap_or_default().normalized(Fill::WINDING);
        self.fill(&outline, color, FillRule::Winding);
    }

    fn image(&mut self, image: &Arc<RgbImage>, bounds: Rect) {
        let placement = AffineTransform::new(bounds.width, 0.0, 0.0, bounds.height, bounds.x, bounds.y).concatenating(&self.state.transform);
        let Some(inverse) = placement.inverted() else { return };
        let corners = [Point::new(0.0, 0.0), Point::new(1.0, 0.0), Point::new(0.0, 1.0), Point::new(1.0, 1.0)].map(|corner| placement.apply(corner));
        let min_x = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min).floor().max(0.0) as usize;
        let max_x = (corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max).ceil().max(0.0) as usize).min(self.width);
        let min_y = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min).floor().max(0.0) as usize;
        let max_y = (corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max).ceil().max(0.0) as usize).min(self.height);
        let alpha = self.state.alpha;
        for row in min_y..max_y {
            for column in min_x..max_x {
                let unit = inverse.apply(Point::new(column as f64 + 0.5, row as f64 + 0.5));
                if !(0.0..1.0).contains(&unit.x) || !(0.0..1.0).contains(&unit.y) {
                    continue;
                }
                let image_x = ((unit.x * f64::from(image.width)) as usize).min(image.width as usize - 1);
                let image_y = (((1.0 - unit.y) * f64::from(image.height)) as usize).min(image.height as usize - 1);
                let at = (image_y * image.width as usize + image_x) * 3;
                let color = Rgb::new(f64::from(image.rgb[at]) / 255.0, f64::from(image.rgb[at + 1]) / 255.0, f64::from(image.rgb[at + 2]) / 255.0);
                let clip = self.state.clip.as_ref().map_or(1.0, |clip| f64::from(clip[row * self.width + column]));
                let opacity = image.alpha.as_ref().map_or(1.0, |values| f64::from(values[image_y * image.width as usize + image_x]) / 255.0);
                let amount = (clip * alpha * opacity).min(1.0);
                let pixel = &mut self.gray[row * self.width + column];
                *pixel = *pixel * (1.0 - amount) + luminance(color) * amount;
            }
        }
    }

    fn group(&mut self, _bounds: Rect, alpha: f64, body: &mut dyn FnMut(&mut dyn Surface)) {
        self.save();
        self.state.alpha *= alpha;
        body(self);
        self.restore();
    }

    fn text(&mut self, run: &GlyphRun, placement: &AffineTransform, color: Rgb) {
        let Some(font) = self.fonts.font(run.face) else { return };
        let mut outline = Path::new();
        for placed in &run.glyphs {
            outline.add_path(&glyph_outline(font, placed.glyph, run.size, Point::new(placed.x, 0.0)).transformed(placement));
        }
        self.fill(&outline, color, FillRule::Winding);
    }
}
