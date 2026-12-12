use omstr_model::event::{ControlID, CourseID, Event, Leg, LegSegment};
use omstr_model::primitives::MapPoint;

use crate::event_editing::EditError;
use crate::leg_editing::update_leg;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HandleEnd {
    Start,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegHandle {
    pub segment: usize,
    pub end: HandleEnd,
    pub position: MapPoint,
    pub anchor: MapPoint,
}

const SMOOTH_TOLERANCE_RADIANS: f64 = 3.0 * std::f64::consts::PI / 180.0;

fn length(point: MapPoint) -> f64 {
    point.x.hypot(point.y)
}

fn scaled(point: MapPoint, factor: f64) -> MapPoint {
    MapPoint::new(point.x * factor, point.y * factor)
}

struct LegAnchors {
    leg: Leg,
    points: Vec<MapPoint>,
}

impl LegAnchors {
    fn new(leg: &Leg, event: &Event) -> Option<LegAnchors> {
        let from = event.control(&leg.from)?.position;
        let to = event.control(&leg.to)?.position;
        let mut points = vec![from];
        points.extend(leg.shape.split_last().map_or(&[][..], |(_, inner)| inner).iter().filter_map(|segment| segment.bend));
        points.push(to);
        (points.len() == leg.shape.len().max(1) + 1).then(|| LegAnchors { leg: leg.clone(), points })
    }

    fn handle(&self, segment: usize, end: HandleEnd) -> Option<MapPoint> {
        let found = self.leg.shape.get(segment)?;
        match end {
            HandleEnd::Start => found.control1,
            HandleEnd::End => found.control2,
        }
    }

    fn anchor(&self, segment: usize, end: HandleEnd) -> MapPoint {
        match end {
            HandleEnd::Start => self.points[segment],
            HandleEnd::End => self.points[segment + 1],
        }
    }

    fn opposite(&self, segment: usize, end: HandleEnd) -> Option<(usize, HandleEnd)> {
        match end {
            HandleEnd::Start => (segment > 0).then(|| (segment - 1, HandleEnd::End)),
            HandleEnd::End => (segment + 1 < self.leg.shape.len()).then_some((segment + 1, HandleEnd::Start)),
        }
    }

    fn is_smooth(&self, index: usize) -> bool {
        if index == 0 || index + 1 >= self.points.len() {
            return false;
        }
        let (Some(incoming), Some(outgoing)) = (self.handle(index - 1, HandleEnd::End), self.handle(index, HandleEnd::Start)) else {
            return false;
        };
        let a = incoming - self.points[index];
        let b = outgoing - self.points[index];
        if length(a) <= 0.0 || length(b) <= 0.0 {
            return false;
        }
        let cosine = (a.x * b.x + a.y * b.y) / (length(a) * length(b));
        cosine <= -SMOOTH_TOLERANCE_RADIANS.cos()
    }

    fn set(&mut self, segment: usize, end: HandleEnd, point: MapPoint) {
        if self.leg.shape[segment].control1.is_none() || self.leg.shape[segment].control2.is_none() {
            self.leg.shape[segment].control1 = Some(self.points[segment]);
            self.leg.shape[segment].control2 = Some(self.points[segment + 1]);
        }
        match end {
            HandleEnd::Start => self.leg.shape[segment].control1 = Some(point),
            HandleEnd::End => self.leg.shape[segment].control2 = Some(point),
        }
    }

    fn straighten_flat_segments(&mut self) {
        for index in 0..self.leg.shape.len() {
            if self.leg.shape[index].control1 == Some(self.points[index]) && self.leg.shape[index].control2 == Some(self.points[index + 1]) {
                self.leg.shape[index].control1 = None;
                self.leg.shape[index].control2 = None;
            }
        }
        if self.leg.shape.len() == 1 && self.leg.shape[0].control1.is_none() {
            self.leg.shape = Vec::new();
        }
    }
}

pub fn handles(event: &Event, from: &ControlID, to: &ControlID, course: &CourseID) -> Vec<LegHandle> {
    let Some(leg) = event.leg(from, to, course) else { return Vec::new() };
    let Some(anchors) = LegAnchors::new(leg, event) else { return Vec::new() };
    let anchors = &anchors;
    (0..leg.shape.len())
        .flat_map(|segment| {
            [HandleEnd::Start, HandleEnd::End].into_iter().filter_map(move |end| {
                let position = anchors.handle(segment, end)?;
                let anchor = anchors.anchor(segment, end);
                (position != anchor).then_some(LegHandle { segment, end, position, anchor })
            })
        })
        .collect::<Vec<_>>()
}

pub fn is_smooth_bend(event: &Event, from: &ControlID, to: &ControlID, course: &CourseID, index: usize) -> bool {
    let Some(leg) = event.leg(from, to, course) else { return false };
    LegAnchors::new(leg, event).is_some_and(|anchors| anchors.is_smooth(index + 1))
}

#[expect(clippy::too_many_arguments, reason = "区間・取っ手・新しい位置・滑らかさの保ち方を呼ぶ側がそれぞれ持っている")]
pub fn move_handle(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    segment: usize,
    end: HandleEnd,
    point: MapPoint,
    keeping_smooth: bool,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    let snapshot = event.clone();
    update_leg(event, from, to, course, random_bytes, |leg| {
        if leg.shape.is_empty() {
            leg.shape = vec![LegSegment::default()];
        }
        let mut anchors = LegAnchors::new(leg, &snapshot).filter(|_| segment < leg.shape.len()).ok_or(EditError::NoSuchBend)?;
        let anchor_index = match end {
            HandleEnd::Start => segment,
            HandleEnd::End => segment + 1,
        };
        let smooth = keeping_smooth && anchors.is_smooth(anchor_index);
        anchors.set(segment, end, point);
        if smooth {
            if let Some((other_segment, other_end)) = anchors.opposite(segment, end) {
                if let Some(other_handle) = anchors.handle(other_segment, other_end) {
                    let anchor = anchors.points[anchor_index];
                    let direction = point - anchor;
                    if length(direction) > 0.0 {
                        let mirrored = anchor - scaled(direction, length(other_handle - anchor) / length(direction));
                        anchors.set(other_segment, other_end, mirrored);
                    }
                }
            }
        }
        anchors.straighten_flat_segments();
        leg.shape = anchors.leg.shape;
        Ok(())
    })
}

pub fn retract_handle(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    segment: usize,
    end: HandleEnd,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    let snapshot = event.clone();
    update_leg(event, from, to, course, random_bytes, |leg| {
        let mut anchors = LegAnchors::new(leg, &snapshot).filter(|anchors| anchors.handle(segment, end).is_some()).ok_or(EditError::NoSuchBend)?;
        let anchor = anchors.anchor(segment, end);
        anchors.set(segment, end, anchor);
        anchors.straighten_flat_segments();
        leg.shape = anchors.leg.shape;
        Ok(())
    })
}

pub fn toggle_smooth_bend(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    index: usize,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    let snapshot = event.clone();
    update_leg(event, from, to, course, random_bytes, |leg| {
        let mut anchors = LegAnchors::new(leg, &snapshot).filter(|anchors| index + 2 < anchors.points.len()).ok_or(EditError::NoSuchBend)?;
        let k = index + 1;
        let (anchor, previous, next) = (anchors.points[k], anchors.points[k - 1], anchors.points[k + 1]);
        if anchors.is_smooth(k) {
            anchors.set(k - 1, HandleEnd::End, anchor);
            anchors.set(k, HandleEnd::Start, anchor);
        } else {
            let tangent = next - previous;
            if length(tangent) <= 0.0 {
                return Ok(());
            }
            let unit = scaled(tangent, 1.0 / length(tangent));
            anchors.set(k - 1, HandleEnd::End, anchor - scaled(unit, anchor.distance(&previous) / 3.0));
            anchors.set(k, HandleEnd::Start, anchor + scaled(unit, anchor.distance(&next) / 3.0));
        }
        anchors.straighten_flat_segments();
        leg.shape = anchors.leg.shape;
        Ok(())
    })
}

pub(crate) fn carry_handles(event: &mut Event, control: &ControlID, delta: MapPoint) {
    for course in &mut event.courses {
        for leg in &mut course.legs {
            carry_leg_handles(leg, control, delta);
        }
    }
}

fn carry_leg_handles(leg: &mut Leg, control: &ControlID, delta: MapPoint) {
    if leg.shape.is_empty() {
        return;
    }
    if &leg.from == control {
        leg.shape[0].control1 = leg.shape[0].control1.map(|point| point + delta);
    }
    if &leg.to == control {
        let last = leg.shape.len() - 1;
        leg.shape[last].control2 = leg.shape[last].control2.map(|point| point + delta);
    }
}
