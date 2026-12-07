use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseID, MarkedSpan};
use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::event_editing::{add_control, add_special_symbol};
use crate::fork_editing::{insert_at, location_of, ElementLocation};
use crate::insertion_anchor::{anchor_after, anchor_before, location_of_anchor};
use crate::later_stage::{LaterCall, LaterTrigger, LaterWork, Outcome};
use omstr_model::course_mask::MaskShape;
use crate::leg_editing::{add_bend, add_gap, bends, set_marked_route};
use crate::leg_handles::toggle_smooth_bend;
use crate::leg_plus::{leg_pluses, LegPlus};
use crate::map_press::{
    map_per_point, CardSubject, MapCard, PendingPress, PressInput, PrintAreaHit, PAPER_GAP_MILLIMETRES, PICK_TOLERANCE_POINTS,
};
use crate::mask_ranges::{leg_leaves_main_line, mask_section_holding};
use crate::pick_order::{MapPick, PickContext};
use crate::picking::Selection;
use crate::press_rules::{Press, PressAction, PressGesture, PressModifiers, PressTarget, Stage};
use crate::tool::{MaskShapeKind, SpecialSymbols, Tool};

impl DocumentState {
    pub fn is_drawing(&self) -> bool {
        self.tool.draws_by_vertices() && !self.pending_points.is_empty()
    }

    pub fn shows_leg_grips(&self) -> bool {
        match self.stage {
            Stage::Course => self.tool == Tool::Select || self.tool == Tool::Curve,
            Stage::WhiteAndSpecial => self.tool == Tool::Select,
            Stage::Map | Stage::Output => false,
        }
    }

    pub fn controls_first(&self) -> bool {
        self.stage == Stage::Course && self.tool == Tool::Curve
    }

    pub fn keeps_card_while_bending(&self) -> bool {
        self.stage == Stage::WhiteAndSpecial
    }

    pub fn mask_editable_course_id(&self) -> Option<CourseID> {
        let course = self.course()?;
        if self.view().shows_overview {
            return None;
        }
        Some(course.id.clone())
    }

    pub fn selected_leg(&self) -> Option<(ControlID, ControlID)> {
        let (from, to) = self.selection.as_ref()?.leg()?;
        self.view().leg_controls(from, to)
    }

    pub fn drawn_bends(&self) -> Vec<MapPoint> {
        if !self.shows_leg_grips() {
            return Vec::new();
        }
        let (Some((a, b)), Some(course)) = (self.selected_leg(), self.course_id.as_ref()) else { return Vec::new() };
        bends(&self.event, &a, &b, course)
    }

    pub fn leg_pluses(&self, map_per_point: f64) -> Vec<LegPlus> {
        if !self.shows_leg_grips() {
            return Vec::new();
        }
        let (Some((a, b)), Some(course)) = (self.selected_leg(), self.course_id.as_ref()) else { return Vec::new() };
        let circles: Vec<_> = self.view().control_circles(PICK_TOLERANCE_POINTS * map_per_point).into_iter().map(|shown| shown.circle).collect();
        leg_pluses(&self.event, &a, &b, course, map_per_point, &circles)
    }

    pub fn kept_trace_end(&self) -> Option<MapPoint> {
        if self.stage == Stage::Course && self.tool == Tool::Curve {
            self.kept_trace.as_ref().and_then(|trace| trace.points.last().copied())
        } else {
            None
        }
    }

    pub fn pick_context(&self, tolerance: f64) -> PickContext {
        let map_per_point = map_per_point(tolerance);
        PickContext {
            map_per_point,
            tolerance,
            selected: if self.shows_leg_grips() { self.selection.clone() } else { None },
            pluses: self.leg_pluses(map_per_point),
            trace_end: self.kept_trace_end(),
            controls_first: self.controls_first(),
        }
    }

    pub fn pick_in_order(&self, point: MapPoint, tolerance: f64) -> Option<MapPick> {
        let context = self.pick_context(tolerance);
        self.view().pick_in_order(point, &context, |_| true)
    }

    pub fn pick(&self, point: MapPoint, tolerance: f64) -> Option<Selection> {
        self.pick_in_order(point, tolerance).and_then(|pick| pick.selection().cloned())
    }

    pub fn begin_press(&mut self, input: &PressInput) -> PendingPress {
        self.begin_press_quietly(input, false)
    }

    pub(super) fn begin_press_quietly(&mut self, input: &PressInput, quietly: bool) -> PendingPress {
        if !quietly {
            self.press_note = None;
        }
        let hits = &input.hits;
        if self.stage == Stage::Output {
            let window = hits.window_handle.clone().or_else(|| hits.window_tag.clone().map(|hit| (hit, PressTarget::WindowTag)));
            if let Some((hit, target)) = window {
                let mut pending = PendingPress::new(input, target);
                pending.window = Some(hit);
                return pending;
            }
        }
        if let Some(tag) = &hits.split_tag {
            let mut pending = PendingPress::new(input, PressTarget::SplitTag);
            pending.picked = Some(Selection::Control(tag.clone()));
            return pending;
        }
        let print_area_hit = hits.print_area;
        let on_description_table = print_area_hit.is_none() && hits.description_table;
        let topmost = print_area_hit.is_some() || on_description_table;
        let custom_vertex = if !topmost && self.tool == Tool::Select { self.custom_object_vertex(input.point, input.tolerance) } else { None };
        let map_pick = if !topmost && custom_vertex.is_none() { self.pick_in_order(input.point, input.tolerance) } else { None };
        let plus = match &map_pick {
            Some(MapPick::Plus(plus)) => Some(*plus),
            Some(MapPick::Picked(_)) | Some(MapPick::TraceEnd) | None => None,
        };
        let picked = if plus.is_none() {
            map_pick.as_ref().and_then(MapPick::selection).cloned()
        } else {
            self.selection.as_ref().and_then(Selection::leg).map(|(from, to)| Selection::Leg { from: from.clone(), to: to.clone() })
        };
        let custom_object = if custom_vertex.is_some() {
            self.selected_custom_object.clone()
        } else if !topmost && map_pick.is_none() {
            hits.custom_object.clone()
        } else {
            None
        };
        let other_branch = if map_pick.is_none() && custom_object.is_none() && custom_vertex.is_none() && self.stage == Stage::Course && !self.is_drawing() {
            self.view().other_branch_at(input.point, input.tolerance)
        } else {
            None
        };
        let mut target = match print_area_hit {
            Some(hit) => press_target_of(hit),
            None if on_description_table => PressTarget::DescriptionTable,
            None => self.press_target(input.point, input.tolerance, picked.as_ref(), plus.is_some(), custom_object.is_some(), custom_vertex.is_some(), other_branch.is_some()),
        };
        let window_line = if target == PressTarget::Empty && self.stage == Stage::Output { hits.window_line.clone() } else { None };
        if window_line.is_some() {
            target = PressTarget::WindowLine;
        }
        if map_pick == Some(MapPick::TraceEnd) {
            target = PressTarget::TraceEnd;
        } else if !quietly && !input.modifiers.contains(PressModifiers::SPACE) {
            self.kept_trace = None;
        }
        let mut pending = PendingPress::new(input, target);
        pending.picked = picked;
        pending.custom_object = custom_object;
        pending.custom_vertex = custom_vertex;
        pending.other_branch = other_branch;
        pending.print_area_hit = print_area_hit;
        pending.editable_print_area = hits.editable_print_area;
        pending.window = window_line;
        pending.plus = plus;
        pending
    }

    fn press_target(
        &self,
        point: MapPoint,
        tolerance: f64,
        picked: Option<&Selection>,
        plus: bool,
        custom_object: bool,
        custom_vertex: bool,
        other_branch: bool,
    ) -> PressTarget {
        if self.is_drawing() {
            if self.pending_points.len() >= 2 && self.pending_points.last().is_some_and(|last| last.distance(&point) <= tolerance) {
                return PressTarget::LastVertex;
            }
            if self.pending_points.len() >= 3 && self.pending_points[0].distance(&point) <= tolerance {
                return PressTarget::FirstVertex;
            }
            return PressTarget::Empty;
        }
        if custom_vertex {
            return PressTarget::CustomVertex;
        }
        if plus {
            return PressTarget::LegPlus;
        }
        match picked {
            Some(Selection::Control(_)) => PressTarget::Control,
            Some(Selection::Number(_)) => PressTarget::Number,
            Some(Selection::PoolControl(_)) => PressTarget::PoolControl,
            Some(Selection::Leg { .. }) => PressTarget::Leg,
            Some(Selection::Bend { .. }) => PressTarget::Bend,
            Some(Selection::Handle { .. }) => PressTarget::Handle,
            Some(Selection::Special(_)) => PressTarget::Special,
            None if custom_object => PressTarget::CustomObject,
            None if other_branch => PressTarget::OtherBranch,
            None => PressTarget::Empty,
        }
    }

    pub fn press(&self, pending: &PendingPress, gesture: PressGesture) -> Press {
        let leg = pending.picked.as_ref().and_then(Selection::leg);
        let mut press = Press::new(self.stage, self.tool.press_tool(), pending.target, gesture);
        press.modifiers = pending.modifiers;
        press.card_open = self.card.is_some();
        press.drawing = self.is_drawing();
        press.all_controls = self.course().is_none();
        press.section_selected = self.selected_mask_section.is_some();
        if let Some((from, to)) = leg {
            press.leg_touches_section = self.mask_section_touches(from, to);
            press.leg_inside_section = self.leg_inside_section(from, to);
            press.leg_off_main_line = self.course().is_some_and(|course| leg_leaves_main_line(course, from, to));
            press.leg_has_bends = match (self.view().leg_controls(from, to), self.course_id.as_ref()) {
                (Some((a, b)), Some(course)) => !bends(&self.event, &a, &b, course).is_empty(),
                _ => false,
            };
        }
        press
    }

    fn mask_section_touches(&self, from: &CourseControlID, to: &CourseControlID) -> bool {
        let Some(id) = &self.selected_mask_section else { return false };
        let Some(section) = self.course().and_then(|course| course.mask.as_ref()).and_then(|mask| mask.sections.iter().find(|section| &section.id == id)) else {
            return false;
        };
        to == &section.first || from == &section.last
    }

    pub fn leg_inside_section(&self, from: &CourseControlID, to: &CourseControlID) -> bool {
        if self.mask_editable_course_id().is_none() {
            return false;
        }
        self.course().is_some_and(|course| mask_section_holding(course, from, to).is_some())
    }

    pub fn release_click(&mut self, pending: &PendingPress) -> Outcome {
        self.clear_mask_list();
        self.in_one_operation(|state| {
            if pending.click_count < 2 {
                state.just_inserted_bend = None;
            }
            let action = state.press(pending, PressGesture::Click).action();
            state.perform_click(action, pending)
        })
    }

    pub fn click(&mut self, input: &PressInput) -> Outcome {
        let pending = self.begin_press(input);
        self.release_click(&pending)
    }

    pub fn perform_click(&mut self, action: PressAction, pending: &PendingPress) -> Outcome {
        match action {
            PressAction::Place => return self.place_with_tool(pending.point, action),
            PressAction::AddToCourse => self.place(ControlKind::Control, pending.point, pending.picked.clone()),
            PressAction::AddVertex | PressAction::FinishDrawing | PressAction::CloseDrawing => {
                return self.add_vertex_if_editable(pending.point, pending.tolerance, pending.click_count, LaterTrigger::Click(action));
            }
            PressAction::SelectAndOpenCard => self.open_card_on_pending(pending),
            PressAction::Select => self.select_without_card(pending),
            PressAction::EditLeg => self.edit_leg_on_press(pending),
            PressAction::CloseCard | PressAction::Deselect => {
                self.close_card();
                if self.stage == Stage::Output {
                    self.selected_window = None;
                }
            }
            PressAction::SelectWindow => {
                if let Some(hit) = pending.window.clone() {
                    return self.select_window_on_map(&hit, None).map_or(Outcome::Done, Outcome::Opened);
                }
            }
            PressAction::OtherStageCard(owner) => {
                if let Some(subject) = subject_of(pending) {
                    self.set_selection(None);
                    self.selected_custom_object = None;
                    self.set_card(Some(MapCard::OtherStage(owner, subject)));
                }
            }
            PressAction::SectionCard(button) => {
                if let Some((from, to)) = pending.picked.as_ref().and_then(Selection::leg) {
                    let (from, to) = (from.clone(), to.clone());
                    self.set_selection(Some(Selection::Leg { from: from.clone(), to: to.clone() }));
                    self.set_card(Some(MapCard::Section { from, to, button }));
                }
            }
            PressAction::ShowBranch => {
                if let Some(branch) = pending.other_branch.clone() {
                    self.close_card();
                    self.place_into(&branch);
                }
            }
            PressAction::ToggleInSelection => {
                if let Some(picked) = pending.picked.clone() {
                    self.toggle_in_selection(picked);
                }
            }
            PressAction::InsertBend => {
                if let Some(plus) = pending.plus {
                    self.insert_bend(plus.position);
                }
            }
            PressAction::Nothing(refusal) => self.press_note = Some(refusal.reason().to_string()),
            PressAction::Draw
            | PressAction::Move
            | PressAction::Reshape
            | PressAction::AddBend
            | PressAction::Pan
            | PressAction::Marquee
            | PressAction::Duplicate
            | PressAction::Trace
            | PressAction::ContinueTrace => {}
        }
        Outcome::Done
    }

    pub fn place_with_tool(&mut self, point: MapPoint, action: PressAction) -> Outcome {
        match self.tool.clone() {
            Tool::Add(kind) => {
                if self.view().shows_overview {
                    return Outcome::Done;
                }
                self.place(kind, point, None);
            }
            Tool::Special(_) => {
                self.pending_points = vec![point];
                self.finish_pending_symbol(LaterTrigger::Click(action));
            }
            Tool::Custom(symbol, _) => self.place_custom_object(&symbol, &[point]),
            Tool::Register => return Outcome::Later(LaterCall::new(LaterTrigger::Click(action), LaterWork::RegistrationClick)),
            Tool::GeoreferencePoint => self.pending_georeference_point = Some(point),
            Tool::Select
            | Tool::Curve
            | Tool::Gap
            | Tool::MarkedRoute
            | Tool::PrintArea
            | Tool::DescriptionTable
            | Tool::MaskEdit(_, _)
            | Tool::Window => return Outcome::Done,
        }
        self.finish_one_shot();
        Outcome::Done
    }

    pub fn finish_pending_symbol(&mut self, _trigger: LaterTrigger) -> Outcome {
        match self.tool.clone() {
            Tool::MaskEdit(operation, MaskShapeKind::Polygon) => {
                if self.pending_points.len() < 3 {
                    return Outcome::Done;
                }
                let points = std::mem::take(&mut self.pending_points);
                self.add_drawn_mask_edit(operation, MaskShape::Polygon(points));
                Outcome::Done
            }
            Tool::Custom(symbol, shape) => {
                if self.pending_points.len() < shape.minimum_points() {
                    return Outcome::Done;
                }
                let points = std::mem::take(&mut self.pending_points);
                self.place_custom_object(&symbol, &points);
                Outcome::Done
            }
            Tool::Special(symbol) => {
                if self.pending_points.len() < SpecialSymbols::minimum_points(symbol) {
                    return Outcome::Done;
                }
                let points = std::mem::take(&mut self.pending_points);
                let name = format!("{}を置く", SpecialSymbols::label(symbol));
                self.perform(&name, |event, random_bytes| {
                    add_special_symbol(event, symbol, points, None, random_bytes);
                    Ok(())
                });
                Outcome::Done
            }
            Tool::MaskEdit(_, MaskShapeKind::Circle | MaskShapeKind::Rectangle)
            | Tool::Select
            | Tool::Add(_)
            | Tool::Curve
            | Tool::Gap
            | Tool::MarkedRoute
            | Tool::PrintArea
            | Tool::DescriptionTable
            | Tool::Register
            | Tool::GeoreferencePoint
            | Tool::Window => Outcome::Done,
        }
    }

    pub fn return_key(&mut self) -> Outcome {
        self.in_one_operation(|state| state.finish_pending_symbol(LaterTrigger::ReturnKey))
    }

    pub(super) fn add_vertex_if_editable(&mut self, point: MapPoint, tolerance: f64, click_count: u32, trigger: LaterTrigger) -> Outcome {
        if matches!(self.tool, Tool::MaskEdit(_, _)) && self.mask_editable_course_id().is_none() {
            return Outcome::Done;
        }
        self.add_vertex(point, tolerance, click_count, trigger)
    }

    pub(super) fn add_vertex(&mut self, point: MapPoint, tolerance: f64, click_count: u32, trigger: LaterTrigger) -> Outcome {
        let closes = self.tool.press_tool() == crate::press_rules::PressTool::VertexArea;
        if closes && self.pending_points.len() >= 3 && self.pending_points[0].distance(&point) <= tolerance {
            return self.finish_pending_symbol(trigger);
        }
        if let Some(last) = self.pending_points.last() {
            if last.distance(&point) <= tolerance {
                if click_count >= 2 || (!closes && self.pending_points.len() >= 2) {
                    return self.finish_pending_symbol(trigger);
                }
                return Outcome::Done;
            }
        }
        self.pending_points.push(point);
        if click_count >= 2 {
            return self.finish_pending_symbol(trigger);
        }
        Outcome::Done
    }

    pub fn cancel_drawing(&mut self) {
        self.pending_points.clear();
    }

    pub(super) fn open_card_on_pending(&mut self, pending: &PendingPress) {
        if let Some(picked) = pending.picked.clone() {
            self.open_card_on(picked);
        } else if let Some(id) = pending.custom_object.clone() {
            self.set_selection(None);
            self.selected_custom_object = Some(id);
            self.set_card(Some(MapCard::Selection));
        }
    }

    pub fn open_card_on(&mut self, picked: Selection) {
        self.selected_custom_object = None;
        self.description_field = None;
        self.set_selection(Some(picked.clone()));
        if let Some(anchor) = self.course().and_then(|course| anchor_after(&self.event, &picked, course)) {
            self.insertion_target = Some(anchor);
        }
        self.set_card(Some(MapCard::Selection));
    }

    fn select_without_card(&mut self, pending: &PendingPress) {
        let just_inserted = self.just_inserted_bend.take();
        if pending.click_count == 2 && pending.picked != just_inserted {
            if let Some(Selection::Bend { from, to, index }) = &pending.picked {
                if let (Some((a, b)), Some(course)) = (self.view().leg_controls(from, to), self.course_id.clone()) {
                    let index = *index;
                    self.perform("角とスムーズを切り替える", |event, random_bytes| toggle_smooth_bend(event, &a, &b, &course, index, random_bytes));
                }
            }
        }
        self.set_selection(pending.picked.clone());
        if !self.keeps_card_while_bending() {
            self.set_card(None);
        }
    }

    fn edit_leg_on_press(&mut self, pending: &PendingPress) {
        let Some(picked @ Selection::Leg { .. }) = pending.picked.clone() else { return };
        let Some((from, to)) = picked.leg().map(|(from, to)| (from.clone(), to.clone())) else { return };
        let Some((a, b)) = self.view().leg_controls(&from, &to) else { return };
        match self.tool {
            Tool::Gap => {
                let Some(distance) = self.view().distance_along_leg(&from, &to, pending.point) else { return };
                let Some(course) = self.course() else { return };
                let length = PAPER_GAP_MILLIMETRES * course.print_scale as f64 / self.event.map_scale as f64;
                let course = course.id.clone();
                self.perform("線を切る", |event, random_bytes| add_gap(event, &a, &b, &course, distance, length, random_bytes));
            }
            Tool::MarkedRoute => {
                let Some(course) = self.course_id.clone() else { return };
                let marked = self.event.leg(&a, &b, &course).is_some_and(|leg| leg.marked_route.is_some());
                let name = if marked { "マークトルートを外す" } else { "マークトルートにする" };
                let span = if marked { None } else { Some(MarkedSpan::WHOLE_LEG) };
                self.perform(name, |event, random_bytes| set_marked_route(event, &a, &b, &course, span, random_bytes));
            }
            Tool::Select
            | Tool::Add(_)
            | Tool::Curve
            | Tool::Special(_)
            | Tool::PrintArea
            | Tool::DescriptionTable
            | Tool::Register
            | Tool::GeoreferencePoint
            | Tool::MaskEdit(_, _)
            | Tool::Custom(_, _)
            | Tool::Window => {}
        }
        self.set_selection(Some(picked));
        self.set_card(None);
    }

    pub fn insert_bend(&mut self, point: MapPoint) {
        let Some((from, to)) = self.selection.as_ref().and_then(Selection::leg).map(|(from, to)| (from.clone(), to.clone())) else { return };
        let (Some((a, b)), Some(course)) = (self.view().leg_controls(&from, &to), self.course_id.clone()) else { return };
        let mut index = None;
        self.perform("曲げ点を足す", |event, random_bytes| {
            index = Some(add_bend(event, &a, &b, &course, point, random_bytes)?);
            Ok(())
        });
        let Some(index) = index else { return };
        let bend = Selection::Bend { from, to, index };
        self.set_selection(Some(bend.clone()));
        self.just_inserted_bend = Some(bend);
        if !self.keeps_card_while_bending() {
            self.set_card(None);
        }
    }

    pub fn place(&mut self, kind: ControlKind, point: MapPoint, picked: Option<Selection>) {
        let location = self.course().map(|course| location_of_anchor(&self.event, self.insertion_target.as_ref(), course));
        let mut inserted = None;
        let name = format!("{}を置く", Tool::Add(kind).label());
        self.perform(&name, |event, random_bytes| {
            let control = match &picked {
                Some(Selection::PoolControl(id)) => id.clone(),
                Some(_) | None => add_control(event, kind, point, None, random_bytes),
            };
            if let Some(location) = &location {
                inserted = Some(insert_at(event, &control, location, random_bytes)?);
            }
            Ok(())
        });
        self.set_card(None);
        self.set_selection(None);
        let (Some(inserted), Some(course)) = (inserted, self.course_id.clone()) else { return };
        let Some(found) = location_of(&self.event, &inserted, &course) else { return };
        self.insertion_target = anchor_before(&self.event, &ElementLocation { container: found.container, index: found.index + 1 });
    }
}

fn press_target_of(hit: PrintAreaHit) -> PressTarget {
    match hit {
        PrintAreaHit::Inside => PressTarget::PrintFrame,
        PrintAreaHit::Handle(_) => PressTarget::PrintHandle,
    }
}

pub(super) fn subject_of(pending: &PendingPress) -> Option<CardSubject> {
    if let Some(picked) = &pending.picked {
        return Some(CardSubject::Selection(picked.clone()));
    }
    pending.custom_object.clone().map(CardSubject::CustomObject)
}
