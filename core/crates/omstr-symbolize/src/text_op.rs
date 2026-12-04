use std::collections::HashMap;
use std::sync::Arc;

use omstr_path::{bounds_of, AffineTransform, LineCap, LineJoin, Path, Point, Rect};
use omstr_text::{glyph_outline, BundledFace, FontLibrary};

use crate::map_scene::{stroke_style, winding, Ink};
use crate::text_run::{TextRun, TextSetting};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub face: BundledFace,
    pub glyph: u16,
    size_bits: u64,
    outline_width_bits: u64,
}

impl GlyphKey {
    pub fn new(face: BundledFace, glyph: u16, size: f64, outline_width: f64) -> GlyphKey {
        GlyphKey { face, glyph, size_bits: size.to_bits(), outline_width_bits: outline_width.to_bits() }
    }

    pub fn size(&self) -> f64 {
        f64::from_bits(self.size_bits)
    }

    pub fn outline_width(&self) -> f64 {
        f64::from_bits(self.outline_width_bits)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextGlyph {
    pub key: GlyphKey,
    pub ink: Arc<Path>,
    pub transform: AffineTransform,
}

impl TextGlyph {
    pub fn placed_ink(&self) -> Path {
        self.ink.transformed(&self.transform)
    }

    pub fn bounding_box(&self) -> Option<Rect> {
        let local = self.ink.bounding_box()?;
        let corners = [
            Point::new(local.min_x(), local.min_y()),
            Point::new(local.max_x(), local.min_y()),
            Point::new(local.max_x(), local.max_y()),
            Point::new(local.min_x(), local.max_y()),
        ];
        bounds_of(corners.map(|p| self.transform.apply(p)))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextOp {
    pub glyphs: Vec<TextGlyph>,
}

impl TextOp {
    pub fn bounding_box(&self) -> Option<Rect> {
        self.glyphs.iter().filter_map(TextGlyph::bounding_box).reduce(|a, b| a.union(&b))
    }

    pub fn ink(&self) -> Ink {
        let mut placed = Path::new();
        for glyph in &self.glyphs {
            placed.add_path(&glyph.placed_ink());
        }
        Ink { shapes: placed.components_separated(winding()), opacity: 1.0 }
    }

    pub fn glyphs_apart(&self) -> bool {
        let boxes: Vec<Rect> = self.glyphs.iter().filter_map(TextGlyph::bounding_box).collect();
        boxes.iter().enumerate().all(|(i, a)| boxes[i + 1..].iter().all(|b| !a.intersects(b)))
    }
}

pub struct GlyphInks<'a> {
    library: &'a FontLibrary,
    inks: HashMap<GlyphKey, Arc<Path>>,
}

impl<'a> GlyphInks<'a> {
    pub fn new(library: &'a FontLibrary) -> GlyphInks<'a> {
        GlyphInks { library, inks: HashMap::new() }
    }

    pub fn ink(&mut self, key: GlyphKey) -> Arc<Path> {
        let library = self.library;
        self.inks.entry(key).or_insert_with(|| Arc::new(local_ink(library, key))).clone()
    }

    pub fn text_op(&mut self, run: &TextRun, setting: &TextSetting) -> TextOp {
        let placement = AffineTransform::rotation(run.angle_degrees.to_radians())
            .concatenating(&AffineTransform::translation(run.anchor.x, run.anchor.y));
        let mut glyphs = Vec::new();
        for (index, line) in run.layout_lines(setting).iter().enumerate() {
            let x = run.origin.x - line.width * run.alignment_factor();
            let y = run.origin.y - index as f64 * run.line_spacing;
            for placed in &line.glyphs {
                let key = GlyphKey::new(placed.face, placed.glyph, line.size, run.outline_width);
                let transform = AffineTransform::translation(x + placed.x, y).concatenating(&placement);
                glyphs.push(TextGlyph { key, ink: self.ink(key), transform });
            }
        }
        TextOp { glyphs }
    }
}

fn local_ink(library: &FontLibrary, key: GlyphKey) -> Path {
    let Some(font) = library.font(key.face) else { return Path::new() };
    let outline = glyph_outline(font, key.glyph, key.size(), Point::new(0.0, 0.0));
    if key.outline_width() > 0.0 {
        let style = stroke_style(key.outline_width(), LineCap::Butt, LineJoin::Round);
        return outline.stroked(&style).unwrap_or_default().normalized(winding());
    }
    outline.normalized(winding())
}
