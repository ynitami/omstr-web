use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::CourseID;
use omstr_model::relay::{CompetitorID, TeamID};
use omstr_model::variations::Variation;

use super::DocumentState;
use crate::class_editing::{
    add_class, assign_class, delete_class, move_competitor, move_team, rename_class, set_competitor_count, set_relay_leg, set_relay_leg_count, set_team_count,
};
use crate::event_editing::EditError;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Entrant {
    Team(TeamID),
    Competitor(CompetitorID),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssignmentRow {
    pub entrant: Entrant,
    pub id: String,
    pub number: i64,
    pub name: String,
    pub leg: Option<i64>,
    pub variation: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssignmentEntry {
    pub entrant: Entrant,
    pub number: i64,
    pub variations: String,
}

impl DocumentState {
    pub fn add_class_named(&mut self, name: &str) -> Option<CompetitionClassID> {
        let mut created = None;
        let course = self.course_id.clone();
        let name = name.to_string();
        self.perform("クラスを足す", |event, random_bytes| {
            created = Some(add_class(event, &name, course.as_ref(), &mut || random_bytes())?);
            Ok(())
        });
        created
    }

    pub fn rename_class(&mut self, id: &CompetitionClassID, name: &str) {
        let (id, name) = (id.clone(), name.to_string());
        self.perform("クラス名を変える", move |event, _| rename_class(event, &id, &name));
    }

    pub fn delete_class(&mut self, id: &CompetitionClassID) {
        let id = id.clone();
        self.perform("クラスを消す", move |event, _| delete_class(event, &id));
    }

    pub fn assign_class(&mut self, id: &CompetitionClassID, course: Option<&CourseID>) {
        let (id, course) = (id.clone(), course.cloned());
        self.perform("クラスのコースを変える", move |event, _| assign_class(event, &id, course.as_ref()));
    }

    pub fn set_relay_leg_count(&mut self, count: i64, id: &CompetitionClassID) {
        let id = id.clone();
        let name = if count > 0 { "走数を変える" } else { "個人戦にする" };
        self.perform(name, move |event, _| set_relay_leg_count(event, count, &id));
    }

    pub fn set_relay_leg(&mut self, leg: i64, id: &CompetitionClassID, course: Option<&CourseID>) {
        let (id, course) = (id.clone(), course.cloned());
        self.perform(&format!("{leg} 走のコースを変える"), move |event, _| set_relay_leg(event, leg, &id, course.as_ref()));
    }

    pub fn move_entrant(&mut self, entrant: &Entrant, id: &CompetitionClassID) {
        let id = id.clone();
        match entrant.clone() {
            Entrant::Team(team) => self.perform("チームのクラスを変える", move |event, _| move_team(event, &team, &id)),
            Entrant::Competitor(competitor) => self.perform("競技者のクラスを変える", move |event, _| move_competitor(event, &competitor, &id)),
        }
    }

    pub fn destinations(&self, entrant: &Entrant, from: &CompetitionClassID) -> Vec<CompetitionClass> {
        let wants_relay = matches!(entrant, Entrant::Team(_));
        self.event.classes.iter().filter(|found| &found.id != from && found.is_relay() == wants_relay).cloned().collect()
    }

    pub fn entrant_count(&self, id: &CompetitionClassID) -> usize {
        let Some(found) = self.event.competition_class(id) else { return 0 };
        if found.is_relay() {
            self.event.teams_of(id).len()
        } else {
            self.event.competitors_of(id).len()
        }
    }

    pub fn assignment_refusal_reasons(&self, id: &CompetitionClassID) -> Vec<String> {
        let Some(found) = self.event.competition_class(id) else { return Vec::new() };
        if found.is_relay() {
            match self.event.relay_plan(id) {
                Ok(_) => Vec::new(),
                Err(refusal) => refusal.problems.iter().map(|problem| problem.message(&self.event)).collect(),
            }
        } else {
            match self.event.individual_plan(id) {
                Ok(_) => Vec::new(),
                Err(refusal) => refusal.problems.iter().map(|problem| problem.message()).collect(),
            }
        }
    }

    pub fn build_assignments(&mut self, id: &CompetitionClassID, entrants: i64) {
        let Some(found) = self.event.competition_class(id) else { return };
        let is_relay = found.is_relay();
        let id = id.clone();
        let name = if is_relay { "チームの割り当てを作る" } else { "競技者の割り当てを作る" };
        self.perform(name, move |event, random_bytes| {
            if is_relay {
                set_team_count(event, entrants, &id, &mut || random_bytes());
                event.assign_relay(&id).map_err(|refusal| EditError::Assignment(refusal.problems.iter().map(|problem| problem.message(event)).collect()))
            } else {
                set_competitor_count(event, entrants, &id, &mut || random_bytes());
                event.assign_individuals(&id).map_err(|refusal| EditError::Assignment(refusal.problems.iter().map(|problem| problem.message()).collect()))
            }
        });
    }

    pub fn assignment_rows(&self, id: &CompetitionClassID) -> Vec<AssignmentRow> {
        let Some(found) = self.event.competition_class(id) else { return Vec::new() };
        let name = |course: &CourseID, variation: &Variation| {
            self.event.course(course).map_or("?".to_string(), |course| self.event.variation_name(course, variation))
        };
        if found.is_relay() {
            let mut rows: Vec<AssignmentRow> = self
                .event
                .team_leg_assignments_of(id)
                .into_iter()
                .filter_map(|assignment| {
                    self.event.teams_of(id).into_iter().find(|team| team.id == assignment.team).map(|team| AssignmentRow {
                        entrant: Entrant::Team(team.id.clone()),
                        id: format!("{}-{}", team.id.raw_value(), assignment.leg),
                        number: team.number,
                        name: team.name.clone(),
                        leg: Some(assignment.leg),
                        variation: name(&assignment.course, &assignment.variation),
                    })
                })
                .collect();
            rows.sort_by_key(|row| (row.number, row.leg.unwrap_or(0)));
            return rows;
        }
        self.event
            .competitor_assignments_of(id)
            .into_iter()
            .filter_map(|assignment| {
                self.event.competitors_of(id).into_iter().find(|person| person.id == assignment.competitor).map(|person| AssignmentRow {
                    entrant: Entrant::Competitor(person.id.clone()),
                    id: person.id.raw_value().to_string(),
                    number: person.number.unwrap_or(0),
                    name: person.name.clone(),
                    leg: None,
                    variation: name(&assignment.course, &assignment.variation),
                })
            })
            .collect()
    }

    pub fn assignment_entries(&self, id: &CompetitionClassID) -> Vec<AssignmentEntry> {
        let mut entries: Vec<AssignmentEntry> = Vec::new();
        for row in self.assignment_rows(id) {
            match entries.last_mut() {
                Some(last) if last.entrant == row.entrant => {
                    last.variations.push('・');
                    last.variations.push_str(&row.variation);
                }
                _ => entries.push(AssignmentEntry { entrant: row.entrant, number: row.number, variations: row.variation }),
            }
        }
        entries
    }

    pub fn courses_of_class(&self, id: &CompetitionClassID) -> Vec<CourseID> {
        let Some(found) = self.event.competition_class(id) else { return Vec::new() };
        let ids: Vec<CourseID> = match &found.relay_legs {
            Some(legs) => legs.iter().filter_map(|leg| leg.course_id.clone()).collect(),
            None => found.course_id.iter().cloned().collect(),
        };
        let mut seen = std::collections::HashSet::new();
        ids.into_iter().filter(|course| seen.insert(course.clone())).collect()
    }
}
