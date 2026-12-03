use std::collections::HashSet;

use omstr_path::{region, Fill, Path, PathElement, Point, Rect, SegmentedPath};

use crate::course_mask::{MapLength, MaskEdit, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use crate::event::{Course, Event};
use crate::split_ranges::SplitRangeDrawing;
use crate::symbology::CourseSymbolCatalog;

#[derive(Clone, Debug, PartialEq)]
pub struct MaskLayout {
    pub sections: Vec<ResolvedMaskSection>,
    pub normal_controls: Vec<Point>,
    pub normal_legs: Vec<NormalMaskLeg>,
    pub keep_clear: f64,
    pub covers_whole_course: bool,
}

impl MaskLayout {
    pub const UNION_SLIVER_AREA: f64 = 0.01;

    pub fn corridor_edges(&self) -> Vec<(MaskSectionID, Path)> {
        (0..self.sections.len())
            .filter(|index| self.sections[*index].section.style == MaskStyle::Corridor)
            .map(|index| {
                let neighbours: Vec<Path> = (0..self.sections.len())
                    .filter(|other| *other != index)
                    .map(|other| self.sections[other].visible_area())
                    .chain(self.normal_controls.iter().map(|control| region::circle(*control, self.keep_clear)))
                    .chain(self.normal_legs.iter().map(|leg| leg.kept_clear(self.keep_clear)))
                    .collect();
                let neighbours = region::union(&neighbours);
                let outline = self.sections[index].visible_area().dropping_closed_loops(MaskLayout::UNION_SLIVER_AREA);
                (self.sections[index].section.id.clone(), closing_loops(&outline.line_subtracting(&neighbours, Fill::WINDING)))
            })
            .collect()
    }
}

fn closing_loops(lines: &Path) -> Path {
    let mut elements = Vec::with_capacity(lines.elements().len());
    let mut start = None;
    let mut current = None;
    for element in lines.elements() {
        match *element {
            PathElement::MoveTo(p) => {
                close_if_back_at_start(&mut elements, start, current);
                start = Some(p);
                current = Some(p);
            }
            PathElement::LineTo(p) | PathElement::QuadTo(_, p) | PathElement::CubicTo(_, _, p) => current = Some(p),
            PathElement::Close => {
                start = None;
                current = None;
            }
        }
        elements.push(element.clone());
    }
    close_if_back_at_start(&mut elements, start, current);
    Path::from_elements(elements)
}

fn close_if_back_at_start(elements: &mut Vec<PathElement>, start: Option<Point>, current: Option<Point>) {
    if let (Some(start), Some(current)) = (start, current) {
        if start == current && !matches!(elements.last(), Some(PathElement::MoveTo(_))) {
            elements.push(PathElement::Close);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NormalMaskLeg {
    pub path: SegmentedPath,
    pub section_ends: Vec<Point>,
}

impl NormalMaskLeg {
    pub fn kept_clear(&self, distance: f64) -> Path {
        let band = region::corridor(&self.path.to_path(), 2.0 * distance);
        if self.section_ends.is_empty() {
            return band;
        }
        let ends: Vec<Path> = self.section_ends.iter().map(|end| region::circle(*end, distance)).collect();
        region::subtract(&band, &region::union(&ends))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedMaskSection {
    pub section: MaskSection,
    pub controls: Vec<Point>,
    pub symbol_radii: Vec<f64>,
    pub legs: Vec<SegmentedPath>,
    pub radius: f64,
    pub half_width: f64,
}

impl ResolvedMaskSection {
    pub fn reach(&self) -> f64 {
        match self.section.style {
            MaskStyle::Window => self.radius,
            MaskStyle::Corridor => self.half_width,
        }
    }

    pub fn visible_area(&self) -> Path {
        match self.section.style {
            MaskStyle::Window => region::window(&self.controls, self.radius),
            MaskStyle::Corridor => {
                let shapes: Vec<Path> = self
                    .controls
                    .iter()
                    .zip(&self.symbol_radii)
                    .map(|(control, symbol)| region::circle(*control, self.half_width.max(*symbol)))
                    .chain(self.legs.iter().map(|leg| region::corridor(&leg.to_path(), 2.0 * self.half_width)))
                    .collect();
                region::union(&shapes)
            }
        }
    }

    pub fn outline(&self) -> Vec<Point> {
        self.controls.iter().copied().chain(self.legs.iter().flat_map(|leg| leg.flattened(0.5))).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskGeometry {
    pub white_range: Path,
    pub visible_area: Path,
    pub kept_clear: Path,
    pub white: Path,
    pub opacity: f64,
}

pub struct MaskDefaults;

impl MaskDefaults {
    pub const WHITE_RANGE_MARGIN: MapLength = MapLength::metres(150.0);
}

impl MaskShape {
    pub fn path(&self) -> Path {
        match self {
            MaskShape::Polygon(points) => {
                let mut path = Path::new();
                path.add_lines(&points.iter().map(|point| point.point()).collect::<Vec<_>>());
                path.close();
                path.normalized(Fill::WINDING)
            }
            MaskShape::Circle { center, radius } => region::circle(center.point(), *radius),
            MaskShape::Rectangle(rect) => {
                region::rectangle(Rect::from_corners(Point::new(rect.min_x, rect.min_y), Point::new(rect.max_x, rect.max_y)))
            }
        }
    }
}

impl Event {
    pub fn map_millimetres_on(&self, length: &MapLength, course: &Course) -> f64 {
        length.map_millimetres(self.map_scale, course.print_scale, CourseSymbolCatalog::isom2017_2())
    }

    pub fn mask_layout(&self, course: &Course, drawing: Option<&SplitRangeDrawing>) -> Option<MaskLayout> {
        let mask = course.mask.as_ref()?;
        if mask.sections.is_empty() || course.has_forking_elements() || !course.mask_section_problems().is_empty() {
            return None;
        }
        let controls = course.course_controls();
        let points: Vec<Point> =
            controls.iter().map(|placed| self.control(&placed.control_id).map(|control| control.position.point())).collect::<Option<_>>()?;
        let legs: Vec<SegmentedPath> = controls
            .iter()
            .zip(controls.iter().skip(1))
            .map(|(from, to)| {
                self.leg_path(&from.control_id, &to.control_id, &course.id)
                    .unwrap_or_else(|| SegmentedPath::straight(Point::ZERO, Point::ZERO))
            })
            .collect();
        let sizing = CourseSymbolCatalog::isom2017_2().sizing(self.map_scale, course.print_scale).ok();
        let symbol_radii: Vec<f64> = controls
            .iter()
            .map(|placed| {
                let control = self.control(&placed.control_id);
                let kind = control.map(|control| drawing.map_or(control.kind, |drawing| drawing.drawn_kind(&placed.id, control.kind)));
                kind.zip(sizing.as_ref()).map_or(0.0, |(kind, sizing)| sizing.radius_for(kind).apparent)
            })
            .collect();
        let mut ranges = Vec::new();
        let mut resolved = Vec::new();
        for section in &mask.sections {
            let range = course.element_range(section)?;
            if *range.end() >= points.len() {
                return None;
            }
            resolved.push(ResolvedMaskSection {
                section: section.clone(),
                controls: range.clone().map(|index| points[index]).collect(),
                symbol_radii: range.clone().map(|index| symbol_radii[index]).collect(),
                legs: (*range.start()..*range.end()).map(|index| legs[index].clone()).collect(),
                radius: self.map_millimetres_on(&section.radius, course),
                half_width: self.map_millimetres_on(&section.width, course) / 2.0,
            });
            ranges.push(range);
        }
        let section_controls: HashSet<usize> = ranges.iter().flat_map(|range| range.clone()).collect();
        let section_legs: HashSet<usize> = ranges.iter().flat_map(|range| *range.start()..*range.end()).collect();
        let normal_legs = (0..legs.len())
            .filter(|index| !section_legs.contains(index))
            .map(|index| NormalMaskLeg {
                path: legs[index].clone(),
                section_ends: [index, index + 1].into_iter().filter(|end| section_controls.contains(end)).map(|end| points[end]).collect(),
            })
            .collect();
        Some(MaskLayout {
            sections: resolved,
            normal_controls: (0..controls.len()).filter(|index| !section_controls.contains(index)).map(|index| points[index]).collect(),
            normal_legs,
            keep_clear: self.map_millimetres_on(&mask.keep_clear, course),
            covers_whole_course: section_controls.len() == controls.len(),
        })
    }

    pub fn default_white_range(&self, section: &ResolvedMaskSection, print_scale: i64) -> Path {
        let offset = section.reach()
            + MaskDefaults::WHITE_RANGE_MARGIN.map_millimetres(self.map_scale, print_scale, CourseSymbolCatalog::isom2017_2());
        let corners = convex_hull::points(&section.outline());
        let edges = corners.iter().zip(corners.iter().skip(1).chain(corners.first())).filter(|(a, b)| a != b);
        let shapes: Vec<Path> = std::iter::once(convex_hull::path_of(&corners))
            .chain(corners.iter().map(|corner| region::circle(*corner, offset)))
            .chain(edges.map(|(a, b)| segment_band(*a, *b, 2.0 * offset)))
            .collect();
        region::union_pairwise(&shapes)
    }

    pub fn mask_geometry(&self, course: &Course, frame: Rect, drawing: Option<&SplitRangeDrawing>) -> Option<MaskGeometry> {
        let mask = course.mask.as_ref()?;
        let layout = self.mask_layout(course, drawing)?;
        let frame_path = region::rectangle(frame);
        let mut white_range = if layout.covers_whole_course {
            frame_path
        } else {
            let ranges: Vec<Path> = layout.sections.iter().map(|section| self.default_white_range(section, course.print_scale)).collect();
            region::union(&ranges).intersection(&frame_path, Fill::WINDING)
        };
        let enabled: Vec<&MaskEdit> = mask.edits.iter().filter(|edit| edit.is_enabled).collect();
        for edit in enabled.iter().filter(|edit| edit.operation.applies_to_white_range()) {
            white_range = Event::apply_mask_edit(edit, &white_range);
        }
        let visible = region::union(&layout.sections.iter().map(ResolvedMaskSection::visible_area).collect::<Vec<_>>());
        let kept: Vec<Path> = layout
            .normal_controls
            .iter()
            .map(|control| region::circle(*control, layout.keep_clear))
            .chain(layout.normal_legs.iter().map(|leg| leg.kept_clear(layout.keep_clear)))
            .collect();
        let kept_clear = region::union(&kept);
        let mut white = region::subtract(&region::subtract(&white_range, &visible), &kept_clear);
        for edit in enabled.iter().filter(|edit| !edit.operation.applies_to_white_range()) {
            white = Event::apply_mask_edit(edit, &white);
        }
        Some(MaskGeometry {
            white_range,
            visible_area: visible,
            kept_clear,
            white,
            opacity: mask.white_opacity_percent.clamp(0.0, 100.0) / 100.0,
        })
    }

    pub fn apply_mask_edit(edit: &MaskEdit, region: &Path) -> Path {
        if edit.operation.adds() {
            region.union(&edit.shape.path(), Fill::WINDING)
        } else {
            region.subtracting(&edit.shape.path(), Fill::WINDING)
        }
    }
}

fn segment_band(start: Point, end: Point, width: f64) -> Path {
    let length = start.distance(end);
    let mut path = Path::new();
    if !(length > 0.0) {
        return path;
    }
    let half = width / 2.0;
    let normal = Point::new(-(end.y - start.y) / length * half, (end.x - start.x) / length * half);
    path.add_lines(&[
        Point::new(start.x + normal.x, start.y + normal.y),
        Point::new(end.x + normal.x, end.y + normal.y),
        Point::new(end.x - normal.x, end.y - normal.y),
        Point::new(start.x - normal.x, start.y - normal.y),
    ]);
    path.close();
    path
}

pub mod convex_hull {
    use omstr_path::{Path, Point};

    fn cross(o: Point, a: Point, b: Point) -> f64 {
        (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
    }

    fn chain(sorted: impl Iterator<Item = Point>) -> Vec<Point> {
        let mut chain: Vec<Point> = Vec::new();
        for p in sorted {
            while chain.len() >= 2 && cross(chain[chain.len() - 2], chain[chain.len() - 1], p) <= 0.0 {
                chain.pop();
            }
            chain.push(p);
        }
        chain
    }

    pub fn points(input: &[Point]) -> Vec<Point> {
        let mut sorted = input.to_vec();
        sorted.sort_by(|a, b| if a.x == b.x { a.y.total_cmp(&b.y) } else { a.x.total_cmp(&b.x) });
        sorted.dedup();
        if sorted.len() <= 2 {
            return sorted;
        }
        let mut lower = chain(sorted.iter().copied());
        lower.pop();
        let mut upper = chain(sorted.iter().rev().copied());
        upper.pop();
        lower.extend(upper);
        lower
    }

    pub fn path_of(input: &[Point]) -> Path {
        let hull = points(input);
        let mut path = Path::new();
        let Some((first, rest)) = hull.split_first() else { return path };
        path.move_to(*first);
        for p in rest {
            path.line_to(*p);
        }
        if hull.len() > 2 {
            path.close();
        }
        path
    }
}
