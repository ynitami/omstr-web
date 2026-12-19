use std::collections::HashMap;

use omstr_export::custom_painting::CustomObjectPainting;
use omstr_export::drawn_north_lines::DrawnNorthLinePainting;
use omstr_export::mask_painting::MaskPainting;
use omstr_model::course_layout::LayoutItem;
use omstr_model::event::{Event, UnderlayID};
use omstr_model::sheet::PrintSheet;
use omstr_model::sheet_layout::{SheetGeometry, SheetMeasure, SheetWindowLayout, WindowOutline};
use omstr_model::sheet_title::{SheetTitle, TitleMeasures};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{AffineTransform, LineCap, LineJoin, Path, Point, Rect};
use omstr_symbolize::map_scene::MapScene;
use omstr_text::{FontLibrary, LineLayout};

use crate::course_map::{draw_course, pdf_underlays_have_north_lines, runs, CirclePainting, ComposerSteps, CourseMapComposer, HiddenSceneCache, PdfMask, PdfUnderlay, CORE_GRAPHICS_MITER_LIMIT};
use crate::surface::Surface;
use crate::writer::{Blend, FillRule, PdfDocument, Rgb, Stroke};

pub const SHEET_INK: Rgb = Rgb { red: 0.0, green: 0.0, blue: 0.0 };

pub struct SheetPainter<'a> {
    pub event: &'a Event,
    pub sheet: &'a PrintSheet,
    pub underlays: &'a [PdfUnderlay],
    pub fonts: &'a FontLibrary,
    pub catalog: &'static CourseSymbolCatalog,
}

impl SheetPainter<'_> {
    pub const CUT_LINE_DASH: [f64; 2] = [2.0, 1.5];
    pub const CUT_LINE_WIDTH: f64 = 0.2;
    pub const MAP_MARGIN: f64 = 2.0;
    pub const BADGE_FONT_SHARE: f64 = 0.58;

    pub fn geometry(&self) -> SheetGeometry {
        SheetGeometry::new(self.sheet.paper)
    }

    pub fn layouts(&self) -> Vec<SheetWindowLayout<'static>> {
        self.event.window_layouts(self.sheet, self.catalog)
    }

    pub fn draw(&self, surface: &mut dyn Surface) {
        let layouts = self.layouts();
        let hiding = HiddenSceneCache::new(self.underlays);
        for layout in &layouts {
            self.draw_window(surface, layout, &hiding);
        }
        if self.sheet.draws_cut_lines {
            for layout in &layouts {
                self.stroke_dashed(surface, &layout.cut_line_outline());
            }
        }
        if self.sheet.draws_title {
            for layout in &layouts {
                if let WindowOutline::Circle { center, radius } = layout.badge_outline(self.sheet.draws_cut_lines) {
                    self.draw_badge(surface, layout.number, self.geometry().pdf_point(paper_point(center)), 2.0 * radius);
                }
            }
            self.draw_title(surface);
        }
    }

    fn pdf_path(&self, outline: &WindowOutline) -> Path {
        outline.path().transformed(&self.geometry().pdf_from_paper())
    }

    fn draw_window(&self, surface: &mut dyn Surface, layout: &SheetWindowLayout<'static>, hiding: &HiddenSceneCache) {
        let outline = self.pdf_path(&layout.outline());
        let course = &layout.course;
        let Some(frame) = layout.map_bounds_of_window().map(|bounds| bounds.inset_by(-Self::MAP_MARGIN, -Self::MAP_MARGIN)) else { return };
        let whitens = course.mask.as_ref().is_some_and(|mask| mask.whitens());
        let painting = hiding.painting(course, whitens);
        let mask = MaskPainting::make(self.event, &layout.mask_course, frame, layout.split_drawing.as_ref()).map(|mut painted| {
            painted.north_lines = painting.north_lines.keys().cloned().collect();
            painted.reduced_maps = painting.reduced.keys().cloned().collect();
            PdfMask { painting: painted, north_lines: painting.north_lines.clone(), reduced_maps: painting.reduced.clone() }
        });
        let drawn = DrawnNorthLinePainting::make(self.event, course, frame, mask.as_ref().map(|mask| &mask.painting), pdf_underlays_have_north_lines(self.underlays));
        let custom = CustomObjectPainting::make(&self.event.custom, Some(&course.id), self.event.map_scale, course.print_scale, self.fonts);
        let to_draw = if layout.draws_course { layout.rotated_layout.as_ref() } else { None };
        let white = mask.as_ref().filter(|mask| mask.painting.hides()).map(|mask| &mask.painting.white);
        let circles = layout.whole_map_area(white).filter(|_| !painting.inside_circles.is_empty()).map(|area| CirclePainting { area, scenes: painting.inside_circles.clone() });
        let scenes: &HashMap<UnderlayID, MapScene> = &painting.outside;
        let composer = CourseMapComposer {
            underlays: self.underlays,
            layout: to_draw,
            mask: mask.as_ref(),
            drawn_north_lines: drawn.as_ref(),
            custom: Some(&custom),
            scenes,
            circles: circles.as_ref(),
        };
        let mut steps = WindowSteps { outline: &outline, paper_from_map: layout.paper_from_map, paper_from_rotated_map: layout.paper_from_rotated_map };
        composer.draw_in_steps(surface, frame, &mut steps);
    }

    fn stroke_dashed(&self, surface: &mut dyn Surface, outline: &WindowOutline) {
        surface.save();
        surface.stroke(
            &self.pdf_path(outline),
            SHEET_INK,
            &Stroke { width: Self::CUT_LINE_WIDTH, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: Self::CUT_LINE_DASH.to_vec() },
        );
        surface.restore();
    }

    pub fn draw_badge(&self, surface: &mut dyn Surface, number: usize, center: Point, diameter: f64) {
        surface.save();
        let mut disc = Path::new();
        disc.add_ellipse(Rect::new(center.x - diameter / 2.0, center.y - diameter / 2.0, diameter, diameter));
        surface.fill(&disc, SHEET_INK, FillRule::Winding);
        let font = SheetTitle::font(diameter * Self::BADGE_FONT_SHARE, true);
        let line = self.fonts.layout_line(&number.to_string(), font.face, font.size);
        if let Some(ink) = glyph_path_bounds(self.fonts, &line) {
            let placement = AffineTransform::translation(center.x - ink.mid_x(), center.y - ink.mid_y());
            for run in runs(&line.glyphs, line.size) {
                surface.text(&run, &placement, Rgb::WHITE);
            }
        }
        surface.restore();
    }

    fn draw_title(&self, surface: &mut dyn Surface) {
        let geometry = self.geometry();
        let title = SheetTitle::layout(self.event, self.sheet, self.fonts, &TitleMeasures::BUNDLED);
        for entry in &title.lines {
            let origin = geometry.pdf_point(paper_point(entry.baseline_origin));
            surface.save();
            let placement = AffineTransform::translation(origin.x, origin.y);
            for run in runs(&entry.glyphs.glyphs, entry.glyphs.size) {
                surface.text(&run, &placement, SHEET_INK);
            }
            surface.restore();
            if let Some(badge) = &entry.badge {
                self.draw_badge(surface, badge.number, geometry.pdf_point(paper_point(badge.center)), badge.diameter);
            }
        }
    }
}

fn paper_point(point: Point) -> omstr_model::sheet::PaperPoint {
    omstr_model::sheet::PaperPoint { x: point.x, y: point.y }
}

pub fn glyph_path_bounds(fonts: &FontLibrary, line: &LineLayout) -> Option<Rect> {
    let mut bounds: Option<Rect> = None;
    for placed in &line.glyphs {
        let Some(font) = fonts.font(placed.face) else { continue };
        let Some(glyph_box) = font.face().glyph_bounding_box(ttf_parser::GlyphId(placed.glyph)) else { continue };
        let scale = line.size / font.units_per_em();
        let rect = Rect::new(
            placed.x + f64::from(glyph_box.x_min) * scale,
            f64::from(glyph_box.y_min) * scale,
            f64::from(glyph_box.x_max - glyph_box.x_min) * scale,
            f64::from(glyph_box.y_max - glyph_box.y_min) * scale,
        );
        bounds = Some(bounds.map_or(rect, |found| found.union(&rect)));
    }
    bounds
}

struct WindowSteps<'p> {
    outline: &'p Path,
    paper_from_map: AffineTransform,
    paper_from_rotated_map: AffineTransform,
}

impl ComposerSteps for WindowSteps<'_> {
    fn map(&mut self, surface: &mut dyn Surface, body: &mut dyn FnMut(&mut dyn Surface)) {
        surface.save();
        surface.clip(self.outline, FillRule::Winding);
        surface.concat(&self.paper_from_map);
        body(surface);
        surface.restore();
    }

    fn course(&mut self, surface: &mut dyn Surface, items: &[&LayoutItem], blend: Blend) {
        let specials: Vec<&LayoutItem> = items.iter().copied().filter(|item| item.is_special()).collect();
        let enclosed: Vec<&LayoutItem> = items.iter().copied().filter(|item| !item.is_special()).collect();
        surface.save();
        surface.clip(self.outline, FillRule::Winding);
        surface.concat(&self.paper_from_rotated_map);
        draw_course(surface, &specials, blend);
        surface.restore();
        surface.save();
        surface.concat(&self.paper_from_rotated_map);
        draw_course(surface, &enclosed, blend);
        surface.restore();
    }

    fn frame(&mut self, surface: &mut dyn Surface) {
        surface.save();
        surface.clip(self.outline, FillRule::Winding);
        surface.stroke(
            self.outline,
            SHEET_INK,
            &Stroke { width: 2.0 * SheetMeasure::FRAME_LINE_WIDTH, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: CORE_GRAPHICS_MITER_LIMIT, dash: Vec::new() },
        );
        surface.restore();
    }
}

pub struct SheetPdf;

impl SheetPdf {
    pub fn write(event: &Event, sheet: &PrintSheet, underlays: &[PdfUnderlay], fonts: &FontLibrary) -> Vec<u8> {
        let painter = SheetPainter { event, sheet, underlays, fonts, catalog: CourseSymbolCatalog::isom2017_2() };
        let mut document = PdfDocument::new(&sheet.name, fonts);
        document.page(sheet.paper.millimetres(), |canvas| painter.draw(canvas));
        document.finish()
    }
}
