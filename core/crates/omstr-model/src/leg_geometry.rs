use omstr_path::{PathSegment, SegmentedPath};

use crate::event::{ControlID, Course, CourseControl, CourseID, Event, Leg, LegSegment};
use crate::primitives::MapPoint;

impl Event {
    pub fn leg_path_of(&self, leg: &Leg) -> Option<SegmentedPath> {
        let from = self.control(&leg.from)?.position;
        let to = self.control(&leg.to)?.position;
        Some(Event::path_between(from, to, &leg.shape))
    }

    pub fn path_between(from: MapPoint, to: MapPoint, shape: &[LegSegment]) -> SegmentedPath {
        if shape.is_empty() {
            return SegmentedPath::straight(from.point(), to.point());
        }
        let segments = shape
            .iter()
            .enumerate()
            .map(|(index, segment)| {
                let end = if index == shape.len() - 1 { to } else { segment.bend.unwrap_or(to) };
                match (segment.control1, segment.control2) {
                    (Some(control1), Some(control2)) => {
                        PathSegment::Cubic { control1: control1.point(), control2: control2.point(), to: end.point() }
                    }
                    _ => PathSegment::Line { to: end.point() },
                }
            })
            .collect();
        SegmentedPath::new(from.point(), segments)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CourseLength {
    pub millimetres: f64,
    pub metres: f64,
}

impl Event {
    pub fn legs_in_order<'a>(&self, course: &'a Course) -> Vec<(&'a CourseControl, &'a CourseControl)> {
        let controls = course.course_controls();
        controls.iter().copied().zip(controls.iter().copied().skip(1)).collect()
    }

    pub fn length(&self, course: &Course) -> CourseLength {
        let total: f64 =
            self.legs_in_order(course).iter().map(|(from, to)| self.leg_millimetres(&from.control_id, &to.control_id, &course.id)).sum();
        CourseLength { millimetres: total, metres: self.metres(total) }
    }

    pub fn leg_lengths(&self, course: &Course) -> Vec<CourseLength> {
        self.legs_in_order(course)
            .iter()
            .map(|(from, to)| {
                let millimetres = self.leg_millimetres(&from.control_id, &to.control_id, &course.id);
                CourseLength { millimetres, metres: self.metres(millimetres) }
            })
            .collect()
    }

    pub fn leg_millimetres(&self, from: &ControlID, to: &ControlID, course: &CourseID) -> f64 {
        let (Some(a), Some(b)) = (self.control(from), self.control(to)) else { return 0.0 };
        if let Some(path) = self.leg(from, to, course).filter(|leg| leg.measures_along_path()).and_then(|leg| self.leg_path_of(leg)) {
            return path.length();
        }
        a.position.distance(&b.position)
    }

    pub fn metres(&self, millimetres: f64) -> f64 {
        millimetres * self.map_scale as f64 / 1000.0
    }
}
