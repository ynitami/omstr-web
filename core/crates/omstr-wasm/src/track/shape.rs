use omstr_edit::leg_trace::{ControlCircle, LegTrace, TraceTolerance};
use omstr_model::event::{Event, LegSegment};
use omstr_model::primitives::MapPoint;
use omstr_path::{CubicBezier, Point, SegmentedPath};

pub const FIT_MAP_PER_POINT: f64 = 0.1;
pub const FIT_CIRCLE_RADIUS_MM: f64 = 0.5;
pub const FLATTENING_TOLERANCE_MM: f64 = 0.25;

const SMOOTH_TOLERANCE_RADIANS: f64 = 3.0 * std::f64::consts::PI / 180.0;
const LOCATE_SAMPLES: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShapeHandleEnd {
    Start,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeHandle {
    pub segment: usize,
    pub end: ShapeHandleEnd,
    pub position: MapPoint,
    pub anchor: MapPoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeError {
    NoSegments,
    NoSuchBend,
    NoSuchHandle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeHit {
    Handle { segment: usize, end: ShapeHandleEnd },
    Bend { index: usize },
    End,
    Line,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SegmentControls {
    pub control1: Option<MapPoint>,
    pub control2: Option<MapPoint>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditableShape {
    pub anchors: Vec<MapPoint>,
    pub segments: Vec<SegmentControls>,
}

fn length(point: MapPoint) -> f64 {
    point.x.hypot(point.y)
}

fn scaled(point: MapPoint, factor: f64) -> MapPoint {
    MapPoint::new(point.x * factor, point.y * factor)
}

fn nearest_within<T: Copy>(items: impl Iterator<Item = (T, MapPoint)>, at: MapPoint, tolerance: f64) -> Option<T> {
    let mut best: Option<(T, f64)> = None;
    for (item, position) in items {
        let distance = position.distance(&at);
        if distance <= tolerance && best.is_none_or(|(_, nearest)| distance < nearest) {
            best = Some((item, distance));
        }
    }
    best.map(|(item, _)| item)
}

impl EditableShape {
    pub fn new(anchors: Vec<MapPoint>, segments: Vec<SegmentControls>) -> Result<EditableShape, ShapeError> {
        if segments.is_empty() || anchors.len() != segments.len() + 1 {
            return Err(ShapeError::NoSegments);
        }
        Ok(EditableShape { anchors, segments })
    }

    pub fn corners(from: MapPoint, to: MapPoint, bends: &[MapPoint]) -> EditableShape {
        let mut anchors = vec![from];
        anchors.extend_from_slice(bends);
        anchors.push(to);
        let segments = vec![SegmentControls::default(); anchors.len() - 1];
        EditableShape { anchors, segments }
    }

    pub fn from_leg(from: MapPoint, to: MapPoint, shape: &[LegSegment]) -> EditableShape {
        if shape.is_empty() {
            return EditableShape::corners(from, to, &[]);
        }
        let mut anchors = vec![from];
        anchors.extend(shape[..shape.len() - 1].iter().map(|segment| segment.bend.unwrap_or(to)));
        anchors.push(to);
        let segments = shape.iter().map(|segment| SegmentControls { control1: segment.control1, control2: segment.control2 }).collect();
        EditableShape { anchors, segments }
    }

    pub fn fitted(from: MapPoint, to: MapPoint, points: &[MapPoint]) -> EditableShape {
        let trace = LegTrace::new(points.to_vec(), FIT_MAP_PER_POINT, ControlCircle::new(from, FIT_CIRCLE_RADIUS_MM), ControlCircle::new(to, FIT_CIRCLE_RADIUS_MM));
        match trace.fitted() {
            Some(fits) => EditableShape::from_leg(from, to, &fits[TraceTolerance::Normal].shape),
            None => EditableShape::corners(from, to, points.get(1..points.len().saturating_sub(1)).unwrap_or_default()),
        }
    }

    pub fn start(&self) -> MapPoint {
        self.anchors[0]
    }

    pub fn end(&self) -> MapPoint {
        self.anchors[self.anchors.len() - 1]
    }

    pub fn bends(&self) -> &[MapPoint] {
        &self.anchors[1..self.anchors.len() - 1]
    }

    pub fn leg_segments(&self) -> Vec<LegSegment> {
        let last = self.segments.len() - 1;
        self.segments
            .iter()
            .enumerate()
            .map(|(index, controls)| LegSegment { control1: controls.control1, control2: controls.control2, bend: (index < last).then(|| self.anchors[index + 1]) })
            .collect()
    }

    pub fn path(&self) -> SegmentedPath {
        Event::path_between(self.start(), self.end(), &self.leg_segments())
    }

    pub fn flattened(&self) -> Vec<MapPoint> {
        let mut points = vec![self.start()];
        for (index, controls) in self.segments.iter().enumerate() {
            let (a, b) = (self.anchors[index], self.anchors[index + 1]);
            if let (Some(c1), Some(c2)) = (controls.control1, controls.control2) {
                let curve = CubicBezier::new(a.point(), c1.point(), c2.point(), b.point());
                let pieces = EditableShape::pieces(&curve);
                points.extend((1..pieces).map(|k| MapPoint::from(curve.point(f64::from(k) / f64::from(pieces)))));
            }
            points.push(b);
        }
        points
    }

    fn pieces(curve: &CubicBezier) -> u32 {
        let second = |p: Point, q: Point, r: Point| (p - q * 2.0 + r).length();
        let bend = second(curve.start, curve.control1, curve.control2).max(second(curve.control1, curve.control2, curve.end));
        let needed = (0.75 * bend / FLATTENING_TOLERANCE_MM).sqrt().ceil();
        if needed >= 1.0 {
            needed.min(f64::from(u16::MAX)) as u32
        } else {
            1
        }
    }

    fn control(&self, segment: usize, end: ShapeHandleEnd) -> Option<MapPoint> {
        let found = self.segments.get(segment)?;
        match end {
            ShapeHandleEnd::Start => found.control1,
            ShapeHandleEnd::End => found.control2,
        }
    }

    fn anchor_of(&self, segment: usize, end: ShapeHandleEnd) -> MapPoint {
        match end {
            ShapeHandleEnd::Start => self.anchors[segment],
            ShapeHandleEnd::End => self.anchors[segment + 1],
        }
    }

    fn opposite(&self, segment: usize, end: ShapeHandleEnd) -> Option<(usize, ShapeHandleEnd)> {
        match end {
            ShapeHandleEnd::Start => (segment > 0).then(|| (segment - 1, ShapeHandleEnd::End)),
            ShapeHandleEnd::End => (segment + 1 < self.segments.len()).then_some((segment + 1, ShapeHandleEnd::Start)),
        }
    }

    fn is_smooth_anchor(&self, index: usize) -> bool {
        if index == 0 || index + 1 >= self.anchors.len() {
            return false;
        }
        let (Some(incoming), Some(outgoing)) = (self.control(index - 1, ShapeHandleEnd::End), self.control(index, ShapeHandleEnd::Start)) else {
            return false;
        };
        let a = incoming - self.anchors[index];
        let b = outgoing - self.anchors[index];
        if length(a) <= 0.0 || length(b) <= 0.0 {
            return false;
        }
        let cosine = (a.x * b.x + a.y * b.y) / (length(a) * length(b));
        cosine <= -SMOOTH_TOLERANCE_RADIANS.cos()
    }

    pub fn is_smooth_bend(&self, index: usize) -> bool {
        self.is_smooth_anchor(index + 1)
    }

    pub fn handles(&self) -> Vec<ShapeHandle> {
        (0..self.segments.len())
            .flat_map(|segment| {
                [ShapeHandleEnd::Start, ShapeHandleEnd::End].into_iter().filter_map(move |end| {
                    let position = self.control(segment, end)?;
                    let anchor = self.anchor_of(segment, end);
                    (position != anchor).then_some(ShapeHandle { segment, end, position, anchor })
                })
            })
            .collect()
    }

    fn set(&mut self, segment: usize, end: ShapeHandleEnd, point: MapPoint) {
        if self.segments[segment].control1.is_none() || self.segments[segment].control2.is_none() {
            self.segments[segment].control1 = Some(self.anchors[segment]);
            self.segments[segment].control2 = Some(self.anchors[segment + 1]);
        }
        match end {
            ShapeHandleEnd::Start => self.segments[segment].control1 = Some(point),
            ShapeHandleEnd::End => self.segments[segment].control2 = Some(point),
        }
    }

    fn straighten_flat_segments(&mut self) {
        for index in 0..self.segments.len() {
            if self.segments[index].control1 == Some(self.anchors[index]) && self.segments[index].control2 == Some(self.anchors[index + 1]) {
                self.segments[index] = SegmentControls::default();
            }
        }
    }

    pub fn move_handle(&mut self, segment: usize, end: ShapeHandleEnd, point: MapPoint, keeping_smooth: bool) -> Result<(), ShapeError> {
        if segment >= self.segments.len() {
            return Err(ShapeError::NoSuchHandle);
        }
        let anchor_index = match end {
            ShapeHandleEnd::Start => segment,
            ShapeHandleEnd::End => segment + 1,
        };
        let smooth = keeping_smooth && self.is_smooth_anchor(anchor_index);
        self.set(segment, end, point);
        if smooth {
            if let Some((other_segment, other_end)) = self.opposite(segment, end) {
                if let Some(other_handle) = self.control(other_segment, other_end) {
                    let anchor = self.anchors[anchor_index];
                    let direction = point - anchor;
                    if length(direction) > 0.0 {
                        let mirrored = anchor - scaled(direction, length(other_handle - anchor) / length(direction));
                        self.set(other_segment, other_end, mirrored);
                    }
                }
            }
        }
        self.straighten_flat_segments();
        Ok(())
    }

    pub fn toggle_smooth(&mut self, index: usize) -> Result<(), ShapeError> {
        if index + 2 >= self.anchors.len() {
            return Err(ShapeError::NoSuchBend);
        }
        let k = index + 1;
        let (anchor, previous, next) = (self.anchors[k], self.anchors[k - 1], self.anchors[k + 1]);
        if self.is_smooth_anchor(k) {
            self.set(k - 1, ShapeHandleEnd::End, anchor);
            self.set(k, ShapeHandleEnd::Start, anchor);
        } else {
            let tangent = next - previous;
            if length(tangent) <= 0.0 {
                return Ok(());
            }
            let unit = scaled(tangent, 1.0 / length(tangent));
            self.set(k - 1, ShapeHandleEnd::End, anchor - scaled(unit, anchor.distance(&previous) / 3.0));
            self.set(k, ShapeHandleEnd::Start, anchor + scaled(unit, anchor.distance(&next) / 3.0));
        }
        self.straighten_flat_segments();
        Ok(())
    }

    fn locate(&self, point: MapPoint) -> (usize, f64, Point) {
        let path = self.path();
        let along = path.nearest(point.point()).distance_along;
        let projected = path.point_at_distance(along);
        let mut segment_start = self.start().point();
        let mut best = (0, 0.0, f64::INFINITY);
        for (index, segment) in path.segments.iter().enumerate() {
            let piece = SegmentedPath::new(segment_start, vec![*segment]);
            for k in 0..=LOCATE_SAMPLES {
                let t = f64::from(k) / f64::from(LOCATE_SAMPLES);
                let d = piece.point_at_distance(piece.length() * t).distance(projected);
                if d < best.2 {
                    best = (index, t, d);
                }
            }
            segment_start = segment.end();
        }
        (best.0, best.1, projected)
    }

    pub fn add_bend(&mut self, near: MapPoint) -> usize {
        let (segment, t, projected) = self.locate(near);
        let old = self.segments[segment];
        if let (Some(c1), Some(c2)) = (old.control1, old.control2) {
            let curve = CubicBezier::new(self.anchors[segment].point(), c1.point(), c2.point(), self.anchors[segment + 1].point());
            let (left, right) = curve.split(t);
            self.segments[segment] = SegmentControls { control1: Some(right.control1.into()), control2: Some(right.control2.into()) };
            self.segments.insert(segment, SegmentControls { control1: Some(left.control1.into()), control2: Some(left.control2.into()) });
            self.anchors.insert(segment + 1, left.end.into());
        } else {
            self.segments.insert(segment, SegmentControls::default());
            self.anchors.insert(segment + 1, projected.into());
        }
        segment
    }

    pub fn move_bend(&mut self, index: usize, point: MapPoint) -> Result<(), ShapeError> {
        if index + 1 >= self.segments.len() {
            return Err(ShapeError::NoSuchBend);
        }
        let delta = point - self.anchors[index + 1];
        self.anchors[index + 1] = point;
        self.segments[index].control2 = self.segments[index].control2.map(|control| control + delta);
        self.segments[index + 1].control1 = self.segments[index + 1].control1.map(|control| control + delta);
        Ok(())
    }

    pub fn remove_bend(&mut self, index: usize) -> Result<(), ShapeError> {
        if index + 1 >= self.segments.len() {
            return Err(ShapeError::NoSuchBend);
        }
        self.segments[index + 1] = SegmentControls::default();
        self.segments.remove(index);
        self.anchors.remove(index + 1);
        Ok(())
    }

    fn curve_through(&mut self, through: MapPoint) {
        let (segment, _, _) = self.locate(through);
        let (a, b) = (self.anchors[segment], self.anchors[segment + 1]);
        let handle = MapPoint::new((8.0 * through.x - a.x - b.x) / 6.0, (8.0 * through.y - a.y - b.y) / 6.0);
        self.segments[segment] = SegmentControls { control1: Some(handle), control2: Some(handle) };
    }

    pub fn bend_line(&mut self, grabbed: MapPoint, current: MapPoint) -> Result<(), ShapeError> {
        if self.bends().is_empty() {
            self.curve_through(current);
            return Ok(());
        }
        self.pull_bend(grabbed, current)
    }

    pub fn pull_bend(&mut self, grabbed: MapPoint, current: MapPoint) -> Result<(), ShapeError> {
        let index = self.add_bend(grabbed);
        let bend = self.bends().get(index).copied().ok_or(ShapeError::NoSuchBend)?;
        self.move_bend(index, bend + (current - grabbed))
    }

    pub fn hit(&self, at: MapPoint, tolerance: f64) -> ShapeHit {
        let handles = self.handles();
        if let Some((segment, end)) = nearest_within(handles.iter().map(|handle| ((handle.segment, handle.end), handle.position)), at, tolerance) {
            return ShapeHit::Handle { segment, end };
        }
        if let Some(index) = nearest_within(self.anchors.iter().copied().enumerate(), at, tolerance) {
            return if index == 0 || index + 1 == self.anchors.len() { ShapeHit::End } else { ShapeHit::Bend { index: index - 1 } };
        }
        if self.path().nearest(at.point()).distance <= tolerance {
            return ShapeHit::Line;
        }
        ShapeHit::Nothing
    }
}
