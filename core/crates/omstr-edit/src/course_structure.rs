use omstr_model::event::{Course, Event};

use crate::fork_editing::{location_of, ElementContainer, ElementLocation};
use crate::picking::Selection;

pub fn insertion_location(event: &Event, selection: Option<&Selection>, course: &Course) -> ElementLocation {
    let end = ElementLocation::new(ElementContainer::Course(course.id.clone()), course.elements.len());
    match selection {
        Some(Selection::Control(id)) | Some(Selection::Number(id)) => location_of(event, id, &course.id)
            .map_or(end, |found| ElementLocation::new(found.container, found.index + 1)),
        Some(Selection::Leg { to, .. }) | Some(Selection::Bend { to, .. }) | Some(Selection::Handle { to, .. }) => {
            location_of(event, to, &course.id).unwrap_or(end)
        }
        Some(Selection::PoolControl(_)) | Some(Selection::Special(_)) | None => end,
    }
}
