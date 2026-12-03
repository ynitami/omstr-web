use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::competition_class::CompetitionClassID;
use crate::event::{CourseID, Event};
use crate::primitives::EntityID;
use crate::variations::Variation;

pub enum TeamTag {}
pub enum CompetitorTag {}

pub type TeamID = EntityID<TeamTag>;
pub type CompetitorID = EntityID<CompetitorTag>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelayLeg {
    #[serde(rename = "courseID", skip_serializing_if = "Option::is_none", default)]
    pub course_id: Option<CourseID>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: TeamID,
    pub number: i64,
    pub name: String,
    #[serde(rename = "classID")]
    pub class_id: CompetitionClassID,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Competitor {
    pub id: CompetitorID,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub number: Option<i64>,
    pub name: String,
    #[serde(rename = "classID")]
    pub class_id: CompetitionClassID,
    #[serde(rename = "teamID", skip_serializing_if = "Option::is_none", default)]
    pub team_id: Option<TeamID>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub leg: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TeamLegAssignment {
    pub team: TeamID,
    pub leg: i64,
    pub course: CourseID,
    pub variation: Variation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompetitorAssignment {
    pub competitor: CompetitorID,
    pub course: CourseID,
    pub variation: Variation,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assignments {
    pub team_legs: Vec<TeamLegAssignment>,
    pub competitors: Vec<CompetitorAssignment>,
}

impl Event {
    pub fn team(&self, id: &TeamID) -> Option<&Team> {
        self.teams.iter().find(|team| &team.id == id)
    }

    pub fn teams_of(&self, class_id: &CompetitionClassID) -> Vec<&Team> {
        let mut teams: Vec<&Team> = self.teams.iter().filter(|team| &team.class_id == class_id).collect();
        teams.sort_by_key(|team| team.number);
        teams
    }

    pub fn team_leg_assignments_of(&self, class_id: &CompetitionClassID) -> Vec<&TeamLegAssignment> {
        let members: HashSet<&TeamID> = self.teams_of(class_id).into_iter().map(|team| &team.id).collect();
        let mut assignments: Vec<&TeamLegAssignment> =
            self.assignments.team_legs.iter().filter(|assignment| members.contains(&assignment.team)).collect();
        assignments.sort_by_key(|assignment| (self.team(&assignment.team).map_or(0, |team| team.number), assignment.leg));
        assignments
    }
}
