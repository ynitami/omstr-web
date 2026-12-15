use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::ops::RangeInclusive;

use omstr_path::{circle_arcs, CubicBezier, Fill, Path, PathElement, Point, Rect, SegmentedPath};

use crate::course_mask::{CourseMask, MaskSectionID, MaskStyle};
use crate::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, Event, SpecialSymbol, SpecialSymbolID};
use crate::layout_reuse::{LayoutReuse, LegInputs, NumberInputs};
use crate::leg_geometry::distance_to_bend;
use crate::number_glyphs::{number_path, number_size};
use crate::number_placement::{best_center, best_center_using, circle_cut_gap, distance_to_box, ObstacleHulls, Obstacle, CIRCLE_DISTANCE_AT_BASE_SCALE};
use crate::primitives::MapPoint;
use crate::split_ranges::SplitRangeDrawing;
use crate::symbology::{CourseSymbolCatalog, CourseSymbolID, PurpleLayer, SymbolSizing};

impl Event {
    pub fn number_text(&self, course: &Course) -> HashMap<CourseControlID, String> {
        let mut ordinals: HashMap<&ControlID, Vec<usize>> = HashMap::new();
        let mut order: Vec<(&CourseControlID, &ControlID)> = Vec::new();
        let mut counter = 0;
        for course_control in course.course_controls() {
            if self.control(&course_control.control_id).map(|control| control.kind) != Some(ControlKind::Control) {
                continue;
            }
            counter += 1;
            ordinals.entry(&course_control.control_id).or_default().push(counter);
            order.push((&course_control.id, &course_control.control_id));
        }
        let mut result = HashMap::new();
        let mut seen: HashSet<&ControlID> = HashSet::new();
        for (course_control_id, control_id) in order {
            if !seen.insert(control_id) {
                continue;
            }
            let numbers = ordinals.get(control_id).map(|found| found.iter().map(usize::to_string).collect::<Vec<_>>().join("/"));
            result.insert(course_control_id.clone(), numbers.unwrap_or_default());
        }
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LayoutOwner {
    Control(CourseControlID),
    Number(CourseControlID),
    Leg { from: CourseControlID, to: CourseControlID },
    Special(SpecialSymbolID),
    CorridorEdge(MaskSectionID),
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayoutStroke {
    pub path: Path,
    pub width: f64,
    pub dash: Vec<f64>,
    pub clip: Option<Path>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutShape {
    Stroke(LayoutStroke),
    Fill(Path),
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayoutItem {
    pub symbol: CourseSymbolID,
    pub layer: PurpleLayer,
    pub shape: LayoutShape,
    pub owner: LayoutOwner,
    pub interior: Option<Path>,
}

impl CourseLayout<'_> {
    pub fn circle_interiors(&self) -> Option<Path> {
        let interiors: Vec<&Path> = self.items.iter().filter_map(|item| item.interior.as_ref()).collect();
        let (first, rest) = interiors.split_first()?;
        Some(rest.iter().fold(first.normalized(Fill::WINDING), |area, next| area.union(next, Fill::WINDING)))
    }

    pub fn whole_map_area(&self, white: Option<&Path>) -> Option<Path> {
        if !self.course.draws_whole_map_in_circles {
            return None;
        }
        let interiors = self.circle_interiors()?;
        let Some(white) = white.filter(|white| !white.is_empty()) else { return Some(interiors) };
        let area = interiors.subtracting(white, Fill::WINDING);
        (!area.is_empty()).then_some(area)
    }
}

impl LayoutItem {
    pub fn bounding_box(&self) -> Option<Rect> {
        match &self.shape {
            LayoutShape::Stroke(stroke) => stroke.path.bounding_box().map(|box_| box_.inset_by(-stroke.width, -stroke.width)),
            LayoutShape::Fill(path) => path.bounding_box(),
        }
    }

    pub fn hit_distance(&self, point: Point) -> f64 {
        match &self.shape {
            LayoutShape::Stroke(stroke) => {
                if closes_itself(&stroke.path) && stroke.path.contains(point, Fill::WINDING) {
                    return 0.0;
                }
                (distance_to_line(&stroke.path, point) - stroke.width / 2.0).max(0.0)
            }
            LayoutShape::Fill(path) => {
                let box_ = path.bounding_box();
                if path.contains(point, Fill::WINDING) || box_.is_some_and(|box_| box_.contains(point)) {
                    return 0.0;
                }
                box_.map_or(f64::INFINITY, |box_| distance_to_box(&box_, point))
            }
        }
    }

    pub fn priority(&self) -> i32 {
        match self.owner {
            LayoutOwner::Number(_) => 3,
            LayoutOwner::Control(_) => 2,
            LayoutOwner::Special(_) => 1,
            LayoutOwner::Leg { .. } => 0,
            LayoutOwner::CorridorEdge(_) => -1,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NumberLabel {
    pub course_control: CourseControlID,
    pub text: String,
    pub center: MapPoint,
    pub digit_height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CourseLayout<'a> {
    pub course: Course,
    pub sizing: SymbolSizing<'a>,
    pub items: Vec<LayoutItem>,
    pub numbers: Vec<NumberLabel>,
    pub pick_only_items: Vec<LayoutItem>,
}

impl CourseLayout<'_> {
    pub fn pickable_items(&self) -> impl Iterator<Item = &LayoutItem> {
        self.items.iter().chain(&self.pick_only_items)
    }

    pub fn items_in(&self, layer: PurpleLayer) -> Vec<&LayoutItem> {
        self.items.iter().filter(|item| item.layer == layer).collect()
    }

    pub fn hit(&self, point: Point, tolerance: f64, accepts: impl Fn(&LayoutOwner) -> bool) -> Option<&LayoutItem> {
        let mut best: Option<(&LayoutItem, f64)> = None;
        for item in self.pickable_items().filter(|item| accepts(&item.owner)) {
            if item.bounding_box().is_none_or(|box_| distance_to_box(&box_, point) > tolerance) {
                continue;
            }
            let distance = item.hit_distance(point);
            if !(distance <= tolerance) {
                continue;
            }
            let better = match best {
                None => true,
                Some((found, least)) => {
                    if distance != least {
                        distance < least
                    } else {
                        item.priority() > found.priority()
                    }
                }
            };
            if better {
                best = Some((item, distance));
            }
        }
        best.map(|(item, _)| item)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseLayoutError {
    UnsupportedPrintScale(i64),
}

impl Event {
    pub fn symbol_sizing<'a>(&self, course: &Course, catalog: &'a CourseSymbolCatalog) -> Result<SymbolSizing<'a>, CourseLayoutError> {
        catalog
            .sizing(self.map_scale, course.print_scale, course.symbol_size_percent)
            .map_err(|_| CourseLayoutError::UnsupportedPrintScale(course.print_scale))
    }

    pub fn layout(&self, course: &Course) -> Result<CourseLayout<'static>, CourseLayoutError> {
        self.layout_with(course, CourseSymbolCatalog::isom2017_2())
    }

    pub fn layout_with<'a>(&self, course: &Course, catalog: &'a CourseSymbolCatalog) -> Result<CourseLayout<'a>, CourseLayoutError> {
        let sizing = self.symbol_sizing(course, catalog)?;
        Ok(CourseLayoutBuilder { event: self, course: self.shown_course(course), sizing, drawing: None, reuse: None }.build())
    }

    pub fn layout_reusing(&self, course: &Course, reuse: &LayoutReuse) -> Result<CourseLayout<'static>, CourseLayoutError> {
        let sizing = self.symbol_sizing(course, CourseSymbolCatalog::isom2017_2())?;
        Ok(CourseLayoutBuilder { event: self, course: self.shown_course(course), sizing, drawing: None, reuse: Some(reuse) }.build())
    }

    pub fn layout_with_drawing(&self, course: &Course, drawing: &SplitRangeDrawing) -> Result<CourseLayout<'static>, CourseLayoutError> {
        self.build_layout(course, Some(drawing), CourseSymbolCatalog::isom2017_2())
    }

    pub(crate) fn build_layout<'a>(
        &self,
        course: &Course,
        drawing: Option<&SplitRangeDrawing>,
        catalog: &'a CourseSymbolCatalog,
    ) -> Result<CourseLayout<'a>, CourseLayoutError> {
        let sizing = self.symbol_sizing(course, catalog)?;
        Ok(CourseLayoutBuilder { event: self, course: course.clone(), sizing, drawing, reuse: None }.build())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SymbolRadii {
    pub leg: f64,
    pub apparent: f64,
}

impl SymbolSizing<'_> {
    pub fn size(&self, id: CourseSymbolID, name: &str) -> f64 {
        self.canonical_size(id, name).unwrap_or(0.0)
    }

    pub fn outer_radius(&self, kind: ControlKind) -> f64 {
        self.radius_for(kind).apparent
    }

    pub fn radius_for(&self, kind: ControlKind) -> SymbolRadii {
        let both = |r: f64| SymbolRadii { leg: r, apparent: r };
        match kind {
            ControlKind::Start => both(self.size(CourseSymbolID::Start, "triangleSide") / 3f64.sqrt()),
            ControlKind::Control => both(self.size(CourseSymbolID::Control, "circleDiameter") / 2.0),
            ControlKind::Finish => both(self.size(CourseSymbolID::Finish, "outerDiameter") / 2.0),
            ControlKind::MapExchange => both(self.size(CourseSymbolID::MapExchange, "circleDiameter") / 2.0),
            ControlKind::MapIssue => SymbolRadii { leg: 0.0, apparent: self.size(CourseSymbolID::MapIssuePoint, "barLength") / 2.0 },
        }
    }

    pub fn layer_of(&self, id: CourseSymbolID) -> PurpleLayer {
        self.layer(id).unwrap_or(PurpleLayer::Upper)
    }
}

struct PlacedPoint<'e> {
    course_control: &'e CourseControl,
    control: &'e Control,
    drawn_kind: ControlKind,
    heading: Option<ControlID>,
    leg_radius: f64,
    apparent_radius: f64,
}

pub(crate) struct CourseLayoutBuilder<'e, 'a> {
    pub(crate) event: &'e Event,
    pub(crate) course: Course,
    pub(crate) sizing: SymbolSizing<'a>,
    pub(crate) drawing: Option<&'e SplitRangeDrawing>,
    pub(crate) reuse: Option<&'e LayoutReuse>,
}

impl<'e, 'a> CourseLayoutBuilder<'e, 'a> {
    fn size(&self, id: CourseSymbolID, name: &str) -> f64 {
        self.sizing.size(id, name)
    }

    fn line(&self) -> f64 {
        self.size(CourseSymbolID::CourseLine, "lineWidth")
    }

    pub(crate) fn build(&self) -> CourseLayout<'a> {
        let course_controls = self.course.course_controls();
        let points: Vec<PlacedPoint> = course_controls
            .iter()
            .filter_map(|cc| {
                let control = self.event.control(&cc.control_id)?;
                let kind = self.drawing.map_or(control.kind, |drawing| drawing.drawn_kind(&cc.id, control.kind));
                let radii = self.sizing.radius_for(kind);
                Some(PlacedPoint {
                    course_control: cc,
                    control,
                    drawn_kind: kind,
                    heading: self.drawing.and_then(|drawing| drawing.points.get(&cc.id)).and_then(|point| point.heading.clone()),
                    leg_radius: radii.leg,
                    apparent_radius: radii.apparent,
                })
            })
            .collect();
        let (edges, hidden_legs) = self.corridor_drawing();
        let mut items = edges;
        let mut pick_only_items = Vec::new();
        let mut obstacles = ObstacleHulls::new();

        for (index, point) in points.iter().enumerate() {
            let next = points[index + 1..].iter().find(|other| other.control.id != point.control.id);
            items.extend(self.point_items(point, next, &points));
            obstacles.push(Obstacle::Disc { center: point.control.position.point(), radius: point.apparent_radius });
        }

        for (a, b) in points.iter().zip(points.iter().skip(1)).filter(|(a, b)| a.control.id != b.control.id) {
            let leg_items = self.leg_items(a, b, &points);
            for item in &leg_items {
                if let LayoutShape::Stroke(stroke) = &item.shape {
                    if let Some(path) = SegmentedPath::from_path(&stroke.path) {
                        obstacles.push(Obstacle::Path(path));
                    }
                }
            }
            let owner = LayoutOwner::Leg { from: a.course_control.id.clone(), to: b.course_control.id.clone() };
            if hidden_legs.contains(&owner) {
                pick_only_items.extend(leg_items);
            } else {
                items.extend(leg_items);
            }
        }

        for special in self.event.special_symbols_shown_on(&self.course.id) {
            items.extend(self.special_items(special));
        }

        let mut numbers = Vec::new();
        let texts = match self.drawing {
            Some(drawing) => drawing.number_texts.clone(),
            None => self.event.number_text(&self.course),
        };
        let digit_height = self.size(CourseSymbolID::ControlNumber, "digitHeight");
        for point in &points {
            let Some(text) = texts.get(&point.course_control.id) else { continue };
            let text_size = number_size(text, digit_height);
            let position = point.control.position.point();
            let fixed = self.drawing.and_then(|drawing| drawing.number_centers.get(&point.course_control.id)).copied();
            let center = if let Some(fixed) = fixed {
                fixed
            } else if let Some(offset) = point.course_control.number_offset {
                Point::new(position.x + offset.x, position.y + offset.y)
            } else {
                let distance =
                    point.apparent_radius + CIRCLE_DISTANCE_AT_BASE_SCALE * (self.sizing.print_factor / self.sizing.map_to_print);
                match self.reuse {
                    Some(reuse) => reuse.number_center(
                        NumberInputs {
                            control: position,
                            distance_from_center: distance,
                            text_size,
                            obstacles: obstacles.in_reach(position, distance),
                        },
                        |inputs| {
                            best_center_using(inputs.control, inputs.distance_from_center, inputs.text_size, &inputs.obstacles, &|path| {
                                reuse.finder_of(path)
                            })
                        },
                    ),
                    None => best_center(position, distance, text_size, obstacles.all()),
                }
            };
            let box_ = Rect::new(center.x - text_size.width / 2.0, center.y - text_size.height / 2.0, text_size.width, text_size.height);
            obstacles.push(Obstacle::Box(box_));
            numbers.push(NumberLabel {
                course_control: point.course_control.id.clone(),
                text: text.clone(),
                center: MapPoint::new(center.x, center.y),
                digit_height,
            });
            items.push(LayoutItem {
                symbol: CourseSymbolID::ControlNumber,
                layer: self.sizing.layer_of(CourseSymbolID::ControlNumber),
                shape: LayoutShape::Fill(number_path(text, digit_height, center)),
                owner: LayoutOwner::Number(point.course_control.id.clone()),
                interior: None,
            });
        }
        CourseLayout { course: self.course.clone(), sizing: self.sizing, items, numbers, pick_only_items }
    }

    fn corridor_drawing(&self) -> (Vec<LayoutItem>, Vec<LayoutOwner>) {
        if !self.course.mask.as_ref().is_some_and(CourseMask::whitens) {
            return (Vec::new(), Vec::new());
        }
        let Some(mask) = self.event.mask_layout(&self.course, self.drawing) else { return (Vec::new(), Vec::new()) };
        let course_controls = self.course.course_controls();
        let hidden_legs = mask
            .sections
            .iter()
            .filter(|section| section.section.style == MaskStyle::Corridor)
            .filter_map(|section| self.course.element_range(&section.section))
            .flat_map(|range| {
                (*range.start()..*range.end())
                    .filter_map(|index| {
                        let from = course_controls.get(index)?;
                        let to = course_controls.get(index + 1)?;
                        Some(LayoutOwner::Leg { from: from.id.clone(), to: to.id.clone() })
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let edges = mask
            .corridor_edges()
            .into_iter()
            .map(|(section, edge)| self.stroke(edge, CourseSymbolID::CourseLine, self.line(), LayoutOwner::CorridorEdge(section), Vec::new(), None))
            .collect();
        (edges, hidden_legs)
    }

    fn direction(&self, point: &PlacedPoint, next: Option<&PlacedPoint>) -> f64 {
        let target = point.heading.as_ref().and_then(|heading| self.event.control(heading)).or(next.map(|next| next.control));
        let Some(target) = target else { return PI / 2.0 };
        if let Some(path) = self.event.leg_path(&point.control.id, &target.id, &self.course.id) {
            return path.tangent_angle_at_distance(0.01);
        }
        let (a, b) = (point.control.position, target.position);
        (b.y - a.y).atan2(b.x - a.x)
    }

    fn stroke(&self, path: Path, symbol: CourseSymbolID, width: f64, owner: LayoutOwner, dash: Vec<f64>, clip: Option<Path>) -> LayoutItem {
        LayoutItem {
            symbol,
            layer: self.sizing.layer_of(symbol),
            shape: LayoutShape::Stroke(LayoutStroke { path, width, dash, clip }),
            owner,
            interior: None,
        }
    }

    fn plain_stroke(&self, path: Path, symbol: CourseSymbolID, width: f64, owner: LayoutOwner) -> LayoutItem {
        self.stroke(path, symbol, width, owner, Vec::new(), None)
    }

    fn point_items(&self, point: &PlacedPoint, next: Option<&PlacedPoint>, others: &[PlacedPoint]) -> Vec<LayoutItem> {
        let center = point.control.position.point();
        let owner = LayoutOwner::Control(point.course_control.id.clone());
        match point.drawn_kind {
            ControlKind::Start => {
                let (angle, width) = (self.direction(point, next), self.size(CourseSymbolID::Start, "lineWidth"));
                let path = triangle(center, point.apparent_radius, angle);
                let item = self.plain_stroke(path, CourseSymbolID::Start, width, owner);
                vec![LayoutItem { interior: Some(triangle(center, point.apparent_radius - width, angle)), ..item }]
            }
            ControlKind::Control => {
                let mut gaps: Vec<RangeInclusive<f64>> = point
                    .course_control
                    .circle_gaps
                    .iter()
                    .map(|gap| {
                        let start = gap.start_degrees * PI / 180.0;
                        start..=(start + gap.sweep_degrees * PI / 180.0)
                    })
                    .collect();
                for other in others.iter().filter(|other| other.control.id != point.control.id && other.apparent_radius > 0.0) {
                    if let Some(gap) =
                        circle_cut_gap(center, point.apparent_radius, other.control.position.point(), other.apparent_radius)
                    {
                        gaps.push(gap);
                    }
                }
                let arcs = circle_arcs::visible_arcs(&gaps);
                let path = circle_arcs::path(center, point.apparent_radius, &arcs);
                let width = self.size(CourseSymbolID::Control, "lineWidth");
                let item = self.plain_stroke(path, CourseSymbolID::Control, width, owner);
                vec![LayoutItem { interior: Some(disc(center, point.apparent_radius - width / 2.0)), ..item }]
            }
            ControlKind::Finish => {
                let mut path = Path::new();
                for r in [self.size(CourseSymbolID::Finish, "innerDiameter") / 2.0, self.size(CourseSymbolID::Finish, "outerDiameter") / 2.0] {
                    path.add_ellipse(Rect::new(center.x - r, center.y - r, 2.0 * r, 2.0 * r));
                }
                let width = self.size(CourseSymbolID::Finish, "lineWidth");
                let item = self.plain_stroke(path, CourseSymbolID::Finish, width, owner);
                let interior = disc(center, self.size(CourseSymbolID::Finish, "outerDiameter") / 2.0 - width / 2.0);
                vec![LayoutItem { interior: Some(interior), ..item }]
            }
            ControlKind::MapExchange => {
                let r = point.apparent_radius;
                let mut path = Path::new();
                path.add_ellipse(Rect::new(center.x - r, center.y - r, 2.0 * r, 2.0 * r));
                path.add_path(&triangle(center, r, self.direction(point, next)));
                let width = self.size(CourseSymbolID::MapExchange, "lineWidth");
                let item = self.plain_stroke(path, CourseSymbolID::MapExchange, width, owner);
                vec![LayoutItem { interior: Some(disc(center, r - width / 2.0)), ..item }]
            }
            ControlKind::MapIssue => {
                let angle = self.direction(point, next) + PI / 2.0;
                let half = self.size(CourseSymbolID::MapIssuePoint, "barLength") / 2.0;
                let mut path = Path::new();
                path.move_to(Point::new(center.x - angle.cos() * half, center.y - angle.sin() * half));
                path.line_to(Point::new(center.x + angle.cos() * half, center.y + angle.sin() * half));
                vec![self.plain_stroke(path, CourseSymbolID::MapIssuePoint, self.size(CourseSymbolID::MapIssuePoint, "barWidth"), owner)]
            }
        }
    }

    fn leg_items(&self, a: &PlacedPoint, b: &PlacedPoint, others: &[PlacedPoint]) -> Vec<LayoutItem> {
        let Some(full) = self.event.leg_path(&a.control.id, &b.control.id, &self.course.id) else { return Vec::new() };
        let line = self.line();
        let inputs = LegInputs {
            full,
            leg: self.event.leg(&a.control.id, &b.control.id, &self.course.id).cloned(),
            from: (a.control.position.point(), a.leg_radius),
            to: (b.control.position.point(), b.leg_radius),
            clearances: others
                .iter()
                .filter(|other| other.control.id != a.control.id && other.control.id != b.control.id && other.apparent_radius > 0.0)
                .map(|other| (other.control.position.point(), other.apparent_radius + line))
                .collect(),
            owner: LayoutOwner::Leg { from: a.course_control.id.clone(), to: b.course_control.id.clone() },
            print_factor: self.sizing.print_factor,
            map_to_print: self.sizing.map_to_print,
        };
        match self.reuse {
            Some(reuse) => reuse.leg_items(inputs, |inputs| self.leg_items_from(inputs)),
            None => self.leg_items_from(&inputs),
        }
    }

    fn leg_items_from(&self, inputs: &LegInputs) -> Vec<LayoutItem> {
        let full = &inputs.full;
        let leg = inputs.leg.as_ref();
        let total = full.length();
        let (from, from_radius) = inputs.from;
        let (to, to_radius) = inputs.to;
        let start_cut = if from_radius > 0.0 { full.distance_leaving_circle(from, from_radius) } else { 0.0 };
        let end_cut = if to_radius > 0.0 { full.distance_entering_circle(to, to_radius) } else { total };
        if !(end_cut > start_cut) {
            return Vec::new();
        }
        let mut gaps: Vec<RangeInclusive<f64>> = vec![0.0..=start_cut, end_cut..=total];
        for gap in leg.map_or(&[][..], |leg| &leg.gaps[..]) {
            gaps.push(gap.start..=(gap.start + gap.length));
        }
        let line = self.line();
        for &(center, clearance) in &inputs.clearances {
            for range in full.inside_ranges_of_circle(center, clearance) {
                if *range.start() > start_cut && *range.end() < end_cut {
                    gaps.push(range);
                }
            }
        }
        let owner = inputs.owner.clone();
        let line_items = |extra: Vec<RangeInclusive<f64>>, symbol: CourseSymbolID| -> Vec<LayoutItem> {
            let ranges: Vec<RangeInclusive<f64>> =
                gaps.iter().cloned().chain(extra).filter(|range| range.end() > range.start()).collect();
            let pieces = full.removing(&ranges);
            if symbol == CourseSymbolID::MarkedRoute {
                let dash = vec![self.size(CourseSymbolID::MarkedRoute, "dashLength"), self.size(CourseSymbolID::MarkedRoute, "gapLength")];
                let width = self.size(CourseSymbolID::MarkedRoute, "lineWidth");
                return pieces
                    .iter()
                    .map(|piece| self.stroke(piece.to_path(), CourseSymbolID::MarkedRoute, width, owner.clone(), dash.clone(), None))
                    .collect();
            }
            pieces.iter().map(|piece| self.plain_stroke(piece.to_path(), CourseSymbolID::CourseLine, line, owner.clone())).collect()
        };
        let Some(span) = leg.and_then(|leg| leg.marked_route) else { return line_items(Vec::new(), CourseSymbolID::CourseLine) };
        let marked_from = span.from_bend.map_or(0.0, |bend| distance_to_bend(full, bend));
        let marked_to = span.to_bend.map_or(total, |bend| distance_to_bend(full, bend));
        let mut result = line_items(vec![marked_from..=marked_to], CourseSymbolID::CourseLine);
        result.extend(line_items(vec![0.0..=marked_from, marked_to..=total], CourseSymbolID::MarkedRoute));
        result
    }

    fn special_items(&self, special: &SpecialSymbol) -> Vec<LayoutItem> {
        let owner = LayoutOwner::Special(special.id.clone());
        let points: Vec<Point> = special.points.iter().map(MapPoint::point).collect();
        let Some(first) = points.first().copied() else { return Vec::new() };
        let angle = special.angle_degrees * PI / 180.0;
        let size = |id: CourseSymbolID, name: &str| self.size(id, name);
        match special.symbol {
            CourseSymbolID::OutOfBoundsBoundary => vec![self.plain_stroke(
                SegmentedPath::polyline(&points).to_path(),
                CourseSymbolID::OutOfBoundsBoundary,
                size(CourseSymbolID::OutOfBoundsBoundary, "lineWidth"),
                owner,
            )],
            CourseSymbolID::OutOfBoundsArea => {
                let area = polygon(&points);
                let spacing = size(CourseSymbolID::OutOfBoundsArea, "hatchSpacing");
                let hatch = cross_hatch(area.bounding_box().unwrap_or(Rect::new(first.x, first.y, 0.0, 0.0)), spacing);
                vec![
                    self.stroke(
                        hatch,
                        CourseSymbolID::OutOfBoundsArea,
                        size(CourseSymbolID::OutOfBoundsArea, "hatchLineWidth"),
                        owner.clone(),
                        Vec::new(),
                        Some(area.clone()),
                    ),
                    self.stroke(
                        area,
                        CourseSymbolID::OutOfBoundsArea,
                        size(CourseSymbolID::OutOfBoundsArea, "borderWidth"),
                        owner,
                        vec![size(CourseSymbolID::OutOfBoundsArea, "borderDashLength"), size(CourseSymbolID::OutOfBoundsArea, "borderGapLength")],
                        None,
                    ),
                ]
            }
            CourseSymbolID::TemporaryConstruction => {
                let area = polygon(&points);
                vec![
                    LayoutItem {
                        symbol: CourseSymbolID::TemporaryConstruction,
                        layer: self.sizing.layer_of(CourseSymbolID::TemporaryConstruction),
                        shape: LayoutShape::Fill(area.clone()),
                        owner: owner.clone(),
                        interior: None,
                    },
                    self.plain_stroke(
                        area,
                        CourseSymbolID::TemporaryConstruction,
                        size(CourseSymbolID::TemporaryConstruction, "outlineWidth"),
                        owner,
                    ),
                ]
            }
            CourseSymbolID::OutOfBoundsRoute => {
                let route = SegmentedPath::polyline(&points);
                let cross_size = size(CourseSymbolID::OutOfBoundsRoute, "crossSize");
                let spacing =
                    (size(CourseSymbolID::OutOfBoundsRoute, "minimumSpacing") + size(CourseSymbolID::OutOfBoundsRoute, "maximumSpacing")) / 2.0;
                let length = route.length();
                let count = 2i64.max((length / spacing).round() as i64 + 1).min(MAXIMUM_ROUTE_CROSSES);
                let mut path = Path::new();
                for k in 0..count {
                    let s = if count == 1 { length / 2.0 } else { length * k as f64 / (count - 1) as f64 };
                    path.add_path(&cross(route.point_at_distance(s), cross_size, PI / 4.0 + route.tangent_angle_at_distance(s)));
                }
                vec![self.plain_stroke(path, CourseSymbolID::OutOfBoundsRoute, size(CourseSymbolID::OutOfBoundsRoute, "lineWidth"), owner)]
            }
            CourseSymbolID::CrossingPoint => {
                let half = size(CourseSymbolID::CrossingPoint, "arcLength") / 2.0;
                let separation = size(CourseSymbolID::CrossingPoint, "innerSeparation") / 2.0 + half * 0.3;
                let mut path = Path::new();
                for side in [-1.0, 1.0] {
                    let radius = half * 2.0;
                    let c = Point::new(
                        first.x + angle.cos() * side * (separation + radius),
                        first.y + angle.sin() * side * (separation + radius),
                    );
                    let mid = angle + if side > 0.0 { PI } else { 0.0 };
                    let sweep = (half / radius).min(1.0).asin();
                    path.move_to(Point::new(c.x + radius * (mid - sweep).cos(), c.y + radius * (mid - sweep).sin()));
                    path.add_arc(c, radius, mid - sweep, mid + sweep, false);
                }
                vec![self.plain_stroke(path, CourseSymbolID::CrossingPoint, size(CourseSymbolID::CrossingPoint, "lineWidth"), owner)]
            }
            CourseSymbolID::FirstAidPost => {
                let half = size(CourseSymbolID::FirstAidPost, "crossSize") / 2.0;
                let arm = size(CourseSymbolID::FirstAidPost, "armWidth") / 2.0;
                let mut path = Path::new();
                path.add_rect(Rect::new(first.x - half, first.y - arm, 2.0 * half, 2.0 * arm));
                path.add_rect(Rect::new(first.x - arm, first.y - half, 2.0 * arm, 2.0 * half));
                vec![LayoutItem {
                    symbol: CourseSymbolID::FirstAidPost,
                    layer: self.sizing.layer_of(CourseSymbolID::FirstAidPost),
                    shape: LayoutShape::Fill(path.normalized(Fill::WINDING)),
                    owner,
                    interior: None,
                }]
            }
            CourseSymbolID::RefreshmentPoint => {
                let w = size(CourseSymbolID::RefreshmentPoint, "lineWidth");
                let top = size(CourseSymbolID::RefreshmentPoint, "topWidth") - w;
                let bottom = size(CourseSymbolID::RefreshmentPoint, "bottomWidth") - w;
                let height = size(CourseSymbolID::RefreshmentPoint, "height") - w;
                let mut path = Path::new();
                path.move_to(Point::new(first.x - top / 2.0, first.y + height / 2.0));
                path.line_to(Point::new(first.x - bottom / 2.0, first.y - height / 2.0));
                path.line_to(Point::new(first.x + bottom / 2.0, first.y - height / 2.0));
                path.line_to(Point::new(first.x + top / 2.0, first.y + height / 2.0));
                path.close();
                vec![self.plain_stroke(path, CourseSymbolID::RefreshmentPoint, w, owner)]
            }
            CourseSymbolID::Start
            | CourseSymbolID::MapIssuePoint
            | CourseSymbolID::Control
            | CourseSymbolID::ControlNumber
            | CourseSymbolID::CourseLine
            | CourseSymbolID::Finish
            | CourseSymbolID::MarkedRoute
            | CourseSymbolID::MapExchange => Vec::new(),
        }
    }
}

const MAXIMUM_ROUTE_CROSSES: i64 = 100_000;
const MAXIMUM_HATCH_LINES: usize = 100_000;

fn disc(center: Point, radius: f64) -> Path {
    let mut path = Path::new();
    path.add_ellipse(Rect::new(center.x - radius, center.y - radius, 2.0 * radius, 2.0 * radius));
    path
}

fn triangle(center: Point, circumradius: f64, angle: f64) -> Path {
    let mut path = Path::new();
    for k in 0..3 {
        let a = angle + k as f64 * 2.0 * PI / 3.0;
        let p = Point::new(center.x + circumradius * a.cos(), center.y + circumradius * a.sin());
        if k == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close();
    path
}

fn polygon(points: &[Point]) -> Path {
    let mut path = Path::new();
    path.add_lines(points);
    path.close();
    path
}

fn cross(center: Point, size: f64, angle: f64) -> Path {
    let mut path = Path::new();
    for a in [angle, angle + PI / 2.0] {
        let (dx, dy) = (a.cos() * size / 2.0, a.sin() * size / 2.0);
        path.move_to(Point::new(center.x - dx, center.y - dy));
        path.line_to(Point::new(center.x + dx, center.y + dy));
    }
    path
}

fn cross_hatch(bounds: Rect, spacing: f64) -> Path {
    let mut path = Path::new();
    let extent = bounds.width + bounds.height;
    let step = spacing * 2f64.sqrt();
    if !(step > 0.0) || !extent.is_finite() {
        return path;
    }
    let mut offset = -extent;
    let mut lines = 0;
    while offset <= extent && lines < MAXIMUM_HATCH_LINES {
        path.move_to(Point::new(bounds.min_x() + offset, bounds.min_y()));
        path.line_to(Point::new(bounds.min_x() + offset + extent, bounds.min_y() + extent));
        path.move_to(Point::new(bounds.min_x() + offset, bounds.max_y()));
        path.line_to(Point::new(bounds.min_x() + offset + extent, bounds.max_y() - extent));
        offset += step;
        lines += 1;
    }
    path
}

fn closes_itself(path: &Path) -> bool {
    path.elements().iter().any(|element| matches!(element, PathElement::Close))
}

fn distance_to_line(path: &Path, point: Point) -> f64 {
    polylines(path)
        .iter()
        .flat_map(|line| line.windows(2).map(|pair| distance_to_segment(point, pair[0], pair[1])).collect::<Vec<_>>())
        .fold(f64::INFINITY, f64::min)
}

const CURVE_SAMPLES: usize = 16;

fn polylines(path: &Path) -> Vec<Vec<Point>> {
    let mut lines = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    let flush = |current: &mut Vec<Point>, lines: &mut Vec<Vec<Point>>| {
        if current.len() == 1 {
            current.push(current[0]);
        }
        if !current.is_empty() {
            lines.push(std::mem::take(current));
        }
    };
    let samples = (1..=CURVE_SAMPLES).map(|k| k as f64 / CURVE_SAMPLES as f64);
    for element in path.elements() {
        let last = current.last().copied().unwrap_or(Point::ZERO);
        match *element {
            PathElement::MoveTo(p) => {
                flush(&mut current, &mut lines);
                current = vec![p];
            }
            PathElement::LineTo(p) => current.push(p),
            PathElement::QuadTo(control, end) => current.extend(samples.clone().map(|t| {
                let u = 1.0 - t;
                Point::new(
                    u * u * last.x + 2.0 * u * t * control.x + t * t * end.x,
                    u * u * last.y + 2.0 * u * t * control.y + t * t * end.y,
                )
            })),
            PathElement::CubicTo(control1, control2, end) => {
                let curve = CubicBezier::new(last, control1, control2, end);
                current.extend(samples.clone().map(|t| curve.point(t)));
            }
            PathElement::Close => {
                if let Some(first) = current.first().copied() {
                    current.push(first);
                }
            }
        }
    }
    flush(&mut current, &mut lines);
    lines
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length_squared = dx * dx + dy * dy;
    let t = if length_squared == 0.0 { 0.0 } else { (((p.x - a.x) * dx + (p.y - a.y) * dy) / length_squared).clamp(0.0, 1.0) };
    (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy))
}
