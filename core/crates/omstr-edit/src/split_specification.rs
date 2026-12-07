use std::collections::HashMap;
use std::fmt;

use omstr_model::course_splits::{SplitNumbering, SplitStartMark};
use omstr_model::event::Event;
use serde::Deserialize;

use crate::split_editing::{insert_split, set_split_numbering, set_split_start_mark};
use crate::swift_text::{canonical, same};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitSpecificationError {
    pub course: String,
    pub message: String,
}

impl fmt::Display for SplitSpecificationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.course, self.message)
    }
}

impl std::error::Error for SplitSpecificationError {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitSpecification {
    pub at: i64,
    pub start_mark: Option<SplitStartMark>,
    pub numbering: Option<SplitNumbering>,
}

impl SplitSpecification {
    pub fn decode(data: &[u8]) -> Result<HashMap<String, Vec<SplitSpecification>>, serde_json::Error> {
        serde_json::from_slice(data)
    }

    pub fn apply(specifications: &HashMap<String, Vec<SplitSpecification>>, event: &mut Event) -> Result<(), SplitSpecificationError> {
        let mut result = event.clone();
        let mut names: Vec<&String> = specifications.keys().collect();
        names.sort_by_key(|name| canonical(name));
        for name in names {
            let failure = |message: String| SplitSpecificationError { course: name.clone(), message };
            let Some(course) = result.courses.iter().find(|course| same(&course.name, name)).cloned() else {
                return Err(failure("unknown course".to_string()));
            };
            for split in &specifications[name] {
                let placed = usize::try_from(split.at - 1)
                    .ok()
                    .and_then(|index| course.elements.get(index))
                    .and_then(|element| element.control())
                    .map(|control| control.id.clone());
                let Some(placed) = placed else {
                    return Err(failure(format!("no control at element {}", split.at)));
                };
                insert_split(&mut result, &placed, &course.id)
                    .and_then(|_| split.start_mark.map_or(Ok(()), |mark| set_split_start_mark(&mut result, mark, &placed, &course.id)))
                    .and_then(|_| split.numbering.map_or(Ok(()), |numbering| set_split_numbering(&mut result, numbering, &placed, &course.id)))
                    .map_err(|error| failure(format!("element {}: {}", split.at, error.description())))?;
            }
        }
        *event = result;
        Ok(())
    }
}
