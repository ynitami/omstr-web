use omstr_model::event::{ControlID, ControlKind, CourseControlID};
use omstr_model::primitives::MapPoint;

use crate::leg_editing::bends;
use crate::leg_handles::handles;
use crate::leg_plus::LegPlus;
use crate::leg_trace::ControlCircle;
use crate::picking::{CourseView, Selection};

#[derive(Clone, Debug, PartialEq)]
pub struct ShownCircle {
    pub selection: Selection,
    pub control: ControlID,
    pub circle: ControlCircle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MapPick {
    TraceEnd,
    Plus(LegPlus),
    Picked(Selection),
}

impl MapPick {
    pub fn selection(&self) -> Option<&Selection> {
        match self {
            MapPick::Picked(selection) => Some(selection),
            MapPick::TraceEnd | MapPick::Plus(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PickContext {
    pub map_per_point: f64,
    pub tolerance: f64,
    pub selected: Option<Selection>,
    pub pluses: Vec<LegPlus>,
    pub trace_end: Option<MapPoint>,
    pub controls_first: bool,
}

impl PickContext {
    pub const TRACE_END_REACH_POINTS: f64 = 12.0;

    pub fn new(map_per_point: f64, tolerance: f64) -> PickContext {
        PickContext { map_per_point, tolerance, selected: None, pluses: Vec::new(), trace_end: None, controls_first: false }
    }
}

impl CourseView<'_> {
    pub fn control_circles(&self, slack: f64) -> Vec<ShownCircle> {
        if self.shows_overview {
            return Vec::new();
        }
        let mut circles: Vec<ShownCircle> = self
            .layout
            .as_ref()
            .map(|layout| layout.course.course_controls())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|placed| {
                let control = self.event.control(&placed.control_id)?;
                Some(ShownCircle {
                    selection: Selection::Control(placed.id.clone()),
                    control: control.id.clone(),
                    circle: ControlCircle::new(control.position, self.radius_of(control.kind) + slack),
                })
            })
            .collect();
        let radius = self.control_radius();
        circles.extend(self.pool_controls().into_iter().map(|control| ShownCircle {
            selection: Selection::PoolControl(control.id.clone()),
            control: control.id.clone(),
            circle: ControlCircle::new(control.position, radius + slack),
        }));
        circles
    }

    pub fn radius_of(&self, kind: ControlKind) -> f64 {
        self.layout.as_ref().map_or_else(|| self.control_radius(), |layout| layout.sizing.outer_radius(kind))
    }

    pub fn nearest_circle(point: MapPoint, circles: &[ShownCircle]) -> Option<&ShownCircle> {
        circles
            .iter()
            .filter(|shown| shown.circle.contains(point))
            .min_by(|a, b| a.circle.reach(point).total_cmp(&b.circle.reach(point)))
    }

    pub fn pick_in_order(&self, point: MapPoint, context: &PickContext, accepts: impl Fn(&Selection) -> bool) -> Option<MapPick> {
        if self.shows_overview {
            return None;
        }
        if let Some(end) = context.trace_end {
            if end.distance(&point) <= PickContext::TRACE_END_REACH_POINTS * context.map_per_point {
                return Some(MapPick::TraceEnd);
            }
        }
        if context.controls_first {
            let accepted: Vec<ShownCircle> = self.control_circles(0.0).into_iter().filter(|shown| accepts(&shown.selection)).collect();
            if let Some(shown) = CourseView::nearest_circle(point, &accepted) {
                return Some(MapPick::Picked(shown.selection.clone()));
            }
        }
        if let Some((from, to)) = context.selected.as_ref().and_then(Selection::leg) {
            if let Some(grip) = self.pick_grip(from, to, point, context.tolerance, &accepts) {
                return Some(MapPick::Picked(grip));
            }
        }
        let layout_hit = |legs: bool| {
            self.layout.as_ref().and_then(|layout| {
                layout.hit(point.point(), context.tolerance, |owner| {
                    CourseView::selection_of(owner).is_some_and(|selection| selection.leg().is_some() == legs && accepts(&selection))
                })
            })
        };
        if let Some(selection) = layout_hit(false).and_then(|item| CourseView::selection_of(&item.owner)) {
            return Some(MapPick::Picked(selection));
        }
        let plus_reach = LegPlus::REACH_POINTS * context.map_per_point;
        if let Some(plus) = context
            .pluses
            .iter()
            .map(|plus| (plus, plus.position.distance(&point)))
            .filter(|(_, distance)| *distance <= plus_reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            return Some(MapPick::Plus(*plus.0));
        }
        let radius = self.control_radius();
        if let Some((pool, _)) = self
            .pool_controls()
            .into_iter()
            .map(|control| (control, control.position.distance(&point)))
            .filter(|(control, distance)| *distance <= radius + context.tolerance && accepts(&Selection::PoolControl(control.id.clone())))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            return Some(MapPick::Picked(Selection::PoolControl(pool.id.clone())));
        }
        layout_hit(true).and_then(|item| CourseView::selection_of(&item.owner)).map(MapPick::Picked)
    }

    fn pick_grip(
        &self,
        from: &CourseControlID,
        to: &CourseControlID,
        point: MapPoint,
        tolerance: f64,
        accepts: &impl Fn(&Selection) -> bool,
    ) -> Option<Selection> {
        let (a, b) = self.leg_controls(from, to)?;
        let course = self.course.as_ref()?;
        let grips: Vec<(Selection, f64)> = handles(self.event, &a, &b, &course.id)
            .into_iter()
            .map(|handle| {
                (Selection::Handle { from: from.clone(), to: to.clone(), segment: handle.segment, end: handle.end }, handle.position.distance(&point))
            })
            .collect();
        let bend_grips: Vec<(Selection, f64)> = bends(self.event, &a, &b, &course.id)
            .into_iter()
            .enumerate()
            .map(|(index, bend)| (Selection::Bend { from: from.clone(), to: to.clone(), index }, bend.distance(&point)))
            .collect();
        for group in [grips, bend_grips] {
            if let Some((selection, _)) =
                group.into_iter().filter(|(selection, distance)| *distance <= tolerance && accepts(selection)).min_by(|a, b| a.1.total_cmp(&b.1))
            {
                return Some(selection);
            }
        }
        None
    }
}
