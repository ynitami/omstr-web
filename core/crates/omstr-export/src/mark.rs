use omstr_path::{AffineTransform, Fill, FillRule, LineCap, LineJoin, Path, Point, StrokeStyle};
use omstr_text::{glyph_outline, BundledFace, FontLibrary};

use crate::dashing::dashed;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintColor {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}

impl PaintColor {
    pub const fn opaque(red: f64, green: f64, blue: f64) -> PaintColor {
        PaintColor { red, green, blue, alpha: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blend {
    Normal,
    Multiply,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StrokeMark {
    pub path: Path,
    pub width: f64,
    pub dash: Vec<f64>,
    pub cap: LineCap,
    pub join: LineJoin,
    pub miter_limit: f64,
    pub clip: Option<Path>,
}

impl StrokeMark {
    pub const CORE_GRAPHICS_MITER_LIMIT: f64 = 10.0;

    pub fn style(&self) -> StrokeStyle {
        StrokeStyle::new(self.width).cap(self.cap).join(self.join).miter_limit(self.miter_limit)
    }

    pub fn dashed_path(&self) -> Path {
        dashed(&self.path, &self.dash)
    }

    pub fn ink(&self) -> Path {
        let outline = if self.width > 0.0 {
            self.dashed_path().stroked(&self.style()).expect("a positive finite width strokes")
        } else {
            Path::new()
        };
        match &self.clip {
            Some(clip) => outline.intersection(clip, Fill::WINDING),
            None => outline,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkGlyph {
    pub character: char,
    pub utf16_index: usize,
    pub face: BundledFace,
    pub glyph: u16,
    pub origin: Point,
    pub size: f64,
    pub rotation: f64,
}

impl MarkGlyph {
    pub fn outline(&self, fonts: &FontLibrary) -> Path {
        let Some(font) = fonts.font(self.face) else { return Path::new() };
        let placement = AffineTransform::rotation(self.rotation).concatenating(&AffineTransform::translation(self.origin.x, self.origin.y));
        glyph_outline(font, self.glyph, self.size, Point::ZERO).transformed(&placement)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MarkShape {
    Fill { path: Path, rule: FillRule },
    Stroke(StrokeMark),
    Text(Vec<MarkGlyph>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub shape: MarkShape,
    pub color: PaintColor,
    pub blend: Blend,
}

impl Mark {
    pub fn ink(&self, fonts: &FontLibrary) -> Path {
        match &self.shape {
            MarkShape::Fill { path, rule } => path.normalized(*rule),
            MarkShape::Stroke(stroke) => stroke.ink(),
            MarkShape::Text(glyphs) => {
                let mut outlines = Path::new();
                for glyph in glyphs {
                    outlines.add_path(&glyph.outline(fonts));
                }
                outlines.normalized(Fill::WINDING)
            }
        }
    }
}
