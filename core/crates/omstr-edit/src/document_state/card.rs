use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseElement};
use omstr_model::forking::BranchID;
use omstr_model::primitives::MapPoint;
use omstr_model::variations::BranchLetters;

use super::DocumentState;
use crate::event_editing::{delete_control, delete_special_symbol};
use crate::finish_conversion::{finish_refusal, make_finish, FinishRefusal};
use crate::fork_editing::{elements_in, insert_fork, location_of, make_loop, remove_element, visit_id, ElementContainer, ElementLocation};
use crate::insertion_anchor::{anchor_after_removing, anchor_before, end_location, location_of_anchor, ElementKey};
use super::pages::{CanvasPick, SidebarPage};
use crate::later_stage::Outcome;
use crate::mask_ranges::MaskSectionEnd;
use crate::leg_editing::{bends, clear_gaps, remove_bend, straighten_leg};
use crate::leg_handles::retract_handle;
use crate::map_press::{CardSubject, MapCard};
use crate::other_branches::variation_keeping;
use crate::picking::{CourseDisplay, Selection};
use crate::press_rules::{SectionCardButton, Stage};
use crate::tool::SpecialSymbols;

pub const WHITE_STAGE_KEEPS_LEG_NOTE: &str = "段階 3 ではレッグをまっすぐにしません。段階 2 で消せます";

impl DocumentState {
    pub fn card_subject(&self) -> Option<CardSubject> {
        match self.card.as_ref()? {
            MapCard::Selection => self
                .selection
                .clone()
                .map(CardSubject::Selection)
                .or_else(|| self.selected_custom_object.clone().map(CardSubject::CustomObject)),
            MapCard::Group => self.group.is_group().then(|| CardSubject::Group(self.group.clone())),
            MapCard::OtherStage(_, subject) => Some(subject.clone()),
            MapCard::Section { from, to, .. } => Some(CardSubject::Selection(Selection::Leg { from: from.clone(), to: to.clone() })),
            MapCard::Trace => self.traced.as_ref().map(|traced| CardSubject::Selection(Selection::Leg { from: traced.leg.from.clone(), to: traced.leg.to.clone() })),
        }
    }

    pub fn card_anchor(&self) -> Option<MapPoint> {
        match self.card_subject()? {
            CardSubject::CustomObject(_) => None,
            CardSubject::Selection(picked) => self.position_of(&picked),
            CardSubject::Group(members) => members.members().iter().filter_map(|member| self.position_of(member)).max_by(|a, b| a.x.total_cmp(&b.x)),
        }
    }

    pub fn position_of(&self, picked: &Selection) -> Option<MapPoint> {
        let view = self.view();
        match picked {
            Selection::Control(id) => view.control_id_of(id).and_then(|control| self.event.control(&control)).map(|control| control.position),
            Selection::Number(id) => view.number_center(id),
            Selection::PoolControl(id) => self.event.control(id).map(|control| control.position),
            Selection::Leg { from, to } => {
                let (a, b) = view.leg_controls(from, to)?;
                let path = view.leg_path(&a, &b)?;
                Some(MapPoint::from(path.point_at_distance(path.length() / 2.0)))
            }
            Selection::Bend { from, to, index } => {
                let (a, b) = view.leg_controls(from, to)?;
                bends(&self.event, &a, &b, self.course_id.as_ref()?).get(*index).copied()
            }
            Selection::Handle { from, to, segment, end } => view.handle(from, to, *segment, *end).map(|handle| handle.position),
            Selection::Special(id) => {
                self.event.special_symbols.iter().find(|special| &special.id == id)?.points.iter().copied().max_by(|a, b| a.x.total_cmp(&b.x))
            }
        }
    }

    pub fn card_title(&self, subject: &CardSubject) -> String {
        match subject {
            CardSubject::CustomObject(id) => {
                let symbol = self
                    .event
                    .custom
                    .objects
                    .iter()
                    .find(|object| &object.id == id)
                    .and_then(|object| self.event.custom.symbols.iter().find(|symbol| symbol.id == object.symbol));
                format!("カスタム {}", symbol.map(|symbol| symbol.name.as_str()).unwrap_or(""))
            }
            CardSubject::Selection(picked) => match picked {
                Selection::Control(id) | Selection::Number(id) => {
                    let occurrence = self.occurrence_note(id).map(|note| format!("（{note}）")).unwrap_or_default();
                    format!("{} {}{occurrence}", self.kind_title(self.view().control_id_of(id).as_ref()), self.label_of(id))
                }
                Selection::PoolControl(id) => {
                    format!("{} {}（このコースに無い）", self.kind_title(Some(id)), self.event.control(id).map(|control| control.code.as_str()).unwrap_or(""))
                }
                Selection::Leg { from, to } | Selection::Bend { from, to, .. } | Selection::Handle { from, to, .. } => {
                    format!("レッグ {}→{}", self.label_of(from), self.label_of(to))
                }
                Selection::Special(id) => self
                    .event
                    .special_symbols
                    .iter()
                    .find(|special| &special.id == id)
                    .map(|special| SpecialSymbols::label(special.symbol))
                    .unwrap_or_else(|| "特設".to_string()),
            },
            CardSubject::Group(members) => group_title(members.count()),
        }
    }

    pub fn kind_title(&self, id: Option<&ControlID>) -> &'static str {
        match id.and_then(|id| self.event.control(id)).map(|control| control.kind) {
            Some(ControlKind::Start) => "スタート",
            Some(ControlKind::Finish) => "ゴール",
            Some(ControlKind::MapExchange) => "地図交換",
            Some(ControlKind::MapIssue) => "地図受け取り",
            Some(ControlKind::Control) | None => "コントロール",
        }
    }

    pub fn label_of(&self, id: &CourseControlID) -> String {
        let view = self.view();
        view.course_control(id).and_then(|placed| self.event.control(&placed.control_id)).map(|control| control.code.clone()).unwrap_or_else(|| "?".to_string())
    }

    pub fn selected_course_control(&self) -> Option<CourseControlID> {
        match &self.selection {
            Some(Selection::Control(id) | Selection::Number(id)) => Some(id.clone()),
            Some(Selection::PoolControl(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } | Selection::Special(_)) | None => None,
        }
    }

    pub fn finish_refusal_of_selection(&self) -> Option<FinishRefusal> {
        let (Some(id), Some(course)) = (self.selected_course_control(), self.course()) else { return Some(FinishRefusal::NotLast) };
        finish_refusal(&self.event, &visit_id(&id), course)
    }

    pub fn make_selected_control_finish(&mut self) {
        let (Some(id), Some(course)) = (self.selected_course_control(), self.course_id.clone()) else { return };
        self.perform("ゴールにする", |event, _| make_finish(event, &visit_id(&id), &course));
    }

    pub fn insert_fork_after_selection(&mut self) {
        let (Some(id), Some(course)) = (self.selected_course_control(), self.course_id.clone()) else { return };
        let Some(found) = location_of(&self.event, &id, &course) else { return };
        self.insert_fork(ElementLocation { container: found.container, index: found.index + 1 });
    }

    pub fn insert_fork(&mut self, location: ElementLocation) {
        self.edit_forks("分岐を入れる", |event, random_bytes| insert_fork(event, &location, 2, random_bytes).map(|_| ()));
    }

    pub fn make_loop(&mut self, location: ElementLocation) {
        self.edit_forks("周回にする", |event, random_bytes| make_loop(event, &location, 2, random_bytes).map(|_| ()));
    }

    pub(super) fn edit_forks(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut omstr_model::event::Event, &mut super::RandomBytes) -> Result<(), crate::event_editing::EditError>,
    ) {
        let before = self.event.clone();
        self.perform(name, change);
        if self.event == before {
            return;
        }
        let notices = crate::fork_editing::fork_edit_notices(&self.event);
        self.message = if notices.is_empty() { None } else { Some(crate::map_press::PageMessage::Info(notices.join("\n"))) };
    }

    pub fn place_into(&mut self, branch: &BranchID) {
        let Some(course) = self.course().cloned() else { return };
        let Some(count) = elements_in(&self.event, &ElementContainer::Branch(branch.clone())).map(<[CourseElement]>::len) else { return };
        self.insertion_target = anchor_before(&self.event, &ElementLocation { container: ElementContainer::Branch(branch.clone()), index: count });
        self.set_course_display(CourseDisplay::Variation);
        let base = self.view().shown_variation.or_else(|| self.preferred_variation.clone()).unwrap_or_default();
        self.preferred_variation = variation_keeping(&self.event, &course, &base, branch);
    }

    pub fn place_into_course(&mut self) {
        self.insertion_target = None;
    }

    pub fn is_inserting_at_end(&self) -> bool {
        let Some(course) = self.course() else { return true };
        location_of_anchor(&self.event, self.insertion_target.as_ref(), course) == end_location(&self.event, course)
    }

    pub fn insertion_target_title(&self) -> String {
        let Some(course) = self.course() else { return String::new() };
        let location = location_of_anchor(&self.event, self.insertion_target.as_ref(), course);
        let place = self.insertion_place_title(&location);
        match &location.container {
            ElementContainer::Branch(id) => {
                let letters = BranchLetters::new(&self.event).letters;
                format!("枝 {} の{}", letters.get(id).map(String::as_str).unwrap_or("?"), place)
            }
            ElementContainer::Course(_) => place,
        }
    }

    fn insertion_place_title(&self, location: &ElementLocation) -> String {
        let Some(elements) = elements_in(&self.event, &location.container) else { return "先頭".to_string() };
        if location.index == 0 || location.index > elements.len() {
            return "先頭".to_string();
        }
        let code = |id: &ControlID| self.event.control(id).map(|control| control.code.clone()).unwrap_or_default();
        match &elements[location.index - 1] {
            CourseElement::Control(placed) => format!("{} の後", code(&placed.control_id)),
            CourseElement::Loop(found) => format!("周回 {} の後", code(&found.center.control_id)),
            CourseElement::Fork(_) => "分岐の後".to_string(),
        }
    }

    pub fn section_card_bend_note(&self, from: &CourseControlID, to: &CourseControlID) -> &'static str {
        if self.course().and_then(|course| course.corridor(from, to)).is_some() {
            "曲げ点・方向線・＋ を引くと、コリドーも一緒に変わります"
        } else {
            "曲げ点・方向線・＋ を引くと、レッグの形が変わります"
        }
    }

    pub fn apply_section_card(&mut self) -> Outcome {
        let (from, to, button) = match &self.card {
            Some(MapCard::Section { from, to, button }) => (from.clone(), to.clone(), *button),
            Some(MapCard::Selection | MapCard::Group | MapCard::OtherStage(_, _) | MapCard::Trace) | None => return Outcome::Done,
        };
        if self.mask_editable_course_id().is_none() {
            return Outcome::Done;
        }
        let opened = match button {
            SectionCardButton::AddSection => {
                self.add_mask_section_over_leg(&from, &to);
                self.show_canvas(CanvasPick::MaskSection, None)
            }
            SectionCardButton::ExtendSection => {
                let Some(section) = self.selected_section().cloned() else { return Outcome::Done };
                if to == section.first {
                    self.move_mask_section_end(MaskSectionEnd::First, &section.id, &from);
                } else if from == section.last {
                    self.move_mask_section_end(MaskSectionEnd::Last, &section.id, &to);
                }
                self.show_canvas(CanvasPick::MaskSection, None)
            }
            SectionCardButton::Unavailable(_, _) => return Outcome::Done,
        };
        self.set_card(None);
        self.set_selection(None);
        opened.map_or(Outcome::Done, Outcome::Opened)
    }

    pub fn delete_selection(&mut self) -> Outcome {
        if let (None, Some(id)) = (&self.selection, self.selected_custom_object.clone()) {
            self.remove_custom_object(&id);
            return Outcome::Done;
        }
        let Some(selection) = self.selection.clone() else { return Outcome::Done };
        if self.stage == Stage::WhiteAndSpecial && matches!(selection, Selection::Leg { .. }) {
            self.press_note = Some(WHITE_STAGE_KEEPS_LEG_NOTE.to_string());
            return Outcome::Done;
        }
        let course = self.course_id.clone();
        let legs = selection.leg().and_then(|(from, to)| self.view().leg_controls(from, to));
        self.perform("削除", |event, random_bytes| {
            match &selection {
                Selection::Control(id) | Selection::Number(id) => {
                    let Some(location) = course.as_ref().and_then(|course| location_of(event, id, course)) else { return Ok(()) };
                    remove_element(event, &location)?;
                }
                Selection::PoolControl(id) => delete_control(event, id),
                Selection::Bend { index, .. } => {
                    let (Some((a, b)), Some(course)) = (&legs, &course) else { return Ok(()) };
                    remove_bend(event, a, b, course, *index, random_bytes)?;
                }
                Selection::Handle { segment, end, .. } => {
                    let (Some((a, b)), Some(course)) = (&legs, &course) else { return Ok(()) };
                    retract_handle(event, a, b, course, *segment, *end, random_bytes)?;
                }
                Selection::Leg { .. } => {
                    let (Some((a, b)), Some(course)) = (&legs, &course) else { return Ok(()) };
                    straighten_leg(event, a, b, course, random_bytes)?;
                    clear_gaps(event, a, b, course, random_bytes)?;
                }
                Selection::Special(id) => delete_special_symbol(event, id),
            }
            Ok(())
        });
        match selection {
            Selection::Handle { from, to, .. } => self.set_selection(Some(Selection::Leg { from, to })),
            Selection::Control(_) | Selection::PoolControl(_) | Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Special(_) => {
                self.set_selection(None)
            }
        }
        Outcome::Done
    }

    pub fn remove_selection_from_course(&mut self) -> Outcome {
        let (Some(id), Some(course)) = (self.selected_course_control(), self.course().cloned()) else { return self.delete_selection() };
        let next = anchor_after_removing(&self.event, &id, &course);
        let removes_anchor = self.insertion_target.as_ref().and_then(|anchor| anchor.element()) == Some(&ElementKey::Control(visit_id(&id)));
        let outcome = self.delete_selection();
        if removes_anchor {
            self.insertion_target = next;
        }
        self.set_card(None);
        outcome
    }

    pub fn add_pool_control_to_course(&mut self, id: &ControlID) {
        let Some(position) = self.event.control(id).map(|control| control.position) else { return };
        self.place(ControlKind::Control, position, Some(Selection::PoolControl(id.clone())));
    }

    pub fn delete_control_everywhere(&mut self, id: &ControlID) {
        let id = id.clone();
        self.perform("コントロールを消す", |event, _| {
            delete_control(event, &id);
            Ok(())
        });
        self.close_card();
    }

    pub fn delete_key_pressed(&mut self) -> Outcome {
        self.delete_key_pressed_on(None)
    }

    pub fn delete_key_pressed_on(&mut self, page: Option<SidebarPage>) -> Outcome {
        self.in_one_operation(|state| {
            if page.is_some_and(|page| state.mask_delete_reaches_section(page)) {
                state.delete_selected_mask_section();
                Outcome::Done
            } else if state.group.is_group() {
                state.delete_group();
                Outcome::Done
            } else if let Some(field) = state.selected_description_field() {
                state.clear_description_field(field);
                Outcome::Done
            } else {
                state.remove_selection_from_course()
            }
        })
    }
}

pub fn group_title(count: usize) -> String {
    format!("{count} 個を選択")
}
