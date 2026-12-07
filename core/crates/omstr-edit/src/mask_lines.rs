use std::fmt;

use omstr_model::course_mask::{MapLength, MaskEdit, MaskEditOperation, MaskSection, MaskShape, MaskStyle};
use omstr_model::event::{Control, Course, Event};
use omstr_model::north_lines::NorthLineSymbols;
use omstr_model::primitives::{MapPoint, MapRect};

use crate::event_editing::{add_course, insert_into, move_control, new_id, set_print_area, set_print_scale, EditError};
use crate::leg_editing::{add_bend, move_bend};
use crate::leg_replacement::courses_using_leg;
use crate::mask_editing::{add_mask_edit, add_mask_section, set_keep_clear, set_white_opacity, MaskEditError};
use crate::swift_text::{non_empty_parts, same, statement_lines, swift_double, swift_double_description, swift_int};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskLinesError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for MaskLinesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.message)
    }
}

const OPERATIONS: [(&str, MaskEditOperation); 4] = [
    ("add-range", MaskEditOperation::AddToWhiteRange),
    ("add-white", MaskEditOperation::AddWhite),
    ("remove-range", MaskEditOperation::RemoveFromWhiteRange),
    ("remove-white", MaskEditOperation::RemoveWhite),
];

const STYLES: [(&str, MaskStyle); 2] = [("window", MaskStyle::Window), ("corridor", MaskStyle::Corridor)];

enum Failure {
    Line(String),
    Edit(String),
}

impl From<EditError> for Failure {
    fn from(error: EditError) -> Self {
        Failure::Edit(error.description())
    }
}

impl From<MaskEditError> for Failure {
    fn from(error: MaskEditError) -> Self {
        Failure::Edit(error.swift_description())
    }
}

pub fn apply(text: &str, base: &Event, random_bytes: &mut impl FnMut() -> [u8; 16]) -> Result<Event, MaskLinesError> {
    let mut event = base.clone();
    for (number, words) in statement_lines(text) {
        let Some((keyword, rest)) = words.split_first() else { continue };
        let mut reader = Reader { words: rest.to_vec(), event: event.clone() };
        match reader.statement(keyword, random_bytes) {
            Ok(()) => event = reader.event,
            Err(Failure::Line(message) | Failure::Edit(message)) => return Err(MaskLinesError { line: number, message }),
        }
    }
    Ok(event)
}

struct Reader {
    words: Vec<String>,
    event: Event,
}

fn fail<T>(message: impl Into<String>) -> Result<T, Failure> {
    Err(Failure::Line(message.into()))
}

impl Reader {
    fn next(&mut self, what: &str) -> Result<String, Failure> {
        if self.words.is_empty() {
            return fail(format!("missing {what}"));
        }
        Ok(self.words.remove(0))
    }

    fn number(&mut self, what: &str) -> Result<f64, Failure> {
        let word = self.next(what)?;
        match swift_double(&word) {
            Some(value) => Ok(value),
            None => fail(format!("{what} is not a number: {word}")),
        }
    }

    fn whole_number(&mut self, what: &str) -> Result<i64, Failure> {
        let value = self.number(what)?;
        match swift_int(value) {
            Some(whole) => Ok(whole),
            None => fail(format!("{what} is out of range: {}", swift_double_description(value))),
        }
    }

    fn finished(&self) -> Result<(), Failure> {
        if self.words.is_empty() {
            Ok(())
        } else {
            fail(format!("unexpected {}", self.words.join(" ")))
        }
    }

    fn course(&mut self) -> Result<Course, Failure> {
        let name = self.next("course name")?;
        match self.event.courses.iter().find(|course| same(&course.name, &name)) {
            Some(found) => Ok(found.clone()),
            None => fail(format!("no course named {name}")),
        }
    }

    fn control(&self, code: &str) -> Result<Control, Failure> {
        match self.event.controls.iter().find(|control| same(&control.code, code)) {
            Some(found) => Ok(found.clone()),
            None => fail(format!("no control with code {code}")),
        }
    }

    fn point(&mut self) -> Result<MapPoint, Failure> {
        let word = self.next("point")?;
        let malformed = || format!("expected x,y or CODE:dx,dy, got {word}");
        let (anchor, offset) = if word.contains(':') {
            let parts = non_empty_parts(&word, ':');
            if parts.len() < 2 {
                return fail(malformed());
            }
            (Some(parts[0].to_string()), parts[1].to_string())
        } else {
            (None, word.clone())
        };
        let values: Vec<f64> = non_empty_parts(&offset, ',').into_iter().filter_map(swift_double).collect();
        if values.len() != 2 {
            return fail(malformed());
        }
        let origin = match anchor {
            Some(code) => self.control(&code)?.position,
            None => MapPoint::new(0.0, 0.0),
        };
        Ok(MapPoint::new(origin.x + values[0], origin.y + values[1]))
    }

    fn shape(&mut self) -> Result<MaskShape, Failure> {
        match self.next("shape")?.as_str() {
            "circle" => {
                let center = self.point()?;
                Ok(MaskShape::Circle { center, radius: self.number("radius")? })
            }
            "rect" => {
                let a = self.point()?;
                let b = self.point()?;
                Ok(MaskShape::Rectangle(MapRect::new(a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y))))
            }
            "polygon" => {
                let mut points = Vec::new();
                while !self.words.is_empty() {
                    points.push(self.point()?);
                }
                if points.len() < 3 {
                    return fail("a polygon needs at least 3 points");
                }
                Ok(MaskShape::Polygon(points))
            }
            other => fail(format!("unknown shape {other}")),
        }
    }

    fn statement(&mut self, keyword: &str, random_bytes: &mut impl FnMut() -> [u8; 16]) -> Result<(), Failure> {
        match keyword {
            "course" => {
                let shape = "expected: course NAME like TEMPLATE = CODE ...";
                let name = self.next("course name")?;
                if self.next("like")? != "like" {
                    return fail(shape);
                }
                let template = self.course()?;
                if self.next("=")? != "=" {
                    return fail(shape);
                }
                if self.event.courses.iter().any(|course| same(&course.name, &name)) {
                    return fail(format!("a course named {name} already exists"));
                }
                let codes = std::mem::take(&mut self.words);
                if codes.len() < 2 {
                    return fail("a course needs at least 2 controls");
                }
                let controls: Vec<_> = codes.iter().map(|code| self.control(code).map(|control| control.id)).collect::<Result<_, _>>()?;
                let id = add_course(&mut self.event, &name, template.print_scale, random_bytes);
                set_print_area(&mut self.event, template.print_area, &id)?;
                for control in controls {
                    insert_into(&mut self.event, &control, &id, None, random_bytes)?;
                }
            }
            "scale" => {
                let target = self.course()?;
                let scale = self.whole_number("scale")?;
                self.finished()?;
                set_print_scale(&mut self.event, scale, &target.id)?;
            }
            "section" => {
                let target = self.course()?;
                let tops: Vec<_> = target.elements.iter().filter_map(|element| element.control().map(|control| control.id.clone())).collect();
                let first = self.whole_number("first position")?;
                let last = self.whole_number("last position")?;
                let index = |position: i64| usize::try_from(position - 1).ok().filter(|index| *index < tops.len());
                let (Some(first), Some(last)) = (index(first), index(last)) else {
                    return fail(format!("positions run from 1 to {}", tops.len()));
                };
                let style_word = self.next("style")?;
                let Some(style) = STYLES.iter().find(|(word, _)| *word == style_word).map(|(_, style)| *style) else {
                    return fail(format!("style is window or corridor, got {style_word}"));
                };
                let mut section = MaskSection::new(new_id(random_bytes), tops[first].clone(), tops[last].clone(), style);
                while !self.words.is_empty() {
                    let option = self.next("option")?;
                    let refused = format!("expected R=METRES or W=METRES, got {option}");
                    let parts = non_empty_parts(&option, '=');
                    let metres = if parts.len() == 2 { swift_double(parts[1]) } else { None };
                    let Some(metres) = metres else { return fail(refused) };
                    match parts[0] {
                        "R" => section.radius = MapLength::metres(metres),
                        "W" => section.width = MapLength::metres(metres),
                        _ => return fail(refused),
                    }
                }
                add_mask_section(&mut self.event, section, &target.id)?;
            }
            "opacity" => {
                let target = self.course()?;
                let percent = self.number("opacity")?;
                self.finished()?;
                set_white_opacity(&mut self.event, percent, &target.id)?;
            }
            "keep-clear" => {
                let target = self.course()?;
                let metres = self.number("metres")?;
                self.finished()?;
                set_keep_clear(&mut self.event, MapLength::metres(metres), &target.id)?;
            }
            "edit" => {
                let target = self.course()?;
                let operation_word = self.next("operation")?;
                let Some(operation) = OPERATIONS.iter().find(|(word, _)| *word == operation_word).map(|(_, operation)| *operation) else {
                    let names: Vec<&str> = OPERATIONS.iter().map(|(word, _)| *word).collect();
                    return fail(format!("operation is one of {}, got {operation_word}", names.join(", ")));
                };
                let shape = self.shape()?;
                let edit = MaskEdit { id: new_id(random_bytes), operation, shape, is_enabled: true };
                self.finished()?;
                add_mask_edit(&mut self.event, edit, &target.id, None)?;
            }
            "move" => {
                let code = self.next("control code")?;
                let moved = self.control(&code)?;
                let to = self.point()?;
                self.finished()?;
                move_control(&mut self.event, &moved.id, to)?;
            }
            "bend" => {
                let from_code = self.next("from code")?;
                let from = self.control(&from_code)?;
                let to_code = self.next("to code")?;
                let to = self.control(&to_code)?;
                let target = self.point()?;
                self.finished()?;
                let middle = MapPoint::new((from.position.x + to.position.x) / 2.0, (from.position.y + to.position.y) / 2.0);
                let courses = courses_using_leg(&self.event, &from.id, &to.id, None);
                if courses.is_empty() {
                    return fail(format!("no course uses {} to {}", from.code, to.code));
                }
                for course in courses {
                    let index = add_bend(&mut self.event, &from.id, &to.id, &course, middle, random_bytes)?;
                    move_bend(&mut self.event, &from.id, &to.id, &course, index, target, random_bytes)?;
                }
            }
            "north-line-symbols" => {
                let choice = match self.words.first().map(String::as_str) {
                    Some("automatic") => NorthLineSymbols::Automatic,
                    Some("none") => NorthLineSymbols::None,
                    None => return fail("expected: north-line-symbols automatic | none | CODE ..."),
                    Some(_) => NorthLineSymbols::Chosen(self.words.clone()),
                };
                self.words.clear();
                for underlay in &mut self.event.underlays {
                    underlay.north_line_symbols = choice.clone();
                }
            }
            other => return fail(format!("unknown statement {other}")),
        }
        Ok(())
    }
}
