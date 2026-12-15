use omstr_edit::document_state::classes::Entrant;
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::CourseID;
use omstr_model::relay::{CompetitorID, TeamID};
use wasm_bindgen::prelude::*;

use super::editor::to_json;
use super::views::{AssignmentChoiceView, AssignmentEntryView, AssignmentView, ClassRowView, ClassesPageView, CourseChoiceView, RelayLegView};
use super::CanvasSession;

const NEW_RELAY_LEGS: i64 = 3;

fn entrant_name(entrant: &Entrant) -> String {
    match entrant {
        Entrant::Team(id) => format!("team:{}", id.raw_value()),
        Entrant::Competitor(id) => format!("competitor:{}", id.raw_value()),
    }
}

fn entrant_of(name: &str) -> Result<Entrant, JsError> {
    match name.split_once(':') {
        Some(("team", id)) => Ok(Entrant::Team(TeamID::new(id))),
        Some(("competitor", id)) => Ok(Entrant::Competitor(CompetitorID::new(id))),
        _ => Err(JsError::new(&format!("割り当ての相手 {name} は無い"))),
    }
}

impl CanvasSession {
    fn assignment_view(&self, id: &CompetitionClassID) -> Option<AssignmentView> {
        let state = &self.state;
        let found = state.event().competition_class(id)?;
        let reasons = state.assignment_refusal_reasons(id);
        Some(AssignmentView {
            class: id.raw_value().to_owned(),
            count_label: if found.is_relay() { "チーム数" } else { "競技者数" },
            count_unit: if found.is_relay() { "チーム" } else { "人" },
            entrants: state.entrant_count(id),
            refusal: (!reasons.is_empty()).then(|| format!("作れません: {}", reasons.join("／"))),
            refusal_help: (!reasons.is_empty()).then(|| reasons.join("\n")),
            entries: state
                .assignment_entries(id)
                .into_iter()
                .map(|entry| AssignmentEntryView {
                    moves: state
                        .destinations(&entry.entrant, id)
                        .into_iter()
                        .map(|destination| AssignmentChoiceView { class: destination.id.raw_value().to_owned(), title: format!("クラスを {} に変える", destination.name) })
                        .collect(),
                    entrant: entrant_name(&entry.entrant),
                    number: entry.number,
                    variations: entry.variations,
                })
                .collect(),
        })
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn classes_page(&self, assignment_class: Option<String>) -> String {
        let state = &self.state;
        let event = state.event();
        let open = assignment_class.map(CompetitionClassID::new);
        to_json(&ClassesPageView {
            courses: event.courses.iter().map(|course| CourseChoiceView { id: course.id.raw_value().to_owned(), name: course.name.clone() }).collect(),
            classes: event
                .classes
                .iter()
                .map(|found| ClassRowView {
                    id: found.id.raw_value().to_owned(),
                    name: found.name.clone(),
                    course: found.course_id.as_ref().map(|id| id.raw_value().to_owned()),
                    relay_title: found.relay_legs.as_ref().map(|legs| format!("リレー・{} 走", legs.len())),
                    relay_legs: found.relay_legs.as_ref().map(|legs| {
                        legs.iter().enumerate().map(|(index, leg)| RelayLegView { leg: index as i64 + 1, course: leg.course_id.as_ref().map(|id| id.raw_value().to_owned()) }).collect()
                    }),
                    open: open.as_ref() == Some(&found.id),
                })
                .collect(),
            add_help: if state.course().is_none() { "足したクラスはコースなしになります" } else { "足したクラスは選んでいるコースに割り当てます" },
            assignment: open.as_ref().and_then(|id| self.assignment_view(id)),
        })
    }

    pub fn add_class(&mut self, name: &str) -> Option<String> {
        let created = self.state.add_class_named(name);
        self.after_change();
        created.map(|id| id.raw_value().to_owned())
    }

    pub fn rename_class(&mut self, id: &str, name: &str) {
        self.state.rename_class(&CompetitionClassID::new(id), name);
        self.after_change();
    }

    pub fn delete_class(&mut self, id: &str) {
        self.state.delete_class(&CompetitionClassID::new(id));
        self.after_change();
    }

    pub fn assign_class_course(&mut self, id: &str, course: Option<String>) {
        self.state.assign_class(&CompetitionClassID::new(id), course.map(CourseID::new).as_ref());
        self.after_change();
    }

    pub fn set_class_relay(&mut self, id: &str, relay: bool) {
        self.state.set_relay_leg_count(if relay { NEW_RELAY_LEGS } else { 0 }, &CompetitionClassID::new(id));
        self.after_change();
    }

    pub fn set_relay_leg_count(&mut self, id: &str, count: u32) {
        self.state.set_relay_leg_count(i64::from(count), &CompetitionClassID::new(id));
        self.after_change();
    }

    pub fn set_relay_leg(&mut self, id: &str, leg: u32, course: Option<String>) {
        self.state.set_relay_leg(i64::from(leg), &CompetitionClassID::new(id), course.map(CourseID::new).as_ref());
        self.after_change();
    }

    pub fn build_assignments(&mut self, id: &str, entrants: u32) {
        self.state.build_assignments(&CompetitionClassID::new(id), i64::from(entrants));
        self.after_change();
    }

    pub fn move_entrant(&mut self, entrant: &str, class: &str) -> Result<(), JsError> {
        self.state.move_entrant(&entrant_of(entrant)?, &CompetitionClassID::new(class));
        self.after_change();
        Ok(())
    }
}
