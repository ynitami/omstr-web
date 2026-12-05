use omstr_model::course_layout::LayoutOwner;
use omstr_model::event::{ControlID, Event, SpecialSymbolID};
use omstr_model::primitives::{MapPoint, MapRect};

use crate::event_editing::{add_special_symbol, delete_control, delete_special_symbol, move_control, move_special_symbol, next_code, EditError};
use crate::fork_editing::{insert_at, location_of, remove_element, ElementLocation};
use crate::picking::{CourseView, Selection};
use crate::press_rules::Stage;

impl Selection {
    pub fn can_join_group(&self) -> bool {
        match self {
            Selection::Control(_) | Selection::PoolControl(_) | Selection::Special(_) => true,
            Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } => false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionGroup {
    members: Vec<Selection>,
}

impl SelectionGroup {
    pub fn new(members: Vec<Selection>) -> SelectionGroup {
        let mut group = SelectionGroup::default();
        for member in members {
            if member.can_join_group() && !group.members.contains(&member) {
                group.members.push(member);
            }
        }
        group
    }

    pub fn members(&self) -> &[Selection] {
        &self.members
    }

    pub fn count(&self) -> usize {
        self.members.len()
    }

    pub fn single(&self) -> Option<&Selection> {
        match self.members.as_slice() {
            [only] => Some(only),
            _ => None,
        }
    }

    pub fn is_group(&self) -> bool {
        self.members.len() >= 2
    }

    pub fn contains(&self, member: &Selection) -> bool {
        self.members.contains(member)
    }

    pub fn toggling(&self, member: &Selection) -> SelectionGroup {
        if self.contains(member) {
            SelectionGroup::new(self.members.iter().filter(|found| *found != member).cloned().collect())
        } else {
            self.adding(std::slice::from_ref(member))
        }
    }

    pub fn adding(&self, more: &[Selection]) -> SelectionGroup {
        SelectionGroup::new(self.members.iter().chain(more).cloned().collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Copied {
    Control { id: ControlID, origin: MapPoint },
    Special(SpecialSymbolID),
}

#[derive(Clone, Debug, PartialEq)]
pub struct DuplicateDraft {
    pub event: Event,
    pub copy: Selection,
    copied: Copied,
}

impl DuplicateDraft {
    pub fn dragged(&self, delta: MapPoint) -> Event {
        let mut edited = self.event.clone();
        match &self.copied {
            Copied::Control { id, origin } => {
                let _ = move_control(&mut edited, id, *origin + delta);
            }
            Copied::Special(id) => move_special_symbol(&mut edited, id, delta),
        }
        edited
    }
}

pub fn duplicate_control(event: &mut Event, id: &ControlID, random_bytes: &mut impl FnMut() -> [u8; 16]) -> Option<ControlID> {
    let original = event.control(id)?.clone();
    let mut copy = original.clone();
    copy.id = crate::event_editing::new_id(random_bytes);
    copy.code = next_code(event, original.kind);
    let copied = copy.id.clone();
    event.controls.push(copy);
    Some(copied)
}

pub fn duplicate_special_symbol(event: &mut Event, id: &SpecialSymbolID, random_bytes: &mut impl FnMut() -> [u8; 16]) -> Option<SpecialSymbolID> {
    let original = event.special_symbols.iter().find(|symbol| &symbol.id == id)?.clone();
    Some(add_special_symbol(event, original.symbol, original.points, original.courses, random_bytes))
}

fn inside(rect: &MapRect, point: MapPoint) -> bool {
    point.x >= rect.min_x && point.x <= rect.max_x && point.y >= rect.min_y && point.y <= rect.max_y
}

impl CourseView<'_> {
    pub fn members_in(&self, rect: &MapRect, stage: Stage) -> Vec<Selection> {
        let owners: Vec<&LayoutOwner> = self.layout.as_ref().map(|layout| layout.pickable_items().map(|item| &item.owner).collect()).unwrap_or_default();
        let mut found = Vec::new();
        match stage {
            Stage::Course => {
                for owner in &owners {
                    let LayoutOwner::Control(id) = owner else { continue };
                    let Some(control) = self.control_id_of(id).and_then(|control_id| self.event.control(&control_id)) else { continue };
                    if inside(rect, control.position) {
                        found.push(Selection::Control(id.clone()));
                    }
                }
                found.extend(self.pool_controls().into_iter().filter(|control| inside(rect, control.position)).map(|control| Selection::PoolControl(control.id.clone())));
            }
            Stage::WhiteAndSpecial => {
                for owner in &owners {
                    let LayoutOwner::Special(id) = owner else { continue };
                    let Some(symbol) = self.event.special_symbols.iter().find(|symbol| &symbol.id == id) else { continue };
                    if symbol.points.iter().all(|point| inside(rect, *point)) {
                        found.push(Selection::Special(id.clone()));
                    }
                }
            }
            Stage::Map | Stage::Output => {}
        }
        SelectionGroup::new(found).members
    }

    pub fn dragged_group(&self, group: &SelectionGroup, start: MapPoint, current: MapPoint) -> Result<Event, EditError> {
        let mut edited = self.event.clone();
        let delta = current - start;
        let mut controls: Vec<ControlID> = Vec::new();
        for member in group.members() {
            match member {
                Selection::Control(id) => {
                    if let Some(control_id) = self.control_id_of(id).filter(|control_id| !controls.contains(control_id)) {
                        controls.push(control_id);
                    }
                }
                Selection::PoolControl(id) => {
                    if !controls.contains(id) {
                        controls.push(id.clone());
                    }
                }
                Selection::Special(id) => move_special_symbol(&mut edited, id, delta),
                Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } => {}
            }
        }
        for id in controls {
            let Some(position) = self.event.control(&id).map(|control| control.position) else { continue };
            move_control(&mut edited, &id, position + delta)?;
        }
        Ok(edited)
    }

    pub fn deleting(&self, group: &SelectionGroup) -> Result<Event, EditError> {
        let mut edited = self.event.clone();
        for member in group.members() {
            match member {
                Selection::Control(id) => {
                    let Some(course) = &self.course else { continue };
                    let Some(location) = location_of(&edited, id, &course.id) else { continue };
                    remove_element(&mut edited, &location)?;
                }
                Selection::PoolControl(id) => delete_control(&mut edited, id),
                Selection::Special(id) => delete_special_symbol(&mut edited, id),
                Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } => {}
            }
        }
        Ok(edited)
    }

    pub fn duplicate_draft(
        &self,
        original: &Selection,
        inserting_at: Option<&ElementLocation>,
        random_bytes: &mut impl FnMut() -> [u8; 16],
    ) -> Result<Option<DuplicateDraft>, EditError> {
        let mut edited = self.event.clone();
        match original {
            Selection::Control(id) => {
                let Some(control_id) = self.control_id_of(id) else { return Ok(None) };
                let Some(origin) = self.event.control(&control_id).map(|control| control.position) else { return Ok(None) };
                let Some(copied) = duplicate_control(&mut edited, &control_id, random_bytes) else { return Ok(None) };
                let copy = match inserting_at {
                    Some(location) => Selection::Control(insert_at(&mut edited, &copied, location, random_bytes)?),
                    None => Selection::PoolControl(copied.clone()),
                };
                Ok(Some(DuplicateDraft { event: edited, copy, copied: Copied::Control { id: copied, origin } }))
            }
            Selection::PoolControl(id) => {
                let Some(origin) = self.event.control(id).map(|control| control.position) else { return Ok(None) };
                let Some(copied) = duplicate_control(&mut edited, id, random_bytes) else { return Ok(None) };
                Ok(Some(DuplicateDraft { event: edited, copy: Selection::PoolControl(copied.clone()), copied: Copied::Control { id: copied, origin } }))
            }
            Selection::Special(id) => {
                let Some(copied) = duplicate_special_symbol(&mut edited, id, random_bytes) else { return Ok(None) };
                Ok(Some(DuplicateDraft { event: edited, copy: Selection::Special(copied.clone()), copied: Copied::Special(copied) }))
            }
            Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } => Ok(None),
        }
    }
}
