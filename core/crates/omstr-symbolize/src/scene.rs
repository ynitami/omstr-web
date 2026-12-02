use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use crate::geometry::{
    bounds, circle_outline, fill_circle, fill_rings, flatten, push_vertex, rotate, scanline_intervals, stroke,
    subpaths, Point, Polyline, FLOATS_PER_VERTEX,
};
use crate::color::rgba;
use omstr_ocad::{
    OcadAreaSymbol, OcadCoordinate, OcadElementKind, OcadFile, OcadLineSymbol, OcadObject, OcadSymbol, OcadSymbolElement,
    OcadSymbolKind,
};

const MAX_PATTERN_PLACEMENTS: usize = 2_000_000;

pub struct DrawLayer {
    pub first_vertex: u32,
    pub vertex_count: u32,
    pub rgba: [f32; 4],
}

pub struct Scene {
    pub vertices: Vec<f32>,
    pub layers: Vec<DrawLayer>,
    pub extent: [f32; 4],
    pub origin: [f32; 2],
    pub notes: BTreeMap<String, u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Role {
    Point,
    Primary,
    Start,
    End,
    Structure,
}

struct Glyph {
    parts: Vec<(i64, Vec<f32>)>,
}

pub struct Symbolizer<'a> {
    file: &'a OcadFile,
    symbols_by_number: HashMap<i64, &'a OcadSymbol>,
    visible_objects: Vec<&'a OcadObject>,
    position_by_number: HashMap<i64, usize>,
    layers: Vec<Vec<f32>>,
    origin: Point,
    glyphs: HashMap<(i64, Role), Rc<Glyph>>,
    pattern_placements: usize,
    notes: BTreeMap<String, u32>,
}

fn mm(hundredths: i64) -> f32 {
    hundredths as f32 / 100.0
}

fn coord_point(c: OcadCoordinate) -> Point {
    [c.x_hundredths() as f32 / 100.0, c.y_hundredths() as f32 / 100.0]
}

fn angle_degrees(object: &OcadObject) -> f32 {
    (object.angle_tenths_degree % 3600) as f32 / 10.0
}

impl<'a> Symbolizer<'a> {
    pub fn new(file: &'a OcadFile) -> Self {
        let mut position_by_number = HashMap::new();
        for (position, color) in file.colors.iter().enumerate() {
            position_by_number.entry(color.number).or_insert(position);
        }
        Symbolizer {
            file,
            symbols_by_number: file.symbols_by_number(),
            visible_objects: file.visible_objects(),
            position_by_number,
            layers: vec![Vec::new(); file.colors.len()],
            origin: [0.0, 0.0],
            glyphs: HashMap::new(),
            pattern_placements: 0,
            notes: BTreeMap::new(),
        }
    }

    pub fn build(mut self) -> Scene {
        let extent = self.extent_of_objects();
        self.origin = [(extent[0] + extent[2]) / 2.0, (extent[1] + extent[3]) / 2.0];
        for object in self.visible_objects.clone() {
            self.add(object);
        }
        let total: usize = self.layers.iter().map(Vec::len).sum();
        let mut vertices = Vec::with_capacity(total);
        let mut layers = Vec::new();
        for position in (0..self.layers.len()).rev() {
            let data = std::mem::take(&mut self.layers[position]);
            if data.is_empty() {
                continue;
            }
            layers.push(DrawLayer {
                first_vertex: (vertices.len() / FLOATS_PER_VERTEX) as u32,
                vertex_count: (data.len() / FLOATS_PER_VERTEX) as u32,
                rgba: rgba(&self.file.colors[position]),
            });
            vertices.extend_from_slice(&data);
        }
        Scene {
            vertices,
            layers,
            extent: [
                extent[0] - self.origin[0],
                extent[1] - self.origin[1],
                extent[2] - self.origin[0],
                extent[3] - self.origin[1],
            ],
            origin: self.origin,
            notes: self.notes,
        }
    }

    fn extent_of_objects(&self) -> [f32; 4] {
        let mut e = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for object in &self.visible_objects {
            for c in object.placed_coordinates() {
                let p = coord_point(*c);
                e = [e[0].min(p[0]), e[1].min(p[1]), e[2].max(p[0]), e[3].max(p[1])];
            }
        }
        if e[0] > e[2] {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            e
        }
    }

    fn note(&mut self, key: &str) {
        *self.notes.entry(key.to_string()).or_insert(0) += 1;
    }

    fn layer(&mut self, color: i64) -> Option<&mut Vec<f32>> {
        match self.position_by_number.get(&color) {
            Some(&p) => Some(&mut self.layers[p]),
            None => {
                self.note("color number not in color table");
                None
            }
        }
    }

    fn points(&self, coords: &[OcadCoordinate]) -> Vec<Point> {
        flatten(coords, self.origin)
    }

    fn rings(&self, coords: &[OcadCoordinate]) -> Vec<Vec<Point>> {
        subpaths(coords).into_iter().map(|s| self.points(s)).collect()
    }

    fn add(&mut self, object: &OcadObject) {
        let Some(&symbol) = self.symbols_by_number.get(&object.symbol) else {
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
                let glyph = self.glyph(symbol.number, Role::Point, elements);
                let at = self.points(&object.coordinates[..1])[0];
                self.place(&glyph, at, angle_degrees(object));
            }
            OcadSymbolKind::Line(line) => {
                let points = self.points(&object.coordinates);
                self.add_line(line, points, symbol.number);
            }
            OcadSymbolKind::Area(area) => self.add_area(area, object),
            OcadSymbolKind::Rectangle(rectangle) => {
                if object.coordinates.len() < 4 {
                    return;
                }
                let mut points: Vec<Point> = object.coordinates[..4].iter().map(|c| self.points(std::slice::from_ref(c))[0]).collect();
                points.push(points[0]);
                let width = mm(rectangle.line_width);
                if let Some(out) = self.layer(rectangle.line_color) {
                    stroke(out, &points, width, false);
                }
            }
            OcadSymbolKind::Text(_) | OcadSymbolKind::LineText(_) => self.note("text not drawn"),
        }
    }

    fn glyph(&mut self, number: i64, role: Role, elements: &[OcadSymbolElement]) -> Rc<Glyph> {
        if let Some(g) = self.glyphs.get(&(number, role)) {
            return g.clone();
        }
        let mut parts = Vec::new();
        for e in elements {
            let mut out = Vec::new();
            match e.kind {
                OcadElementKind::Line => {
                    let points = flatten(&e.coordinates, [0.0, 0.0]);
                    stroke(&mut out, &points, mm(e.line_width), e.flags & 1 != 0);
                }
                OcadElementKind::Area => {
                    let rings: Vec<Vec<Point>> = subpaths(&e.coordinates).into_iter().map(|s| flatten(s, [0.0, 0.0])).collect();
                    fill_rings(&mut out, &rings);
                }
                OcadElementKind::Circle => {
                    if let Some(c) = e.coordinates.first() {
                        stroke(&mut out, &circle_outline(coord_point(*c), mm(e.diameter) / 2.0), mm(e.line_width), false);
                    }
                }
                OcadElementKind::Dot => {
                    if let Some(c) = e.coordinates.first() {
                        fill_circle(&mut out, coord_point(*c), mm(e.diameter) / 2.0);
                    }
                }
                OcadElementKind::Unknown(_) => self.note("symbol element of unknown kind"),
            }
            if !out.is_empty() {
                parts.push((e.color, out));
            }
        }
        let glyph = Rc::new(Glyph { parts });
        self.glyphs.insert((number, role), glyph.clone());
        glyph
    }

    fn place(&mut self, glyph: &Glyph, at: Point, angle_degrees: f32) {
        let radians = angle_degrees.to_radians();
        for (color, data) in &glyph.parts {
            let Some(out) = self.layer(*color) else { continue };
            out.reserve(data.len());
            for v in data.chunks_exact(FLOATS_PER_VERTEX) {
                let p = rotate([v[0], v[1]], radians);
                push_vertex(out, [p[0] + at[0], p[1] + at[1]], rotate([v[2], v[3]], radians));
            }
        }
    }

    fn place_along(&mut self, glyph: &Glyph, line: &Polyline, distances: &[f32]) {
        if glyph.parts.is_empty() {
            return;
        }
        for &d in distances {
            if let Some((p, angle)) = line.location(d) {
                self.place(glyph, p, angle.to_degrees());
            }
        }
    }

    fn add_line(&mut self, line: &OcadLineSymbol, points: Vec<Point>, number: i64) {
        let polyline = Polyline::new(points);
        let length = polyline.length();
        if length <= 0.0 {
            return;
        }
        let round = |flags: i64| flags & 1 != 0;

        if line.fr_width > 0 {
            let width = mm(line.fr_width);
            if let Some(out) = self.layer(line.fr_color) {
                stroke(out, &polyline.points, width, round(line.fr_style));
            }
        }

        if line.dbl_mode > 0 {
            let width = mm(line.dbl_width);
            if line.dbl_flags & 1 != 0 && width > 0.0 {
                if let Some(out) = self.layer(line.dbl_fill_color) {
                    stroke(out, &polyline.points, width, false);
                }
            }
            for (side_width, color, sign) in [(line.dbl_left_width, line.dbl_left_color, 1.0), (line.dbl_right_width, line.dbl_right_color, -1.0)] {
                if side_width <= 0 {
                    continue;
                }
                let offset = polyline.offset(sign * (width / 2.0 + mm(side_width) / 2.0));
                if let Some(out) = self.layer(color) {
                    stroke(out, &offset, mm(side_width), false);
                }
            }
            if line.dbl_mode >= 2 {
                self.note("dashed double-line sides drawn solid");
            }
        }

        let start = mm(line.dist_from_start);
        let end = length - mm(line.dist_to_end);
        let mut gap_centres = Vec::new();
        if line.line_width > 0 && end > start {
            let width = mm(line.line_width);
            let main = mm(line.main_length);
            let gap = mm(line.main_gap);
            let pieces: Vec<Vec<Point>> = if gap > 0.0 && main > 0.0 {
                let mut pieces = Vec::new();
                let mut d = start;
                let mut dash = if line.end_length > 0 { mm(line.end_length) } else { main };
                while d < end {
                    let e = (d + dash).min(end);
                    pieces.push(polyline.slice(d, e));
                    if e + gap < end {
                        gap_centres.push(e + gap / 2.0);
                    }
                    d = e + gap;
                    dash = main;
                }
                pieces
            } else if start > 0.0 || end < length {
                vec![polyline.slice(start, end)]
            } else {
                vec![polyline.points.clone()]
            };
            if line.sec_gap > 0 {
                self.note("secondary gaps drawn solid");
            }
            let round_ends = round(line.line_ends as i64);
            if let Some(out) = self.layer(line.line_color) {
                for piece in &pieces {
                    stroke(out, piece, width, round_ends);
                }
            }
        }

        if !line.primary_elements.is_empty() {
            let spacing = mm(line.main_length + line.main_gap);
            let distances = if !gap_centres.is_empty() {
                gap_centres
            } else if spacing > 0.0 {
                let mut d = mm(line.end_length) + mm(line.main_gap) / 2.0;
                let mut v = Vec::new();
                while d <= length {
                    v.push(d);
                    d += spacing;
                }
                v
            } else {
                vec![length / 2.0]
            };
            let glyph = self.glyph(number, Role::Primary, &line.primary_elements);
            self.place_along(&glyph, &polyline, &distances);
        }
        if line.uses_start_symbol() && !line.start_elements.is_empty() {
            let glyph = self.glyph(number, Role::Start, &line.start_elements);
            self.place_along(&glyph, &polyline, &[0.0]);
        }
        if line.uses_end_symbol() && !line.end_elements.is_empty() {
            let glyph = self.glyph(number, Role::End, &line.end_elements);
            self.place_along(&glyph, &polyline, &[length]);
        }
    }

    fn add_area(&mut self, area: &OcadAreaSymbol, object: &OcadObject) {
        let rings = self.rings(&object.coordinates);
        let rotation = angle_degrees(object);
        if area.fill_on {
            let ok = match self.layer(area.fill_color) {
                Some(out) => fill_rings(out, &rings),
                None => true,
            };
            if !ok {
                self.note("area triangulation failed");
            }
        }
        if area.hatch_mode > 0 && area.hatch_distance > 0 {
            let angles = if area.hatch_mode == 2 { vec![area.hatch_angle1, area.hatch_angle2] } else { vec![area.hatch_angle1] };
            for angle in angles {
                self.add_hatch(area, &rings, (angle as f32 / 10.0 + rotation).to_radians());
            }
        }
        if area.structure_mode > 0 && area.structure_width > 0 && area.structure_height > 0 {
            self.add_structure(area, &rings, (area.structure_angle as f32 / 10.0 + rotation).to_radians(), object.symbol);
        }
        if area.border_on {
            if let Some(OcadSymbolKind::Line(border)) = self.symbols_by_number.get(&area.border_symbol).map(|s| &s.kind) {
                for mut ring in rings {
                    if let Some(&first) = ring.first() {
                        ring.push(first);
                        self.add_line(border, ring, area.border_symbol);
                    }
                }
            }
        }
    }

    fn local_rings(rings: &[Vec<Point>], radians: f32) -> Vec<Vec<Point>> {
        rings.iter().map(|r| r.iter().map(|p| rotate(*p, -radians)).collect()).collect()
    }

    fn add_hatch(&mut self, area: &OcadAreaSymbol, rings: &[Vec<Point>], radians: f32) {
        let local = Self::local_rings(rings, radians);
        let Some(b) = bounds(&local) else { return };
        let distance = mm(area.hatch_distance);
        let width = mm(area.hatch_line_width);
        let mut segments = Vec::new();
        let mut y = (b[1] / distance).ceil() * distance;
        while y <= b[3] {
            for (x0, x1) in scanline_intervals(&local, y) {
                segments.push([rotate([x0, y], radians), rotate([x1, y], radians)]);
            }
            y += distance;
        }
        if let Some(out) = self.layer(area.hatch_color) {
            for s in &segments {
                stroke(out, s, width, false);
            }
        }
    }

    fn add_structure(&mut self, area: &OcadAreaSymbol, rings: &[Vec<Point>], radians: f32, number: i64) {
        let glyph = self.glyph(number, Role::Structure, &area.structure_elements);
        if glyph.parts.is_empty() {
            return;
        }
        let local = Self::local_rings(rings, radians);
        let Some(b) = bounds(&local) else { return };
        let w = mm(area.structure_width);
        let h = mm(area.structure_height);
        let degrees = radians.to_degrees();
        let first_row = (b[1] / h).floor() as i64;
        let last_row = (b[3] / h).ceil() as i64;
        for row in first_row..=last_row {
            let y = row as f32 * h;
            let shift = if area.structure_mode == 2 && row.rem_euclid(2) == 1 { w / 2.0 } else { 0.0 };
            for (x0, x1) in scanline_intervals(&local, y) {
                let mut column = ((x0 - shift) / w).ceil();
                loop {
                    let x = column * w + shift;
                    if x > x1 {
                        break;
                    }
                    if self.pattern_placements >= MAX_PATTERN_PLACEMENTS {
                        self.note("pattern placements capped");
                        return;
                    }
                    self.pattern_placements += 1;
                    self.place(&glyph, rotate([x, y], radians), degrees);
                    column += 1.0;
                }
            }
        }
    }
}
