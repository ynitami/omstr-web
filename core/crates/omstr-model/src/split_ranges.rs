use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;

use omstr_path::Point;

use crate::course_layout::{CourseLayout, CourseLayoutError};
use crate::course_mask::MaskSection;
use crate::course_splits::{SplitNumbering, SplitRangeReference, SplitStartMark};
use crate::event::{ControlID, ControlKind, Course, CourseControlID, CourseElement, Event};
use crate::leg_geometry::CourseLength;
use crate::symbology::CourseSymbolCatalog;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitPointMark {
    Start,
    MapExchange,
    PlainCircle,
}

impl SplitPointMark {
    pub fn drawn_kind(&self) -> ControlKind {
        match self {
            SplitPointMark::Start => ControlKind::Start,
            SplitPointMark::MapExchange => ControlKind::MapExchange,
            SplitPointMark::PlainCircle => ControlKind::Control,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SplitPointDrawing {
    pub mark: Option<SplitPointMark>,
    pub heading: Option<ControlID>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplitRangeDrawing {
    pub points: HashMap<CourseControlID, SplitPointDrawing>,
    pub number_texts: HashMap<CourseControlID, String>,
    pub number_centers: HashMap<CourseControlID, Point>,
}

impl SplitRangeDrawing {
    pub fn drawn_kind(&self, course_control: &CourseControlID, kind: ControlKind) -> ControlKind {
        self.points.get(course_control).and_then(|point| point.mark).map_or(kind, |mark| mark.drawn_kind())
    }
}

impl SplitStartMark {
    pub fn point_mark(&self) -> SplitPointMark {
        match self {
            SplitStartMark::Start => SplitPointMark::Start,
            SplitStartMark::MapExchange => SplitPointMark::MapExchange,
        }
    }

    pub fn default_mark(kind: Option<ControlKind>) -> SplitStartMark {
        if kind == Some(ControlKind::MapExchange) {
            SplitStartMark::MapExchange
        } else {
            SplitStartMark::Start
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitRange {
    pub number: usize,
    pub reference: SplitRangeReference,
    pub bounds: RangeInclusive<usize>,
}

impl SplitRange {
    pub fn contains_leg(&self, index: usize) -> bool {
        *self.bounds.start() <= index && index + 1 <= *self.bounds.end()
    }
}

impl Course {
    pub fn split_ranges(&self) -> Vec<SplitRange> {
        let splits = self.split_indices();
        if splits.is_empty() {
            return Vec::new();
        }
        let starts = std::iter::once(0).chain(splits.iter().copied());
        let ends = splits.iter().copied().chain(std::iter::once(self.elements.len().saturating_sub(1)));
        starts
            .zip(ends)
            .enumerate()
            .map(|(offset, (start, end))| SplitRange {
                number: offset + 1,
                reference: if offset == 0 {
                    SplitRangeReference::FIRST
                } else {
                    SplitRangeReference { after: self.elements[start].control().map(|control| control.id.clone()) }
                },
                bounds: start..=end,
            })
            .collect()
    }

    pub fn split_range(&self, reference: Option<&SplitRangeReference>) -> Option<SplitRange> {
        let reference = reference?;
        self.split_ranges().into_iter().find(|range| &range.reference == reference)
    }

    pub fn split_range_copy(&self, range: &SplitRange) -> Course {
        let mut copy = self.clone();
        copy.elements = self.elements.get(range.bounds.clone()).map(<[CourseElement]>::to_vec).unwrap_or_default();
        if let Some(mask) = &mut copy.mask {
            mask.sections = mask.sections.iter().filter_map(|section| self.cut(section, &range.bounds)).collect();
        }
        copy
    }

    pub fn cut(&self, section: &MaskSection, bounds: &RangeInclusive<usize>) -> Option<MaskSection> {
        let original = self.element_range(section)?;
        if original.start() == original.end() {
            return bounds.contains(original.start()).then(|| section.clone());
        }
        let lower = *original.start().max(bounds.start());
        let upper = *original.end().min(bounds.end());
        if lower >= upper {
            return None;
        }
        let first = self.elements.get(lower)?.control()?.id.clone();
        let last = self.elements.get(upper)?.control()?.id.clone();
        Some(MaskSection { first, last, ..section.clone() })
    }
}

impl Event {
    pub fn split_range_number_texts(&self, course: &Course) -> HashMap<usize, HashMap<CourseControlID, String>> {
        let mut result = HashMap::new();
        let mut counter = 0;
        for range in course.split_ranges() {
            let first = course.elements.get(*range.bounds.start()).and_then(CourseElement::control);
            if range.number > 1 && first.and_then(|control| control.split).is_some_and(|split| split.numbering == SplitNumbering::Restarting) {
                counter = 0;
            }
            let mut ordinals: HashMap<&ControlID, Vec<usize>> = HashMap::new();
            let mut order: Vec<(&CourseControlID, &ControlID)> = Vec::new();
            let skipped = usize::from(range.number > 1);
            for element in course.elements.get(range.bounds.clone()).unwrap_or_default().iter().skip(skipped) {
                let Some(course_control) = element.control() else { continue };
                if self.control(&course_control.control_id).map(|control| control.kind) != Some(ControlKind::Control) {
                    continue;
                }
                counter += 1;
                ordinals.entry(&course_control.control_id).or_default().push(counter);
                order.push((&course_control.id, &course_control.control_id));
            }
            let mut texts = HashMap::new();
            let mut seen: HashSet<&ControlID> = HashSet::new();
            for (course_control_id, control_id) in order {
                if !seen.insert(control_id) {
                    continue;
                }
                let joined = ordinals[control_id].iter().map(usize::to_string).collect::<Vec<_>>().join("/");
                texts.insert(course_control_id.clone(), joined);
            }
            result.insert(range.number, texts);
        }
        result
    }

    pub fn split_range_drawing(&self, course: &Course, range: &SplitRange) -> SplitRangeDrawing {
        let mut points = HashMap::new();
        let (start, end) = (*range.bounds.start(), *range.bounds.end());
        if range.number > 1 {
            if let Some(first) = course.elements.get(start).and_then(CourseElement::control) {
                if let Some(split) = first.split {
                    points.insert(first.id.clone(), SplitPointDrawing { mark: Some(split.start_mark.point_mark()), heading: None });
                }
            }
        }
        if end + 1 < course.elements.len() {
            if let Some(last) = course.elements.get(end).and_then(CourseElement::control) {
                let kind = self.control(&last.control_id).map(|control| control.kind);
                let heading = course.elements[end + 1..]
                    .iter()
                    .filter_map(CourseElement::control)
                    .find(|control| control.control_id != last.control_id)
                    .map(|control| control.control_id.clone());
                let mark = (kind == Some(ControlKind::MapExchange)).then_some(SplitPointMark::PlainCircle);
                points.insert(last.id.clone(), SplitPointDrawing { mark, heading });
            }
        }
        let number_texts = self.split_range_number_texts(course).remove(&range.number).unwrap_or_default();
        SplitRangeDrawing { points, number_texts, number_centers: HashMap::new() }
    }

    pub fn split_range_layout(&self, range: &SplitRange, course: &Course) -> Result<CourseLayout<'static>, CourseLayoutError> {
        self.split_range_layout_with(range, course, CourseSymbolCatalog::isom2017_2())
    }

    pub fn split_range_layout_with<'a>(
        &self,
        range: &SplitRange,
        course: &Course,
        catalog: &'a CourseSymbolCatalog,
    ) -> Result<CourseLayout<'a>, CourseLayoutError> {
        let whole = self.build_layout(course, None, catalog)?;
        let mut drawing = self.split_range_drawing(course, range);
        let mut whole_centers: HashMap<&CourseControlID, Point> = HashMap::new();
        for number in &whole.numbers {
            whole_centers.entry(&number.course_control).or_insert(number.center.point());
        }
        for id in drawing.number_texts.keys() {
            if let Some(center) = whole_centers.get(id) {
                drawing.number_centers.insert(id.clone(), *center);
            }
        }
        self.build_layout(&course.split_range_copy(range), Some(&drawing), catalog)
    }

    pub fn split_range_length(&self, range: &SplitRange, course: &Course) -> CourseLength {
        self.length(&course.split_range_copy(range))
    }
}
