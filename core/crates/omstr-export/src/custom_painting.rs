use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;

use omstr_model::custom_objects::{
    CustomColor, CustomColorID, CustomGeometry, CustomLayers, CustomObject, CustomObjectID, CustomSymbol, CustomSymbolKind, LayerOrder,
    LayerTier, LineDash, TextAlignment,
};
use omstr_edit::swift_text::same;
use omstr_model::event::CourseID;
use omstr_path::{AffineTransform, Fill, FillRule, LineCap, LineJoin, Path, Point, Rect, StrokeStyle};
use omstr_text::{BundledFace, FontLibrary, FontRequest, FontResolver, LineLayout, Script, Style};

use crate::mark::{Blend, Mark, MarkGlyph, MarkShape, PaintColor, StrokeMark};
use crate::text_lines::text_lines;

pub const LAYER_TIERS: [LayerTier; 4] = [LayerTier::BelowUnderlay, LayerTier::BetweenUnderlayBands, LayerTier::AboveUnderlayBelowUpperPurple, LayerTier::Top];

pub fn tier_index(tier: LayerTier) -> usize {
    LAYER_TIERS.iter().position(|known| *known == tier).expect("every tier is listed")
}

pub fn bundled_face_name(face: BundledFace) -> &'static str {
    face.file_name().strip_suffix(".ttf").unwrap_or(face.file_name())
}

pub fn bundled_face_stands_for(face: BundledFace, requested: &str) -> bool {
    let requested = requested.to_lowercase();
    match face.script() {
        Script::Latin => ["arial", "helvetica", "helvetica neue"].contains(&requested.as_str()),
        Script::Japanese => requested.starts_with("hiragino"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomTextLine {
    pub layout: LineLayout,
    pub utf16_start: usize,
}

impl CustomTextLine {
    pub fn width(&self) -> f64 {
        self.layout.width
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomTextPiece {
    pub lines: Vec<CustomTextLine>,
    pub anchor: Point,
    pub alignment_factor: f64,
    pub line_spacing: f64,
    pub rotation_degrees: f64,
}

impl CustomTextPiece {
    pub fn line_origin(&self, index: usize) -> Point {
        Point::new(-self.lines[index].width() * self.alignment_factor, -(index as f64) * self.line_spacing)
    }

    pub fn placement(&self) -> AffineTransform {
        AffineTransform::rotation(self.rotation_degrees * PI / 180.0).concatenating(&AffineTransform::translation(self.anchor.x, self.anchor.y))
    }

    pub fn glyphs(&self) -> Vec<MarkGlyph> {
        let placement = self.placement();
        let rotation = self.rotation_degrees * PI / 180.0;
        let mut glyphs = Vec::new();
        for (index, line) in self.lines.iter().enumerate() {
            let origin = self.line_origin(index);
            for placed in &line.layout.glyphs {
                glyphs.push(MarkGlyph {
                    character: placed.character,
                    utf16_index: line.utf16_start + placed.utf16_index,
                    face: placed.face,
                    glyph: placed.glyph,
                    origin: placement.apply(Point::new(origin.x + placed.x, origin.y)),
                    size: line.layout.size,
                    rotation,
                });
            }
        }
        glyphs
    }

    pub fn reach(&self) -> f64 {
        let width = self.lines.iter().map(CustomTextLine::width).reduce(f64::max).unwrap_or(0.0);
        width + self.line_spacing * (self.lines.len() + 1) as f64
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PieceShape {
    Fill(Path),
    Stroke { path: Path, width: f64, dash: Vec<f64> },
    Text(CustomTextPiece),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomPiece {
    pub object: CustomObjectID,
    pub color: PaintColor,
    pub layer: LayerOrder,
    pub shape: PieceShape,
}

impl CustomPiece {
    pub fn bounds(&self) -> Option<Rect> {
        match &self.shape {
            PieceShape::Fill(path) => path.bounding_box(),
            PieceShape::Stroke { path, width, .. } => path.bounding_box().map(|bounds| bounds.inset_by(-width, -width)),
            PieceShape::Text(text) => {
                let reach = text.reach();
                Some(Rect::new(text.anchor.x - reach, text.anchor.y - reach, reach * 2.0, reach * 2.0))
            }
        }
    }

    pub fn mark(&self) -> Mark {
        let shape = match &self.shape {
            PieceShape::Fill(path) => MarkShape::Fill { path: path.clone(), rule: FillRule::Winding },
            PieceShape::Stroke { path, width, dash } => MarkShape::Stroke(StrokeMark {
                path: path.clone(),
                width: *width,
                dash: dash.clone(),
                cap: LineCap::Butt,
                join: LineJoin::Round,
                miter_limit: StrokeMark::CORE_GRAPHICS_MITER_LIMIT,
                clip: None,
            }),
            PieceShape::Text(text) => MarkShape::Text(text.glyphs()),
        };
        Mark { shape, color: self.color, blend: Blend::Normal }
    }

    pub fn hits(&self, point: Point, tolerance: f64) -> bool {
        match &self.shape {
            PieceShape::Fill(path) => path.contains(point, Fill::WINDING) || rounded_band(path, tolerance * 2.0).contains(point, Fill::WINDING),
            PieceShape::Stroke { path, width, .. } => rounded_band(path, width + tolerance * 2.0).contains(point, Fill::WINDING),
            PieceShape::Text(text) => {
                let radians = -text.rotation_degrees * PI / 180.0;
                let (dx, dy) = (point.x - text.anchor.x, point.y - text.anchor.y);
                let local = Point::new(dx * radians.cos() - dy * radians.sin(), dx * radians.sin() + dy * radians.cos());
                text.lines.iter().enumerate().any(|(index, line)| {
                    let width = line.width();
                    let spacing = text.line_spacing;
                    let line_box = Rect::new(-width * text.alignment_factor, -(index as f64) * spacing - spacing * 0.25, width, spacing).inset_by(-tolerance, -tolerance);
                    line_box.contains(local)
                })
            }
        }
    }
}

fn rounded_band(path: &Path, width: f64) -> Path {
    path.stroked(&StrokeStyle::new(width).cap(LineCap::Round).join(LineJoin::Round).miter_limit(1.0)).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomObjectPainting {
    pub pieces: Vec<CustomPiece>,
    pub substituted_fonts: BTreeMap<String, Vec<String>>,
    pub missing_glyphs: usize,
}

impl CustomObjectPainting {
    pub fn make(custom: &CustomLayers, course: Option<&CourseID>, map_scale: i64, print_scale: i64, fonts: &FontLibrary) -> CustomObjectPainting {
        let colors = first_by_id(&custom.colors, |color| color.id.clone());
        let symbols = first_by_id(&custom.symbols, |symbol| symbol.id.clone());
        let mut color_index: HashMap<CustomColorID, usize> = HashMap::new();
        for (index, color) in custom.colors.iter().enumerate() {
            color_index.entry(color.id.clone()).or_insert(index);
        }
        let mut builder = Builder { colors, paper_to_map: print_scale as f64 / map_scale as f64, fonts, resolver: FontResolver::new(), pieces: Vec::new(), substitutions: BTreeMap::new(), missing_glyphs: 0 };
        let shown: Vec<&CustomObject> = match course {
            Some(course) => custom.objects.iter().filter(|object| object.courses.as_ref().is_none_or(|courses| courses.iter().any(|shown| same(shown.raw_value(), course.raw_value())))).collect(),
            None => custom.objects.iter().collect(),
        };
        for object in shown {
            if let Some(symbol) = symbols.get(&object.symbol) {
                builder.add(object, symbol);
            }
        }
        let mut ordered: Vec<(usize, (CustomColorID, CustomPiece))> = builder.pieces.into_iter().enumerate().collect();
        ordered.sort_by(|(left_offset, (left_color, left)), (right_offset, (right_color, right))| {
            let (a, b) = (left.layer, right.layer);
            tier_index(a.tier)
                .cmp(&tier_index(b.tier))
                .then(a.position.cmp(&b.position))
                .then(color_index.get(left_color).copied().unwrap_or(0).cmp(&color_index.get(right_color).copied().unwrap_or(0)))
                .then(left_offset.cmp(right_offset))
        });
        CustomObjectPainting {
            pieces: ordered.into_iter().map(|(_, (_, piece))| piece).collect(),
            substituted_fonts: builder.substitutions,
            missing_glyphs: builder.missing_glyphs,
        }
    }

    pub fn pieces_in(&self, tier: LayerTier) -> Vec<&CustomPiece> {
        self.pieces.iter().filter(|piece| piece.layer.tier == tier).collect()
    }

    pub fn extent(&self, tier: LayerTier) -> Option<Rect> {
        self.pieces_in(tier).iter().filter_map(|piece| piece.bounds()).reduce(|a, b| a.union(&b))
    }

    pub fn marks(&self, tier: LayerTier) -> Vec<Mark> {
        self.pieces_in(tier).iter().map(|piece| piece.mark()).collect()
    }

    pub fn hit(&self, point: Point, tolerance: f64) -> Option<&CustomObjectID> {
        self.pieces.iter().rev().find(|piece| piece.hits(point, tolerance)).map(|piece| &piece.object)
    }
}

fn first_by_id<'a, T, K: std::hash::Hash + Eq>(items: &'a [T], key: impl Fn(&T) -> K) -> HashMap<K, &'a T> {
    let mut found = HashMap::new();
    for item in items {
        found.entry(key(item)).or_insert(item);
    }
    found
}

struct Builder<'a> {
    colors: HashMap<CustomColorID, &'a CustomColor>,
    paper_to_map: f64,
    fonts: &'a FontLibrary,
    resolver: FontResolver,
    pieces: Vec<(CustomColorID, CustomPiece)>,
    substitutions: BTreeMap<String, Vec<String>>,
    missing_glyphs: usize,
}

impl Builder<'_> {
    fn mm(&self, paper: f64) -> f64 {
        paper * self.paper_to_map
    }

    fn append(&mut self, object: &CustomObject, color_id: Option<&CustomColorID>, shape: PieceShape) {
        let Some(color_id) = color_id else { return };
        let Some(color) = self.colors.get(color_id) else { return };
        let piece = CustomPiece { object: object.id.clone(), color: PaintColor::opaque(color.rgb.red, color.rgb.green, color.rgb.blue), layer: color.layer, shape };
        self.pieces.push((color_id.clone(), piece));
    }

    fn add(&mut self, object: &CustomObject, symbol: &CustomSymbol) {
        match &symbol.kind {
            CustomSymbolKind::Point { color, diameter } => {
                let d = self.mm(*diameter);
                for point in geometry_points(&object.geometry) {
                    let mut circle = Path::new();
                    circle.add_ellipse(Rect::new(point.x - d / 2.0, point.y - d / 2.0, d, d));
                    self.append(object, Some(color), PieceShape::Fill(circle));
                }
            }
            CustomSymbolKind::Line { color, width, dash } => {
                let shape = PieceShape::Stroke { path: geometry_path(&object.geometry), width: self.mm(*width), dash: dash_lengths(dash).into_iter().map(|length| self.mm(length)).collect() };
                self.append(object, Some(color), shape);
            }
            CustomSymbolKind::Area { fill, border, border_width } => {
                let path = closed_geometry_path(&object.geometry);
                self.append(object, fill.as_ref(), PieceShape::Fill(path.clone()));
                if *border_width > 0.0 {
                    let width = self.mm(*border_width);
                    self.append(object, border.as_ref(), PieceShape::Stroke { path, width, dash: Vec::new() });
                }
            }
            CustomSymbolKind::Text { color, font_name, size, bold, italic } => {
                let (Some(text), Some(anchor)) = (&object.text, geometry_points(&object.geometry).first().copied()) else { return };
                let size_mm = self.mm(text.size.unwrap_or(*size));
                let resolved = self.resolver.resolve(&FontRequest { family: font_name, size: size_mm, style: Style { bold: *bold, italic: *italic } });
                let lines = lay_out_lines(self.fonts, &text.string, resolved.face, size_mm);
                self.record(&lines, font_name);
                let piece = CustomTextPiece { lines, anchor, alignment_factor: alignment_factor(text.alignment), line_spacing: size_mm * 1.2, rotation_degrees: object.rotation_degrees };
                self.append(object, Some(color), PieceShape::Text(piece));
            }
        }
    }

    fn record(&mut self, lines: &[CustomTextLine], requested: &str) {
        self.missing_glyphs += lines.iter().map(|line| line.layout.missing.len()).sum::<usize>();
        let mut faces: Vec<BundledFace> = Vec::new();
        for face in lines.iter().flat_map(|line| line.layout.glyphs.iter().map(|glyph| glyph.face)) {
            if !faces.contains(&face) {
                faces.push(face);
            }
        }
        if faces.is_empty() || faces.iter().all(|face| bundled_face_stands_for(*face, requested)) {
            return;
        }
        let listed = self.substitutions.entry(requested.to_owned()).or_default();
        for name in faces.into_iter().map(bundled_face_name) {
            if !listed.iter().any(|known| known == name) {
                listed.push(name.to_owned());
            }
        }
    }
}

pub fn lay_out_lines(fonts: &FontLibrary, text: &str, face: BundledFace, size: f64) -> Vec<CustomTextLine> {
    let mut start = 0;
    text_lines(text)
        .into_iter()
        .map(|line| {
            let laid = CustomTextLine { layout: fonts.layout_line(line, face, size), utf16_start: start };
            start += line.encode_utf16().count() + 1;
            laid
        })
        .collect()
}

pub fn alignment_factor(alignment: TextAlignment) -> f64 {
    match alignment {
        TextAlignment::Left => 0.0,
        TextAlignment::Centre => 0.5,
        TextAlignment::Right => 1.0,
    }
}

pub fn dash_lengths(dash: &LineDash) -> Vec<f64> {
    match dash {
        LineDash::Solid => Vec::new(),
        LineDash::Dashed { dash, gap } => vec![*dash, *gap],
    }
}

fn geometry_points(geometry: &CustomGeometry) -> Vec<Point> {
    match geometry {
        CustomGeometry::Point(point) => vec![point.point()],
        CustomGeometry::Path { points, .. } => points.iter().map(|point| point.point()).collect(),
    }
}

fn geometry_path(geometry: &CustomGeometry) -> Path {
    let mut path = Path::new();
    let CustomGeometry::Path { points, closed } = geometry else { return path };
    let points: Vec<Point> = points.iter().map(|point| point.point()).collect();
    if points.is_empty() {
        return path;
    }
    path.add_lines(&points);
    if *closed {
        path.close();
    }
    path
}

fn closed_geometry_path(geometry: &CustomGeometry) -> Path {
    match geometry {
        CustomGeometry::Path { points, .. } => geometry_path(&CustomGeometry::Path { points: points.clone(), closed: true }),
        CustomGeometry::Point(_) => geometry_path(geometry),
    }
}
