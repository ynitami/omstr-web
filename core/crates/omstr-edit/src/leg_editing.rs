use omstr_model::event::{ControlID, CourseID, Event, LegGap, LegSegment, LengthMeasure, MarkedSpan};
use omstr_model::event::Leg;
use omstr_model::primitives::MapPoint;
use omstr_path::{CubicBezier, Point, SegmentedPath};

use crate::event_editing::{new_id, EditError};

pub fn update_leg(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    random_bytes: &mut impl FnMut() -> [u8; 16],
    body: impl FnOnce(&mut Leg) -> Result<(), EditError>,
) -> Result<(), EditError> {
    if event.control(from).is_none() || event.control(to).is_none() {
        return Err(EditError::NoSuchControl);
    }
    let course = event.courses.iter_mut().find(|found| &found.id == course).ok_or(EditError::NoSuchCourse)?;
    if let Some(leg) = course.legs.iter_mut().find(|leg| &leg.from == from && &leg.to == to) {
        return body(leg);
    }
    let mut leg = Leg::new(new_id(random_bytes), from.clone(), to.clone());
    body(&mut leg)?;
    course.legs.push(leg);
    Ok(())
}

pub fn bends(event: &Event, from: &ControlID, to: &ControlID, course: &CourseID) -> Vec<MapPoint> {
    let Some(leg) = event.leg(from, to, course) else { return Vec::new() };
    let Some((_, inner)) = leg.shape.split_last() else { return Vec::new() };
    inner.iter().filter_map(|segment| segment.bend).collect()
}

fn segment_ends(event: &Event, leg: &Leg) -> Vec<MapPoint> {
    let Some(end) = event.control(&leg.to).map(|control| control.position) else { return Vec::new() };
    let mut ends: Vec<MapPoint> = leg.shape.split_last().map_or(&[][..], |(_, inner)| inner).iter().filter_map(|segment| segment.bend).collect();
    ends.push(end);
    ends
}

fn locate(event: &Event, point: MapPoint, leg: &Leg) -> Option<(usize, f64, Point)> {
    let start = event.control(&leg.from)?.position;
    let path = event.leg_path_of(leg)?;
    let along = path.nearest(point.point()).distance_along;
    let projected = path.point_at_distance(along);
    let mut segment_start = start.point();
    let mut best = (0, 0.0, f64::INFINITY);
    for (index, segment) in path.segments.iter().enumerate() {
        let piece = SegmentedPath::new(segment_start, vec![*segment]);
        let samples = 64;
        for k in 0..=samples {
            let t = f64::from(k) / f64::from(samples);
            let d = piece.point_at_distance(piece.length() * t).distance(projected);
            if d < best.2 {
                best = (index, t, d);
            }
        }
        segment_start = segment.end();
    }
    Some((best.0, best.1, projected))
}

fn shift(span: MarkedSpan, bends_from: i64, delta: i64) -> MarkedSpan {
    MarkedSpan {
        from_bend: span.from_bend.map(|bend| if bend >= bends_from { bend + delta } else { bend }),
        to_bend: span.to_bend.map(|bend| if bend >= bends_from { bend + delta } else { bend }),
    }
}

pub fn add_bend(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    near: MapPoint,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<usize, EditError> {
    let snapshot = event.clone();
    let mut index = 0;
    update_leg(event, from, to, course, random_bytes, |leg| {
        if leg.shape.is_empty() {
            leg.shape = vec![LegSegment::default()];
        }
        let Some((segment, t, projected)) = locate(&snapshot, near, leg) else { return Ok(()) };
        let Some(start) = snapshot.control(&leg.from).map(|control| control.position) else { return Ok(()) };
        let mut starts = vec![start];
        starts.extend(segment_ends(&snapshot, leg));
        let old = leg.shape[segment];
        if let (Some(c1), Some(c2)) = (old.control1, old.control2) {
            let curve = CubicBezier::new(starts[segment].point(), c1.point(), c2.point(), starts[segment + 1].point());
            let (left, right) = curve.split(t);
            leg.shape[segment] = LegSegment { control1: Some(right.control1.into()), control2: Some(right.control2.into()), bend: old.bend };
            leg.shape.insert(
                segment,
                LegSegment { control1: Some(left.control1.into()), control2: Some(left.control2.into()), bend: Some(left.end.into()) },
            );
        } else {
            leg.shape.insert(segment, LegSegment { control1: None, control2: None, bend: Some(projected.into()) });
        }
        let at = i64::try_from(segment).unwrap_or(i64::MAX);
        leg.marked_route = leg.marked_route.map(|span| shift(span, at, 1));
        index = segment;
        Ok(())
    })?;
    Ok(index)
}

pub fn move_bend(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    index: usize,
    point: MapPoint,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    update_leg(event, from, to, course, random_bytes, |leg| {
        if index + 1 >= leg.shape.len() {
            return Err(EditError::NoSuchBend);
        }
        let old = leg.shape[index].bend.ok_or(EditError::NoSuchBend)?;
        let delta = point - old;
        leg.shape[index].bend = Some(point);
        leg.shape[index].control2 = leg.shape[index].control2.map(|control| control + delta);
        leg.shape[index + 1].control1 = leg.shape[index + 1].control1.map(|control| control + delta);
        Ok(())
    })
}

pub fn remove_bend(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    index: usize,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    update_leg(event, from, to, course, random_bytes, |leg| {
        if index + 1 >= leg.shape.len() {
            return Err(EditError::NoSuchBend);
        }
        leg.shape[index + 1] = LegSegment { control1: None, control2: None, bend: leg.shape[index + 1].bend };
        leg.shape.remove(index);
        if leg.shape.len() == 1 && leg.shape[0].control1.is_none() {
            leg.shape = Vec::new();
        }
        let removed = i64::try_from(index).unwrap_or(i64::MAX);
        let renumbered = |bend: Option<i64>| {
            bend.and_then(|bend| match bend.cmp(&removed) {
                std::cmp::Ordering::Equal => None,
                std::cmp::Ordering::Greater => Some(bend - 1),
                std::cmp::Ordering::Less => Some(bend),
            })
        };
        leg.marked_route = leg.marked_route.map(|span| MarkedSpan { from_bend: renumbered(span.from_bend), to_bend: renumbered(span.to_bend) });
        Ok(())
    })
}

pub fn curve_leg(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    through: MapPoint,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    let snapshot = event.clone();
    update_leg(event, from, to, course, random_bytes, |leg| {
        if leg.shape.is_empty() {
            leg.shape = vec![LegSegment::default()];
        }
        let Some((segment, _, _)) = locate(&snapshot, through, leg) else { return Ok(()) };
        let Some(start) = snapshot.control(&leg.from).map(|control| control.position) else { return Ok(()) };
        let mut starts = vec![start];
        starts.extend(segment_ends(&snapshot, leg));
        let (a, b) = (starts[segment], starts[segment + 1]);
        let handle = MapPoint::new((8.0 * through.x - a.x - b.x) / 6.0, (8.0 * through.y - a.y - b.y) / 6.0);
        leg.shape[segment].control1 = Some(handle);
        leg.shape[segment].control2 = Some(handle);
        Ok(())
    })
}

pub fn straighten_leg(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    update_leg(event, from, to, course, random_bytes, |leg| {
        leg.shape = Vec::new();
        leg.marked_route = leg.marked_route.map(|_| MarkedSpan::WHOLE_LEG);
        Ok(())
    })
}

pub fn add_gap(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    distance: f64,
    length: f64,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    update_leg(event, from, to, course, random_bytes, |leg| {
        leg.gaps.push(LegGap { start: (distance - length / 2.0).max(0.0), length });
        leg.gaps.sort_by(|a, b| a.start.total_cmp(&b.start));
        Ok(())
    })
}

pub fn clear_gaps(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    update_leg(event, from, to, course, random_bytes, |leg| {
        leg.gaps = Vec::new();
        Ok(())
    })
}

pub fn set_marked_route(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    span: Option<MarkedSpan>,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    update_leg(event, from, to, course, random_bytes, |leg| {
        leg.marked_route = span;
        Ok(())
    })
}

pub fn set_length_measure(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    measure: LengthMeasure,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    update_leg(event, from, to, course, random_bytes, |leg| {
        leg.length_measure = measure;
        Ok(())
    })
}

pub fn bend_leg(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    grabbed: MapPoint,
    current: MapPoint,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    if bends(event, from, to, course).is_empty() {
        return curve_leg(event, from, to, course, current, random_bytes);
    }
    pull_bend(event, from, to, course, grabbed, current, random_bytes)
}

pub fn pull_bend(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    grabbed: MapPoint,
    current: MapPoint,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<(), EditError> {
    let index = add_bend(event, from, to, course, grabbed, random_bytes)?;
    let bend = bends(event, from, to, course).get(index).copied().ok_or(EditError::NoSuchBend)?;
    move_bend(event, from, to, course, index, bend + (current - grabbed), random_bytes)
}
