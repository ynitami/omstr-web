use serde::{Deserialize, Serialize};

use crate::event::{CourseID, Event};
use crate::primitives::EntityID;
use crate::relay::RelayLeg;

pub enum CompetitionClassTag {}
pub type CompetitionClassID = EntityID<CompetitionClassTag>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompetitionClass {
    pub id: CompetitionClassID,
    pub name: String,
    #[serde(rename = "courseID", skip_serializing_if = "Option::is_none", default)]
    pub course_id: Option<CourseID>,
    #[serde(rename = "relayLegs", skip_serializing_if = "Option::is_none", default)]
    pub relay_legs: Option<Vec<RelayLeg>>,
}

impl CompetitionClass {
    pub fn is_relay(&self) -> bool {
        self.relay_legs.is_some()
    }
}

impl Event {
    pub fn competition_class(&self, id: &CompetitionClassID) -> Option<&CompetitionClass> {
        self.classes.iter().find(|class| &class.id == id)
    }

    pub fn classes_of(&self, course: &CourseID) -> Vec<&CompetitionClass> {
        self.classes.iter().filter(|class| class.course_id.as_ref() == Some(course)).collect()
    }

    pub fn class_names_of(&self, course: &CourseID) -> Vec<&str> {
        self.classes_of(course).into_iter().map(|class| class.name.as_str()).collect()
    }
}
