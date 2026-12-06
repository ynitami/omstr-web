use std::fmt;

use omstr_model::control_description::{ControlDescription, DescriptionDimensions, DescriptionInstruction, DescriptionPlacement};
use omstr_model::event::{ControlKind, Course, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbolCatalog};
use omstr_model::text::trimming_whitespaces;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::description_cell::column_raw_value;
use crate::description_editing::{place_descriptions, set_description, set_finish_instruction, set_instruction};
use crate::event_editing::EditError;

pub const DESCRIPTION_COLUMNS: [DescriptionColumn; 6] =
    [DescriptionColumn::C, DescriptionColumn::D, DescriptionColumn::E, DescriptionColumn::F, DescriptionColumn::G, DescriptionColumn::H];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptionLinesError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for DescriptionLinesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for DescriptionLinesError {}

#[derive(Clone, Debug, PartialEq)]
pub enum DescriptionLinesFailure {
    Line(DescriptionLinesError),
    Edit(EditError),
}

impl DescriptionLinesFailure {
    pub fn line_error(&self) -> Option<&DescriptionLinesError> {
        match self {
            DescriptionLinesFailure::Line(error) => Some(error),
            DescriptionLinesFailure::Edit(_) => None,
        }
    }
}

impl From<DescriptionLinesError> for DescriptionLinesFailure {
    fn from(error: DescriptionLinesError) -> Self {
        DescriptionLinesFailure::Line(error)
    }
}

impl From<EditError> for DescriptionLinesFailure {
    fn from(error: EditError) -> Self {
        DescriptionLinesFailure::Edit(error)
    }
}

pub fn description_value(description: &ControlDescription, column: DescriptionColumn) -> Option<&str> {
    match column {
        DescriptionColumn::C => description.similar.as_deref(),
        DescriptionColumn::D => description.feature.as_deref(),
        DescriptionColumn::E => description.appearance.as_deref(),
        DescriptionColumn::F => match &description.dimensions {
            Some(DescriptionDimensions::Symbol(id)) => Some(id),
            Some(DescriptionDimensions::Text(text)) => Some(text),
            None => None,
        },
        DescriptionColumn::G => description.location.as_deref(),
        DescriptionColumn::H => description.other.as_deref(),
        DescriptionColumn::Start | DescriptionColumn::Instruction | DescriptionColumn::Finish | DescriptionColumn::StartDistance => None,
    }
}

pub fn set_description_value(
    description: &mut ControlDescription,
    column: DescriptionColumn,
    value: Option<String>,
    catalog: &DescriptionSymbolCatalog,
) {
    match column {
        DescriptionColumn::C => description.similar = value,
        DescriptionColumn::D => description.feature = value,
        DescriptionColumn::E => description.appearance = value,
        DescriptionColumn::F => {
            description.dimensions = value.map(|value| {
                if catalog.symbol(&value).is_some_and(|symbol| symbol.column == DescriptionColumn::F) {
                    DescriptionDimensions::Symbol(value)
                } else {
                    DescriptionDimensions::Text(value)
                }
            })
        }
        DescriptionColumn::G => description.location = value,
        DescriptionColumn::H => description.other = value,
        DescriptionColumn::Start | DescriptionColumn::Instruction | DescriptionColumn::Finish | DescriptionColumn::StartDistance => {}
    }
}

pub fn apply(text: &str, base: &Event) -> Result<Event, DescriptionLinesFailure> {
    apply_with_catalog(text, base, DescriptionSymbolCatalog::control_descriptions_2024())
}

pub fn apply_with_catalog(text: &str, base: &Event, catalog: &DescriptionSymbolCatalog) -> Result<Event, DescriptionLinesFailure> {
    let mut event = base.clone();
    for (index, raw) in text.split(is_newline).enumerate() {
        let statement = Statement { number: index + 1, cells: cells_of(raw), catalog };
        let Some(keyword) = statement.cells.first().filter(|keyword| !keyword.is_empty()) else { continue };
        match keyword.as_str() {
            "control" => statement.control(&mut event)?,
            "after" => statement.after(&mut event)?,
            "finish" => statement.finish(&mut event)?,
            "place" => statement.place(&mut event)?,
            other => return Err(statement.fail(format!("unknown statement {other}")).into()),
        }
    }
    Ok(event)
}

fn is_newline(c: char) -> bool {
    matches!(c, '\u{000A}'..='\u{000D}' | '\u{0085}' | '\u{2028}' | '\u{2029}')
}

fn cells_of(raw: &str) -> Vec<String> {
    let line = trimming_whitespaces(before_comment(raw));
    line.split('\t').map(|cell| trimming_whitespaces(cell).to_string()).collect()
}

fn before_comment(raw: &str) -> &str {
    let mut characters = raw.char_indices().peekable();
    while let Some((offset, c)) = characters.next() {
        let extended = characters.peek().is_some_and(|&(_, next)| extends_cluster(next));
        if c == '#' && !extended {
            return &raw[..offset];
        }
    }
    raw
}

fn extends_cluster(c: char) -> bool {
    is_combining_mark(c) || c == '\u{200D}' || ('\u{1F3FB}'..='\u{1F3FF}').contains(&c)
}

fn same_text(a: &str, b: &str) -> bool {
    a.nfc().eq(b.nfc())
}

struct Statement<'c> {
    number: usize,
    cells: Vec<String>,
    catalog: &'c DescriptionSymbolCatalog,
}

impl Statement<'_> {
    fn fail(&self, message: impl Into<String>) -> DescriptionLinesError {
        DescriptionLinesError { line: self.number, message: message.into() }
    }

    fn symbol(&self, id: &str, column: DescriptionColumn) -> Result<String, DescriptionLinesError> {
        match self.catalog.symbol(id) {
            Some(found) if found.column == column => Ok(found.id.clone()),
            Some(_) | None => Err(self.fail(format!("{id} is not a column {} symbol", column_raw_value(column)))),
        }
    }

    fn course<'e>(&self, event: &'e Event, name: &str) -> Result<&'e Course, DescriptionLinesError> {
        event.courses.iter().find(|course| same_text(&course.name, name)).ok_or_else(|| self.fail(format!("no course named {name}")))
    }

    fn length(&self, index: usize) -> Result<Option<f64>, DescriptionLinesError> {
        let Some(cell) = self.cells.get(index).filter(|cell| !cell.is_empty()) else { return Ok(None) };
        match swift_double(cell) {
            Some(value) if value > 0.0 => Ok(Some(value)),
            Some(_) | None => Err(self.fail(format!("length {cell} is not a positive number of metres"))),
        }
    }

    fn control(&self, event: &mut Event) -> Result<(), DescriptionLinesFailure> {
        if self.cells.len() != 8 {
            return Err(self.fail("expected: control CODE C D E F G H (8 tab-separated cells)").into());
        }
        let code = &self.cells[1];
        let control = event
            .controls
            .iter()
            .find(|control| same_text(&control.code, code))
            .map(|control| control.id.clone())
            .ok_or_else(|| self.fail(format!("no control with code {code}")))?;
        let mut description = ControlDescription::default();
        for (offset, column) in DESCRIPTION_COLUMNS.into_iter().enumerate() {
            let cell = &self.cells[offset + 2];
            if cell == "-" || cell.is_empty() {
                continue;
            }
            let is_size =
                column == DescriptionColumn::F && self.catalog.symbol(cell).is_none_or(|symbol| symbol.column != DescriptionColumn::F);
            let value = if is_size { cell.clone() } else { self.symbol(cell, column)? };
            set_description_value(&mut description, column, Some(value), self.catalog);
        }
        Ok(set_description(event, description, &control)?)
    }

    fn after(&self, event: &mut Event) -> Result<(), DescriptionLinesFailure> {
        if self.cells.len() != 4 && self.cells.len() != 5 {
            return Err(self.fail("expected: after COURSE CODE SYMBOL [METRES]").into());
        }
        let found = self.course(event, &self.cells[1])?;
        let code = &self.cells[2];
        let course_controls = found.course_controls();
        let matches: Vec<_> = course_controls
            .iter()
            .filter(|placed| event.control(&placed.control_id).is_some_and(|control| same_text(&control.code, code)))
            .collect();
        let [course_control] = matches.as_slice() else {
            let course = &self.cells[1];
            return Err(self.fail(if matches.is_empty() {
                format!("{code} is not on {course}")
            } else {
                format!("{code} is on {course} more than once")
            }).into());
        };
        let starts_the_course = event.control(&course_control.control_id).is_some_and(|control| control.kind == ControlKind::Start)
            && course_controls.first().is_some_and(|first| first.id == course_control.id);
        let id = &self.cells[3];
        let column = if starts_the_course && self.catalog.symbol(id).is_some_and(|symbol| symbol.column == DescriptionColumn::StartDistance) {
            DescriptionColumn::StartDistance
        } else {
            DescriptionColumn::Instruction
        };
        let instruction = DescriptionInstruction { symbol: self.symbol(id, column)?, length: self.length(4)? };
        let after = course_control.id.clone();
        let course = found.id.clone();
        Ok(set_instruction(event, Some(instruction), &after, &course)?)
    }

    fn finish(&self, event: &mut Event) -> Result<(), DescriptionLinesFailure> {
        if self.cells.len() != 3 && self.cells.len() != 4 {
            return Err(self.fail("expected: finish COURSE SYMBOL [METRES]").into());
        }
        let course = self.course(event, &self.cells[1])?.id.clone();
        let instruction = DescriptionInstruction { symbol: self.symbol(&self.cells[2], DescriptionColumn::Finish)?, length: self.length(3)? };
        Ok(set_finish_instruction(event, Some(instruction), &course)?)
    }

    fn place(&self, event: &mut Event) -> Result<(), DescriptionLinesError> {
        let numbers = (self.cells.len() == 5).then(|| (swift_double(&self.cells[2]), swift_double(&self.cells[3]), swift_double(&self.cells[4])));
        let Some((Some(x), Some(y), Some(cell))) = numbers else {
            return Err(self.fail("expected: place COURSE X Y CELL"));
        };
        let course = self.course(event, &self.cells[1])?.id.clone();
        let placement = DescriptionPlacement { top_left: MapPoint::new(x, y), cell_size: cell };
        place_descriptions(event, Some(placement), &course).map_err(|_| self.fail(format!("cell size {} is not positive", self.cells[4])))
    }
}

fn swift_double(text: &str) -> Option<f64> {
    let (negative, unsigned) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let magnitude = if let Some(hex) = unsigned.strip_prefix("0x") {
        hexadecimal(hex)?
    } else if let Some(payload) = nan_payload(unsigned) {
        payload?
    } else {
        return text.parse().ok();
    };
    Some(if negative { -magnitude } else { magnitude })
}

fn nan_payload(text: &str) -> Option<Option<f64>> {
    let head = text.get(..4)?;
    if !head.eq_ignore_ascii_case("nan(") {
        return None;
    }
    let inside = text[4..].strip_suffix(')')?;
    let numeric = inside.is_empty()
        || inside.bytes().all(|b| b.is_ascii_digit())
        || inside.strip_prefix("0x").is_some_and(|hex| !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()));
    Some(numeric.then_some(f64::NAN))
}

fn hexadecimal(text: &str) -> Option<f64> {
    let (digits, exponent) = match text.find(['p', 'P']) {
        Some(at) => (&text[..at], Some(&text[at + 1..])),
        None => (text, None),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let mut mantissa: u64 = 0;
    let mut scale: i64 = 0;
    let mut sticky = false;
    let whole_digits = whole.chars().count();
    for (index, c) in whole.chars().chain(fraction.chars()).enumerate() {
        let digit = u64::from(c.to_digit(16)?);
        let in_fraction = index >= whole_digits;
        if mantissa < 1 << 56 {
            mantissa = mantissa * 16 + digit;
            if in_fraction {
                scale -= 4;
            }
        } else {
            sticky |= digit != 0;
            if !in_fraction {
                scale += 4;
            }
        }
    }
    if let Some(exponent) = exponent {
        scale = scale.saturating_add(decimal_exponent(exponent)?);
    }
    if sticky {
        mantissa |= 1;
    }
    Some(scaled(mantissa as f64, scale))
}

fn decimal_exponent(text: &str) -> Option<i64> {
    let (negative, digits) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value = digits.bytes().fold(0i64, |value, b| value.saturating_mul(10).saturating_add(i64::from(b - b'0')));
    Some(if negative { -value } else { value })
}

fn scaled(mut value: f64, mut exponent: i64) -> f64 {
    while exponent != 0 && value != 0.0 && value.is_finite() {
        let step = exponent.clamp(-1000, 1000);
        value *= 2f64.powi(step as i32);
        exponent -= step;
    }
    value
}
