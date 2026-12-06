use omstr_model::event::{ControlID, Course, CourseID, Event, LegGap, LegSegment, MarkedSpan};
use omstr_path::SegmentedPath;

use crate::event_editing::EditError;
use crate::leg_editing::update_leg;

#[derive(Clone, Debug, PartialEq)]
pub struct LegReplacement {
    pub gaps_before: usize,
    pub gaps: Vec<LegGap>,
    pub widened_mark: bool,
    pub other_courses: usize,
}

impl LegReplacement {
    pub fn merged_gaps(&self) -> bool {
        self.gaps.len() < self.gaps_before
    }
}

pub fn courses_using_leg(event: &Event, from: &ControlID, to: &ControlID, except: Option<&CourseID>) -> Vec<CourseID> {
    event
        .courses
        .iter()
        .filter(|course| Some(&course.id) != except)
        .filter(|course| {
            shown_courses(event, course).iter().any(|shown| {
                event.legs_in_order(shown).iter().any(|(a, b)| &a.control_id == from && &b.control_id == to)
            })
        })
        .map(|course| course.id.clone())
        .collect()
}

pub fn shown_courses(event: &Event, course: &Course) -> Vec<Course> {
    if !course.has_forking_elements() {
        return vec![event.shown_course(course)];
    }
    let Ok(enumeration) = event.variations(course) else { return vec![event.shown_course(course)] };
    enumeration.variations.iter().filter_map(|variation| event.flattened(course, variation)).collect()
}

pub fn replace_leg_shape(
    event: &mut Event,
    from: &ControlID,
    to: &ControlID,
    course: &CourseID,
    shape: Vec<LegSegment>,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<LegReplacement, EditError> {
    let gaps_before = event.leg(from, to, course).map_or(0, |leg| leg.gaps.len());
    let old_path = event.leg_path(from, to, course);
    let snapshot = event.clone();
    let mut widened = false;
    let mut gaps = Vec::new();
    update_leg(event, from, to, course, random_bytes, |leg| {
        leg.shape = shape;
        if let Some(mark) = leg.marked_route {
            if mark != MarkedSpan::WHOLE_LEG {
                leg.marked_route = Some(MarkedSpan::WHOLE_LEG);
                widened = true;
            }
        }
        let (Some(old_path), Some(new_path)) = (old_path, snapshot.leg_path_of(leg)) else { return Ok(()) };
        leg.gaps = carried(&leg.gaps, &old_path, &new_path);
        gaps = leg.gaps.clone();
        Ok(())
    })?;
    let other_courses = courses_using_leg(event, from, to, Some(course)).len();
    Ok(LegReplacement { gaps_before, gaps, widened_mark: widened, other_courses })
}

pub fn carried(gaps: &[LegGap], old_path: &SegmentedPath, new_path: &SegmentedPath) -> Vec<LegGap> {
    let old_length = old_path.length();
    let new_length = new_path.length();
    let mut placed: Vec<LegGap> = gaps
        .iter()
        .map(|gap| {
            let middle = (gap.start + gap.length / 2.0).max(0.0).min(old_length);
            let along = new_path.nearest(old_path.point_at_distance(middle)).distance_along;
            let length = gap.length.min(new_length);
            LegGap { start: (along - length / 2.0).max(0.0).min(new_length - length), length }
        })
        .collect();
    placed.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut merged: Vec<LegGap> = Vec::new();
    for gap in placed {
        match merged.last_mut() {
            Some(last) if gap.start <= last.start + last.length => {
                last.length = (last.start + last.length).max(gap.start + gap.length) - last.start;
            }
            _ => merged.push(gap),
        }
    }
    merged
}
