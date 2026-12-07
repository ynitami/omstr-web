use omstr_model::primitives::{MapPoint, MapRect};

use super::custom::{moved_custom_object, moved_custom_vertex};
use super::DocumentState;
use crate::event_editing::set_print_area;
use super::map_windows::edited_print_area;
use crate::later_stage::{LaterCall, LaterTrigger, Outcome};
use crate::leg_editing::{bend_leg, pull_bend};
use crate::map_press::{map_per_point, Gesture, PendingPress, PressInput, PrintAreaHit, DRAG_THRESHOLD_POINTS};
use crate::picking::{CourseView, Selection};
use crate::press_rules::{PressAction, PressGesture, PressTarget};
use crate::tool::{MaskShapeKind, Tool};

impl DocumentState {
    pub fn press_down(&mut self, input: &PressInput) {
        let pending = self.begin_press(input);
        self.pending_press = Some(pending);
        self.gesture = None;
    }

    pub fn press_moved(&mut self, point: MapPoint) {
        if self.gesture.is_none() {
            let Some(pending) = self.pending_press.clone() else { return };
            if pending.point.distance(&point) < DRAG_THRESHOLD_POINTS * map_per_point(pending.tolerance) {
                return;
            }
            let gesture = self.start_drag(&pending);
            self.gesture = Some(gesture);
            self.pending_press = None;
        }
        let Some(gesture) = self.gesture.take() else { return };
        let gesture = self.dragged(gesture, point);
        self.gesture = Some(gesture);
    }

    pub fn press_up(&mut self) -> Outcome {
        let outcome = if let Some(gesture) = self.gesture.take() {
            self.released(gesture)
        } else if let Some(pending) = self.pending_press.take() {
            self.release_click(&pending)
        } else {
            Outcome::Done
        };
        self.pending_press = None;
        self.gesture = None;
        outcome
    }

    pub fn start_drag(&mut self, pending: &PendingPress) -> Gesture {
        let gesture = self.in_one_operation(|state| state.start_gesture(pending));
        self.lightens_white = self.stage == crate::press_rules::Stage::WhiteAndSpecial && gesture.bends_leg();
        gesture
    }

    fn start_gesture(&mut self, pending: &PendingPress) -> Gesture {
        let action = self.press(pending, PressGesture::Drag).action();
        self.start_gesture_for(action, pending)
    }

    pub fn start_gesture_for(&mut self, action: PressAction, pending: &PendingPress) -> Gesture {
        match action {
            PressAction::Draw => self.start_drawing(pending),
            PressAction::Move => self.start_move(pending),
            PressAction::Reshape => self.start_reshape(pending),
            PressAction::Marquee => Gesture::Marquee { start: pending.point, current: pending.point },
            PressAction::Duplicate => self.start_duplicate(pending),
            PressAction::AddBend if pending.plus.is_some() => {
                let (Some(picked @ Selection::Leg { .. }), Some(plus)) = (pending.picked.clone(), pending.plus) else { return Gesture::Pan };
                if !self.keeps_card_while_bending() {
                    self.set_card(None);
                }
                self.set_selection(Some(picked.clone()));
                self.begin_preview();
                Gesture::AddBend { selection: picked, grabbed: plus.position, start: pending.point, base: self.event.clone() }
            }
            PressAction::Trace => self.start_trace(pending),
            PressAction::ContinueTrace => self.continue_trace(pending),
            PressAction::AddBend | PressAction::EditLeg => {
                let Some(picked @ Selection::Leg { .. }) = pending.picked.clone() else { return Gesture::Pan };
                let Some((from, to)) = picked.leg().and_then(|(from, to)| self.view().leg_controls(from, to)) else { return Gesture::Pan };
                self.set_card(None);
                self.set_selection(Some(picked));
                self.begin_preview();
                Gesture::BendLeg { from, to, grabbed: pending.point, base: self.event.clone() }
            }
            PressAction::Place
            | PressAction::AddToCourse
            | PressAction::AddVertex
            | PressAction::FinishDrawing
            | PressAction::CloseDrawing
            | PressAction::SelectAndOpenCard
            | PressAction::Select
            | PressAction::InsertBend
            | PressAction::Pan
            | PressAction::ToggleInSelection
            | PressAction::CloseCard
            | PressAction::Deselect
            | PressAction::OtherStageCard(_)
            | PressAction::SectionCard(_)
            | PressAction::ShowBranch
            | PressAction::SelectWindow
            | PressAction::Nothing(_) => {
                if self.tool == Tool::Curve {
                    if let Some(refusal) = self.view().overview_trace_refusal(pending.point, pending.tolerance) {
                        self.press_note = Some(refusal.reason().to_string());
                    }
                }
                Gesture::Pan
            }
        }
    }

    fn start_drawing(&mut self, pending: &PendingPress) -> Gesture {
        match self.tool.clone() {
            Tool::PrintArea => Gesture::PrintArea { start: pending.point, current: pending.point },
            Tool::MaskEdit(_, shape @ (MaskShapeKind::Circle | MaskShapeKind::Rectangle)) => {
                if self.mask_editable_course_id().is_none() {
                    return Gesture::Pan;
                }
                Gesture::MaskShape { shape, start: pending.point, current: pending.point }
            }
            Tool::MaskEdit(_, MaskShapeKind::Polygon)
            | Tool::Select
            | Tool::Add(_)
            | Tool::Curve
            | Tool::Gap
            | Tool::MarkedRoute
            | Tool::Special(_)
            | Tool::DescriptionTable
            | Tool::Register
            | Tool::GeoreferencePoint
            | Tool::Custom(_, _)
            | Tool::Window => {
                if !self.tool.draws_by_vertices() {
                    return Gesture::Pan;
                }
                if !self.is_drawing() {
                    self.add_vertex_if_editable(pending.point, pending.tolerance, 1, LaterTrigger::Drag(PressAction::Draw));
                }
                Gesture::Vertex { current: pending.point, tolerance: pending.tolerance }
            }
        }
    }

    fn start_move(&mut self, pending: &PendingPress) -> Gesture {
        self.set_card(None);
        if let (PressTarget::WindowCenter, Some(hit)) = (pending.target, &pending.window) {
            return self.start_map_window_drag(hit, PressTarget::WindowCenter, pending.point);
        }
        if let (PressTarget::PrintFrame, Some(hit)) = (pending.target, pending.print_area_hit) {
            return self.start_print_area_edit(hit, pending.point, pending.editable_print_area);
        }
        if pending.target == PressTarget::DescriptionTable {
            return self.start_description_move(pending.point);
        }
        if let (PressTarget::CustomObject, Some(id)) = (pending.target, pending.custom_object.clone()) {
            self.set_selection(None);
            self.selected_custom_object = Some(id.clone());
            self.begin_preview();
            return Gesture::CustomMove { id, start: pending.point, base: self.event.clone() };
        }
        let Some(picked) = pending.picked.clone() else { return Gesture::Pan };
        if self.group.contains(&picked) {
            self.begin_preview();
            return Gesture::MoveGroup { group: self.group.clone(), start: pending.point, base: self.event.clone() };
        }
        self.selected_custom_object = None;
        self.set_selection(Some(picked.clone()));
        self.begin_preview();
        Gesture::Move { selection: picked, start: pending.point, base: self.event.clone() }
    }

    fn start_reshape(&mut self, pending: &PendingPress) -> Gesture {
        if !self.keeps_card_while_bending() {
            self.set_card(None);
        }
        if let (PressTarget::WindowEdge, Some(hit)) = (pending.target, &pending.window) {
            return self.start_map_window_drag(hit, PressTarget::WindowEdge, pending.point);
        }
        if let (PressTarget::PrintHandle, Some(hit)) = (pending.target, pending.print_area_hit) {
            return self.start_print_area_edit(hit, pending.point, pending.editable_print_area);
        }
        if let (Some(id), Some(vertex)) = (pending.custom_object.clone(), pending.custom_vertex) {
            self.begin_preview();
            return Gesture::CustomVertex { id, vertex, base: self.event.clone() };
        }
        let Some(picked) = pending.picked.clone() else { return Gesture::Pan };
        self.set_selection(Some(picked.clone()));
        self.begin_preview();
        match picked {
            Selection::Handle { .. } => {
                Gesture::Reshape { selection: picked, start: pending.point, base: self.event.clone(), keeping_smooth: !pending.breaking_smooth }
            }
            Selection::Control(_) | Selection::PoolControl(_) | Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Special(_) => {
                Gesture::Move { selection: picked, start: pending.point, base: self.event.clone() }
            }
        }
    }

    pub fn dragged(&mut self, gesture: Gesture, point: MapPoint) -> Gesture {
        let course = self.course_id.clone();
        let edited = match &gesture {
            Gesture::Trace => {
                self.trace_dragged(point);
                None
            }
            Gesture::Pan | Gesture::Later(_) => None,
            Gesture::Move { selection, start, base } => {
                let view = CourseView::with(base, course.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls);
                view.dragged(selection, *start, point, true, &mut self.random_bytes).ok()
            }
            Gesture::AddBend { selection, grabbed, start, base } => {
                let view = CourseView::with(base, course.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls);
                match (selection.leg().and_then(|(from, to)| view.leg_controls(from, to)), &course) {
                    (Some((a, b)), Some(course)) => {
                        let mut edited = base.clone();
                        pull_bend(&mut edited, &a, &b, course, *grabbed, *grabbed + (point - *start), &mut self.random_bytes).ok().map(|_| edited)
                    }
                    _ => None,
                }
            }
            Gesture::MoveGroup { group, start, base } => {
                let view = CourseView::with(base, course.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls);
                view.dragged_group(group, *start, point).ok()
            }
            Gesture::Duplicate { draft, start } => Some(draft.dragged(point - *start)),
            Gesture::Reshape { selection, start, base, keeping_smooth } => {
                let view = CourseView::with(base, course.as_ref(), self.course_display, self.preferred_variation.as_ref(), self.shows_pool_controls);
                view.dragged(selection, *start, point, *keeping_smooth, &mut self.random_bytes).ok()
            }
            Gesture::BendLeg { from, to, grabbed, base } => course.as_ref().and_then(|course| {
                let mut edited = base.clone();
                bend_leg(&mut edited, from, to, course, *grabbed, point, &mut self.random_bytes).ok().map(|_| edited)
            }),
            Gesture::CustomMove { id, start, base } => moved_custom_object(base, id, *start, point),
            Gesture::CustomVertex { id, vertex, base } => moved_custom_vertex(base, id, *vertex, point),
            Gesture::PrintAreaEdit { hit, area, start, base } => self.previewed_print_area(edited_print_area(*hit, area, *start, point), base),
            Gesture::DescriptionMove { start, base } => self.previewed_descriptions(point.x - start.x, point.y - start.y, base),
            Gesture::WindowCenter { sheet, window, start, center } => self.dragged_map_window_center(sheet, window, *start, *center, point),
            Gesture::WindowEdge { sheet, window, horizontal } => self.dragged_map_window_edge(sheet, window, *horizontal, point),
            Gesture::Marquee { .. } | Gesture::PrintArea { .. } | Gesture::MaskShape { .. } | Gesture::Vertex { .. } => None,
        };
        if let Some(edited) = edited {
            self.preview(edited);
        }
        match gesture {
            Gesture::Marquee { start, .. } => Gesture::Marquee { start, current: point },
            Gesture::PrintArea { start, .. } => Gesture::PrintArea { start, current: point },
            Gesture::MaskShape { shape, start, .. } => Gesture::MaskShape { shape, start, current: point },
            Gesture::Vertex { tolerance, .. } => Gesture::Vertex { current: point, tolerance },
            other @ (Gesture::Pan
            | Gesture::Move { .. }
            | Gesture::MoveGroup { .. }
            | Gesture::Duplicate { .. }
            | Gesture::Reshape { .. }
            | Gesture::AddBend { .. }
            | Gesture::BendLeg { .. }
            | Gesture::Trace
            | Gesture::CustomMove { .. }
            | Gesture::CustomVertex { .. }
            | Gesture::PrintAreaEdit { .. }
            | Gesture::DescriptionMove { .. }
            | Gesture::WindowCenter { .. }
            | Gesture::WindowEdge { .. }
            | Gesture::Later(_)) => other,
        }
    }

    pub fn released(&mut self, gesture: Gesture) -> Outcome {
        self.lightens_white = false;
        self.in_one_operation(|state| state.release_gesture(gesture))
    }

    fn release_gesture(&mut self, gesture: Gesture) -> Outcome {
        match gesture {
            Gesture::Pan => {}
            Gesture::Move { selection, .. } => match selection {
                Selection::Bend { .. } => self.commit_preview("曲げ点を動かす"),
                Selection::Control(_) | Selection::PoolControl(_) | Selection::Number(_) | Selection::Leg { .. } | Selection::Handle { .. } | Selection::Special(_) => {
                    self.commit_preview("移動")
                }
            },
            Gesture::MoveGroup { group, .. } => {
                self.commit_preview(&format!("{} 個を動かす", group.count()));
                self.set_card(Some(crate::map_press::MapCard::Group));
            }
            Gesture::Duplicate { draft, .. } => {
                self.commit_preview("複製");
                self.open_card_on(draft.copy);
            }
            Gesture::Marquee { start, current } => {
                let rect = rect_between(start, current);
                let found = self.view().members_in(&rect, self.stage);
                self.add_to_selection(&found);
            }
            Gesture::Reshape { .. } => self.commit_preview("方向線を動かす"),
            Gesture::AddBend { .. } | Gesture::BendLeg { .. } => self.commit_preview("レッグを曲げる"),
            Gesture::PrintArea { start, current } => {
                let Some(id) = self.course_id.clone() else { return Outcome::Done };
                let rect = rect_between(start, current);
                if rect.max_x - rect.min_x <= 1.0 || rect.max_y - rect.min_y <= 1.0 {
                    return Outcome::Done;
                }
                self.perform("印刷範囲を決める", |event, _| set_print_area(event, Some(rect), &id));
            }
            Gesture::MaskShape { shape, start, current } => {
                let (Tool::MaskEdit(operation, _), Some(drawn)) = (self.tool.clone(), shape.shape(start, current)) else { return Outcome::Done };
                self.add_drawn_mask_edit(operation, drawn);
            }
            Gesture::PrintAreaEdit { hit: PrintAreaHit::Inside, .. } => self.commit_preview("印刷範囲を動かす"),
            Gesture::PrintAreaEdit { .. } => self.commit_preview("印刷範囲の大きさを変える"),
            Gesture::DescriptionMove { .. } => self.commit_preview("定義表を動かす"),
            Gesture::WindowCenter { .. } => self.commit_preview("見せる所を動かす"),
            Gesture::WindowEdge { .. } => self.commit_preview("窓の大きさを変える"),
            Gesture::Vertex { current, tolerance } => return self.add_vertex(current, tolerance, 1, LaterTrigger::Release),
            Gesture::Trace => return self.trace_released(),
            Gesture::CustomMove { .. } => self.commit_preview("オブジェクトを動かす"),
            Gesture::CustomVertex { .. } => self.commit_preview("オブジェクトの頂点を動かす"),
            Gesture::Later(call) => return Outcome::Later(LaterCall::new(LaterTrigger::Release, call.work)),
        }
        Outcome::Done
    }

}

fn rect_between(start: MapPoint, current: MapPoint) -> MapRect {
    MapRect::new(start.x.min(current.x), start.y.min(current.y), start.x.max(current.x), start.y.max(current.y))
}
