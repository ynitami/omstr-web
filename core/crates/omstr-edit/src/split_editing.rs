use std::collections::{HashMap, HashSet};

use omstr_model::course_splits::{CourseSplit, SplitNumbering, SplitRangeReference, SplitStartMark};
use omstr_model::forking::updating_controls;
use omstr_model::event::{ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};

use crate::event_editing::EditError;
use crate::fork_editing::{visit_id, ElementContainer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitRefusal {
    CourseHasForks,
    CourseHasSplits,
    FirstElement,
    LastElement,
    AlreadySplit,
    NotSplit,
    NoNeighbour,
    NeighbourIsSplit,
    NoCourseControl,
}

impl SplitRefusal {
    pub const ALL: [SplitRefusal; 9] = [
        SplitRefusal::CourseHasForks,
        SplitRefusal::CourseHasSplits,
        SplitRefusal::FirstElement,
        SplitRefusal::LastElement,
        SplitRefusal::AlreadySplit,
        SplitRefusal::NotSplit,
        SplitRefusal::NoNeighbour,
        SplitRefusal::NeighbourIsSplit,
        SplitRefusal::NoCourseControl,
    ];

    pub fn reason(self) -> &'static str {
        match self {
            SplitRefusal::CourseHasForks => "分岐のあるコースは分けられません",
            SplitRefusal::CourseHasSplits => "分割範囲のあるコースには分岐を入れられません",
            SplitRefusal::FirstElement => "前にスタートかコントロールを足すと、ここで分けられます",
            SplitRefusal::LastElement => "後ろにコントロールかゴールを足すと、ここで分けられます",
            SplitRefusal::AlreadySplit => "ここはもう分け目です",
            SplitRefusal::NotSplit => "ここは分け目ではありません",
            SplitRefusal::NoNeighbour => "最初と最後の要素には分け目を移せません",
            SplitRefusal::NeighbourIsSplit => "隣はもう分け目です",
            SplitRefusal::NoCourseControl => "このコースにそのコントロールがありません",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitToggle {
    Hidden,
    Off,
    On,
    Refused(SplitRefusal),
}

fn placement_refusal(course: &Course, index: usize) -> Option<SplitRefusal> {
    if course.has_forking_elements() {
        return Some(SplitRefusal::CourseHasForks);
    }
    if index == 0 {
        return Some(SplitRefusal::FirstElement);
    }
    if index + 1 >= course.elements.len() {
        return Some(SplitRefusal::LastElement);
    }
    None
}

fn split_free(course: &Course, index: usize) -> bool {
    placement_refusal(course, index).is_none() && course.elements[index].control().is_none_or(|control| control.split.is_none())
}

fn carry_splits(course: &mut Course, before: &[CourseControl]) -> HashMap<CourseControlID, CourseControlID> {
    let mut position: HashMap<CourseControlID, usize> = HashMap::new();
    for (index, element) in course.elements.iter().enumerate() {
        if let Some(control) = element.control() {
            position.entry(control.id.clone()).or_insert(index);
        }
    }
    let mut moves: HashMap<CourseControlID, CourseControlID> = HashMap::new();
    let mut moved_into: HashSet<usize> = HashSet::new();
    for (p, old) in before.iter().enumerate() {
        let Some(split) = old.split else { continue };
        if position.contains_key(&old.id) {
            continue;
        }
        let backward = before[..p].iter().rev().find_map(|control| position.get(&control.id).copied());
        let forward = before[p + 1..].iter().find_map(|control| position.get(&control.id).copied());
        let target = if let Some(backward) = backward.filter(|index| split_free(course, *index)) {
            Some(backward)
        } else if let Some(forward) = forward.filter(|index| split_free(course, *index)) {
            Some(forward)
        } else if let Some(forward) =
            forward.filter(|index| moved_into.contains(index) && index + 1 < course.elements.len() && split_free(course, index + 1))
        {
            Some(forward + 1)
        } else {
            None
        };
        let Some(target) = target else { continue };
        let CourseElement::Control(control) = &mut course.elements[target] else { continue };
        control.split = Some(split);
        moved_into.insert(target);
        moves.insert(old.id.clone(), control.id.clone());
    }
    moves
}

pub fn fork_refusal(event: &Event, container: &ElementContainer) -> Option<SplitRefusal> {
    match container {
        ElementContainer::Course(id) => event.course(id).filter(|course| course.has_splits()).map(|_| SplitRefusal::CourseHasSplits),
        ElementContainer::Branch(_) => None,
    }
}

pub fn split_toggle(event: &Event, course_control: &CourseControlID, course: &Course) -> SplitToggle {
    let visit = visit_id(course_control);
    if let Some(index) = course.top_level_index(&visit) {
        if let Some(kind) = course.elements[index].control().and_then(|control| event.control(&control.control_id)).map(|control| control.kind) {
            if index == 0 && kind == ControlKind::Start {
                return SplitToggle::Hidden;
            }
            if index + 1 == course.elements.len() && kind == ControlKind::Finish {
                return SplitToggle::Hidden;
            }
        }
    }
    if course.has_forking_elements() {
        return SplitToggle::Refused(SplitRefusal::CourseHasForks);
    }
    let Some(index) = course.top_level_index(&visit) else { return SplitToggle::Refused(SplitRefusal::NoCourseControl) };
    if course.elements[index].control().is_some_and(|control| control.split.is_some()) {
        return SplitToggle::On;
    }
    placement_refusal(course, index).map_or(SplitToggle::Off, SplitToggle::Refused)
}

pub(crate) fn keep_splits(event: &mut Event, index: usize, previous: &[CourseElement]) {
    let before: Vec<CourseControl> = previous.iter().filter_map(|element| element.control().cloned()).collect();
    let splits_before: Vec<CourseControlID> = before.iter().filter(|control| control.split.is_some()).map(|control| control.id.clone()).collect();
    if splits_before.is_empty() {
        return;
    }
    let moves = carry_splits(&mut event.courses[index], &before);
    event.courses[index].drop_misplaced_splits();
    let course_id = event.courses[index].id.clone();
    reattach_windows(event, &course_id, &splits_before, &moves);
}

fn reattach_windows(
    event: &mut Event,
    course_id: &CourseID,
    splits_before: &[CourseControlID],
    moves: &HashMap<CourseControlID, CourseControlID>,
) {
    let current: HashSet<CourseControlID> =
        event.course(course_id).map(|course| course.split_controls().into_iter().map(|control| control.id.clone()).collect()).unwrap_or_default();
    let carried = |id: &CourseControlID| -> Option<CourseControlID> {
        let moved = moves.get(id).unwrap_or(id);
        current.contains(moved).then(|| moved.clone())
    };
    for sheet in &mut event.sheets {
        for window in sheet.windows.iter_mut().filter(|window| &window.course == course_id) {
            let Some(range) = &window.range else { continue };
            let replacement = if current.is_empty() {
                None
            } else if let Some(after) = &range.after {
                let earlier = splits_before.iter().take_while(|id| *id != after).filter_map(&carried).last();
                Some(SplitRangeReference { after: carried(after).or(earlier) })
            } else {
                Some(SplitRangeReference::FIRST)
            };
            if replacement.as_ref() == Some(range) {
                continue;
            }
            window.range = replacement;
            window.manual_frame = None;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitMoveDirection {
    Backward,
    Forward,
}

impl SplitMoveDirection {
    fn step(self, index: usize) -> Option<usize> {
        match self {
            SplitMoveDirection::Backward => index.checked_sub(1),
            SplitMoveDirection::Forward => Some(index + 1),
        }
    }
}

pub fn fork_refusal_of_course(event: &Event, id: Option<&CourseID>) -> Option<SplitRefusal> {
    id.and_then(|id| event.course(id)).filter(|course| course.has_splits()).map(|_| SplitRefusal::CourseHasSplits)
}

pub fn split_insertion_refusal(course_control: &CourseControlID, course: &Course) -> Option<SplitRefusal> {
    if course.has_forking_elements() {
        return Some(SplitRefusal::CourseHasForks);
    }
    let Some(index) = course.top_level_index(course_control) else { return Some(SplitRefusal::NoCourseControl) };
    if course.elements[index].control().is_some_and(|control| control.split.is_some()) {
        return Some(SplitRefusal::AlreadySplit);
    }
    placement_refusal(course, index)
}

pub fn split_move_refusal(course_control: &CourseControlID, course: &Course, direction: SplitMoveDirection) -> Option<SplitRefusal> {
    let Some(index) = course.top_level_index(course_control) else { return Some(SplitRefusal::NoCourseControl) };
    if course.elements[index].control().is_none_or(|control| control.split.is_none()) {
        return Some(SplitRefusal::NotSplit);
    }
    let Some(target) = direction.step(index).filter(|target| placement_refusal(course, *target).is_none()) else {
        return Some(SplitRefusal::NoNeighbour);
    };
    if course.elements[target].control().is_some_and(|control| control.split.is_some()) {
        return Some(SplitRefusal::NeighbourIsSplit);
    }
    None
}

pub fn split_move_target<'c>(course_control: &CourseControlID, course: &'c Course, direction: SplitMoveDirection) -> Option<&'c CourseControl> {
    if split_move_refusal(course_control, course, direction).is_some() {
        return None;
    }
    let index = course.top_level_index(course_control)?;
    course.elements[direction.step(index)?].control()
}

fn update_split(
    event: &mut Event,
    course_control: &CourseControlID,
    course: &CourseID,
    mut body: impl FnMut(&mut Option<CourseSplit>),
) -> Result<(), EditError> {
    let index = event.courses.iter().position(|found| &found.id == course).ok_or(EditError::NoSuchCourse)?;
    let elements = updating_controls(&event.courses[index].elements, &mut |control| {
        if &control.id == course_control {
            body(&mut control.split);
        }
    });
    event.courses[index].elements = elements;
    Ok(())
}

pub fn insert_split(event: &mut Event, course_control: &CourseControlID, course: &CourseID) -> Result<(), EditError> {
    let found = event.course(course).ok_or(EditError::NoSuchCourse)?;
    if let Some(refusal) = split_insertion_refusal(course_control, found) {
        return Err(EditError::Split(refusal));
    }
    let kind = found
        .course_controls()
        .into_iter()
        .find(|control| &control.id == course_control)
        .and_then(|control| event.control(&control.control_id))
        .map(|control| control.kind);
    let split = CourseSplit { start_mark: SplitStartMark::default_mark(kind), numbering: SplitNumbering::Continuing };
    update_split(event, course_control, course, |slot| *slot = Some(split))
}

fn split_ids(course: &Course) -> Vec<CourseControlID> {
    course.split_controls().into_iter().map(|control| control.id.clone()).collect()
}

pub fn remove_split(event: &mut Event, course_control: &CourseControlID, course: &CourseID) -> Result<(), EditError> {
    let found = event.course(course).ok_or(EditError::NoSuchCourse)?;
    let before = split_ids(found);
    if !before.contains(course_control) {
        return Err(EditError::Split(SplitRefusal::NotSplit));
    }
    update_split(event, course_control, course, |slot| *slot = None)?;
    reattach_windows(event, course, &before, &HashMap::new());
    Ok(())
}

pub fn move_split(
    event: &mut Event,
    course_control: &CourseControlID,
    course: &CourseID,
    direction: SplitMoveDirection,
) -> Result<CourseControlID, EditError> {
    let found = event.course(course).ok_or(EditError::NoSuchCourse)?;
    if let Some(refusal) = split_move_refusal(course_control, found, direction) {
        return Err(EditError::Split(refusal));
    }
    let target = split_move_target(course_control, found, direction).map(|control| control.id.clone());
    let split = found.split_controls().into_iter().find(|control| &control.id == course_control).and_then(|control| control.split);
    let (Some(target), Some(split)) = (target, split) else {
        return Err(EditError::Split(SplitRefusal::NotSplit));
    };
    let before = split_ids(found);
    update_split(event, course_control, course, |slot| *slot = None)?;
    update_split(event, &target, course, |slot| *slot = Some(split))?;
    let moves = HashMap::from([(course_control.clone(), target.clone())]);
    reattach_windows(event, course, &before, &moves);
    Ok(target)
}

fn require_split(event: &Event, course_control: &CourseControlID, course: &CourseID) -> Result<(), EditError> {
    if event.course(course).is_some_and(|found| found.split_controls().iter().any(|control| &control.id == course_control)) {
        Ok(())
    } else {
        Err(EditError::Split(SplitRefusal::NotSplit))
    }
}

pub fn set_split_start_mark(event: &mut Event, mark: SplitStartMark, course_control: &CourseControlID, course: &CourseID) -> Result<(), EditError> {
    require_split(event, course_control, course)?;
    update_split(event, course_control, course, |slot| {
        if let Some(split) = slot {
            split.start_mark = mark;
        }
    })
}

pub fn set_split_numbering(event: &mut Event, numbering: SplitNumbering, course_control: &CourseControlID, course: &CourseID) -> Result<(), EditError> {
    require_split(event, course_control, course)?;
    update_split(event, course_control, course, |slot| {
        if let Some(split) = slot {
            split.numbering = numbering;
        }
    })
}
