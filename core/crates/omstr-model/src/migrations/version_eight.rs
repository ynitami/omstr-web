use serde_json::{Map, Value};

use super::{object_at, objects_at, objects_value};
use crate::event::CourseElement;
use crate::forking::{Fork, ForkCatalog};
use crate::leg_pairs::{leg_pairs, main_line_pairs, LegPair};
use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 8, upgrade };

fn upgrade(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    let mut event = object_at(object, "event");
    let legs = objects_at(&event, "legs");
    let courses = objects_at(&event, "courses");
    let pairs = pairs_by_course(&courses, event.get("forks"))?;
    let courses = courses
        .into_iter()
        .zip(pairs)
        .map(|(mut course, pairs)| {
            let copied = pairs.iter().filter_map(|pair| legs.iter().find(|leg| joins(leg, pair)).cloned()).map(Value::Object).collect();
            course.insert("legs".to_string(), Value::Array(copied));
            course
        })
        .collect();
    event.insert("courses".to_string(), objects_value(courses));
    event.remove("legs");
    object.insert("event".to_string(), Value::Object(event));
    Ok(())
}

fn joins(leg: &Map<String, Value>, pair: &LegPair) -> bool {
    leg.get("from").and_then(Value::as_str) == Some(pair.from.raw_value()) && leg.get("to").and_then(Value::as_str) == Some(pair.to.raw_value())
}

fn pairs_by_course(courses: &[Map<String, Value>], forks: Option<&Value>) -> Result<Vec<Vec<LegPair>>, ProjectFormatError> {
    let elements = courses.iter().map(course_elements).collect::<Result<Vec<_>, _>>()?;
    let catalog = match forks {
        None => ForkCatalog::new(&[]).ok(),
        Some(value) => serde_json::from_value::<Vec<Fork>>(value.clone()).ok().and_then(|forks| ForkCatalog::new(&forks).ok()),
    };
    let walked = catalog.and_then(|catalog| elements.iter().map(|elements| leg_pairs(elements, &catalog)).collect::<Result<Vec<_>, _>>().ok());
    Ok(walked.unwrap_or_else(|| elements.iter().map(|elements| main_line_pairs(elements)).collect()))
}

fn course_elements(course: &Map<String, Value>) -> Result<Vec<CourseElement>, ProjectFormatError> {
    let elements = course.get("elements").cloned().unwrap_or_else(|| Value::Array(Vec::new()));
    serde_json::from_value(elements).map_err(|error| ProjectFormatError::UndecodableEvent { message: error.to_string() })
}
