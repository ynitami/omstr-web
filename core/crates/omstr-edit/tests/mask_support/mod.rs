#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::sync::atomic::{AtomicU64, Ordering};

use omstr_edit::event_editing::{add_control, insert_into, move_control, remove_from_course};
use omstr_edit::leg_editing::{add_bend, curve_leg, move_bend};
use omstr_edit::mask_editing::update_mask_section;
use omstr_model::course_mask::{CourseMask, LengthUnit, MapLength, MaskEdit, MaskEditOperation, MaskSection, MaskShape, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegID, LegSegment};
use omstr_model::primitives::{EntityID, MapPoint, MapRect};
use omstr_path::Rect;

use crate::mask_oracle::{MaskOracle, SplitMix64};

static NEXT: AtomicU64 = AtomicU64::new(1 << 40);

pub fn ids() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes[8..].copy_from_slice(&NEXT.fetch_add(1, Ordering::Relaxed).to_be_bytes());
    bytes
}

pub const ORACLE_TOLERANCE: f64 = 0.1;

pub fn assert_white_follows_the_definition(event: &Event, id: &CourseID, label: &str, samples: usize, seed: u64) {
    let course = event.course(id).expect("a course");
    let area = course.print_area.expect("a print area");
    let frame = Rect::new(area.min_x, area.min_y, area.max_x - area.min_x, area.max_y - area.min_y);
    if course.mask.as_ref().is_none_or(|mask| mask.sections.is_empty()) {
        assert!(event.mask_geometry(course, frame, None).is_none(), "{label}");
        return;
    }
    let geometry = event.mask_geometry(course, frame, None).unwrap_or_else(|| panic!("{label}: no mask"));
    let oracle = MaskOracle::new(event, course, frame);
    let mut rng = SplitMix64::new(seed);
    let mut compared = 0;
    for _ in 0..samples {
        let x = rng.range(frame.min_x() - 10.0, frame.max_x() + 10.0);
        let y = rng.range(frame.min_y() - 10.0, frame.max_y() + 10.0);
        let p = omstr_path::Point::new(x, y);
        let Some(expected) = oracle.expected_white(p, ORACLE_TOLERANCE) else { continue };
        compared += 1;
        assert_eq!(geometry.white.contains(p, omstr_path::Fill::WINDING), expected, "{label} {p:?}");
    }
    assert!(compared > samples / 2, "{label}: compared {compared} of {samples}");
}

pub struct SampleParts {
    pub count: usize,
    pub parts: usize,
}

impl SampleParts {
    pub fn range(&self, part: usize) -> std::ops::Range<usize> {
        (self.count * (part - 1) / self.parts)..(self.count * part / self.parts)
    }
}

pub struct MaskCase {
    pub seed: u64,
    pub event: Event,
    pub course_id: CourseID,
}

pub struct NoChangeToMake;

pub struct MaskCaseGenerator {
    rng: SplitMix64,
    state: u64,
}

pub const CHANGE_NAMES: [&str; 8] = [
    "move a control",
    "add a control",
    "remove a control",
    "bend a leg",
    "curve a leg",
    "change a section's range",
    "change a section's style",
    "change R and W",
];

impl MaskCaseGenerator {
    pub fn new(seed: u64) -> MaskCaseGenerator {
        MaskCaseGenerator { rng: SplitMix64::new(seed), state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.rng.next_u64()
    }

    pub fn roll(&mut self, lo: usize, hi: usize) -> usize {
        lo + (self.next() % (hi - lo + 1) as u64) as usize
    }

    pub fn real(&mut self, lo: f64, hi: f64) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.rng.range(lo, hi)
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.real(0.0, 1.0) < p
    }

    pub fn point(&mut self) -> MapPoint {
        let x = self.real(20.0, 180.0);
        let y = self.real(-180.0, -20.0);
        MapPoint::new(x, y)
    }

    fn positions(&mut self, count: usize) -> Vec<MapPoint> {
        let mut points: Vec<MapPoint> = (0..count).map(|_| self.point()).collect();
        if count >= 4 && self.chance(0.4) {
            let centre = self.point();
            let r = self.real(3.0, 8.0);
            points[0] = MapPoint::new(centre.x - r, centre.y);
            points[1] = MapPoint::new(centre.x + r, centre.y);
        }
        if count >= 5 && self.chance(0.4) {
            let (a, b) = (points[1], points[2]);
            let dx = self.real(-1.0, 1.0);
            let dy = self.real(-1.0, 1.0);
            points[3] = MapPoint::new((a.x + b.x) / 2.0 + dx, (a.y + b.y) / 2.0 + dy);
        }
        if count >= 6 && self.chance(0.4) {
            let centre = self.point();
            points[2] = MapPoint::new(centre.x - 20.0, centre.y - 20.0);
            points[3] = MapPoint::new(centre.x + 20.0, centre.y + 20.0);
            points[4] = MapPoint::new(centre.x - 20.0, centre.y + 20.0);
            points[5] = MapPoint::new(centre.x + 20.0, centre.y - 20.0);
        }
        points
    }

    pub fn length(&mut self, lo: f64, hi: f64) -> MapLength {
        match self.roll(0, 3) {
            0 => MapLength::metres(self.real(lo, hi)),
            1 => MapLength::new(self.real(lo, hi) / 10.0, LengthUnit::MapMillimetres),
            2 => MapLength::new(self.real(lo, hi) / 10.0, LengthUnit::PrintMillimetres),
            _ => MapLength::new(self.real(lo, hi) / 15.0, LengthUnit::PrintMillimetresScaledLikeCourseSymbols),
        }
    }

    fn style(&mut self) -> MaskStyle {
        if self.chance(0.5) {
            MaskStyle::Window
        } else {
            MaskStyle::Corridor
        }
    }

    fn section(&mut self, first: CourseControlID, last: CourseControlID, style: MaskStyle) -> MaskSection {
        let mut section = MaskSection::new(EntityID::from_random_bytes(ids()), first, last, style);
        section.radius = self.length(30.0, 120.0);
        section.width = self.length(40.0, 160.0);
        section
    }

    fn sections(&mut self, count: usize, ids: &[CourseControlID]) -> Vec<MaskSection> {
        if self.chance(0.25) {
            let style = self.style();
            return vec![self.section(ids[0].clone(), ids[count - 1].clone(), style)];
        }
        let mut result: Vec<MaskSection> = Vec::new();
        let mut index = self.roll(0, 1);
        while index < count {
            let span = self.roll(0, 3);
            let last = (count - 1).min(index + span);
            if self.chance(0.7) {
                let style = self.style();
                result.push(self.section(ids[index].clone(), ids[last].clone(), style));
            }
            let step = self.roll(0, 3) as i64 - 1;
            index = if step < 0 && last > index { last } else { last + 1 + step.max(0) as usize };
        }
        if result.is_empty() {
            result = vec![self.section(ids[1].clone(), ids[(count - 1).min(2)].clone(), MaskStyle::Corridor)];
        }
        result
    }

    fn shape(&mut self) -> MaskShape {
        match self.roll(0, 2) {
            0 => {
                let center = self.point();
                MaskShape::Circle { center, radius: self.real(5.0, 40.0) }
            }
            1 => {
                let (a, b) = (self.point(), self.point());
                MaskShape::Rectangle(MapRect::new(a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y)))
            }
            _ => {
                let count = self.roll(3, 6);
                MaskShape::Polygon((0..count).map(|_| self.point()).collect())
            }
        }
    }

    pub fn edits(&mut self) -> Vec<MaskEdit> {
        let operations =
            [MaskEditOperation::AddToWhiteRange, MaskEditOperation::RemoveFromWhiteRange, MaskEditOperation::AddWhite, MaskEditOperation::RemoveWhite];
        let count = self.roll(1, 5);
        (0..count)
            .map(|_| {
                let operation = operations[self.roll(0, 3)];
                let shape = self.shape();
                let is_enabled = self.chance(0.85);
                MaskEdit { id: EntityID::from_random_bytes(ids()), operation, shape, is_enabled }
            })
            .collect()
    }

    pub fn make(&mut self) -> MaskCase {
        let seed = self.state;
        let mut event = Event::new("Mask case", 10000);
        let count = self.roll(4, 10);
        event.controls = self
            .positions(count)
            .into_iter()
            .enumerate()
            .map(|(index, position)| {
                let kind = if index == 0 {
                    ControlKind::Start
                } else if index == count - 1 {
                    ControlKind::Finish
                } else {
                    ControlKind::Control
                };
                Control::new(ControlID::new(format!("c{index}")), (31 + index).to_string(), kind, position)
            })
            .collect();
        let scale = if self.chance(0.5) { 10000 } else { 15000 };
        let mut course = Course::new(CourseID::new("course"), "Course", scale);
        for index in 0..count - 1 {
            if !self.chance(0.35) {
                continue;
            }
            let mut leg = Leg::new(LegID::from_random_bytes(ids()), ControlID::new(format!("c{index}")), ControlID::new(format!("c{}", index + 1)));
            let (a, b) = (event.controls[index].position, event.controls[index + 1].position);
            if self.chance(0.5) {
                let c1 = MapPoint::new(b.x + self.real(-30.0, 30.0), b.y + self.real(-30.0, 30.0));
                let c2 = MapPoint::new(a.x + self.real(-30.0, 30.0), a.y + self.real(-30.0, 30.0));
                leg.shape = vec![LegSegment { control1: Some(c1), control2: Some(c2), bend: None }];
            } else {
                let bend = MapPoint::new((a.x + b.x) / 2.0 + self.real(-25.0, 25.0), (a.y + b.y) / 2.0 + self.real(-25.0, 25.0));
                leg.shape = vec![LegSegment { control1: None, control2: None, bend: Some(bend) }, LegSegment { control1: None, control2: None, bend: None }];
            }
            course.legs.push(leg);
        }
        let ids_list: Vec<CourseControlID> = (0..count).map(|index| CourseControlID::new(format!("cc{index}"))).collect();
        course.elements =
            (0..count).map(|index| CourseElement::Control(CourseControl::new(ids_list[index].clone(), ControlID::new(format!("c{index}"))))).collect();
        course.print_area = Some(MapRect::new(0.0, -200.0, 200.0, 0.0));
        let sections = self.sections(count, &ids_list);
        let keep_clear = self.length(30.0, 100.0);
        course.mask = Some(CourseMask { sections, white_opacity_percent: 100.0, keep_clear, ..CourseMask::default() });
        event.courses = vec![course];
        MaskCase { seed, event, course_id: CourseID::new("course") }
    }

    pub fn change(&mut self, event: &mut Event, id: &CourseID) -> Result<&'static str, NoChangeToMake> {
        let name = CHANGE_NAMES[self.roll(0, CHANGE_NAMES.len() - 1)];
        let course = event.course(id).unwrap().clone();
        let placed: Vec<CourseControl> = course.course_controls().into_iter().cloned().collect();
        let leg = self.roll(0, placed.len() - 2);
        let (from, to) = (placed[leg].control_id.clone(), placed[leg + 1].control_id.clone());
        let sections = course.mask.as_ref().map(|mask| mask.sections.clone()).unwrap_or_default();
        let refused = |_| NoChangeToMake;
        match name {
            "move a control" => {
                let index = self.roll(0, placed.len() - 1);
                let to = self.point();
                move_control(event, &placed[index].control_id, to).map_err(refused)?;
            }
            "add a control" => {
                let at = self.point();
                let added = add_control(event, ControlKind::Control, at, None, &mut ids);
                let index = self.roll(1, placed.len() - 1);
                insert_into(event, &added, id, Some(index), &mut ids).map_err(refused)?;
            }
            "remove a control" => {
                if placed.len() <= 3 {
                    return Err(NoChangeToMake);
                }
                let index = self.roll(1, placed.len() - 2);
                remove_from_course(event, &placed[index].id, id).map_err(refused)?;
            }
            "bend a leg" => {
                let a = event.control(&from).unwrap().position;
                let b = event.control(&to).unwrap().position;
                let index = add_bend(event, &from, &to, id, MapPoint::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0), &mut ids).map_err(refused)?;
                let target = self.point();
                move_bend(event, &from, &to, id, index, target, &mut ids).map_err(refused)?;
            }
            "curve a leg" => {
                let through = self.point();
                curve_leg(event, &from, &to, id, through, &mut ids).map_err(refused)?;
            }
            "change a section's range" => {
                if sections.is_empty() {
                    return Err(NoChangeToMake);
                }
                let first = self.roll(0, placed.len() - 1);
                let last = self.roll(first, placed.len() - 1);
                let target = sections[self.roll(0, sections.len() - 1)].id.clone();
                let (first_id, last_id) = (placed[first].id.clone(), placed[last].id.clone());
                update_mask_section(event, &target, id, |section| {
                    section.first = first_id;
                    section.last = last_id;
                })
                .map_err(|_| NoChangeToMake)?;
            }
            "change a section's style" => {
                if sections.is_empty() {
                    return Err(NoChangeToMake);
                }
                let target = sections[self.roll(0, sections.len() - 1)].id.clone();
                update_mask_section(event, &target, id, |section| {
                    section.style = if section.style == MaskStyle::Window { MaskStyle::Corridor } else { MaskStyle::Window };
                })
                .map_err(|_| NoChangeToMake)?;
            }
            _ => {
                if sections.is_empty() {
                    return Err(NoChangeToMake);
                }
                let radius = self.length(30.0, 120.0);
                let width = self.length(40.0, 160.0);
                let target = sections[self.roll(0, sections.len() - 1)].id.clone();
                update_mask_section(event, &target, id, |section| {
                    section.radius = radius;
                    section.width = width;
                })
                .map_err(|_| NoChangeToMake)?;
            }
        }
        Ok(name)
    }
}
