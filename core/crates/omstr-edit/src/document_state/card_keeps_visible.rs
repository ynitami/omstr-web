use omstr_model::event::CourseControlID;
use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::map_press::{CardSubject, MapCard};
use crate::picking::Selection;
use crate::press_rules::Stage;

pub const KEPT_SAMPLES: usize = 24;
pub const RIM_STEPS: usize = 8;
pub const NEXT_LEG_STEPS: usize = 16;

impl DocumentState {
    pub fn card_keeps_visible(&self) -> Vec<MapPoint> {
        if self.card == Some(MapCard::Trace) {
            return self.trace_keeps_visible();
        }
        let subject = self.card_subject();
        if let Some(CardSubject::Group(members)) = &subject {
            return members.members().iter().filter_map(|member| self.position_of(member)).collect();
        }
        let anchor = self.card_anchor();
        let (Some(CardSubject::Selection(picked)), Some(anchor)) = (subject, anchor) else { return anchor.into_iter().collect() };
        match &picked {
            Selection::Control(id) | Selection::Number(id) => {
                let Some(shown) = self.view().shown_course else { return vec![anchor] };
                let controls: Vec<CourseControlID> = shown.course_controls().into_iter().map(|placed| placed.id.clone()).collect();
                let Some(index) = controls.iter().position(|control| control == id) else { return vec![anchor] };
                [index.checked_sub(1), Some(index + 1)]
                    .into_iter()
                    .flatten()
                    .filter_map(|neighbour| controls.get(neighbour))
                    .filter_map(|neighbour| self.position_of(&Selection::Control(neighbour.clone())))
                    .flat_map(|neighbour| [anchor, neighbour])
                    .collect()
            }
            Selection::Leg { from, to } | Selection::Bend { from, to, .. } | Selection::Handle { from, to, .. } => self.leg_keeps_visible(from, to),
            Selection::PoolControl(_) | Selection::Special(_) => vec![anchor],
        }
    }

    pub fn card_keeps_visible_first(&self) -> Vec<MapPoint> {
        if self.card == Some(MapCard::Trace) {
            return self.traced.as_ref().map(|traced| self.end_circle_rim(&traced.leg.to)).unwrap_or_default();
        }
        let Some(CardSubject::Selection(picked)) = self.card_subject() else { return Vec::new() };
        let Some((_, to)) = picked.leg() else { return Vec::new() };
        self.end_circle_rim(to)
    }

    fn trace_keeps_visible(&self) -> Vec<MapPoint> {
        let Some(traced) = &self.traced else { return Vec::new() };
        let points = &traced.trace.points;
        let step = (points.len() / KEPT_SAMPLES).max(1);
        points.iter().step_by(step).copied().chain(self.leg_keeps_visible(&traced.leg.from, &traced.leg.to)).collect()
    }

    pub fn leg_keeps_visible(&self, from: &CourseControlID, to: &CourseControlID) -> Vec<MapPoint> {
        let view = self.view();
        let Some((a, b)) = view.leg_controls(from, to) else { return Vec::new() };
        let Some(path) = view.leg_path(&a, &b) else { return Vec::new() };
        let distances: Vec<f64> = (0..=KEPT_SAMPLES).map(|step| path.length() * step as f64 / KEPT_SAMPLES as f64).collect();
        let along: Vec<MapPoint> = distances.iter().map(|distance| MapPoint::from(path.point_at_distance(*distance))).collect();
        let half = self.corridor_half_width(from, to);
        let sides: Vec<MapPoint> = if half > 0.0 {
            [1.0, -1.0]
                .into_iter()
                .flat_map(|side: f64| {
                    distances.iter().map(move |distance| (side, *distance))
                })
                .map(|(side, distance)| {
                    let centre = path.point_at_distance(distance);
                    let normal = path.tangent_angle_at_distance(distance) + std::f64::consts::FRAC_PI_2;
                    MapPoint::new(centre.x + normal.cos() * half * side, centre.y + normal.sin() * half * side)
                })
                .collect()
        } else {
            Vec::new()
        };
        along.iter().rev().chain(along.iter()).copied().chain(sides).chain(self.end_circle_rim(to)).chain(self.next_leg_path(from, to)).collect()
    }

    fn corridor_half_width(&self, from: &CourseControlID, to: &CourseControlID) -> f64 {
        if self.stage != Stage::WhiteAndSpecial {
            return 0.0;
        }
        let Some(course) = self.course() else { return 0.0 };
        let Some(section) = course.corridor(from, to) else { return 0.0 };
        self.event.map_millimetres_on(&section.width, course) / 2.0
    }

    pub fn end_circle_rim(&self, to: &CourseControlID) -> Vec<MapPoint> {
        let Some(circle) = self.view().trace_circle(to) else { return Vec::new() };
        (0..=RIM_STEPS)
            .map(|step| {
                let angle = step as f64 * std::f64::consts::FRAC_PI_4;
                MapPoint::new(circle.center.x + angle.cos() * circle.radius, circle.center.y + angle.sin() * circle.radius)
            })
            .collect()
    }

    pub fn next_leg_path(&self, from: &CourseControlID, to: &CourseControlID) -> Vec<MapPoint> {
        let view = self.view();
        let Some(shown) = view.shown_course.as_ref() else { return Vec::new() };
        let legs = self.event.legs_in_order(shown);
        let Some(index) = legs.iter().position(|(a, b)| &a.id == from && &b.id == to) else { return Vec::new() };
        let Some((next_from, next_to)) = legs.get(index + 1) else { return Vec::new() };
        let Some(path) = view.leg_path(&next_from.control_id, &next_to.control_id) else { return Vec::new() };
        (0..=NEXT_LEG_STEPS).map(|step| MapPoint::from(path.point_at_distance(path.length() * step as f64 / NEXT_LEG_STEPS as f64))).collect()
    }
}
