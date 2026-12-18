use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use omstr_export::class_label::{self, ClassLabel, CLASS_LABEL_FACE, CLASS_LABEL_FONT_SIZE, CLASS_LABEL_PADDING};
use omstr_export::composer::{above_purple_positions, below_purple_positions, purple_mode, PurpleMode};
use omstr_export::course_painter::purple;
use omstr_export::custom_painting::{CustomObjectPainting, PieceShape};
use omstr_export::drawn_north_lines::DrawnNorthLinePainting;
use omstr_export::hidden_scenes::{build_hidden_scene, HiddenSceneKey, HiddenSceneKind};
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_export::mark::PaintColor;
use omstr_export::mask_painting::MaskPainting;
use omstr_export::north_line_choice::north_line_codes;
use omstr_export::symbol_hiding::HiddenSymbolPlans;
use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutShape};
use omstr_model::custom_objects::LayerTier;
use omstr_model::event::{Event, Underlay, UnderlayID};
use omstr_model::north_lines::{NorthLineSymbols, PurpleSide};
use omstr_model::symbology::PurpleLayer;
use omstr_ocad::OcadFile;
use omstr_path::{AffineTransform, LineCap, LineJoin, Path, Point, Rect};
use omstr_symbolize::map_scene::{DrawOp, GlyphShape, MapScene};
use omstr_text::{BundledFace, FontLibrary};
use omstr_underlay::geometry::{native_bounds, NativeSize};

use crate::description::PastedDescriptions;
use crate::geometry::PageGeometry;
use crate::ink_raster::GrayRaster;
use crate::pdf_import::{import_page, ImportedPage, PdfImportError};
use crate::sheets::MapSheet;
use crate::surface::Surface;
use crate::writer::{Blend, FillRule, GlyphRun, PdfDocument, PlacedGlyph, Rgb, RgbImage, Stroke};

pub const MAP_MITER_LIMIT: f64 = 4.0;
pub const CORE_GRAPHICS_MITER_LIMIT: f64 = 10.0;
pub const LABEL_BACKGROUND_PIXELS_PER_MILLIMETRE: f64 = 1.0;
const RASTER_GRAYSCALE: f64 = 0.5;

pub enum UnderlayContent {
    Ocad { file: Box<OcadFile>, scene: Box<MapScene> },
    Image(Arc<RgbImage>),
    Pdf(Arc<ImportedPage>),
    PdfRaster { image: Arc<RgbImage>, media_box: [f64; 4] },
}

pub struct PdfUnderlay {
    pub underlay: Underlay,
    pub loaded: LoadedUnderlay,
    pub content: UnderlayContent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnderlayReadError {
    Ocad(String),
    Png(crate::png::PngError),
    Pdf(PdfImportError),
    NotSupported,
}

impl PdfUnderlay {
    pub fn ocad(underlay: &Underlay, bytes: &[u8]) -> Result<PdfUnderlay, UnderlayReadError> {
        let file = OcadFile::parse(bytes).map_err(|error| UnderlayReadError::Ocad(format!("{error:?}")))?;
        Ok(PdfUnderlay::ocad_file(underlay, file))
    }

    pub fn ocad_file(underlay: &Underlay, file: OcadFile) -> PdfUnderlay {
        let scene = omstr_symbolize::symbolizer::Symbolizer::scene(&file);
        let reference = rect_applying(scene.extent, &underlay.to_reference.affine_transform());
        let loaded = LoadedUnderlay::ocad(underlay, &file, reference, 0);
        PdfUnderlay { underlay: underlay.clone(), loaded, content: UnderlayContent::Ocad { file: Box::new(file), scene: Box::new(scene) } }
    }

    pub fn image(underlay: &Underlay, image: RgbImage) -> PdfUnderlay {
        let bounds = native_bounds(NativeSize::Image { width: image.width, height: image.height }, underlay.pixels_per_millimetre);
        let reference = rect_applying(Rect::new(bounds.min_x, bounds.min_y, bounds.width(), bounds.height()), &underlay.to_reference.affine_transform());
        PdfUnderlay { underlay: underlay.clone(), loaded: LoadedUnderlay::raster(underlay, reference, 0), content: UnderlayContent::Image(Arc::new(image)) }
    }

    pub fn pdf(underlay: &Underlay, bytes: &[u8]) -> Result<PdfUnderlay, UnderlayReadError> {
        let index = usize::try_from(underlay.pdf_page.unwrap_or(0)).map_err(|_| UnderlayReadError::Pdf(PdfImportError::NoSuchPage))?;
        let page = import_page(bytes, index).map_err(UnderlayReadError::Pdf)?;
        let bounds = media_box_millimetres(page.media_box);
        let reference = rect_applying(bounds, &underlay.to_reference.affine_transform());
        Ok(PdfUnderlay { underlay: underlay.clone(), loaded: LoadedUnderlay::raster(underlay, reference, 0), content: UnderlayContent::Pdf(Arc::new(page)) })
    }

    pub fn pdf_raster(underlay: &Underlay, image: RgbImage, media_box: [f64; 4]) -> PdfUnderlay {
        let reference = rect_applying(media_box_millimetres(media_box), &underlay.to_reference.affine_transform());
        PdfUnderlay { underlay: underlay.clone(), loaded: LoadedUnderlay::raster(underlay, reference, 0), content: UnderlayContent::PdfRaster { image: Arc::new(image), media_box } }
    }

    pub fn png(underlay: &Underlay, bytes: &[u8]) -> Result<PdfUnderlay, UnderlayReadError> {
        Ok(PdfUnderlay::image(underlay, crate::png::decode_png(bytes).map_err(UnderlayReadError::Png)?))
    }

    pub fn native_bounds(&self) -> Rect {
        match &self.content {
            UnderlayContent::Ocad { scene, .. } => scene.extent,
            UnderlayContent::Image(image) => {
                let bounds = native_bounds(NativeSize::Image { width: image.width, height: image.height }, self.underlay.pixels_per_millimetre);
                Rect::new(bounds.min_x, bounds.min_y, bounds.width(), bounds.height())
            }
            UnderlayContent::Pdf(page) => media_box_millimetres(page.media_box),
            UnderlayContent::PdfRaster { media_box, .. } => media_box_millimetres(*media_box),
        }
    }

    pub fn north_line_codes(&self) -> HashSet<String> {
        if !self.loaded.is_ocad() {
            return HashSet::new();
        }
        north_line_codes(&self.underlay.north_line_symbols, &self.loaded)
    }

    fn draw(&self, surface: &mut dyn Surface, visible: Rect, positions: Option<Range<usize>>, replacement: Option<&MapScene>) {
        let to_reference = self.underlay.to_reference.affine_transform();
        surface.save();
        surface.concat(&to_reference);
        let native_visible = to_reference.inverted().map_or(visible, |inverse| rect_applying(visible, &inverse));
        match &self.content {
            UnderlayContent::Ocad { scene, .. } => {
                let adjusted = replacement.unwrap_or(scene).adjusted(&self.underlay.display);
                let positions = positions.unwrap_or(0..adjusted.color_count());
                draw_scene(surface, &adjusted, positions, native_visible);
            }
            UnderlayContent::Pdf(page) => {
                surface.save();
                surface.concat(&AffineTransform::scale(MILLIMETRES_PER_POINT, MILLIMETRES_PER_POINT));
                surface.imported_page(page);
                surface.restore();
                self.apply_raster_display(surface);
            }
            UnderlayContent::Image(image) | UnderlayContent::PdfRaster { image, .. } => {
                surface.image(image, self.native_bounds());
                self.apply_raster_display(surface);
            }
        }
        surface.restore();
    }

    fn apply_raster_display(&self, surface: &mut dyn Surface) {
        let bounds = self.native_bounds();
        if self.underlay.display.grayscale {
            surface.save();
            surface.set_state(Blend::Saturation, 1.0);
            surface.fill_rect(bounds, Rgb::new(RASTER_GRAYSCALE, RASTER_GRAYSCALE, RASTER_GRAYSCALE));
            surface.restore();
        }
        if self.underlay.display.dim_percent > 0.0 {
            surface.save();
            surface.set_state(Blend::Normal, (self.underlay.display.dim_percent / 100.0).min(1.0));
            surface.fill_rect(bounds, Rgb::WHITE);
            surface.restore();
        }
    }

    fn file(&self) -> Option<&OcadFile> {
        match &self.content {
            UnderlayContent::Ocad { file, .. } => Some(file),
            UnderlayContent::Image(_) | UnderlayContent::Pdf(_) | UnderlayContent::PdfRaster { .. } => None,
        }
    }
}

const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;

fn media_box_millimetres(media_box: [f64; 4]) -> Rect {
    let [x0, y0, x1, y1] = media_box;
    Rect::new(x0 * MILLIMETRES_PER_POINT, y0 * MILLIMETRES_PER_POINT, (x1 - x0) * MILLIMETRES_PER_POINT, (y1 - y0) * MILLIMETRES_PER_POINT)
}

pub fn pdf_underlays_have_north_lines(underlays: &[PdfUnderlay]) -> bool {
    underlays.iter().any(|underlay| !underlay.north_line_codes().is_empty())
}

fn rect_applying(rect: Rect, transform: &AffineTransform) -> Rect {
    let corners = [Point::new(rect.min_x(), rect.min_y()), Point::new(rect.max_x(), rect.min_y()), Point::new(rect.min_x(), rect.max_y()), Point::new(rect.max_x(), rect.max_y())].map(|corner| transform.apply(corner));
    let min_x = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let max_x = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let min_y = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let max_y = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

pub fn draw_scene(surface: &mut dyn Surface, scene: &MapScene, positions: Range<usize>, visible: Rect) {
    for position in scene.draw_order(positions) {
        let layer = &scene.layers[position];
        let color = Rgb::from_array(layer.rgb);
        let opacity = layer.opacity().clamp(0.0, 1.0);
        let mut body = |surface: &mut dyn Surface| {
            for op in layer.visible_ops(visible) {
                draw_op(surface, op, color);
            }
        };
        if opacity < 1.0 {
            surface.group(scene.extent, opacity, &mut body);
        } else {
            body(surface);
        }
    }
}

fn draw_op(surface: &mut dyn Surface, op: &DrawOp, color: Rgb) {
    match op {
        DrawOp::Shape(GlyphShape::Fill(path)) => surface.fill(path, color, FillRule::EvenOdd),
        DrawOp::Shape(GlyphShape::Stroke(path, style)) => {
            surface.stroke(path, color, &Stroke { width: style.width, cap: style.cap, join: style.join, miter_limit: MAP_MITER_LIMIT, dash: Vec::new() });
        }
        DrawOp::Pattern { .. } | DrawOp::Text(_) => {
            let ink = op.ink();
            if ink.opacity < 1.0 {
                surface.save();
                surface.set_state(Blend::Normal, ink.opacity);
            }
            for shape in &ink.shapes {
                surface.fill(shape, color, FillRule::Winding);
            }
            if ink.opacity < 1.0 {
                surface.restore();
            }
        }
    }
}

fn paint(color: PaintColor) -> Rgb {
    Rgb::new(color.red, color.green, color.blue)
}

pub fn draw_course(surface: &mut dyn Surface, items: &[&LayoutItem], blend: Blend) {
    let color = paint(purple());
    surface.save();
    surface.set_state(blend, 1.0);
    for item in items {
        match &item.shape {
            LayoutShape::Fill(path) => surface.fill(path, color, FillRule::Winding),
            LayoutShape::Stroke(stroke) => {
                surface.save();
                if let Some(clip) = &stroke.clip {
                    surface.clip(clip, FillRule::Winding);
                }
                surface.stroke(&stroke.path, color, &Stroke { width: stroke.width, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: stroke.dash.clone() });
                surface.restore();
            }
        }
    }
    surface.restore();
}

fn draw_custom(surface: &mut dyn Surface, custom: &CustomObjectPainting, tier: LayerTier) {
    for piece in custom.pieces_in(tier) {
        let color = paint(piece.color);
        surface.save();
        match &piece.shape {
            PieceShape::Fill(path) => surface.fill(path, color, FillRule::Winding),
            PieceShape::Stroke { path, width, dash } => {
                surface.stroke(path, color, &Stroke { width: *width, cap: LineCap::Butt, join: LineJoin::Round, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: dash.clone() });
            }
            PieceShape::Text(text) => {
                let placement = text.placement();
                for (index, line) in text.lines.iter().enumerate() {
                    let origin = text.line_origin(index);
                    let line_placement = AffineTransform::translation(origin.x, origin.y).concatenating(&placement);
                    for run in runs(&line.layout.glyphs, line.layout.size) {
                        surface.text(&run, &line_placement, color);
                    }
                }
            }
        }
        surface.restore();
    }
}

pub fn runs(glyphs: &[omstr_text::PlacedGlyph], size: f64) -> Vec<GlyphRun> {
    let mut runs: Vec<GlyphRun> = Vec::new();
    for glyph in glyphs {
        match runs.last_mut() {
            Some(run) if run.face == glyph.face => {
                run.glyphs.push(PlacedGlyph { glyph: glyph.glyph, x: glyph.x });
                run.text.push(Some(glyph.character.to_string()));
            }
            _ => runs.push(GlyphRun { face: glyph.face, size, glyphs: vec![PlacedGlyph { glyph: glyph.glyph, x: glyph.x }], text: vec![Some(glyph.character.to_string())] }),
        }
    }
    runs
}

fn draw_north_lines(surface: &mut dyn Surface, drawn: &DrawnNorthLinePainting) {
    surface.save();
    if let Some(clip) = &drawn.clip {
        surface.clip(clip, FillRule::Winding);
    }
    surface.stroke(&drawn.lines, paint(drawn.color), &Stroke { width: drawn.width, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: Vec::new() });
    surface.restore();
}

pub struct PdfMask {
    pub painting: MaskPainting,
    pub north_lines: HashMap<UnderlayID, MapScene>,
    pub reduced_maps: HashMap<UnderlayID, MapScene>,
}

impl PdfMask {
    fn draw_masked(&self, surface: &mut dyn Surface, visible: Rect, body: &mut dyn FnMut(&mut dyn Surface)) {
        if !self.painting.hides() {
            body(surface);
            return;
        }
        surface.save();
        surface.clip(&self.painting.shown_area(visible), FillRule::Winding);
        body(surface);
        surface.restore();
        if self.painting.opacity >= 1.0 {
            return;
        }
        surface.save();
        surface.clip(&self.painting.white, FillRule::Winding);
        let bounds = self.painting.white.bounding_box().unwrap_or(visible);
        surface.group(bounds, 1.0 - self.painting.opacity, body);
        surface.restore();
    }

    fn draw_on_white(&self, surface: &mut dyn Surface, body: &mut dyn FnMut(&mut dyn Surface)) {
        if !self.painting.hides() {
            return;
        }
        surface.save();
        surface.clip(&self.painting.white, FillRule::Winding);
        body(surface);
        surface.restore();
    }
}

pub struct CirclePainting {
    pub area: Path,
    pub scenes: HashMap<UnderlayID, MapScene>,
}

pub struct CourseMapComposer<'a> {
    pub underlays: &'a [PdfUnderlay],
    pub layout: Option<&'a CourseLayout<'static>>,
    pub mask: Option<&'a PdfMask>,
    pub drawn_north_lines: Option<&'a DrawnNorthLinePainting>,
    pub custom: Option<&'a CustomObjectPainting>,
    pub scenes: &'a HashMap<UnderlayID, MapScene>,
    pub circles: Option<&'a CirclePainting>,
}

impl CourseMapComposer<'_> {
    pub fn purple_mode(&self) -> PurpleMode {
        let loaded: Vec<LoadedUnderlay> = self.underlays.iter().map(|underlay| underlay.loaded.clone()).collect();
        purple_mode(&loaded)
    }

    fn draw_underlay(&self, surface: &mut dyn Surface, underlay: &PdfUnderlay, visible: Rect, positions: Option<Range<usize>>) {
        self.draw_outside_circles(surface, underlay, visible, positions.clone());
        if let Some(circles) = self.circles {
            if let Some(scene) = circles.scenes.get(&underlay.underlay.id) {
                surface.save();
                surface.clip(&circles.area, FillRule::Winding);
                underlay.draw(surface, visible, positions, Some(scene));
                surface.restore();
            }
        }
    }

    fn draw_outside_circles(&self, surface: &mut dyn Surface, underlay: &PdfUnderlay, visible: Rect, positions: Option<Range<usize>>) {
        let scene = self.scenes.get(&underlay.underlay.id);
        let Some(mask) = self.mask else {
            underlay.draw(surface, visible, positions, scene);
            return;
        };
        mask.draw_masked(surface, visible, &mut |inner| underlay.draw(inner, visible, positions.clone(), scene));
        let in_white = mask.reduced_maps.get(&underlay.underlay.id).or_else(|| mask.north_lines.get(&underlay.underlay.id));
        if let Some(in_white) = in_white {
            mask.draw_on_white(surface, &mut |inner| underlay.draw(inner, visible, positions.clone(), Some(in_white)));
        }
    }

    fn north_lines(&self, surface: &mut dyn Surface, side: PurpleSide) {
        if let Some(drawn) = self.drawn_north_lines.filter(|drawn| drawn.purple_side == side) {
            draw_north_lines(surface, drawn);
        }
    }

    fn custom(&self, surface: &mut dyn Surface, tier: LayerTier) {
        if let Some(custom) = self.custom {
            draw_custom(surface, custom, tier);
        }
    }

    pub fn draw(&self, surface: &mut dyn Surface, visible: Rect) {
        self.draw_in_steps(surface, visible, &mut WholePageSteps);
    }

    pub fn draw_in_steps(&self, surface: &mut dyn Surface, visible: Rect, steps: &mut dyn ComposerSteps) {
        match self.purple_mode() {
            PurpleMode::Insert { split } => {
                let inserted: Vec<&PdfUnderlay> = self.underlays.iter().filter(|underlay| underlay.loaded.supports_purple_insertion()).collect();
                steps.map(surface, &mut |surface| {
                    self.custom(surface, LayerTier::BelowUnderlay);
                    for underlay in self.underlays.iter().filter(|underlay| !underlay.loaded.supports_purple_insertion()) {
                        self.draw_underlay(surface, underlay, visible, None);
                    }
                    for underlay in &inserted {
                        let range = below_purple_positions(split, underlay.loaded.color_table_count);
                        self.draw_underlay(surface, underlay, visible, Some(range.start as usize..range.end as usize));
                    }
                    self.north_lines(surface, PurpleSide::BelowPurple);
                    self.custom(surface, LayerTier::BetweenUnderlayBands);
                });
                if let Some(layout) = self.layout {
                    steps.course(surface, &layout.items_in(PurpleLayer::Lower), Blend::Normal);
                }
                steps.map(surface, &mut |surface| {
                    for underlay in &inserted {
                        let range = above_purple_positions(split, underlay.loaded.color_table_count);
                        self.draw_underlay(surface, underlay, visible, Some(range.start as usize..range.end as usize));
                    }
                    self.custom(surface, LayerTier::AboveUnderlayBelowUpperPurple);
                });
                steps.frame(surface);
                if let Some(layout) = self.layout {
                    steps.course(surface, &layout.items_in(PurpleLayer::Upper), Blend::Normal);
                }
            }
            PurpleMode::MultiplyOnTop => {
                steps.map(surface, &mut |surface| {
                    self.custom(surface, LayerTier::BelowUnderlay);
                    for underlay in self.underlays {
                        self.draw_underlay(surface, underlay, visible, None);
                    }
                    self.north_lines(surface, PurpleSide::BelowPurple);
                    self.custom(surface, LayerTier::BetweenUnderlayBands);
                    self.custom(surface, LayerTier::AboveUnderlayBelowUpperPurple);
                });
                steps.frame(surface);
                if let Some(layout) = self.layout {
                    let mut items = layout.items_in(PurpleLayer::Lower);
                    items.extend(layout.items_in(PurpleLayer::Upper));
                    steps.course(surface, &items, Blend::Multiply);
                }
            }
        }
        steps.map(surface, &mut |surface| {
            self.north_lines(surface, PurpleSide::AbovePurple);
            self.custom(surface, LayerTier::Top);
        });
    }
}

pub trait ComposerSteps {
    fn map(&mut self, surface: &mut dyn Surface, body: &mut dyn FnMut(&mut dyn Surface));
    fn course(&mut self, surface: &mut dyn Surface, items: &[&LayoutItem], blend: Blend);
    fn frame(&mut self, surface: &mut dyn Surface);
}

pub struct WholePageSteps;

impl ComposerSteps for WholePageSteps {
    fn map(&mut self, surface: &mut dyn Surface, body: &mut dyn FnMut(&mut dyn Surface)) {
        body(surface);
    }

    fn course(&mut self, surface: &mut dyn Surface, items: &[&LayoutItem], blend: Blend) {
        draw_course(surface, items, blend);
    }

    fn frame(&mut self, _surface: &mut dyn Surface) {}
}

type HiddenSceneSlot = (UnderlayID, HiddenSceneKind, Vec<String>);

pub struct HiddenSceneCache<'u> {
    underlays: &'u [PdfUnderlay],
    scenes: RefCell<HashMap<HiddenSceneSlot, Option<MapScene>>>,
}

impl<'u> HiddenSceneCache<'u> {
    pub fn new(underlays: &'u [PdfUnderlay]) -> HiddenSceneCache<'u> {
        HiddenSceneCache { underlays, scenes: RefCell::new(HashMap::new()) }
    }

    fn loaded(&self) -> Vec<LoadedUnderlay> {
        self.underlays.iter().map(|underlay| underlay.loaded.clone()).collect()
    }

    fn choice(&self, id: &UnderlayID) -> NorthLineSymbols {
        self.underlays.iter().find(|underlay| &underlay.underlay.id == id).map_or(NorthLineSymbols::Automatic, |underlay| underlay.underlay.north_line_symbols.clone())
    }

    pub fn scene(&self, id: &UnderlayID, kind: HiddenSceneKind, codes: &HashSet<String>) -> Option<MapScene> {
        let underlay = self.underlays.iter().find(|underlay| &underlay.underlay.id == id)?;
        let file = underlay.file()?;
        let key = HiddenSceneKey::new(id.clone(), underlay.loaded.generation, kind, codes);
        let slot = (id.clone(), kind, key.codes.clone());
        if let Some(known) = self.scenes.borrow().get(&slot) {
            return known.clone();
        }
        let made = build_hidden_scene(file, &underlay.loaded, &key);
        self.scenes.borrow_mut().insert(slot, made.clone());
        made
    }

    pub fn hidden_everywhere(&self, course: &omstr_model::event::Course) -> BTreeMap<UnderlayID, BTreeSet<String>> {
        let loaded = self.loaded();
        let choices = |id: &UnderlayID| self.choice(id);
        HiddenSymbolPlans { underlays: &loaded, choices: &choices }.hidden_everywhere(course)
    }

    pub fn painting(&self, course: &omstr_model::event::Course, whitens: bool) -> SymbolHidingPainting {
        let loaded = self.loaded();
        let choices = |id: &UnderlayID| self.choice(id);
        let plans = HiddenSymbolPlans { underlays: &loaded, choices: &choices };
        let painting = plans.painting(course, whitens);
        let mut result = SymbolHidingPainting::default();
        let set = |codes: &BTreeSet<String>| codes.iter().cloned().collect::<HashSet<String>>();
        for (id, codes) in &painting.outside {
            if let Some(scene) = self.scene(id, HiddenSceneKind::Outside, &set(codes)) {
                result.outside.insert(id.clone(), scene);
            }
        }
        for underlay in loaded.iter().filter(|underlay| underlay.is_ocad()) {
            if let Some(inside) = plans.plan(course, underlay).inside_circles {
                if let Some(scene) = self.scene(&underlay.id, HiddenSceneKind::InsideCircles, &inside) {
                    result.inside_circles.insert(underlay.id.clone(), scene);
                }
            }
        }
        for (id, codes) in &painting.reduced {
            if let Some(scene) = self.scene(id, HiddenSceneKind::Reduced, &set(codes)) {
                result.reduced.insert(id.clone(), scene);
            }
        }
        for (id, codes) in &painting.north_lines {
            if let Some(scene) = self.scene(id, HiddenSceneKind::NorthLines, &set(codes)) {
                result.north_lines.insert(id.clone(), scene);
            }
        }
        result
    }
}

#[derive(Default)]
pub struct SymbolHidingPainting {
    pub outside: HashMap<UnderlayID, MapScene>,
    pub reduced: HashMap<UnderlayID, MapScene>,
    pub north_lines: HashMap<UnderlayID, MapScene>,
    pub inside_circles: HashMap<UnderlayID, MapScene>,
}

pub fn label_ink(page: &PageGeometry, layout: &CourseLayout<'static>, underlays: &[PdfUnderlay], scenes: &HashMap<UnderlayID, MapScene>) -> GrayRaster<'static> {
    let latin = FontLibrary::shared_latin();
    let mut raster = GrayRaster::new(page.paper_size, LABEL_BACKGROUND_PIXELS_PER_MILLIMETRE, latin);
    raster.save();
    raster.concat(&page.canonical_to_paper());
    raster.clip_rect(page.print_area);
    let composer = CourseMapComposer { underlays, layout: None, mask: None, drawn_north_lines: None, custom: None, scenes, circles: None };
    composer.draw(&mut raster, page.print_area);
    let mut items: Vec<&LayoutItem> = layout.items_in(PurpleLayer::Lower);
    items.extend(layout.items_in(PurpleLayer::Upper));
    draw_course(&mut raster, &items, Blend::Multiply);
    raster.restore();
    raster
}

pub fn draw_label(surface: &mut dyn Surface, label: &ClassLabel, fonts: &FontLibrary) {
    let line = fonts.layout_line(&label.text, CLASS_LABEL_FACE, CLASS_LABEL_FONT_SIZE);
    let mut faces: Vec<BundledFace> = line.glyphs.iter().map(|glyph| glyph.face).collect();
    if faces.is_empty() {
        faces.push(CLASS_LABEL_FACE);
    }
    let descent = faces.iter().filter_map(|face| fonts.metrics(*face, CLASS_LABEL_FONT_SIZE)).map(|metrics| metrics.descent).fold(0.0_f64, f64::max);
    surface.save();
    surface.fill_rect(Rect::new(label.origin.x, label.origin.y, label.size.width, label.size.height), Rgb::WHITE);
    let placement = AffineTransform::translation(label.origin.x + CLASS_LABEL_PADDING, label.origin.y + CLASS_LABEL_PADDING + descent);
    for run in runs(&line.glyphs, line.size) {
        surface.text(&run, &placement, paint(purple()));
    }
    surface.restore();
}

pub struct PrintedPage {
    pub geometry: PageGeometry,
    pub label: Option<ClassLabel>,
    pub descriptions: Option<PastedDescriptions>,
}

impl PrintedPage {
    pub fn make(sheet: &MapSheet, event: &Event, geometry: PageGeometry, underlays: &[PdfUnderlay], hiding: &HiddenSceneCache, fonts: &FontLibrary) -> PrintedPage {
        let course = &sheet.layout.course;
        let descriptions = PastedDescriptions::make(event, course, &geometry);
        let reserved = descriptions.as_ref().and_then(PastedDescriptions::frame);
        let label = sheet.label.as_ref().map(|text| {
            let mut label_scenes: HashMap<UnderlayID, MapScene> = HashMap::new();
            for (id, codes) in &hiding.hidden_everywhere(course) {
                if codes.is_empty() {
                    continue;
                }
                if let Some(scene) = hiding.scene(id, HiddenSceneKind::Outside, &codes.iter().cloned().collect()) {
                    label_scenes.insert(id.clone(), scene);
                }
            }
            let grid = label_ink(&geometry, &sheet.layout, underlays, &label_scenes).ink_grid();
            let ink = |rect: Rect| grid.ink(Some(rect));
            class_label::make(text, &sheet.layout.items, &geometry.label_page(), Some(&ink), reserved, fonts)
        });
        PrintedPage { geometry, label, descriptions }
    }

    pub fn draw_over_map(&self, surface: &mut dyn Surface, fonts: &FontLibrary) {
        if let Some(descriptions) = &self.descriptions {
            descriptions.draw(surface, fonts);
        }
        if let Some(label) = &self.label {
            draw_label(surface, label, fonts);
        }
    }
}

pub fn write_sheets(sheets: &[MapSheet], event: &Event, underlays: &[PdfUnderlay], title: &str, fonts: &FontLibrary) -> Vec<u8> {
    let hiding = HiddenSceneCache::new(underlays);
    let have_north_lines = pdf_underlays_have_north_lines(underlays);
    let mut document = PdfDocument::new(title, fonts);
    let mut known: HashMap<String, PageGeometry> = HashMap::new();
    for sheet in sheets {
        let course = &sheet.layout.course;
        let key = course.id.raw_value().to_owned();
        let page = match known.get(&key) {
            Some(page) => *page,
            None => {
                let Some(page) = PageGeometry::of(event, course) else { continue };
                known.insert(key, page);
                page
            }
        };
        let printed = PrintedPage::make(sheet, event, page, underlays, &hiding, fonts);
        let whitens = course.mask.as_ref().is_some_and(|mask| mask.whitens());
        let painting = hiding.painting(course, whitens);
        let mask = MaskPainting::make(event, course, page.print_area, None).map(|mut painting_mask| {
            painting_mask.north_lines = painting.north_lines.keys().cloned().collect();
            painting_mask.reduced_maps = painting.reduced.keys().cloned().collect();
            PdfMask { painting: painting_mask, north_lines: painting.north_lines.clone(), reduced_maps: painting.reduced.clone() }
        });
        let drawn = DrawnNorthLinePainting::make(event, course, page.print_area, mask.as_ref().map(|mask| &mask.painting), have_north_lines);
        let custom = CustomObjectPainting::make(&event.custom, Some(&course.id), event.map_scale, course.print_scale, fonts);
        let white = mask.as_ref().filter(|mask| mask.painting.hides()).map(|mask| &mask.painting.white);
        let circles = sheet.layout.whole_map_area(white).filter(|_| !painting.inside_circles.is_empty()).map(|area| CirclePainting { area, scenes: painting.inside_circles.clone() });
        let composer = CourseMapComposer {
            underlays,
            layout: Some(&sheet.layout),
            mask: mask.as_ref(),
            drawn_north_lines: drawn.as_ref(),
            custom: Some(&custom),
            scenes: &painting.outside,
            circles: circles.as_ref(),
        };
        document.page(page.paper_size, |canvas| {
            canvas.save();
            canvas.concat(&page.canonical_to_paper());
            canvas.clip_rect(page.print_area);
            composer.draw(canvas, page.print_area);
            canvas.restore();
            printed.draw_over_map(canvas, fonts);
        });
    }
    document.finish()
}
