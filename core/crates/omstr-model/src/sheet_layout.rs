use std::f64::consts::PI;

use omstr_path::{AffineTransform, Path, Point, Rect};

use crate::course_layout::{CourseLayout, LayoutItem, LayoutOwner, LayoutShape};
use crate::course_mask::MaskShape;
use crate::event::{AngleGap, Course, CourseControl, CourseElement, CourseID, Event, LegSegment};
use crate::forking::{Branch, Fork};
use crate::primitives::MapPoint;
use crate::rects::{rect_applying, rect_center, rect_intersection};
use crate::sheet::{PaperPoint, PrintSheet, SheetPaper, SheetWindow, WindowShape};
use crate::split_ranges::{SplitRange, SplitRangeDrawing};
use crate::symbology::CourseSymbolCatalog;

pub struct SheetMeasure;

impl SheetMeasure {
    pub const MARGIN: f64 = 3.0;
    pub const CUT_LINE_GAP: f64 = 2.5;
    pub const FRAME_LINE_WIDTH: f64 = 0.25;
    pub const BADGE_DIAMETER: f64 = 6.8;
    pub const BADGE_GAP: f64 = 0.8;
    pub const PAPER_EDGE_CLEARANCE: f64 = 5.0;
    pub const TITLE_INSET: f64 = 10.0;
    pub const EMPTY_COURSE_DIAMETER: f64 = 60.0;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetSize {
    pub width: f64,
    pub height: f64,
}

impl SheetSize {
    pub const fn new(width: f64, height: f64) -> Self {
        SheetSize { width, height }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WindowOutline {
    Circle { center: Point, radius: f64 },
    Rectangle(Rect),
}

impl WindowOutline {
    pub fn bounds(&self) -> Rect {
        match *self {
            WindowOutline::Circle { center, radius } => Rect::new(center.x - radius, center.y - radius, 2.0 * radius, 2.0 * radius),
            WindowOutline::Rectangle(rect) => rect,
        }
    }

    pub fn expanded(&self, distance: f64) -> WindowOutline {
        match *self {
            WindowOutline::Circle { center, radius } => WindowOutline::Circle { center, radius: radius + distance },
            WindowOutline::Rectangle(rect) => WindowOutline::Rectangle(rect.inset_by(-distance, -distance)),
        }
    }

    pub fn offset(&self, dx: f64, dy: f64) -> WindowOutline {
        match *self {
            WindowOutline::Circle { center, radius } => WindowOutline::Circle { center: Point::new(center.x + dx, center.y + dy), radius },
            WindowOutline::Rectangle(rect) => WindowOutline::Rectangle(Rect::new(rect.x + dx, rect.y + dy, rect.width, rect.height)),
        }
    }

    pub fn path(&self) -> Path {
        let mut path = Path::new();
        match *self {
            WindowOutline::Circle { .. } => path.add_ellipse(self.bounds()),
            WindowOutline::Rectangle(rect) => path.add_rect(rect),
        };
        path
    }

    pub fn contains(&self, point: Point) -> bool {
        match *self {
            WindowOutline::Circle { center, radius } => point.distance(center) <= radius,
            WindowOutline::Rectangle(rect) => rect.contains(point),
        }
    }

    pub fn distance(&self, point: Point) -> f64 {
        match *self {
            WindowOutline::Circle { center, radius } => (point.distance(center) - radius).abs(),
            WindowOutline::Rectangle(rect) => {
                if rect.contains(point) {
                    return (point.x - rect.min_x()).min(rect.max_x() - point.x).min(point.y - rect.min_y()).min(rect.max_y() - point.y);
                }
                let dx = (rect.min_x() - point.x).max(0.0).max(point.x - rect.max_x());
                let dy = (rect.min_y() - point.y).max(0.0).max(point.y - rect.max_y());
                dx.hypot(dy)
            }
        }
    }

    pub fn overlaps(&self, other: &WindowOutline) -> bool {
        match (*self, *other) {
            (WindowOutline::Circle { center: a, radius: ra }, WindowOutline::Circle { center: b, radius: rb }) => a.distance(b) < ra + rb,
            (WindowOutline::Circle { center, radius }, WindowOutline::Rectangle(rect))
            | (WindowOutline::Rectangle(rect), WindowOutline::Circle { center, radius }) => {
                let nearest = Point::new(center.x.max(rect.min_x()).min(rect.max_x()), center.y.max(rect.min_y()).min(rect.max_y()));
                center.distance(nearest) < radius
            }
            (WindowOutline::Rectangle(a), WindowOutline::Rectangle(b)) => {
                rect_intersection(&a, &b).is_some_and(|common| common.width > 0.0 && common.height > 0.0)
            }
        }
    }

    pub fn overlaps_rect(&self, rect: Rect) -> bool {
        self.overlaps(&WindowOutline::Rectangle(rect))
    }

    pub fn is_inside(&self, rect: Rect) -> bool {
        let found = self.bounds();
        found.min_x() >= rect.min_x() && found.max_x() <= rect.max_x() && found.min_y() >= rect.min_y() && found.max_y() <= rect.max_y()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetGeometry {
    pub paper_size: SheetSize,
}

impl SheetGeometry {
    pub fn new(paper: SheetPaper) -> Self {
        let (width, height) = paper.millimetres();
        SheetGeometry { paper_size: SheetSize::new(width, height) }
    }

    pub fn pdf_from_paper(&self) -> AffineTransform {
        SheetGeometry::flip(self.paper_size.height)
    }

    pub fn pdf_point(&self, point: PaperPoint) -> Point {
        Point::new(point.x, self.paper_size.height - point.y)
    }

    pub fn clearance_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.paper_size.width, self.paper_size.height)
            .inset_by(SheetMeasure::PAPER_EDGE_CLEARANCE, SheetMeasure::PAPER_EDGE_CLEARANCE)
    }

    pub fn flip(height: f64) -> AffineTransform {
        AffineTransform::new(1.0, 0.0, 0.0, -1.0, 0.0, height)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowSizing {
    Fitted,
    Manual,
}

pub struct PivotLayoutRequest<'r, 'a> {
    pub course: &'r CourseID,
    pub range: Option<&'r SplitRange>,
    pub rotation_degrees: f64,
    pub compute: &'r dyn Fn() -> Option<CourseLayout<'a>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetWindowLayout<'a> {
    pub window: SheetWindow,
    pub number: usize,
    pub course: Course,
    pub paper_size: SheetSize,
    pub draws_course: bool,
    pub rotated_layout: Option<CourseLayout<'a>>,
    pub map_center: MapPoint,
    pub size: SheetSize,
    pub fitted_size: Option<SheetSize>,
    pub symbols_fit: bool,
    pub paper_from_map: AffineTransform,
    pub paper_from_rotated_map: AffineTransform,
    pub enclosure_offset: Point,
    pub range: Option<SplitRange>,
    pub mask_course: Course,
    pub split_drawing: Option<SplitRangeDrawing>,
}

impl SheetWindowLayout<'_> {
    pub fn sizing(&self) -> WindowSizing {
        if self.window.manual_frame.is_none() {
            WindowSizing::Fitted
        } else {
            WindowSizing::Manual
        }
    }

    pub fn enclosed_items(&self) -> Vec<&LayoutItem> {
        self.rotated_layout.iter().flat_map(|layout| layout.items.iter()).filter(|item| !item.is_special()).collect()
    }

    pub fn whole_map_area(&self, white: Option<&Path>) -> Option<Path> {
        if !self.draws_course {
            return None;
        }
        let area = self.rotated_layout.as_ref()?.whole_map_area(None)?;
        let map_from_rotated_map = self.paper_from_rotated_map.concatenating(&self.paper_from_map.inverted()?);
        let placed = area.transformed(&map_from_rotated_map);
        let Some(white) = white.filter(|white| !white.is_empty()) else { return Some(placed) };
        let shown = placed.subtracting(white, omstr_path::Fill::WINDING);
        (!shown.is_empty()).then_some(shown)
    }

    pub fn special_items(&self) -> Vec<&LayoutItem> {
        self.rotated_layout.iter().flat_map(|layout| layout.items.iter()).filter(|item| item.is_special()).collect()
    }

    pub fn paper_center(&self) -> Point {
        Point::new(self.window.paper_center.x, self.window.paper_center.y)
    }

    pub fn outline(&self) -> WindowOutline {
        let center = self.paper_center();
        match self.window.shape {
            WindowShape::Circle => WindowOutline::Circle { center, radius: self.size.width / 2.0 },
            WindowShape::Rectangle => WindowOutline::Rectangle(Rect::new(
                center.x - self.size.width / 2.0,
                center.y - self.size.height / 2.0,
                self.size.width,
                self.size.height,
            )),
        }
    }

    pub fn cut_line_outline(&self) -> WindowOutline {
        self.outline().expanded(SheetMeasure::CUT_LINE_GAP)
    }

    pub fn outer_outline(&self, draws_cut_lines: bool) -> WindowOutline {
        if draws_cut_lines {
            self.cut_line_outline()
        } else {
            self.outline()
        }
    }

    pub fn badge_center(&self, draws_cut_lines: bool) -> Point {
        let reach = SheetMeasure::BADGE_GAP + SheetMeasure::BADGE_DIAMETER / 2.0;
        let diagonal = 0.5f64.sqrt();
        match self.outer_outline(draws_cut_lines) {
            WindowOutline::Circle { center, radius } => {
                let distance = radius + reach;
                Point::new(center.x - distance * diagonal, center.y - distance * diagonal)
            }
            WindowOutline::Rectangle(rect) => Point::new(rect.min_x() - reach * diagonal, rect.min_y() - reach * diagonal),
        }
    }

    pub fn badge_outline(&self, draws_cut_lines: bool) -> WindowOutline {
        WindowOutline::Circle { center: self.badge_center(draws_cut_lines), radius: SheetMeasure::BADGE_DIAMETER / 2.0 }
    }

    pub fn occupied_outlines(&self, draws_title: bool, draws_cut_lines: bool) -> Vec<WindowOutline> {
        let outer = self.outer_outline(draws_cut_lines);
        if draws_title {
            vec![outer, self.badge_outline(draws_cut_lines)]
        } else {
            vec![outer]
        }
    }

    pub fn map_bounds_of_window(&self) -> Option<Rect> {
        let inverse = self.paper_from_map.inverted().unwrap_or(self.paper_from_map);
        let outline_in_pdf = self.outline().path().transformed(&SheetGeometry::flip(self.paper_size.height));
        outline_in_pdf.bounding_box().map(|found| rect_applying(&found, &inverse))
    }

    pub fn north_dial_angle_radians(&self) -> f64 {
        self.window.rotation_degrees * PI / 180.0
    }
}

impl LayoutItem {
    pub fn is_special(&self) -> bool {
        matches!(self.owner, LayoutOwner::Special(_))
    }

    pub(crate) fn applying(&self, transform: &AffineTransform) -> LayoutItem {
        let shape = match &self.shape {
            LayoutShape::Fill(path) => LayoutShape::Fill(path.transformed(transform)),
            LayoutShape::Stroke(stroke) => {
                let mut stroke = stroke.clone();
                stroke.path = stroke.path.transformed(transform);
                stroke.clip = stroke.clip.map(|clip| clip.transformed(transform));
                LayoutShape::Stroke(stroke)
            }
        };
        LayoutItem { shape, interior: self.interior.as_ref().map(|interior| interior.transformed(transform)), ..self.clone() }
    }
}

impl<'a> CourseLayout<'a> {
    pub fn applying(&self, transform: &AffineTransform) -> CourseLayout<'a> {
        let mut layout = self.clone();
        layout.items = self.items.iter().map(|item| item.applying(transform)).collect();
        layout.pick_only_items = self.pick_only_items.iter().map(|item| item.applying(transform)).collect();
        for number in &mut layout.numbers {
            number.center = transform.apply(number.center.point()).into();
        }
        layout
    }
}

pub struct SheetRotation;

impl SheetRotation {
    pub fn math_radians(clockwise_degrees: f64) -> f64 {
        -clockwise_degrees * PI / 180.0
    }

    pub fn about(pivot: Point, clockwise_degrees: f64) -> AffineTransform {
        AffineTransform::translation(pivot.x, pivot.y)
            .rotated_by(SheetRotation::math_radians(clockwise_degrees))
            .translated_by(-pivot.x, -pivot.y)
    }
}

struct Turning {
    about: AffineTransform,
    vector: AffineTransform,
    degrees: f64,
}

impl Turning {
    fn point(&self, p: MapPoint) -> MapPoint {
        self.about.apply(p.point()).into()
    }

    fn offset(&self, p: MapPoint) -> MapPoint {
        self.vector.apply(p.point()).into()
    }

    fn element(&self, element: &CourseElement) -> CourseElement {
        match element {
            CourseElement::Control(control) => CourseElement::Control(self.course_control(control)),
            CourseElement::Fork(_) => element.clone(),
            CourseElement::Loop(found) => {
                let mut turned = found.clone();
                turned.center = self.course_control(&found.center);
                turned.branches = found.branches.iter().map(|branch| self.branch(branch)).collect();
                CourseElement::Loop(turned)
            }
        }
    }

    fn course_control(&self, control: &CourseControl) -> CourseControl {
        let mut turned = control.clone();
        turned.number_offset = control.number_offset.map(|offset| self.offset(offset));
        turned.circle_gaps =
            control.circle_gaps.iter().map(|gap| AngleGap { start_degrees: gap.start_degrees - self.degrees, sweep_degrees: gap.sweep_degrees }).collect();
        turned
    }

    fn branch(&self, branch: &Branch) -> Branch {
        let mut turned = branch.clone();
        turned.elements = branch.elements.iter().map(|element| self.element(element)).collect();
        turned
    }

    fn fork(&self, fork: &Fork) -> Fork {
        let mut turned = fork.clone();
        turned.branches = fork.branches.iter().map(|branch| self.branch(branch)).collect();
        turned
    }

    fn leg_segment(&self, segment: &LegSegment) -> LegSegment {
        LegSegment {
            control1: segment.control1.map(|p| self.point(p)),
            control2: segment.control2.map(|p| self.point(p)),
            bend: segment.bend.map(|p| self.point(p)),
        }
    }

    fn mask_shape(&self, shape: &MaskShape) -> MaskShape {
        match shape {
            MaskShape::Polygon(points) => MaskShape::Polygon(points.iter().map(|p| self.point(*p)).collect()),
            MaskShape::Circle { center, radius } => MaskShape::Circle { center: self.point(*center), radius: *radius },
            MaskShape::Rectangle(rect) => MaskShape::Polygon(
                [
                    MapPoint::new(rect.min_x, rect.min_y),
                    MapPoint::new(rect.max_x, rect.min_y),
                    MapPoint::new(rect.max_x, rect.max_y),
                    MapPoint::new(rect.min_x, rect.max_y),
                ]
                .into_iter()
                .map(|p| self.point(p))
                .collect(),
            ),
        }
    }
}

struct Enclosure {
    center: Point,
    box_: Rect,
    radius: f64,
    shape: WindowShape,
}

impl Enclosure {
    const TOLERANCE: f64 = 1e-6;

    fn new(items: &[&LayoutItem], shape: WindowShape) -> Option<Enclosure> {
        let boxes: Vec<Rect> = items.iter().filter_map(|item| item.bounding_box()).collect();
        let box_ = boxes.iter().copied().reduce(|united, next| united.union(&next))?;
        let (center, radius) = match shape {
            WindowShape::Rectangle => (rect_center(&box_), 0.0),
            WindowShape::Circle => {
                let corners: Vec<Point> = boxes
                    .iter()
                    .flat_map(|found| {
                        [
                            Point::new(found.min_x(), found.min_y()),
                            Point::new(found.max_x(), found.min_y()),
                            Point::new(found.min_x(), found.max_y()),
                            Point::new(found.max_x(), found.max_y()),
                        ]
                    })
                    .collect();
                smallest_enclosing_circle(&corners)
            }
        };
        Some(Enclosure { center, box_, radius, shape })
    }

    fn paper_size(&self, scale: f64) -> SheetSize {
        match self.shape {
            WindowShape::Rectangle => {
                SheetSize::new(self.box_.width * scale + 2.0 * SheetMeasure::MARGIN, self.box_.height * scale + 2.0 * SheetMeasure::MARGIN)
            }
            WindowShape::Circle => {
                let diameter = 2.0 * (self.radius * scale + SheetMeasure::MARGIN);
                SheetSize::new(diameter, diameter)
            }
        }
    }

    fn fits(fitted: SheetSize, offset: Point, size: SheetSize, shape: WindowShape) -> bool {
        match shape {
            WindowShape::Rectangle => {
                offset.x.abs() * 2.0 + fitted.width <= size.width + Enclosure::TOLERANCE
                    && offset.y.abs() * 2.0 + fitted.height <= size.height + Enclosure::TOLERANCE
            }
            WindowShape::Circle => offset.x.hypot(offset.y) * 2.0 + fitted.width <= size.width + Enclosure::TOLERANCE,
        }
    }
}

pub fn smallest_enclosing_circle(points: &[Point]) -> (Point, f64) {
    let mut circle = (points.first().copied().unwrap_or(Point::new(0.0, 0.0)), 0.0);
    let contains = |circle: &(Point, f64), p: Point| p.distance(circle.0) <= circle.1 * (1.0 + 1e-12) + 1e-9;
    for (i, &p) in points.iter().enumerate() {
        if contains(&circle, p) {
            continue;
        }
        circle = (p, 0.0);
        for (j, &q) in points[..i].iter().enumerate() {
            if contains(&circle, q) {
                continue;
            }
            circle = (Point::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0), p.distance(q) / 2.0);
            for &r in &points[..j] {
                if contains(&circle, r) {
                    continue;
                }
                circle = circumcircle(p, q, r).unwrap_or(circle);
            }
        }
    }
    circle
}

fn circumcircle(a: Point, b: Point, c: Point) -> Option<(Point, f64)> {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if !(d.abs() > 1e-12) {
        return None;
    }
    let (a2, b2, c2) = (a.x * a.x + a.y * a.y, b.x * b.x + b.y * b.y, c.x * c.x + c.y * c.y);
    let center = Point::new(
        (a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d,
        (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d,
    );
    Some((center, a.distance(center)))
}

fn enclosing_center(points: &[Point]) -> Option<Point> {
    let first = points.first()?;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (first.x, first.x, first.y, first.y);
    for p in points {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    Some(rect_center(&Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)))
}

impl Event {
    pub fn rotated_copy(&self, pivot: MapPoint, clockwise_degrees: f64) -> Event {
        let turning = Turning {
            about: SheetRotation::about(pivot.point(), clockwise_degrees),
            vector: AffineTransform::rotation(SheetRotation::math_radians(clockwise_degrees)),
            degrees: clockwise_degrees,
        };
        let mut copy = self.clone();
        for control in &mut copy.controls {
            control.position = turning.point(control.position);
        }
        for special in &mut copy.special_symbols {
            special.points = special.points.iter().map(|p| turning.point(*p)).collect();
            special.angle_degrees -= clockwise_degrees;
        }
        for course in &mut copy.courses {
            course.elements = course.elements.iter().map(|element| turning.element(element)).collect();
            for leg in &mut course.legs {
                leg.shape = leg.shape.iter().map(|segment| turning.leg_segment(segment)).collect();
            }
            if let Some(mask) = &mut course.mask {
                for edit in &mut mask.edits {
                    edit.shape = turning.mask_shape(&edit.shape);
                }
            }
        }
        copy.forks = self.forks.iter().map(|fork| turning.fork(fork)).collect();
        copy
    }

    pub fn window_layout<'a>(
        &self,
        window: &SheetWindow,
        number: usize,
        paper: SheetPaper,
        catalog: &'a CourseSymbolCatalog,
    ) -> Option<SheetWindowLayout<'a>> {
        self.window_layout_reusing(window, number, paper, catalog, &|request| (request.compute)())
    }

    pub fn window_layout_reusing<'a>(
        &self,
        window: &SheetWindow,
        number: usize,
        paper: SheetPaper,
        catalog: &'a CourseSymbolCatalog,
        pivot_layouts: &dyn Fn(PivotLayoutRequest<'_, 'a>) -> Option<CourseLayout<'a>>,
    ) -> Option<SheetWindowLayout<'a>> {
        let course = self.course(&window.course)?;
        let (paper_width, paper_height) = paper.millimetres();
        let range = if course.has_forking_elements() { None } else { course.split_range(window.range.as_ref()) };
        let shown = range.as_ref().map_or_else(|| self.shown_course(course), |range| course.split_range_copy(range));
        let scale = self.map_scale as f64 / course.print_scale as f64;
        let positions: Vec<Point> =
            shown.course_controls().iter().filter_map(|control| self.control(&control.control_id)).map(|control| control.position.point()).collect();
        let pivot = enclosing_center(&positions);
        let theta = window.rotation_degrees;
        let rotation = AffineTransform::rotation(SheetRotation::math_radians(theta));

        let mut pivot_layout: Option<CourseLayout<'a>> = None;
        let mut enclosure: Option<Enclosure> = None;
        if let Some(pivot) = pivot {
            let compute = || {
                let turned = self.rotated_copy(pivot.into(), theta);
                turned.course(&course.id).and_then(|turned_course| match &range {
                    Some(range) => turned.split_range_layout_with(range, turned_course, catalog).ok(),
                    None => turned.layout_with(turned_course, catalog).ok(),
                })
            };
            pivot_layout = pivot_layouts(PivotLayoutRequest { course: &course.id, range: range.as_ref(), rotation_degrees: theta, compute: &compute });
            if let Some(layout) = &pivot_layout {
                let enclosed: Vec<&LayoutItem> = layout.items.iter().filter(|item| !item.is_special()).collect();
                enclosure = Enclosure::new(&enclosed, window.shape);
            }
        }

        let map_center: Point;
        let size: SheetSize;
        let mut fitted_size: Option<SheetSize> = None;
        match (&enclosure, pivot, window.manual_frame) {
            (Some(enclosure), Some(pivot), manual) => {
                let fitted = enclosure.paper_size(scale);
                fitted_size = Some(fitted);
                if let Some(manual) = manual {
                    map_center = manual.map_center.point();
                    size = SheetSize::new(manual.width, manual.height);
                } else {
                    map_center = SheetRotation::about(pivot, -theta).apply(enclosure.center);
                    size = fitted;
                }
            }
            (_, _, Some(manual)) => {
                map_center = manual.map_center.point();
                size = SheetSize::new(manual.width, manual.height);
            }
            (_, _, None) => {
                map_center = pivot
                    .or_else(|| self.print_page(course).and_then(|page| page.printed_area).map(|area| rect_center(&area)))
                    .unwrap_or(Point::new(0.0, 0.0));
                size = SheetSize::new(SheetMeasure::EMPTY_COURSE_DIAMETER, SheetMeasure::EMPTY_COURSE_DIAMETER);
            }
        }

        let mut rotated_layout = None;
        let mut enclosure_offset = Point::new(0.0, 0.0);
        if let (Some(layout), Some(pivot)) = (&pivot_layout, pivot) {
            let difference = Point::new(map_center.x - pivot.x, map_center.y - pivot.y);
            let turned = rotation.apply(difference);
            let shift = AffineTransform::translation(difference.x - turned.x, difference.y - turned.y);
            rotated_layout = Some(layout.applying(&shift));
            if let Some(enclosure) = &enclosure {
                let center_at_m = shift.apply(enclosure.center);
                enclosure_offset = Point::new((center_at_m.x - map_center.x) * scale, -(center_at_m.y - map_center.y) * scale);
            }
        }

        let paper_center_pdf = Point::new(window.paper_center.x, paper_height - window.paper_center.y);
        let paper_from_rotated_map = AffineTransform::translation(paper_center_pdf.x, paper_center_pdf.y)
            .scaled_by(scale, scale)
            .translated_by(-map_center.x, -map_center.y);
        let paper_from_map = AffineTransform::translation(paper_center_pdf.x, paper_center_pdf.y)
            .rotated_by(SheetRotation::math_radians(theta))
            .scaled_by(scale, scale)
            .translated_by(-map_center.x, -map_center.y);

        let symbols_fit = fitted_size.is_none_or(|fitted| Enclosure::fits(fitted, enclosure_offset, size, window.shape));
        Some(SheetWindowLayout {
            window: window.clone(),
            number,
            course: course.clone(),
            paper_size: SheetSize::new(paper_width, paper_height),
            draws_course: !course.has_forking_elements(),
            rotated_layout,
            map_center: map_center.into(),
            size,
            fitted_size,
            symbols_fit,
            paper_from_map,
            paper_from_rotated_map,
            enclosure_offset,
            mask_course: range.as_ref().map_or_else(|| course.clone(), |range| course.split_range_copy(range)),
            split_drawing: range.as_ref().map(|range| self.split_range_drawing(course, range)),
            range,
        })
    }

    pub fn window_layouts<'a>(&self, sheet: &PrintSheet, catalog: &'a CourseSymbolCatalog) -> Vec<SheetWindowLayout<'a>> {
        self.window_layouts_reusing(sheet, catalog, &|request| (request.compute)())
    }

    pub fn window_layouts_reusing<'a>(
        &self,
        sheet: &PrintSheet,
        catalog: &'a CourseSymbolCatalog,
        pivot_layouts: &dyn Fn(PivotLayoutRequest<'_, 'a>) -> Option<CourseLayout<'a>>,
    ) -> Vec<SheetWindowLayout<'a>> {
        sheet
            .windows
            .iter()
            .enumerate()
            .filter_map(|(offset, window)| self.window_layout_reusing(window, offset + 1, sheet.paper, catalog, pivot_layouts))
            .collect()
    }
}
