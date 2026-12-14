use omstr_model::event::{ControlID, ControlKind, CourseControlID, Event};
use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::control_list::{control_list, ControlListRow};
use crate::leg_replacement::{courses_using_leg, replace_leg_shape, LegReplacement};
use crate::leg_trace::{ControlCircle, LegTrace, TraceFits, TraceTolerance};
use crate::map_press::{map_per_point, Gesture, MapCard, PendingPress};
use crate::picking::Selection;
use crate::press_rules::{PressRefusal, SectionCardButton, Stage};
use crate::later_stage::Outcome;
use crate::trace_record::TraceRecord;
use crate::trace_target::{CourseLeg, TraceRelease, TraceStart, TraceStartRefusal};

pub const TRACE_NEEDS_NEXT_CIRCLE: &str = "次のコントロールの円まで引いてください";

#[derive(Clone, Debug, PartialEq)]
pub struct TraceDraft {
    pub pending: PendingPress,
    pub start: Result<TraceStart, TraceStartRefusal>,
    pub circle: Option<ControlCircle>,
    pub points: Vec<MapPoint>,
    pub map_per_point: f64,
    pub target: Option<TraceRelease>,
    pub target_tag: Option<String>,
}

impl TraceDraft {
    pub fn left_circle(&self) -> bool {
        let Some(circle) = &self.circle else { return false };
        self.points.iter().any(|point| !circle.contains(*point))
    }

    pub fn target_leg(&self) -> Option<&CourseLeg> {
        match &self.target {
            Some(TraceRelease::Leg(leg)) => Some(leg),
            Some(TraceRelease::OtherCircle | TraceRelease::Far) | None => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TracedLeg {
    pub leg: CourseLeg,
    pub from: ControlID,
    pub to: ControlID,
    pub trace: LegTrace,
    pub fits: TraceFits,
    pub base: Event,
    pub replacement: LegReplacement,
    pub tolerance: TraceTolerance,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceNotices {
    pub line: String,
    pub detail: String,
}

pub fn end_label(row: &ControlListRow) -> String {
    match row.kind {
        ControlKind::Control => row.order.clone(),
        ControlKind::Start => "S".to_string(),
        ControlKind::Finish => "F".to_string(),
        ControlKind::MapExchange | ControlKind::MapIssue => row.code.clone(),
    }
}

impl DocumentState {
    pub fn trace_tolerance(&self) -> TraceTolerance {
        self.trace_tolerance
    }

    pub fn moved_gap_legs(&self) -> &[CourseLeg] {
        &self.moved_gap_legs
    }

    pub fn moved_gap_ends(&self) -> Vec<(MapPoint, f64)> {
        let view = self.view();
        let Some(course) = self.course_id.as_ref() else { return Vec::new() };
        self.moved_gap_legs
            .iter()
            .flat_map(|leg| {
                let Some((a, b)) = view.leg_controls(&leg.from, &leg.to) else { return Vec::new() };
                let Some(path) = self.event.leg_path(&a, &b, course) else { return Vec::new() };
                let gaps = self.event.leg(&a, &b, course).map(|leg| leg.gaps.clone()).unwrap_or_default();
                gaps.iter()
                    .flat_map(|gap| [gap.start, gap.start + gap.length])
                    .map(|distance| {
                        let point = path.point_at_distance(distance);
                        (MapPoint::new(point.x, point.y), path.tangent_angle_at_distance(distance))
                    })
                    .collect()
            })
            .collect()
    }

    pub(super) fn start_trace(&mut self, pending: &PendingPress) -> Gesture {
        let start = pending.picked.as_ref().map_or(Err(TraceStartRefusal::NotInCourse), |picked| self.view().trace_start(picked));
        if let Err(refusal) = &start {
            self.press_note = Some(refusal.reason().to_string());
        }
        self.set_card(None);
        let circle = pending.picked.as_ref().and_then(|picked| self.trace_start_circle(picked));
        self.tracing = Some(TraceDraft {
            pending: pending.clone(),
            start,
            circle,
            points: vec![pending.point],
            map_per_point: map_per_point(pending.tolerance),
            target: None,
            target_tag: None,
        });
        Gesture::Trace
    }

    pub(super) fn continue_trace(&mut self, pending: &PendingPress) -> Gesture {
        let Some(mut draft) = self.kept_trace.take() else { return Gesture::Pan };
        draft.points.push(pending.point);
        self.tracing = Some(draft);
        Gesture::Trace
    }

    pub fn trace_start_circle(&self, picked: &Selection) -> Option<ControlCircle> {
        let view = self.view();
        match picked {
            Selection::Control(id) | Selection::Number(id) => {
                let control = view.control_id_of(id).and_then(|control| self.event.control(&control))?;
                Some(ControlCircle::new(control.position, view.radius_of(control.kind)))
            }
            Selection::PoolControl(id) => self.event.control(id).map(|control| ControlCircle::new(control.position, view.control_radius())),
            Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } | Selection::Special(_) => None,
        }
    }

    pub(super) fn trace_dragged(&mut self, point: MapPoint) {
        let Some(mut draft) = self.tracing.take() else { return };
        draft.points.push(point);
        if let Ok(start) = &draft.start {
            let target = self.view().trace_release(start, point, draft.pending.tolerance);
            if Some(&target) != draft.target.as_ref() {
                draft.target = Some(target);
                draft.target_tag = draft.target_leg().map(|leg| self.trace_target_tag(leg));
            }
        }
        self.tracing = Some(draft);
    }

    pub fn trace_target_tag(&self, leg: &CourseLeg) -> String {
        let others = self.other_courses_using(leg);
        let tag = format!("{} → {} をなぞります", self.order_label(&leg.from), self.order_label(&leg.to));
        if others > 0 {
            format!("{tag}（ほかに {others} コースでも使用）")
        } else {
            tag
        }
    }

    pub fn other_courses_using(&self, leg: &CourseLeg) -> usize {
        let Some((a, b)) = self.view().leg_controls(&leg.from, &leg.to) else { return 0 };
        courses_using_leg(&self.event, &a, &b, self.course_id.as_ref()).len()
    }

    pub(super) fn trace_released(&mut self) -> Outcome {
        let Some(draft) = self.tracing.take() else { return Outcome::Done };
        if !draft.left_circle() {
            return self.release_click(&draft.pending);
        }
        let (Ok(start), Some(last)) = (&draft.start, draft.points.last().copied()) else { return Outcome::Done };
        let release = self.view().trace_release(start, last, draft.pending.tolerance);
        if release == TraceRelease::Far {
            self.kept_trace = Some(draft);
            self.press_note = Some(PressRefusal::DragToContinueTrace.reason().to_string());
            return Outcome::Done;
        }
        let (TraceRelease::Leg(leg), Some(circle)) = (&release, draft.circle) else {
            self.press_note = Some(TRACE_NEEDS_NEXT_CIRCLE.to_string());
            return Outcome::Done;
        };
        let Some(end) = self.view().trace_circle(&leg.to) else {
            self.press_note = Some(TRACE_NEEDS_NEXT_CIRCLE.to_string());
            return Outcome::Done;
        };
        let trace = LegTrace::new(draft.points.clone(), draft.map_per_point, circle, end);
        let Some(fits) = trace.fitted() else { return self.release_click(&draft.pending) };
        self.apply_trace(trace, fits, leg);
        Outcome::Done
    }

    pub fn apply_trace(&mut self, trace: LegTrace, fits: TraceFits, leg: &CourseLeg) {
        let Some((a, b)) = self.view().leg_controls(&leg.from, &leg.to) else { return };
        let Some(course) = self.course_id.clone() else { return };
        let base = self.event.clone();
        let mut edited = base.clone();
        let tolerance = self.trace_tolerance;
        let Ok(replacement) = replace_leg_shape(&mut edited, &a, &b, &course, fits[tolerance].shape.clone(), &mut self.random_bytes) else { return };
        self.perform("レッグをなぞる", |event, _| {
            *event = edited;
            Ok(())
        });
        self.set_selection(Some(Selection::Leg { from: leg.from.clone(), to: leg.to.clone() }));
        self.set_card(Some(MapCard::Trace));
        self.mark_moved_gaps(leg, &replacement);
        self.traced = Some(TracedLeg { leg: leg.clone(), from: a, to: b, trace, fits, base, replacement, tolerance });
    }

    pub fn show_leg(&mut self, leg: &CourseLeg) {
        self.set_selection(Some(Selection::Leg { from: leg.from.clone(), to: leg.to.clone() }));
        let card = (self.stage == Stage::WhiteAndSpecial)
            .then(|| MapCard::Section { from: leg.from.clone(), to: leg.to.clone(), button: SectionCardButton::AddSection });
        self.set_card(card);
    }

    pub fn pour_trace(&mut self, record: &TraceRecord, leg: &CourseLeg, tolerance: Option<TraceTolerance>) -> bool {
        let view = self.view();
        let (Some(start), Some(end)) = (view.trace_circle(&leg.from), view.trace_circle(&leg.to)) else { return false };
        let trace = record.trace_between(start, end);
        let Some(fits) = trace.fitted() else { return false };
        self.apply_trace(trace, fits, leg);
        if let Some(tolerance) = tolerance {
            self.choose_trace_tolerance(tolerance);
        }
        true
    }

    fn mark_moved_gaps(&mut self, leg: &CourseLeg, replacement: &LegReplacement) {
        self.moved_gap_legs.retain(|moved| moved != leg);
        if replacement.gaps_before > 0 {
            self.moved_gap_legs.push(leg.clone());
        }
    }

    pub fn choose_trace_tolerance(&mut self, tolerance: TraceTolerance) {
        if self.card != Some(MapCard::Trace) {
            return;
        }
        let Some(mut traced) = self.traced.clone() else { return };
        self.trace_tolerance = tolerance;
        let Some(course) = self.course_id.clone() else { return };
        let mut edited = traced.base.clone();
        let Ok(replacement) =
            replace_leg_shape(&mut edited, &traced.from, &traced.to, &course, traced.fits[tolerance].shape.clone(), &mut self.random_bytes)
        else {
            return;
        };
        self.replace_without_undo(edited);
        self.mark_moved_gaps(&traced.leg, &replacement);
        traced.replacement = replacement;
        traced.tolerance = tolerance;
        self.traced = Some(traced);
    }

    pub fn order_label(&self, id: &CourseControlID) -> String {
        let view = self.view();
        let row = view.shown_course.as_ref().and_then(|shown| control_list(&self.event, shown).into_iter().find(|row| &row.id == id));
        match row {
            Some(row) => end_label(&row),
            None => self.label_of(id),
        }
    }

    pub fn trace_heading(&self) -> String {
        let Some(traced) = &self.traced else { return String::new() };
        format!("レッグ {} → {} をなぞった形にしました", self.order_label(&traced.leg.from), self.order_label(&traced.leg.to))
    }

    pub fn trace_tolerance_title(&self, tolerance: TraceTolerance) -> String {
        let Some(traced) = &self.traced else { return tolerance.title().to_string() };
        format!("{}・{} 点", tolerance.title(), traced.fits[tolerance].bends.len())
    }

    pub fn trace_summary(&self) -> String {
        let Some(traced) = &self.traced else { return String::new() };
        let fit = &traced.fits[traced.tolerance];
        let print_scale = self.course().map_or(self.event.map_scale, |course| course.print_scale) as f64;
        let printed = fit.max_deviation() * self.event.map_scale as f64 / print_scale;
        format!("曲げ点 {}・ずれ 最大 {:.1} mm（印刷で）", fit.bends.len(), printed)
    }

    pub fn trace_notices(&self) -> Option<TraceNotices> {
        let replacement = &self.traced.as_ref()?.replacement;
        let mut line = Vec::new();
        let mut detail = Vec::new();
        if replacement.gaps_before > 0 {
            line.push(format!("切れ目 {} つを移しました", replacement.gaps_before));
            let merged = if replacement.merged_gaps() { "（1 つにまとめました）" } else { "" };
            detail.push(format!("切れ目 {} つを新しい道に移しました。位置を確かめてください{merged}", replacement.gaps_before));
        }
        if replacement.widened_mark {
            line.push("マークをレッグ全体に".to_string());
            detail.push("マークの範囲をレッグ全体にしました".to_string());
        }
        if replacement.other_courses > 0 {
            line.push(format!("ほかに {} コースで使用", replacement.other_courses));
            detail.push(format!("ほかに {} コースでも使っているレッグです", replacement.other_courses));
        }
        (!line.is_empty()).then(|| TraceNotices { line: line.join("・"), detail: detail.join("\n") })
    }
}
