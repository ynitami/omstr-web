/* Ported from Purple Pen, src/MapModel/MapModel/OcadFileFormat.cs and OcadImport.cs
 * (https://github.com/petergolde/PurplePen, commit bcd20c43c15a1f7746c68fa1ea9c881228ea5aee).
 *
 * Copyright (c) 2006-2008, Peter Golde
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are
 * met:
 *
 * 1. Redistributions of source code must retain the above copyright
 * notice, this list of conditions and the following disclaimer.
 *
 * 2. Redistributions in binary form must reproduce the above copyright
 * notice, this list of conditions and the following disclaimer in the
 * documentation and/or other materials provided with the distribution.
 *
 * 3. Neither the name of Peter Golde, nor "Purple Pen", nor the names
 * of its contributors may be used to endorse or promote products
 * derived from this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND
 * CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
 * MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
 * DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
 * CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
 * SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
 * BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
 * SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
 * INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
 * WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
 * NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE
 * USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 */

use std::collections::{BTreeMap, HashMap, HashSet};

use omstr_ocad::{OcadAreaSymbol, OcadCoordinate, OcadElementKind, OcadFile, OcadLineSymbol, OcadObject, OcadSymbol, OcadSymbolElement, OcadSymbolKind};
use omstr_path::{AffineTransform, LineCap, LineJoin, Path, Point, Rect, StrokeStyle};
use omstr_text::{FontLibrary, FontResolver};

use crate::color::naive_rgb;
use crate::line_layout::{DashSpec, Interval, LineLayout};
use crate::map_scene::{plain_stroke, stroke_style, DrawOp, GlyphShape, MapScene, PatternCell, SceneLayer};
use crate::ocad_path_builder::OcadPathBuilder;
use crate::path_metrics::PathMetrics;
use crate::text_op::GlyphInks;
use crate::text_run::{text_runs, TextSetting};

pub const REPEAT_LIMIT: f64 = 100_000.0;

#[derive(Clone, Debug, Default)]
struct Glyph {
    parts: Vec<(i64, GlyphShape)>,
}

pub struct Symbolizer<'a> {
    file: &'a OcadFile,
    symbols: HashMap<i64, &'a OcadSymbol>,
    position_by_color_number: HashMap<i64, usize>,
    layers: Vec<SceneLayer>,
    notes: BTreeMap<String, i64>,
    glyph_cache: HashMap<String, Glyph>,
    text: TextSetting<'a>,
    fonts: FontResolver,
    glyph_inks: GlyphInks<'a>,
}

impl<'a> Symbolizer<'a> {
    pub fn new(file: &'a OcadFile) -> Self {
        Symbolizer::with_fonts(file, FontLibrary::shared_latin())
    }

    pub fn with_fonts(file: &'a OcadFile, library: &'a FontLibrary) -> Self {
        let mut position_by_color_number = HashMap::new();
        for (position, color) in file.colors.iter().enumerate() {
            position_by_color_number.entry(color.number).or_insert(position);
        }
        Symbolizer {
            file,
            symbols: file.symbols_by_number(),
            position_by_color_number,
            layers: file.colors.iter().map(|c| SceneLayer::new(c.clone(), naive_rgb(&c.cmyk))).collect(),
            notes: BTreeMap::new(),
            glyph_cache: HashMap::new(),
            text: TextSetting::bundled(library),
            fonts: FontResolver::new(),
            glyph_inks: GlyphInks::new(library),
        }
    }

    pub fn scene_with_fonts(file: &OcadFile, library: &FontLibrary) -> MapScene {
        Symbolizer::with_fonts(file, library).build()
    }

    pub fn scene(file: &OcadFile) -> MapScene {
        Symbolizer::new(file).build()
    }

    pub fn scene_only_symbols(file: &OcadFile, symbols: &HashSet<i64>) -> MapScene {
        Symbolizer::new(file).build_including(|object| symbols.contains(&object.symbol))
    }

    pub fn build(self) -> MapScene {
        self.build_including(|_| true)
    }

    pub fn build_including(mut self, is_included: impl Fn(&OcadObject) -> bool) -> MapScene {
        let visible = self.file.visible_objects();
        for &object in &visible {
            if is_included(object) {
                self.add(object);
            }
        }
        let extent = OcadFile::extent(visible.iter().copied())
            .map(|r| Rect::new(r.min_x, r.min_y, r.width(), r.height()))
            .unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0));
        MapScene { layers: self.layers, extent, notes: self.notes, substituted_fonts: self.fonts.substitutions().clone() }
    }

    fn note(&mut self, key: &str) {
        *self.notes.entry(key.to_string()).or_default() += 1;
    }

    fn append(&mut self, op: DrawOp, color: i64) {
        let Some(&position) = self.position_by_color_number.get(&color) else {
            self.note("color number not in color table");
            return;
        };
        self.layers[position].append(op);
    }

    fn add(&mut self, object: &OcadObject) {
        let Some(&symbol) = self.symbols.get(&object.symbol) else {
            self.note("object without symbol");
            return;
        };
        if symbol.is_hidden() {
            self.note("object of hidden symbol skipped");
            return;
        }
        if object.coordinates.is_empty() {
            return;
        }
        match &symbol.kind {
            OcadSymbolKind::Point(elements) => {
                let at = OcadPathBuilder::point(&object.coordinates[0]);
                let glyph = self.glyph(symbol.number, elements, "point");
                self.place(&glyph, at, object.angle_degrees());
            }
            OcadSymbolKind::Line(line) => self.add_line(line, &object.coordinates, symbol.number),
            OcadSymbolKind::Area(area) => self.add_area(area, object),
            OcadSymbolKind::Text(_) | OcadSymbolKind::LineText(_) => self.add_text(object, symbol),
            OcadSymbolKind::Rectangle(rectangle) => {
                if object.coordinates.len() < 4 {
                    return;
                }
                let corners: Vec<Point> = object.coordinates[..4].iter().map(OcadPathBuilder::point).collect();
                let mut path = Path::new();
                path.add_lines(&corners).close();
                if rectangle.radius > 0 {
                    self.note("rectangle corner radius drawn square");
                }
                self.append(DrawOp::Shape(GlyphShape::Stroke(path, plain_stroke(mm(rectangle.line_width)))), rectangle.line_color);
            }
        }
    }

    fn add_text(&mut self, object: &OcadObject, symbol: &OcadSymbol) {
        let text = text_runs(object, symbol, &mut self.fonts, &self.text);
        for note in text.notes {
            self.note(note);
        }
        for run in text.runs {
            let op = self.glyph_inks.text_op(&run, &self.text);
            self.append(DrawOp::Text(op), run.color);
        }
    }

    pub fn cap(flags: i64) -> LineCap {
        if flags & 1 != 0 {
            LineCap::Round
        } else {
            LineCap::Butt
        }
    }

    pub fn join(flags: i64) -> LineJoin {
        if flags & 1 != 0 {
            LineJoin::Round
        } else if flags & 4 != 0 {
            LineJoin::Miter
        } else {
            LineJoin::Bevel
        }
    }

    fn flagged_stroke(width: f64, flags: i64) -> StrokeStyle {
        stroke_style(width, Self::cap(flags), Self::join(flags))
    }

    fn glyph(&mut self, key: i64, elements: &[OcadSymbolElement], role: &str) -> Glyph {
        let cache_key = format!("{key}/{role}");
        if let Some(cached) = self.glyph_cache.get(&cache_key) {
            return cached.clone();
        }
        let mut parts = Vec::new();
        for e in elements {
            match e.kind {
                OcadElementKind::Line => {
                    let path = OcadPathBuilder::path(&e.coordinates, false);
                    parts.push((e.color, GlyphShape::Stroke(path, Self::flagged_stroke(mm(e.line_width), e.flags as i64))));
                }
                OcadElementKind::Area => parts.push((e.color, GlyphShape::Fill(OcadPathBuilder::path(&e.coordinates, true)))),
                OcadElementKind::Circle => {
                    let Some(c) = e.coordinates.first() else { continue };
                    parts.push((e.color, GlyphShape::Stroke(Self::circle(c, mm(e.diameter) / 2.0), plain_stroke(mm(e.line_width)))));
                }
                OcadElementKind::Dot => {
                    let Some(c) = e.coordinates.first() else { continue };
                    parts.push((e.color, GlyphShape::Fill(Self::circle(c, mm(e.diameter) / 2.0))));
                }
                OcadElementKind::Unknown(_) => self.note("symbol element of unknown kind"),
            }
        }
        let glyph = Glyph { parts };
        self.glyph_cache.insert(cache_key, glyph.clone());
        glyph
    }

    fn circle(c: &OcadCoordinate, r: f64) -> Path {
        let center = OcadPathBuilder::point(c);
        let mut path = Path::new();
        path.add_ellipse(Rect::new(center.x - r, center.y - r, 2.0 * r, 2.0 * r));
        path
    }

    fn place(&mut self, glyph: &Glyph, at: Point, angle_degrees: f64) {
        let t = AffineTransform::rotation(angle_degrees.to_radians()).concatenating(&AffineTransform::translation(at.x, at.y));
        for (color, shape) in &glyph.parts {
            self.append(DrawOp::Shape(shape.transformed(&t)), *color);
        }
    }

    fn place_along(&mut self, glyph: &Glyph, metrics: &PathMetrics, distances: &[f64]) {
        if glyph.parts.is_empty() {
            return;
        }
        for &d in distances {
            let Some(location) = metrics.location(d) else { continue };
            self.place(glyph, location.point, location.angle.to_degrees());
        }
    }

    fn add_line(&mut self, line: &OcadLineSymbol, coordinates: &[OcadCoordinate], symbol_number: i64) {
        let path = OcadPathBuilder::path(coordinates, false);
        let metrics = PathMetrics::new(&path);
        let length = metrics.length();
        if !(length > 0.0) {
            return;
        }
        let trimmed = Interval::new(mm(line.dist_from_start), length - mm(line.dist_to_end));
        let is_trimmed = line.dist_from_start > 0 || line.dist_to_end > 0;
        if is_trimmed && line.line_ends & 2 != 0 {
            self.note("line pointed ends drawn blunt");
        }
        let ends = line.line_ends as i64;
        let dash = DashSpec {
            main_length: mm(line.main_length),
            end_length: mm(line.end_length),
            gap: mm(line.main_gap),
            secondary_gap: mm(line.sec_gap),
            end_gap: mm(line.end_gap),
            minimum_gaps: line.min_sym + 1,
        };

        if line.fr_width > 0 {
            let style = Self::flagged_stroke(mm(line.fr_width), line.fr_style);
            self.append(DrawOp::Shape(GlyphShape::Stroke(path.clone(), style)), line.fr_color);
        }

        if line.dbl_mode > 0 {
            self.add_double_line(line, &metrics, &path);
        }

        if line.line_width > 0 {
            let style = Self::flagged_stroke(mm(line.line_width), ends);
            if line.main_gap > 0 || line.sec_gap > 0 {
                if Self::too_many_dashes(trimmed.length(), &dash) {
                    self.note("line dashes beyond the repeat limit drawn solid");
                    self.append(DrawOp::Shape(GlyphShape::Stroke(PathMetrics::path(&metrics.slice(trimmed)), style)), line.line_color);
                } else {
                    let mut dashed = Path::new();
                    for s in LineLayout::dashes(trimmed.length(), &dash) {
                        let s = Interval::new(s.start + trimmed.start, s.end + trimmed.start);
                        dashed.add_path(&PathMetrics::path(&metrics.slice(s)));
                    }
                    self.append(DrawOp::Shape(GlyphShape::Stroke(dashed, style)), line.line_color);
                }
            } else if is_trimmed {
                self.append(DrawOp::Shape(GlyphShape::Stroke(PathMetrics::path(&metrics.slice(trimmed)), style)), line.line_color);
            } else {
                self.append(DrawOp::Shape(GlyphShape::Stroke(path.clone(), style)), line.line_color);
            }
        }

        self.add_decorations(line, &metrics, coordinates, &dash, symbol_number);
    }

    fn too_many_dashes(length: f64, spec: &DashSpec) -> bool {
        let main = if spec.main_length > 0.0 { spec.main_length } else { length };
        !(length / (main + spec.gap.max(0.0)) <= REPEAT_LIMIT)
    }

    fn add_double_line(&mut self, line: &OcadLineSymbol, metrics: &PathMetrics, path: &Path) {
        let width = mm(line.dbl_width);
        if line.dbl_flags & 1 != 0 && width > 0.0 {
            self.append(DrawOp::Shape(GlyphShape::Stroke(path.clone(), plain_stroke(width))), line.dbl_fill_color);
            if line.dbl_mode == 4 {
                self.note("dashed double-line fill drawn solid");
            }
        }
        let centre = metrics.slice(Interval::new(0.0, metrics.length()));
        let side_dash = DashSpec::new(mm(line.dbl_length), mm(line.dbl_length), mm(line.dbl_gap));
        let sides = [
            (width / 2.0 + mm(line.dbl_left_width) / 2.0, line.dbl_left_width, line.dbl_left_color, line.dbl_mode >= 2),
            (-(width / 2.0 + mm(line.dbl_right_width) / 2.0), line.dbl_right_width, line.dbl_right_color, line.dbl_mode >= 3),
        ];
        for (offset, side_width, color, dashed) in sides {
            if side_width <= 0 {
                continue;
            }
            let polyline = PathMetrics::offset(&centre, offset);
            let side_path = if dashed && side_dash.gap > 0.0 {
                let side_metrics = PathMetrics::new(&PathMetrics::path(&polyline));
                if Self::too_many_dashes(side_metrics.length(), &side_dash) {
                    self.note("line dashes beyond the repeat limit drawn solid");
                    PathMetrics::path(&polyline)
                } else {
                    let mut dashed_path = Path::new();
                    for s in LineLayout::dashes(side_metrics.length(), &side_dash) {
                        dashed_path.add_path(&PathMetrics::path(&side_metrics.slice(s)));
                    }
                    dashed_path
                }
            } else {
                PathMetrics::path(&polyline)
            };
            self.append(DrawOp::Shape(GlyphShape::Stroke(side_path, plain_stroke(mm(side_width)))), color);
        }
    }

    fn spaced_within_limit(&mut self, length: f64, first: f64, distance: f64, minimum: i64) -> Vec<f64> {
        let inner = length - 2.0 * first;
        let expected = if distance > 0.0 && inner >= 0.0 { inner / distance + 1.0 } else { 1.0 };
        if !(expected <= REPEAT_LIMIT) || minimum as f64 > REPEAT_LIMIT {
            self.note("line symbols beyond the repeat limit not drawn");
            return Vec::new();
        }
        LineLayout::spaced(length, first, distance, minimum)
    }

    fn add_decorations(&mut self, line: &OcadLineSymbol, metrics: &PathMetrics, coordinates: &[OcadCoordinate], dash: &DashSpec, symbol_number: i64) {
        let length = metrics.length();
        let spacing = mm(line.main_length + line.main_gap);
        let first = mm(line.end_length) + mm(line.main_gap) / 2.0;
        let minimum = (line.min_sym + 1).max(1);
        if !line.primary_elements.is_empty() {
            let centres = if line.dec_mode > 0 {
                self.note("line decrease mode drawn evenly spaced");
                self.spaced_within_limit(length, first, spacing, minimum)
            } else if (line.line_width > 0 && line.main_gap > 0) || line.sec_gap > 0 {
                if Self::too_many_dashes(length, dash) {
                    self.note("line symbols beyond the repeat limit not drawn");
                    Vec::new()
                } else {
                    LineLayout::gap_centers(length, dash)
                }
            } else {
                self.spaced_within_limit(length, first, spacing, minimum)
            };
            let count = line.n_prim_sym.max(1);
            if centres.len() as f64 * count as f64 > REPEAT_LIMIT {
                self.note("line symbols beyond the repeat limit not drawn");
            } else {
                let positions = LineLayout::grouped(&centres, count, mm(line.prim_sym_dist));
                let glyph = self.glyph(symbol_number, &line.primary_elements, "primary");
                self.place_along(&glyph, metrics, &positions);
            }
        }
        if line.uses_secondary_symbol() && !line.secondary_elements.is_empty() {
            let mut positions = self.spaced_within_limit(length, first, spacing, minimum);
            positions.pop();
            let positions: Vec<f64> = positions.into_iter().map(|p| p + mm(line.main_length) / 2.0).collect();
            let glyph = self.glyph(symbol_number, &line.secondary_elements, "secondary");
            self.place_along(&glyph, metrics, &positions);
        }
        if line.uses_corner_symbol() && !line.corner_elements.is_empty() {
            let corners: Vec<Point> =
                coordinates.iter().filter(|c| c.is_corner() && !c.is_bezier_control()).map(OcadPathBuilder::point).collect();
            let glyph = self.glyph(symbol_number, &line.corner_elements, "corner");
            for corner in corners {
                let angle = Self::nearest_angle(metrics, corner);
                self.place(&glyph, corner, angle);
            }
        }
        if line.uses_start_symbol() && !line.start_elements.is_empty() {
            let glyph = self.glyph(symbol_number, &line.start_elements, "start");
            self.place_along(&glyph, metrics, &[0.0]);
        }
        if line.uses_end_symbol() && !line.end_elements.is_empty() {
            let glyph = self.glyph(symbol_number, &line.end_elements, "end");
            self.place_along(&glyph, metrics, &[length]);
        }
    }

    pub fn nearest_angle(metrics: &PathMetrics, point: Point) -> f64 {
        let mut best = 0;
        let mut best_distance = f64::INFINITY;
        for (i, p) in metrics.points().iter().enumerate() {
            let d = p.distance(point);
            if d < best_distance {
                best_distance = d;
                best = i;
            }
        }
        let Some(&distance) = metrics.cumulative().get(best) else {
            return 0.0;
        };
        metrics.location(distance).map_or(0.0, |l| l.angle.to_degrees())
    }

    fn add_area(&mut self, area: &OcadAreaSymbol, object: &OcadObject) {
        let path = OcadPathBuilder::path(&object.coordinates, true);
        let rotation = object.angle_degrees();
        if area.fill_on {
            self.append(DrawOp::Shape(GlyphShape::Fill(path.clone())), area.fill_color);
        }
        if area.hatch_mode > 0 && area.hatch_distance > 0 {
            let angles = if area.hatch_mode == 2 { vec![area.hatch_angle1, area.hatch_angle2] } else { vec![area.hatch_angle1] };
            for angle in angles {
                let mut line = Path::new();
                line.move_to(Point::new(0.0, 0.0)).line_to(Point::new(50.0, 0.0));
                let cell = PatternCell {
                    width: 50.0,
                    height: mm(area.hatch_distance),
                    angle_degrees: angle as f64 / 10.0 + rotation,
                    shapes: vec![GlyphShape::Stroke(line, plain_stroke(mm(area.hatch_line_width)))],
                };
                self.append(DrawOp::Pattern { area: path.clone(), cell }, area.hatch_color);
            }
        }
        if area.structure_mode > 0 && area.structure_width > 0 && area.structure_height > 0 {
            self.add_structure(area, &path, rotation, object.symbol);
        }
        if area.border_on {
            if let Some(&border) = self.symbols.get(&area.border_symbol) {
                if let OcadSymbolKind::Line(line) = &border.kind {
                    for sub in OcadPathBuilder::subpaths(&object.coordinates) {
                        let Some(first) = sub.iter().find(|c| !c.is_bezier_control()) else { continue };
                        let mut closed = sub.to_vec();
                        closed.push(*first);
                        self.add_line(line, &closed, border.number);
                    }
                }
            }
        }
    }

    fn add_structure(&mut self, area: &OcadAreaSymbol, path: &Path, rotation: f64, symbol_number: i64) {
        if area.structure_draw != 0 {
            self.note("structure draw mode other than clip drawn clipped");
        }
        if area.structure_irregular_var_x > 0 && area.structure_irregular_var_y > 0 {
            self.note("irregular structure drawn regular");
        }
        let glyph = self.glyph(symbol_number, &area.structure_elements, "structure");
        let (width, height) = (mm(area.structure_width), mm(area.structure_height));
        let mut colors: Vec<i64> = Vec::new();
        for (color, _) in &glyph.parts {
            if !colors.contains(color) {
                colors.push(*color);
            }
        }
        for color in colors {
            let parts: Vec<&GlyphShape> = glyph.parts.iter().filter(|(c, _)| *c == color).map(|(_, s)| s).collect();
            let mut shapes: Vec<GlyphShape> = parts.iter().map(|&s| s.clone()).collect();
            let mut cell_height = height;
            if area.structure_mode == 2 {
                let shifted = AffineTransform::translation(width / 2.0, height);
                shapes.extend(parts.iter().map(|s| s.transformed(&shifted)));
                cell_height = height * 2.0;
            }
            let cell = PatternCell { width, height: cell_height, angle_degrees: area.structure_angle as f64 / 10.0 + rotation, shapes };
            self.append(DrawOp::Pattern { area: path.clone(), cell }, color);
        }
    }
}

fn mm(hundredths: i64) -> f64 {
    hundredths as f64 / 100.0
}
