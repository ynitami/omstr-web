use std::collections::BTreeMap;
use std::ops::Range;

use omstr_ocad::OcadColor;
use omstr_path::{bounds_of, AffineTransform, Fill, LineCap, LineJoin, Path, Point, Rect, StrokeStyle};

use crate::color::layer_opacity;
use crate::text_op::TextOp;

pub const RENDER_TOLERANCE_MM: f64 = 0.005;
pub const MITER_LIMIT: f64 = 4.0;
pub const TINT_CELL_LIMIT: f64 = 400_000.0;
pub const TINT_INK_PER_BOUNDING_AREA: f64 = 0.785;

pub fn even_odd() -> Fill {
    Fill::EVEN_ODD.tolerance(RENDER_TOLERANCE_MM)
}

pub fn winding() -> Fill {
    Fill::WINDING.tolerance(RENDER_TOLERANCE_MM)
}

pub fn stroke_style(width: f64, cap: LineCap, join: LineJoin) -> StrokeStyle {
    StrokeStyle::new(width).cap(cap).join(join).miter_limit(MITER_LIMIT).tolerance(RENDER_TOLERANCE_MM)
}

pub fn plain_stroke(width: f64) -> StrokeStyle {
    stroke_style(width, LineCap::Butt, LineJoin::Bevel)
}

#[derive(Clone, Debug, PartialEq)]
pub enum GlyphShape {
    Fill(Path),
    Stroke(Path, StrokeStyle),
}

impl GlyphShape {
    pub fn transformed(&self, t: &AffineTransform) -> GlyphShape {
        match self {
            GlyphShape::Fill(p) => GlyphShape::Fill(p.transformed(t)),
            GlyphShape::Stroke(p, s) => GlyphShape::Stroke(p.transformed(t), *s),
        }
    }

    pub fn bounding_box(&self) -> Option<Rect> {
        match self {
            GlyphShape::Fill(p) => p.bounding_box(),
            GlyphShape::Stroke(p, s) => p.bounding_box().map(|b| b.inset_by(-s.width / 2.0, -s.width / 2.0)),
        }
    }

    pub fn outline(&self) -> Path {
        match self {
            GlyphShape::Fill(p) => p.clone(),
            GlyphShape::Stroke(p, s) => {
                if !(s.width > 0.0) {
                    return Path::new();
                }
                p.stroked(s).unwrap_or_default()
            }
        }
    }

    fn fill_rule(&self) -> Fill {
        match self {
            GlyphShape::Fill(_) => even_odd(),
            GlyphShape::Stroke(..) => winding(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PatternCell {
    pub width: f64,
    pub height: f64,
    pub angle_degrees: f64,
    pub shapes: Vec<GlyphShape>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellGrid {
    pub first_column: i64,
    pub first_row: i64,
    pub columns: i64,
    pub rows: i64,
}

impl PatternCell {
    pub fn rotation(&self) -> AffineTransform {
        AffineTransform::rotation(self.angle_degrees.to_radians())
    }

    pub fn grid(&self, region: Rect) -> Option<CellGrid> {
        if !(self.width > 0.0 && self.height > 0.0) {
            return None;
        }
        let inverse = self.rotation().inverted()?;
        let corners = [
            Point::new(region.min_x(), region.min_y()),
            Point::new(region.max_x(), region.min_y()),
            Point::new(region.max_x(), region.max_y()),
            Point::new(region.min_x(), region.max_y()),
        ];
        let local = bounds_of(corners.iter().map(|&p| inverse.apply(p)))?;
        let columns = (local.width / self.width).ceil() + 2.0;
        let rows = (local.height / self.height).ceil() + 2.0;
        if !(columns * rows <= TINT_CELL_LIMIT) {
            return None;
        }
        Some(CellGrid {
            first_column: (local.min_x() / self.width).floor() as i64 - 1,
            first_row: (local.min_y() / self.height).floor() as i64 - 1,
            columns: columns as i64,
            rows: rows as i64,
        })
    }

    pub fn tint_opacity(&self) -> f64 {
        let inked: f64 = self
            .shapes
            .iter()
            .filter_map(GlyphShape::bounding_box)
            .map(|b| b.width * b.height * TINT_INK_PER_BOUNDING_AREA)
            .sum();
        (inked / (self.width * self.height)).min(1.0)
    }

    pub fn tiles(&self, grid: &CellGrid) -> Path {
        let rotation = self.rotation();
        let outlines: Vec<Path> = self.shapes.iter().map(GlyphShape::outline).collect();
        let mut tiles = Path::new();
        for row in grid.first_row..grid.first_row + grid.rows {
            for column in grid.first_column..grid.first_column + grid.columns {
                let t = AffineTransform::translation(column as f64 * self.width, row as f64 * self.height)
                    .concatenating(&rotation);
                for outline in &outlines {
                    tiles.add_path(&outline.transformed(&t));
                }
            }
        }
        tiles
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawOp {
    Shape(GlyphShape),
    Pattern { area: Path, cell: PatternCell },
    Text(TextOp),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ink {
    pub shapes: Vec<Path>,
    pub opacity: f64,
}

impl DrawOp {
    pub fn bounding_box(&self) -> Option<Rect> {
        match self {
            DrawOp::Shape(s) => s.bounding_box(),
            DrawOp::Pattern { area, .. } => area.bounding_box(),
            DrawOp::Text(text) => text.bounding_box(),
        }
    }

    pub fn ink(&self) -> Ink {
        match self {
            DrawOp::Shape(shape) => Ink { shapes: shape.outline().components_separated(shape.fill_rule()), opacity: 1.0 },
            DrawOp::Pattern { area, cell } => Self::pattern_ink(area, cell),
            DrawOp::Text(text) => text.ink(),
        }
    }

    fn pattern_ink(area: &Path, cell: &PatternCell) -> Ink {
        let Some(region) = area.bounding_box() else {
            return Ink::default();
        };
        if !(cell.width > 0.0 && cell.height > 0.0) {
            return Ink::default();
        }
        let Some(grid) = cell.grid(region) else {
            return Ink { shapes: area.components_separated(even_odd()), opacity: cell.tint_opacity() };
        };
        let cells = cell.tiles(&grid).normalized(winding());
        let clip = area.normalized(even_odd());
        Ink { shapes: cells.intersection(&clip, winding()).components_separated(winding()), opacity: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneLayer {
    pub color: OcadColor,
    pub rgb: [f64; 3],
    pub ops: Vec<DrawOp>,
    pub bounds: Vec<Option<Rect>>,
}

impl SceneLayer {
    pub fn new(color: OcadColor, rgb: [f64; 3]) -> Self {
        SceneLayer { color, rgb, ops: Vec::new(), bounds: Vec::new() }
    }

    pub fn append(&mut self, op: DrawOp) {
        self.bounds.push(op.bounding_box());
        self.ops.push(op);
    }

    pub fn opacity(&self) -> f64 {
        layer_opacity(&self.color)
    }

    pub fn visible_ops(&self, visible: Rect) -> impl Iterator<Item = &DrawOp> {
        self.ops.iter().zip(&self.bounds).filter(move |(_, b)| b.is_some_and(|b| b.intersects(&visible))).map(|(op, _)| op)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InsertionOrder {
    pub below: Range<usize>,
    pub above: Range<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapScene {
    pub layers: Vec<SceneLayer>,
    pub extent: Rect,
    pub notes: BTreeMap<String, i64>,
    pub substituted_fonts: BTreeMap<String, String>,
}

impl MapScene {
    pub fn color_count(&self) -> usize {
        self.layers.len()
    }

    pub fn draw_order(&self, table_positions: Range<usize>) -> Vec<usize> {
        let end = table_positions.end.min(self.layers.len());
        (table_positions.start.min(end)..end).rev().filter(|&p| self.layers[p].opacity() > 0.0).collect()
    }

    pub fn draw_all_order(&self) -> Vec<usize> {
        self.draw_order(0..self.layers.len())
    }

    pub fn draw_inserting(&self, split: usize) -> InsertionOrder {
        let split = split.min(self.layers.len());
        InsertionOrder { below: split..self.layers.len(), above: 0..split }
    }

    pub fn origin(&self) -> Point {
        Point::new(self.extent.mid_x(), self.extent.mid_y())
    }
}
