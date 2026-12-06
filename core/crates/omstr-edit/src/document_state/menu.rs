use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::later_stage::{LaterCall, LaterTrigger, LaterWork, Outcome};
use crate::leg_editing::{clear_gaps, set_length_measure, set_marked_route, straighten_leg};
use crate::leg_handles::{is_smooth_bend, toggle_smooth_bend};
use crate::fork_editing::location_of;
use crate::map_menu::{map_menu, MapMenuCommand, MapMenuEntry, MapMenuState, MapMenuSubject};
use crate::map_press::PressInput;
use crate::picking::Selection;
use crate::press_rules::Stage;
use crate::selection_group::SelectionGroup;
use omstr_model::event::{ControlID, CourseControlID, Event, MarkedSpan};

impl DocumentState {
    pub fn menu_target(&mut self, point: MapPoint, tolerance: f64) -> Option<Selection> {
        if self.is_drawing() {
            return None;
        }
        let pending = self.begin_press_quietly(&PressInput::new(point, tolerance), true);
        let picked = pending.picked?;
        let in_stage = pending.target.stage().is_none_or(|owner| owner == self.stage);
        if !(in_stage || self.bends_selected_leg_in_white_stage(&picked)) || self.menu_subject(&picked).is_none() {
            return None;
        }
        Some(picked)
    }

    fn bends_selected_leg_in_white_stage(&self, picked: &Selection) -> bool {
        if !self.keeps_card_while_bending() {
            return false;
        }
        match (picked.leg(), self.selection.as_ref().and_then(Selection::leg)) {
            (Some(leg), Some(selected)) => leg == selected,
            _ => false,
        }
    }

    pub fn menu_subject(&self, picked: &Selection) -> Option<MapMenuSubject> {
        match picked {
            Selection::Control(id) | Selection::Number(id) => Some(MapMenuSubject::CourseControl(id.clone())),
            Selection::PoolControl(id) => Some(MapMenuSubject::PoolControl(id.clone())),
            Selection::Leg { from, to } => self.view().leg_controls(from, to).map(|(from, to)| MapMenuSubject::Leg { from, to }),
            Selection::Bend { from, to, index } => self.view().leg_controls(from, to).map(|(from, to)| MapMenuSubject::Bend { from, to, index: *index }),
            Selection::Handle { .. } | Selection::Special(_) => None,
        }
    }

    pub fn prepare_menu(&mut self, picked: &Selection) -> SelectionGroup {
        let before = self.selected_members();
        self.select_for_menu(picked);
        before
    }

    pub fn map_menu(&self, picked: &Selection, members: &SelectionGroup, point: Option<MapPoint>) -> Vec<MapMenuEntry> {
        let Some(subject) = self.menu_subject(picked) else { return Vec::new() };
        let state = MapMenuState {
            course: self.course_id.clone(),
            is_in_selection: members.contains(picked),
            point,
            bends_only: self.stage == Stage::WhiteAndSpecial,
        };
        map_menu(&self.event, &subject, &state)
    }

    pub fn menu_title(&self, picked: &Selection) -> String {
        let title = self.card_title(&crate::map_press::CardSubject::Selection(picked.clone()));
        match picked {
            Selection::Bend { .. } => format!("曲げ点（{title}）"),
            Selection::Control(_) | Selection::PoolControl(_) | Selection::Number(_) | Selection::Leg { .. } | Selection::Handle { .. } | Selection::Special(_) => title,
        }
    }

    fn select_for_menu(&mut self, picked: &Selection) {
        if self.group.is_group() && picked.can_join_group() {
            return;
        }
        if self.selection.as_ref() == Some(picked) && self.selected_custom_object.is_none() {
            return;
        }
        self.selected_custom_object = None;
        self.description_field = None;
        self.set_selection(Some(picked.clone()));
        if !(self.keeps_card_while_bending() && picked.leg().is_some()) {
            self.set_card(None);
        }
    }

    pub fn delete_control_question(&self, id: &ControlID) -> String {
        let others = self.event.courses.iter().filter(|course| Some(&course.id) != self.course_id.as_ref() && self.event.control_ids_used_by(course).contains(id)).count();
        if others == 0 {
            "このコントロールを消しますか".to_string()
        } else {
            format!("ほかに {others} コースで使っています。消しますか")
        }
    }

    pub fn run_menu_with_members(&mut self, command: MapMenuCommand, picked: &Selection, members: &SelectionGroup) -> Outcome {
        if command != MapMenuCommand::AddToSelection {
            return self.run_menu(command, picked);
        }
        self.in_one_operation(|state| {
            state.show_group(members.toggling(picked));
            Outcome::Done
        })
    }

    pub fn run_menu(&mut self, command: MapMenuCommand, picked: &Selection) -> Outcome {
        self.in_one_operation(|state| state.run_menu_command(command, picked))
    }

    fn run_menu_command(&mut self, command: MapMenuCommand, picked: &Selection) -> Outcome {
        self.group = SelectionGroup::default();
        self.select_for_menu(picked);
        let leg = picked.leg().and_then(|(from, to)| self.view().leg_controls(from, to));
        let course = self.course_id.clone();
        match command {
            MapMenuCommand::AddBranch(_) | MapMenuCommand::ToggleSplit => {
                let work = if matches!(command, MapMenuCommand::ToggleSplit) { LaterWork::ToggleSplit } else { LaterWork::AddBranch };
                return Outcome::Later(LaterCall::new(LaterTrigger::Menu(command), work));
            }
            MapMenuCommand::ForkAfter => self.insert_fork_after_selection(),
            MapMenuCommand::MakeLoop => {
                let (Some(id), Some(course)) = (self.selected_course_control(), course) else { return Outcome::Done };
                let Some(location) = location_of(&self.event, &id, &course) else { return Outcome::Done };
                self.make_loop(location);
            }
            MapMenuCommand::Duplicate => self.duplicate_beside(picked),
            MapMenuCommand::AddToSelection => self.toggle_in_selection(picked.clone()),
            MapMenuCommand::RemoveFromCourse => return self.remove_selection_from_course(),
            MapMenuCommand::MakeFinish => self.make_selected_control_finish(),
            MapMenuCommand::AddToCourse => {
                if let Selection::PoolControl(id) = picked {
                    self.add_pool_control_to_course(id);
                }
            }
            MapMenuCommand::DeleteControl(id) => {
                self.delete_control_everywhere(&id);
                self.set_selection(None);
            }
            MapMenuCommand::LengthMeasure(measure) => {
                self.edit_leg_named(leg, course, "測り方を変える", |event, a, b, course, random_bytes| set_length_measure(event, a, b, course, measure, random_bytes));
            }
            MapMenuCommand::ToggleMarkedRoute => {
                let marked = match (&leg, &course) {
                    (Some((a, b)), Some(course)) => self.event.leg(a, b, course).is_some_and(|leg| leg.marked_route.is_some()),
                    _ => return Outcome::Done,
                };
                let name = if marked { "マークトルートを外す" } else { "マークトルートにする" };
                let span = if marked { None } else { Some(MarkedSpan::WHOLE_LEG) };
                self.edit_leg_named(leg, course, name, |event, a, b, course, random_bytes| set_marked_route(event, a, b, course, span, random_bytes));
            }
            MapMenuCommand::Straighten => {
                self.edit_leg_named(leg, course, "直線に戻す", |event, a, b, course, random_bytes| straighten_leg(event, a, b, course, random_bytes));
            }
            MapMenuCommand::ClearGaps => {
                self.edit_leg_named(leg, course, "切れ目を消す", |event, a, b, course, random_bytes| clear_gaps(event, a, b, course, random_bytes));
            }
            MapMenuCommand::Corner | MapMenuCommand::Smooth => {
                let (Selection::Bend { index, .. }, Some((a, b)), Some(course)) = (picked, leg, course) else { return Outcome::Done };
                let index = *index;
                if is_smooth_bend(&self.event, &a, &b, &course, index) == (command == MapMenuCommand::Smooth) {
                    return Outcome::Done;
                }
                self.perform("角とスムーズを切り替える", |event, random_bytes| toggle_smooth_bend(event, &a, &b, &course, index, random_bytes));
            }
            MapMenuCommand::RemoveBend => return self.delete_selection(),
            MapMenuCommand::AddBendHere(point) => self.insert_bend(point),
        }
        Outcome::Done
    }

    pub fn previous_leg(&self, id: &CourseControlID) -> Option<(CourseControlID, CourseControlID)> {
        let shown = self.view().shown_course?;
        let controls = shown.course_controls();
        let index = controls.iter().position(|placed| &placed.id == id).filter(|index| *index > 0)?;
        Some((controls[index - 1].id.clone(), id.clone()))
    }

    pub fn edit_leg(
        &mut self,
        leg: &(CourseControlID, CourseControlID),
        name: &str,
        change: impl FnOnce(&mut Event, &ControlID, &ControlID, &omstr_model::event::CourseID, &mut super::RandomBytes) -> Result<(), crate::event_editing::EditError>,
    ) {
        let controls = self.view().leg_controls(&leg.0, &leg.1);
        let course = self.course_id.clone();
        self.edit_leg_named(controls, course, name, change);
    }

    fn edit_leg_named(
        &mut self,
        leg: Option<(ControlID, ControlID)>,
        course: Option<omstr_model::event::CourseID>,
        name: &str,
        change: impl FnOnce(&mut Event, &ControlID, &ControlID, &omstr_model::event::CourseID, &mut super::RandomBytes) -> Result<(), crate::event_editing::EditError>,
    ) {
        let (Some((a, b)), Some(course)) = (leg, course) else { return };
        self.perform(name, |event, random_bytes| change(event, &a, &b, &course, random_bytes));
    }
}
