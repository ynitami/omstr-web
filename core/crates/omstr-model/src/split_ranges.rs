use std::collections::HashMap;

use omstr_path::Point;

use crate::event::{ControlID, ControlKind, CourseControlID};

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
