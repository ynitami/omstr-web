#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::collections::HashSet;

use omstr_model::course_mask::{MaskShape, MaskStyle};
use omstr_model::event::{Course, Event};
use omstr_model::mask_generation::MaskDefaults;
use omstr_model::split_ranges::SplitRangeDrawing;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{Point, Rect, SegmentedPath};

pub struct SplitMix64(u64);

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        SplitMix64(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * ((self.next_u64() >> 11) as f64 / (1u64 << 53) as f64)
    }

    pub fn point(&mut self) -> Point {
        let x = self.range(-10.0, 210.0);
        let y = self.range(-210.0, 10.0);
        Point::new(x, y)
    }
}

pub struct OracleSection {
    pub style: MaskStyle,
    pub controls: Vec<Point>,
    pub control_reach: Vec<f64>,
    pub legs: Vec<SegmentedPath>,
    pub reach: f64,
    pub hull: HullBounds,
    pub hull_polygon: Vec<Point>,
}

pub struct OracleLeg {
    pub path: SegmentedPath,
    pub section_ends: Vec<Point>,
}

pub struct MaskOracle<'a> {
    pub event: &'a Event,
    pub course: &'a Course,
    pub frame: Rect,
    pub sections: Vec<OracleSection>,
    pub normal_controls: Vec<Point>,
    pub normal_legs: Vec<OracleLeg>,
    pub keep: f64,
    pub whole_course: bool,
}

pub fn distance(p: Point, q: Point) -> f64 {
    (p.x - q.x).hypot(p.y - q.y)
}

impl<'a> MaskOracle<'a> {
    pub fn new(event: &'a Event, course: &'a Course, frame: Rect) -> Self {
        MaskOracle::drawn(event, course, frame, None)
    }

    pub fn drawn(event: &'a Event, course: &'a Course, frame: Rect, drawing: Option<&SplitRangeDrawing>) -> Self {
        let controls = course.course_controls();
        let points: Vec<Point> = controls.iter().map(|c| event.control(&c.control_id).expect("a placed control").position.point()).collect();
        let legs: Vec<SegmentedPath> = controls
            .iter()
            .zip(controls.iter().skip(1))
            .map(|(a, b)| event.leg_path(&a.control_id, &b.control_id, &course.id).expect("a leg path"))
            .collect();
        let sizing = CourseSymbolCatalog::isom2017_2().sizing(event.map_scale, course.print_scale, 100).expect("a supported print scale");
        let symbol_radii: Vec<f64> = controls
            .iter()
            .map(|c| {
                let kind = event.control(&c.control_id).expect("a control").kind;
                sizing.radius_for(drawing.map_or(kind, |drawing| drawing.drawn_kind(&c.id, kind))).apparent
            })
            .collect();
        let mut in_section = HashSet::new();
        let mut section_legs = HashSet::new();
        let mask = course.mask.as_ref().expect("a mask");
        let mut sections = Vec::new();
        for section in &mask.sections {
            let first = controls.iter().position(|c| c.id == section.first).expect("first on the course");
            let last = controls.iter().position(|c| c.id == section.last).expect("last on the course");
            in_section.extend(first..=last);
            section_legs.extend(first..last);
            let reach = match section.style {
                MaskStyle::Window => event.map_millimetres(&section.radius, course),
                MaskStyle::Corridor => event.map_millimetres(&section.width, course) / 2.0,
            };
            let control_reach =
                (first..=last).map(|i| if section.style == MaskStyle::Window { reach } else { reach.max(symbol_radii[i]) }).collect();
            let section_leg_paths: Vec<SegmentedPath> = legs[first..last].to_vec();
            let hull_points: Vec<Point> =
                points[first..=last].iter().copied().chain(section_leg_paths.iter().flat_map(|leg| leg.flattened(0.5))).collect();
            sections.push(OracleSection {
                style: section.style,
                controls: points[first..=last].to_vec(),
                control_reach,
                legs: section_leg_paths,
                reach,
                hull: HullBounds::new(&hull_points),
                hull_polygon: convex_hull(&hull_points),
            });
        }
        let normal_legs = (0..legs.len())
            .filter(|i| !section_legs.contains(i))
            .map(|i| OracleLeg {
                path: legs[i].clone(),
                section_ends: [i, i + 1].into_iter().filter(|e| in_section.contains(e)).map(|e| points[e]).collect(),
            })
            .collect();
        let normal_controls = (0..points.len()).filter(|i| !in_section.contains(i)).map(|i| points[i]).collect();
        MaskOracle {
            event,
            course,
            frame,
            sections,
            normal_controls,
            normal_legs,
            keep: event.map_millimetres(&mask.keep_clear, course),
            whole_course: in_section.len() == controls.len(),
        }
    }

    pub fn margin(&self, p: Point, section: &OracleSection) -> f64 {
        let around_controls =
            section.controls.iter().zip(&section.control_reach).map(|(c, r)| r - distance(p, *c)).fold(f64::NEG_INFINITY, f64::max);
        if section.style != MaskStyle::Corridor {
            return around_controls;
        }
        let nearest = section.legs.iter().map(|leg| leg.nearest(p).distance).fold(f64::INFINITY, f64::min);
        around_controls.max(section.reach - nearest)
    }

    pub fn visible_margin(&self, p: Point) -> f64 {
        self.sections.iter().map(|section| self.margin(p, section)).fold(f64::NEG_INFINITY, f64::max)
    }

    pub fn kept_margin(&self, p: Point) -> f64 {
        let around_controls = self.normal_controls.iter().map(|c| self.keep - distance(p, *c)).fold(f64::NEG_INFINITY, f64::max);
        let along_legs = self
            .normal_legs
            .iter()
            .map(|leg| {
                std::iter::once(self.keep - leg.path.nearest(p).distance)
                    .chain(leg.section_ends.iter().map(|end| distance(p, *end) - self.keep))
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(f64::NEG_INFINITY, f64::max);
        around_controls.max(along_legs)
    }

    pub fn leg_groups(&self) -> Vec<Vec<&SegmentedPath>> {
        self.sections
            .iter()
            .map(|section| section.legs.iter().collect())
            .chain(std::iter::once(self.normal_legs.iter().map(|leg| &leg.path).collect()))
            .collect()
    }

    pub fn legs_from_different_groups_pass_within(&self, limit: f64) -> bool {
        let groups = self.leg_groups();
        for (i, group) in groups.iter().enumerate() {
            for leg in group {
                let ends = [leg.start, leg.end()];
                let samples: Vec<Point> =
                    leg.flattened(2.0).into_iter().filter(|p| ends.iter().all(|end| distance(*p, *end) > 3.0)).collect();
                for other in groups[i + 1..].iter().flatten() {
                    let other_ends = [other.start, other.end()];
                    if samples
                        .iter()
                        .any(|p| other_ends.iter().all(|end| distance(*p, *end) > 3.0) && other.nearest(*p).distance < limit)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn extra(&self) -> f64 {
        MaskDefaults::white_range_margin(self.course.print_scale).map_millimetres(self.event.map_scale, self.course.print_scale, 100, CourseSymbolCatalog::isom2017_2())
    }

    pub fn frame_margin(p: Point, rect: Rect) -> f64 {
        (p.x - rect.min_x()).min(rect.max_x() - p.x).min(p.y - rect.min_y()).min(rect.max_y() - p.y)
    }

    pub fn shape_margin(p: Point, shape: &MaskShape) -> f64 {
        match shape {
            MaskShape::Circle { center, radius } => (distance(p, center.point()) - radius).abs(),
            MaskShape::Rectangle(rect) => {
                let r = standardized(rect);
                if r.contains(p) {
                    return MaskOracle::frame_margin(p, r);
                }
                (r.min_x() - p.x).max(0.0).max(p.x - r.max_x()).hypot((r.min_y() - p.y).max(0.0).max(p.y - r.max_y()))
            }
            MaskShape::Polygon(points) => {
                let cg: Vec<Point> = points.iter().map(|p| p.point()).collect();
                cg.iter()
                    .zip(cg.iter().skip(1).chain(cg.first()))
                    .map(|(a, b)| segment_distance(p, *a, *b))
                    .fold(f64::INFINITY, f64::min)
            }
        }
    }

    pub fn shape_contains(p: Point, shape: &MaskShape) -> bool {
        match shape {
            MaskShape::Circle { center, radius } => distance(p, center.point()) < *radius,
            MaskShape::Rectangle(rect) => standardized(rect).contains(p),
            MaskShape::Polygon(points) => winding_number(p, &points.iter().map(|p| p.point()).collect::<Vec<_>>()) != 0,
        }
    }

    pub fn expected_white(&self, p: Point, tolerance: f64) -> Option<bool> {
        let edits: Vec<_> = self.course.mask.as_ref().map(|mask| mask.edits.iter().filter(|e| e.is_enabled).collect()).unwrap_or_default();
        let margins: Vec<f64> = [MaskOracle::frame_margin(p, self.frame).abs(), self.visible_margin(p).abs(), self.kept_margin(p).abs()]
            .into_iter()
            .chain(edits.iter().map(|edit| MaskOracle::shape_margin(p, &edit.shape)))
            .collect();
        let range_sides: Vec<Option<bool>> = if self.whole_course {
            Vec::new()
        } else {
            self.sections.iter().map(|section| section.hull.side(p, section.reach + self.extra(), tolerance)).collect()
        };
        if !margins.iter().all(|m| *m > tolerance) || !range_sides.iter().all(Option::is_some) {
            return None;
        }
        let mut in_range = self.frame.contains(p) && (self.whole_course || range_sides.contains(&Some(true)));
        for edit in edits.iter().filter(|e| e.operation.applies_to_white_range()) {
            if MaskOracle::shape_contains(p, &edit.shape) {
                in_range = edit.operation.adds();
            }
        }
        let mut white = in_range && self.visible_margin(p) < 0.0 && self.kept_margin(p) < 0.0;
        for edit in edits.iter().filter(|e| !e.operation.applies_to_white_range()) {
            if MaskOracle::shape_contains(p, &edit.shape) {
                white = edit.operation.adds();
            }
        }
        Some(white)
    }

    pub fn largest_white_circle(&self) -> f64 {
        let edit_circles = self.enabled_edits(true).into_iter().chain(self.enabled_edits(false)).filter_map(|shape| match shape {
            MaskShape::Circle { radius, .. } => Some(*radius),
            _ => None,
        });
        let range_circles = self.sections.iter().filter(|_| !self.whole_course).map(|section| section.reach + self.extra());
        edit_circles.chain(range_circles).fold(0.0, f64::max)
    }

    pub fn range_boundary_distance(&self, p: Point) -> f64 {
        let frame = MaskOracle::frame_margin(p, self.frame).abs();
        let ranges = if self.whole_course {
            f64::INFINITY
        } else {
            self.sections
                .iter()
                .map(|section| (distance_to_convex_polygon(p, &section.hull_polygon) - section.reach - self.extra()).abs())
                .fold(f64::INFINITY, f64::min)
        };
        self.enabled_edits(true).iter().map(|shape| MaskOracle::shape_margin(p, shape)).fold(frame.min(ranges), f64::min)
    }

    pub fn white_boundary_distance(&self, p: Point) -> f64 {
        let regions = self.range_boundary_distance(p).min(self.visible_margin(p).abs()).min(self.kept_margin(p).abs());
        self.enabled_edits(false).iter().map(|shape| MaskOracle::shape_margin(p, shape)).fold(regions, f64::min)
    }

    pub fn neighbour_boundary_distance(&self, p: Point, section: usize) -> f64 {
        (0..self.sections.len())
            .filter(|other| *other != section)
            .map(|other| self.margin(p, &self.sections[other]).abs())
            .fold(self.kept_margin(p).abs(), f64::min)
    }

    fn enabled_edits(&self, on_the_white_range: bool) -> Vec<&MaskShape> {
        self.course
            .mask
            .iter()
            .flat_map(|mask| mask.edits.iter())
            .filter(|edit| edit.is_enabled && edit.operation.applies_to_white_range() == on_the_white_range)
            .map(|edit| &edit.shape)
            .collect()
    }

    pub fn outside_default_range(&self, p: Point, margin: f64) -> bool {
        self.sections.iter().all(|section| section.hull.distance_bounds(p).0 > section.reach + self.extra() + margin)
    }
}

pub fn standardized(rect: &omstr_model::primitives::MapRect) -> Rect {
    Rect::from_corners(Point::new(rect.min_x, rect.min_y), Point::new(rect.max_x, rect.max_y))
}

pub fn winding_number(p: Point, polygon: &[Point]) -> i32 {
    let mut winding = 0;
    for (a, b) in polygon.iter().zip(polygon.iter().skip(1).chain(polygon.first())) {
        let side = (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y);
        if a.y <= p.y && b.y > p.y && side > 0.0 {
            winding += 1;
        }
        if a.y > p.y && b.y <= p.y && side < 0.0 {
            winding -= 1;
        }
    }
    winding
}

pub fn segment_distance(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy))
}

pub struct HullBounds {
    pub support: Vec<f64>,
    pub vertices: Vec<Point>,
}

fn directions() -> &'static [Point] {
    static DIRECTIONS: std::sync::OnceLock<Vec<Point>> = std::sync::OnceLock::new();
    DIRECTIONS.get_or_init(|| {
        (0..360).map(|k| Point::new((k as f64 * std::f64::consts::PI / 180.0).cos(), (k as f64 * std::f64::consts::PI / 180.0).sin())).collect()
    })
}

impl HullBounds {
    pub fn new(points: &[Point]) -> Self {
        let directions = directions();
        let mut support = vec![f64::NEG_INFINITY; directions.len()];
        let mut owners = vec![0usize; directions.len()];
        for (index, point) in points.iter().enumerate() {
            for (k, direction) in directions.iter().enumerate() {
                let projection = point.x * direction.x + point.y * direction.y;
                if projection > support[k] {
                    support[k] = projection;
                    owners[k] = index;
                }
            }
        }
        let mut vertices: Vec<Point> = Vec::new();
        for owner in owners {
            if vertices.last() != Some(&points[owner]) {
                vertices.push(points[owner]);
            }
        }
        while vertices.len() > 1 && vertices.first() == vertices.last() {
            vertices.pop();
        }
        HullBounds { support, vertices }
    }

    pub fn distance_bounds(&self, p: Point) -> (f64, f64) {
        let mut lower: f64 = 0.0;
        for (k, direction) in directions().iter().enumerate() {
            let gap = p.x * direction.x + p.y * direction.y - self.support[k];
            if gap > lower {
                lower = gap;
            }
        }
        (lower, self.distance_to_inner_polygon(p))
    }

    pub fn distance_to_inner_polygon(&self, p: Point) -> f64 {
        if self.vertices.len() <= 1 {
            return distance(p, self.vertices[0]);
        }
        let edges: Vec<(Point, Point)> =
            self.vertices.iter().copied().zip(self.vertices.iter().copied().skip(1).chain(self.vertices.first().copied())).collect();
        let inside = self.vertices.len() > 2 && edges.iter().all(|(a, b)| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) >= 0.0);
        if inside {
            return 0.0;
        }
        edges.iter().map(|(a, b)| segment_distance(p, *a, *b)).fold(f64::INFINITY, f64::min)
    }

    pub fn side(&self, p: Point, reach: f64, tolerance: f64) -> Option<bool> {
        let (lower, upper) = self.distance_bounds(p);
        if upper < reach - tolerance {
            return Some(true);
        }
        if lower > reach + tolerance {
            return Some(false);
        }
        None
    }
}

pub fn convex_hull(points: &[Point]) -> Vec<Point> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    sorted.dedup();
    if sorted.len() < 3 {
        return sorted;
    }
    let turn = |o: Point, a: Point, b: Point| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut hull: Vec<Point> = Vec::new();
    for pass in [sorted.clone(), sorted.iter().rev().copied().collect()] {
        let start = hull.len();
        for p in pass {
            while hull.len() >= start + 2 && turn(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

pub fn distance_to_convex_polygon(p: Point, polygon: &[Point]) -> f64 {
    match polygon.len() {
        0 => f64::INFINITY,
        1 => distance(p, polygon[0]),
        _ => {
            let edges: Vec<(Point, Point)> = polygon.iter().copied().zip(polygon.iter().copied().skip(1).chain(polygon.first().copied())).collect();
            let inside = polygon.len() > 2 && edges.iter().all(|(a, b)| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) >= 0.0);
            if inside {
                0.0
            } else {
                edges.iter().map(|(a, b)| segment_distance(p, *a, *b)).fold(f64::INFINITY, f64::min)
            }
        }
    }
}
