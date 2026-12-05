use std::collections::{HashMap, HashSet};

use omstr_model::course_splits::SplitRangeReference;
use omstr_model::event::{ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};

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
