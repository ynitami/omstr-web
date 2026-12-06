use omstr_model::primitives::MapPoint;

use crate::picking::CourseView;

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

impl CourseView<'_> {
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
