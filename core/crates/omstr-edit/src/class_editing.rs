use std::collections::HashSet;

use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{CourseID, Event};
use omstr_model::relay::{CompetitorID, RelayLeg, TeamID};
use omstr_model::text::is_whitespace_or_newline;
use unicode_normalization::UnicodeNormalization;

use crate::event_editing::{new_id, EditError};

fn same_name(a: &str, b: &str) -> bool {
    a.nfc().eq(b.nfc())
}

fn valid_class_name(event: &Event, name: &str, excluding: Option<&CompetitionClassID>) -> Result<String, EditError> {
    let trimmed = name.trim_matches(is_whitespace_or_newline);
    if trimmed.is_empty() {
        return Err(EditError::EmptyClassName);
    }
    if event.classes.iter().any(|class| Some(&class.id) != excluding && same_name(&class.name, trimmed)) {
        return Err(EditError::DuplicateClassName(trimmed.to_string()));
    }
    Ok(trimmed.to_string())
}

pub(crate) fn update_class(
    event: &mut Event,
    id: &CompetitionClassID,
    body: impl FnOnce(&mut CompetitionClass),
) -> Result<(), EditError> {
    let class = event.classes.iter_mut().find(|class| &class.id == id).ok_or(EditError::NoSuchClass)?;
    body(class);
    Ok(())
}

pub fn add_class(
    event: &mut Event,
    name: &str,
    course: Option<&CourseID>,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<CompetitionClassID, EditError> {
    let trimmed = valid_class_name(event, name, None)?;
    if course.is_some_and(|course| event.course(course).is_none()) {
        return Err(EditError::NoSuchCourse);
    }
    let added = CompetitionClass { id: new_id(random_bytes), name: trimmed, course_id: course.cloned(), relay_legs: None };
    let id = added.id.clone();
    event.classes.push(added);
    Ok(id)
}

pub fn rename_class(event: &mut Event, id: &CompetitionClassID, name: &str) -> Result<(), EditError> {
    let trimmed = valid_class_name(event, name, Some(id))?;
    update_class(event, id, |class| class.name = trimmed)
}

pub fn delete_class(event: &mut Event, id: &CompetitionClassID) -> Result<(), EditError> {
    if event.competition_class(id).is_none() {
        return Err(EditError::NoSuchClass);
    }
    set_team_count(event, 0, id, &mut || [0; 16]);
    event.remove_competitors(id);
    event.classes.retain(|class| &class.id != id);
    Ok(())
}

pub fn set_relay_leg_count(event: &mut Event, count: i64, id: &CompetitionClassID) -> Result<(), EditError> {
    update_class(event, id, |relay| {
        if count <= 0 {
            relay.course_id = relay.course_id.clone().or_else(|| relay.relay_legs.as_ref().and_then(|legs| legs.first()).and_then(|leg| leg.course_id.clone()));
            relay.relay_legs = None;
            return;
        }
        let wanted = count as usize;
        let mut legs = relay.relay_legs.clone().unwrap_or_default();
        let seed = legs.last().and_then(|leg| leg.course_id.clone()).or_else(|| relay.course_id.clone());
        legs.truncate(wanted);
        while legs.len() < wanted {
            legs.push(RelayLeg { course_id: seed.clone() });
        }
        relay.relay_legs = Some(legs);
        relay.course_id = None;
    })?;
    if count <= 0 {
        set_team_count(event, 0, id, &mut || [0; 16]);
    }
    let leg_count = count.max(0);
    let members: HashSet<TeamID> = event.teams_of(id).into_iter().map(|team| team.id.clone()).collect();
    event.assignments.team_legs.retain(|assignment| !(members.contains(&assignment.team) && assignment.leg > leg_count));
    Ok(())
}

pub fn set_relay_leg(event: &mut Event, leg: i64, id: &CompetitionClassID, course: Option<&CourseID>) -> Result<(), EditError> {
    if course.is_some_and(|course| event.course(course).is_none()) {
        return Err(EditError::NoSuchCourse);
    }
    let in_range = event
        .competition_class(id)
        .and_then(|class| class.relay_legs.as_ref())
        .is_some_and(|legs| leg >= 1 && (leg as usize) <= legs.len());
    if !in_range {
        return Err(EditError::NoSuchClass);
    }
    update_class(event, id, |class| {
        if let Some(legs) = class.relay_legs.as_mut() {
            legs[leg as usize - 1] = RelayLeg { course_id: course.cloned() };
        }
    })
}

pub fn set_team_count(event: &mut Event, count: i64, id: &CompetitionClassID, random_bytes: &mut impl FnMut() -> [u8; 16]) {
    let wanted = count.max(0) as usize;
    let existing: Vec<(TeamID, i64)> = event.teams_of(id).into_iter().map(|team| (team.id.clone(), team.number)).collect();
    if existing.len() < wanted {
        let first = existing.iter().map(|found| found.1).max().unwrap_or(0) + 1;
        event.add_teams(wanted - existing.len(), id, first, random_bytes);
    } else if existing.len() > wanted {
        let removed: HashSet<TeamID> = existing[wanted..].iter().map(|found| found.0.clone()).collect();
        event.teams.retain(|team| !removed.contains(&team.id));
        event.assignments.team_legs.retain(|assignment| !removed.contains(&assignment.team));
        event.competitors.retain(|competitor| !competitor.team_id.as_ref().is_some_and(|team| removed.contains(team)));
    }
}

pub fn set_competitor_count(event: &mut Event, count: i64, id: &CompetitionClassID, random_bytes: &mut impl FnMut() -> [u8; 16]) {
    let wanted = count.max(0) as usize;
    let existing: Vec<CompetitorID> = event.competitors_of(id).into_iter().map(|found| found.id.clone()).collect();
    if existing.len() < wanted {
        event.add_competitors(wanted - existing.len(), id, None, random_bytes);
    } else if existing.len() > wanted {
        let removed: HashSet<CompetitorID> = existing[wanted..].iter().cloned().collect();
        event.competitors.retain(|found| !removed.contains(&found.id));
        event.assignments.competitors.retain(|assignment| !removed.contains(&assignment.competitor));
    }
}

pub fn move_team(event: &mut Event, team: &TeamID, id: &CompetitionClassID) -> Result<(), EditError> {
    if event.competition_class(id).is_none() {
        return Err(EditError::NoSuchClass);
    }
    let index = event.teams.iter().position(|found| &found.id == team).ok_or(EditError::NoSuchTeam)?;
    if &event.teams[index].class_id == id {
        return Ok(());
    }
    let number = event.teams_of(id).iter().map(|found| found.number).max().unwrap_or(0) + 1;
    event.teams[index].number = number;
    event.teams[index].class_id = id.clone();
    event.assignments.team_legs.retain(|assignment| &assignment.team != team);
    Ok(())
}

pub fn move_competitor(event: &mut Event, competitor: &CompetitorID, id: &CompetitionClassID) -> Result<(), EditError> {
    if event.competition_class(id).is_none() {
        return Err(EditError::NoSuchClass);
    }
    let index = event.competitors.iter().position(|found| &found.id == competitor).ok_or(EditError::NoSuchCompetitor)?;
    if &event.competitors[index].class_id == id {
        return Ok(());
    }
    let number = event.competitors_of(id).iter().filter_map(|found| found.number).max().unwrap_or(0) + 1;
    event.competitors[index].number = Some(number);
    event.competitors[index].class_id = id.clone();
    event.assignments.competitors.retain(|assignment| &assignment.competitor != competitor);
    Ok(())
}

pub fn assign_class(event: &mut Event, id: &CompetitionClassID, course: Option<&CourseID>) -> Result<(), EditError> {
    if course.is_some_and(|course| event.course(course).is_none()) {
        return Err(EditError::NoSuchCourse);
    }
    update_class(event, id, |class| class.course_id = course.cloned())
}
