use std::collections::HashSet;

use omstr_model::event::{ControlID, CourseControlID};
use omstr_model::primitives::MapPoint;

use crate::leg_trace::ControlCircle;
use crate::picking::{CourseView, Selection};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CourseLeg {
    pub from: CourseControlID,
    pub to: CourseControlID,
}

impl CourseLeg {
    pub fn new(from: CourseControlID, to: CourseControlID) -> CourseLeg {
        CourseLeg { from, to }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TraceStartRefusal {
    NoCourse,
    Overview,
    NotInCourse,
    NoNextLeg,
}

impl TraceStartRefusal {
    pub fn reason(self) -> &'static str {
        match self {
            TraceStartRefusal::NoCourse => "コースを選ぶと、レッグをなぞれます",
            TraceStartRefusal::Overview => "変化を 1 つ選ぶと、レッグをなぞれます",
            TraceStartRefusal::NotInCourse => "このコントロールはコースに入っていません",
            TraceStartRefusal::NoNextLeg => "このコントロールから出るレッグがありません",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceStart {
    pub control: ControlID,
    pub legs: Vec<CourseLeg>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraceRelease {
    Leg(CourseLeg),
    OtherCircle,
    Far,
}

impl TraceRelease {
    pub const REACH_RADII: f64 = 3.0;
}

impl CourseView<'_> {
    pub fn trace_start(&self, selection: &Selection) -> Result<TraceStart, TraceStartRefusal> {
        if self.course.is_none() {
            return Err(TraceStartRefusal::NoCourse);
        }
        if self.shows_overview {
            return Err(TraceStartRefusal::Overview);
        }
        let id = match selection {
            Selection::Control(picked) | Selection::Number(picked) => picked,
            Selection::PoolControl(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } | Selection::Special(_) => {
                return Err(TraceStartRefusal::NotInCourse)
            }
        };
        let (Some(shown_course), Some(control)) = (self.shown_course.as_ref(), self.control_id_of(id)) else {
            return Err(TraceStartRefusal::NotInCourse);
        };
        let mut seen: HashSet<ControlID> = HashSet::new();
        let legs: Vec<CourseLeg> = self
            .event
            .legs_in_order(shown_course)
            .into_iter()
            .filter(|(from, to)| from.control_id == control && to.control_id != control && seen.insert(to.control_id.clone()))
            .map(|(from, to)| CourseLeg::new(from.id.clone(), to.id.clone()))
            .collect();
        if legs.is_empty() {
            Err(TraceStartRefusal::NoNextLeg)
        } else {
            Ok(TraceStart { control, legs })
        }
    }

    pub fn trace_circle(&self, id: &CourseControlID) -> Option<ControlCircle> {
        let placed = self.course_control(id)?;
        let control = self.event.control(&placed.control_id)?;
        Some(ControlCircle::new(control.position, self.radius_of(control.kind)))
    }

    pub fn trace_release(&self, start: &TraceStart, point: MapPoint, slack: f64) -> TraceRelease {
        let circles = self.control_circles(slack);
        if let Some(circle) = CourseView::nearest_circle(point, &circles) {
            return start
                .legs
                .iter()
                .find(|leg| self.control_id_of(&leg.to).as_ref() == Some(&circle.control))
                .map_or(TraceRelease::OtherCircle, |leg| TraceRelease::Leg(leg.clone()));
        }
        let mut nearest: Option<(&CourseLeg, f64)> = None;
        for leg in &start.legs {
            let Some(circle) = self.trace_circle(&leg.to) else {
                continue;
            };
            let distance = circle.center.distance(&point);
            if distance <= TraceRelease::REACH_RADII * (circle.radius + slack) && nearest.is_none_or(|(_, best)| distance < best) {
                nearest = Some((leg, distance));
            }
        }
        nearest.map_or(TraceRelease::Far, |(leg, _)| TraceRelease::Leg(leg.clone()))
    }

    pub fn overview_trace_refusal(&self, point: MapPoint, slack: f64) -> Option<TraceStartRefusal> {
        if !self.shows_overview {
            return None;
        }
        let course = self.course.as_ref()?;
        let touches = self
            .event
            .control_ids_used_by(course)
            .iter()
            .filter_map(|id| self.event.control(id))
            .any(|control| (control.position.x - point.x).hypot(control.position.y - point.y) <= self.radius_of(control.kind) + slack);
        touches.then_some(TraceStartRefusal::Overview)
    }
}
