use std::collections::HashMap;

use omstr_model::event::{ControlID, ControlKind, CourseID, Event};
use omstr_model::geodesy::GeoreferenceProblem;
use omstr_model::primitives::MapPoint;
use serde::{Deserialize, Serialize};

use crate::frame::MapGeoreference;

pub const MAX_VARIATIONS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ControlRole {
    Start,
    Control,
    Finish,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishedControl {
    pub code: String,
    pub role: ControlRole,
    pub map: MapPoint,
}

/// 分岐の変化 1 つぶんの並び。sequence は controls の添字で、蝶型では同じ添字が 2 度出る
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishedVariation {
    pub code: String,
    pub name: String,
    pub sequence: Vec<usize>,
}

/// omstr-track が大会（Event）の代わりに受け取るコース。公開のときに omstr-model から取り出す
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishedCourse {
    pub name: String,
    pub georeference: MapGeoreference,
    pub controls: Vec<PublishedControl>,
    pub variations: Vec<PublishedVariation>,
    pub variations_truncated: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PublishError {
    UnknownCourse,
    Georeference(GeoreferenceProblem),
    Forking(String),
    NoControls,
}

impl std::fmt::Display for PublishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PublishError::UnknownCourse => write!(f, "コースが見つかりません"),
            PublishError::Georeference(problem) => write!(f, "地図の座標設定が使えません: {}", problem.explanation()),
            PublishError::Forking(message) => write!(f, "分岐を並べられません: {message}"),
            PublishError::NoControls => write!(f, "コースに通過するコントロールが 2 つ以上ありません"),
        }
    }
}

impl PublishedCourse {
    pub fn from_event(event: &Event, course_id: &CourseID) -> Result<PublishedCourse, PublishError> {
        let course = event.course(course_id).ok_or(PublishError::UnknownCourse)?;
        let georeferencer = event.georeferencer().map_err(PublishError::Georeference)?;
        let enumeration = event.variations_limited(course, MAX_VARIATIONS).map_err(|e| PublishError::Forking(e.message()))?;

        let mut controls: Vec<PublishedControl> = Vec::new();
        let mut index_of: HashMap<ControlID, usize> = HashMap::new();
        let mut variations = Vec::new();
        for variation in &enumeration.variations {
            let flat = event.flattened(course, variation).ok_or_else(|| PublishError::Forking("変化をたどれません".into()))?;
            let mut sequence = Vec::new();
            for course_control in flat.course_controls() {
                let Some(control) = event.control(&course_control.control_id) else { continue };
                let role = match control.kind {
                    ControlKind::Start => ControlRole::Start,
                    ControlKind::Finish => ControlRole::Finish,
                    ControlKind::Control | ControlKind::MapExchange => ControlRole::Control,
                    ControlKind::MapIssue => continue,
                };
                let index = *index_of.entry(control.id.clone()).or_insert_with(|| {
                    controls.push(PublishedControl { code: control.code.clone(), role, map: control.position });
                    controls.len() - 1
                });
                sequence.push(index);
            }
            if sequence.len() < 2 {
                return Err(PublishError::NoControls);
            }
            variations.push(PublishedVariation {
                code: event.variation_code(course, variation),
                name: event.variation_name(course, variation),
                sequence,
            });
        }
        if variations.is_empty() {
            return Err(PublishError::NoControls);
        }
        Ok(PublishedCourse {
            name: course.name.clone(),
            georeference: MapGeoreference::from(&georeferencer),
            controls,
            variations,
            variations_truncated: enumeration.is_truncated,
        })
    }

    pub fn leg_key(&self, from: usize, to: usize) -> String {
        format!("{}-{}", self.controls[from].code, self.controls[to].code)
    }
}
