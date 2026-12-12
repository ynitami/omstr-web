/* Ported from Purple Pen, src/MapModel/MapModel/OcadFileFormat.cs and OcadImport.cs
 * (https://github.com/petergolde/PurplePen, commit bcd20c43c15a1f7746c68fa1ea9c881228ea5aee).
 *
 * Copyright (c) 2006-2008, Peter Golde
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are
 * met:
 *
 * 1. Redistributions of source code must retain the above copyright
 * notice, this list of conditions and the following disclaimer.
 *
 * 2. Redistributions in binary form must reproduce the above copyright
 * notice, this list of conditions and the following disclaimer in the
 * documentation and/or other materials provided with the distribution.
 *
 * 3. Neither the name of Peter Golde, nor "Purple Pen", nor the names
 * of its contributors may be used to endorse or promote products
 * derived from this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND
 * CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
 * MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
 * DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
 * CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
 * SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
 * BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
 * SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
 * INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
 * WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
 * NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE
 * USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 */

use crate::byte_reader::{ByteReader, OcadReadError, ReadResult};
use crate::parameter_value::{field_code_matches, parse_double, parse_int, split_field_code, trim_whitespaces};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OcadFileType {
    Map,
    CourseSetting,
    Server,
    Other(u8),
}

impl OcadFileType {
    pub fn from_raw(raw: u8) -> Self {
        match raw {
            0 => OcadFileType::Map,
            1 => OcadFileType::CourseSetting,
            8 => OcadFileType::Server,
            other => OcadFileType::Other(other),
        }
    }

    pub fn raw(self) -> u8 {
        match self {
            OcadFileType::Map => 0,
            OcadFileType::CourseSetting => 1,
            OcadFileType::Server => 8,
            OcadFileType::Other(raw) => raw,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadHeader {
    pub file_type: OcadFileType,
    pub version: i64,
    pub subversion: i64,
    pub sub_subversion: i64,
    pub first_symbol_block: i64,
    pub first_object_index_block: i64,
    pub first_string_index_block: i64,
}

impl OcadHeader {
    pub const BYTE_SIZE: i64 = 60;

    pub(crate) fn read(r: &mut ByteReader) -> ReadResult<OcadHeader> {
        r.seek(0)?;
        if r.u16()? != 0x0CAD {
            return Err(OcadReadError::NotOcadFile);
        }
        let file_type = OcadFileType::from_raw(r.u8()?);
        r.u8()?;
        let version = r.i16()? as i64;
        let subversion = r.u8()? as i64;
        let sub_subversion = r.u8()? as i64;
        let first_symbol_block = r.u32()? as i64;
        let first_object_index_block = r.u32()? as i64;
        r.skip(16)?;
        let first_string_index_block = r.u32()? as i64;
        Ok(OcadHeader {
            file_type,
            version,
            subversion,
            sub_subversion,
            first_symbol_block,
            first_object_index_block,
            first_string_index_block,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OcadCoordinate {
    pub raw_x: i32,
    pub raw_y: i32,
}

impl OcadCoordinate {
    pub fn new(raw_x: i32, raw_y: i32) -> Self {
        OcadCoordinate { raw_x, raw_y }
    }

    pub fn from_hundredths(x_hundredths_mm: i32, y_hundredths_mm: i32, x_flags: i32, y_flags: i32) -> Self {
        OcadCoordinate {
            raw_x: x_hundredths_mm.wrapping_shl(8) | (x_flags & 0xFF),
            raw_y: y_hundredths_mm.wrapping_shl(8) | (y_flags & 0xFF),
        }
    }

    pub fn x_mm(self) -> f64 {
        self.x_hundredths() as f64 / 100.0
    }

    pub fn y_mm(self) -> f64 {
        self.y_hundredths() as f64 / 100.0
    }

    pub fn x_hundredths(self) -> i32 {
        self.raw_x >> 8
    }

    pub fn y_hundredths(self) -> i32 {
        self.raw_y >> 8
    }

    pub fn is_first_bezier_control(self) -> bool {
        self.raw_x & 1 != 0
    }

    pub fn is_second_bezier_control(self) -> bool {
        self.raw_x & 2 != 0
    }

    pub fn is_bezier_control(self) -> bool {
        self.raw_x & 3 != 0
    }

    pub fn has_no_left_line(self) -> bool {
        self.raw_x & 4 != 0
    }

    pub fn is_gap(self) -> bool {
        self.raw_x & 8 != 0
    }

    pub fn is_corner(self) -> bool {
        self.raw_y & 1 != 0
    }

    pub fn starts_hole(self) -> bool {
        self.raw_y & 2 != 0
    }

    pub fn has_no_right_line(self) -> bool {
        self.raw_y & 4 != 0
    }

    pub fn is_dash_point(self) -> bool {
        self.raw_y & 8 != 0
    }

    pub(crate) fn read_array(r: &mut ByteReader, count: i64) -> ReadResult<Vec<OcadCoordinate>> {
        if count < 0 {
            return Err(OcadReadError::ImplausibleCount { what: "coordinate", count, offset: r.position() });
        }
        let body = r.raw(count.saturating_mul(8))?;
        Ok(body
            .as_chunks::<8>().0.iter()
            .map(|c| OcadCoordinate {
                raw_x: i32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                raw_y: i32::from_le_bytes([c[4], c[5], c[6], c[7]]),
            })
            .collect())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcadElementKind {
    Line,
    Area,
    Circle,
    Dot,
    Unknown(i16),
}

impl OcadElementKind {
    pub fn from_raw(raw: i16) -> Self {
        match raw {
            1 => OcadElementKind::Line,
            2 => OcadElementKind::Area,
            3 => OcadElementKind::Circle,
            4 => OcadElementKind::Dot,
            other => OcadElementKind::Unknown(other),
        }
    }

    pub fn raw(self) -> i16 {
        match self {
            OcadElementKind::Line => 1,
            OcadElementKind::Area => 2,
            OcadElementKind::Circle => 3,
            OcadElementKind::Dot => 4,
            OcadElementKind::Unknown(raw) => raw,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadSymbolElement {
    pub kind: OcadElementKind,
    pub flags: u16,
    pub color: i64,
    pub line_width: i64,
    pub diameter: i64,
    pub coordinates: Vec<OcadCoordinate>,
}

impl OcadSymbolElement {
    pub(crate) fn read_list(r: &mut ByteReader, units: i64) -> ReadResult<Vec<OcadSymbolElement>> {
        let mut remaining_units = units;
        let mut result = Vec::new();
        while remaining_units > 0 {
            let kind = OcadElementKind::from_raw(r.i16()?);
            let flags = r.u16()?;
            let color = r.i16()? as i64;
            let line_width = r.i16()? as i64;
            let diameter = r.i16()? as i64;
            let n_poly = r.i16()? as i64;
            r.skip(4)?;
            if n_poly < 0 || n_poly + 2 > remaining_units {
                return Err(OcadReadError::ImplausibleCount {
                    what: "symbol element point",
                    count: n_poly,
                    offset: r.position(),
                });
            }
            let coordinates = OcadCoordinate::read_array(r, n_poly)?;
            result.push(OcadSymbolElement { kind, flags, color, line_width, diameter, coordinates });
            remaining_units -= 2 + n_poly;
        }
        Ok(result)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadLineSymbol {
    pub line_color: i64,
    pub line_width: i64,
    pub line_ends: u16,
    pub dist_from_start: i64,
    pub dist_to_end: i64,
    pub main_length: i64,
    pub end_length: i64,
    pub main_gap: i64,
    pub sec_gap: i64,
    pub end_gap: i64,
    pub min_sym: i64,
    pub n_prim_sym: i64,
    pub prim_sym_dist: i64,
    pub dbl_mode: u16,
    pub dbl_flags: u16,
    pub dbl_fill_color: i64,
    pub dbl_left_color: i64,
    pub dbl_right_color: i64,
    pub dbl_width: i64,
    pub dbl_left_width: i64,
    pub dbl_right_width: i64,
    pub dbl_length: i64,
    pub dbl_gap: i64,
    pub dec_mode: u16,
    pub dec_last: i64,
    pub fr_color: i64,
    pub fr_width: i64,
    pub fr_style: i64,
    pub use_symbol_flags: u8,
    pub primary_elements: Vec<OcadSymbolElement>,
    pub secondary_elements: Vec<OcadSymbolElement>,
    pub corner_elements: Vec<OcadSymbolElement>,
    pub start_elements: Vec<OcadSymbolElement>,
    pub end_elements: Vec<OcadSymbolElement>,
}

impl OcadLineSymbol {
    pub(crate) fn read(r: &mut ByteReader) -> ReadResult<OcadLineSymbol> {
        let line_color = r.i16()? as i64;
        let line_width = r.i16()? as i64;
        let line_ends = r.u16()?;
        let dist_from_start = r.i16()? as i64;
        let dist_to_end = r.i16()? as i64;
        let main_length = r.i16()? as i64;
        let end_length = r.i16()? as i64;
        let main_gap = r.i16()? as i64;
        let sec_gap = r.i16()? as i64;
        let end_gap = r.i16()? as i64;
        let min_sym = r.i16()? as i64;
        let n_prim_sym = r.i16()? as i64;
        let prim_sym_dist = r.i16()? as i64;
        let dbl_mode = r.u16()?;
        let dbl_flags = r.u16()?;
        let dbl_fill_color = r.i16()? as i64;
        let dbl_left_color = r.i16()? as i64;
        let dbl_right_color = r.i16()? as i64;
        let dbl_width = r.i16()? as i64;
        let dbl_left_width = r.i16()? as i64;
        let dbl_right_width = r.i16()? as i64;
        let dbl_length = r.i16()? as i64;
        let dbl_gap = r.i16()? as i64;
        r.skip(6)?;
        let dec_mode = r.u16()?;
        let dec_last = r.i16()? as i64;
        r.skip(2)?;
        let fr_color = r.i16()? as i64;
        let fr_width = r.i16()? as i64;
        let fr_style = r.i16()? as i64;
        let prim_size = r.i16()? as i64;
        let sec_size = r.i16()? as i64;
        let corner_size = r.i16()? as i64;
        let start_size = r.i16()? as i64;
        let end_size = r.i16()? as i64;
        let use_symbol_flags = r.u8()?;
        r.u8()?;
        Ok(OcadLineSymbol {
            line_color,
            line_width,
            line_ends,
            dist_from_start,
            dist_to_end,
            main_length,
            end_length,
            main_gap,
            sec_gap,
            end_gap,
            min_sym,
            n_prim_sym,
            prim_sym_dist,
            dbl_mode,
            dbl_flags,
            dbl_fill_color,
            dbl_left_color,
            dbl_right_color,
            dbl_width,
            dbl_left_width,
            dbl_right_width,
            dbl_length,
            dbl_gap,
            dec_mode,
            dec_last,
            fr_color,
            fr_width,
            fr_style,
            use_symbol_flags,
            primary_elements: OcadSymbolElement::read_list(r, prim_size)?,
            secondary_elements: OcadSymbolElement::read_list(r, sec_size)?,
            corner_elements: OcadSymbolElement::read_list(r, corner_size)?,
            start_elements: OcadSymbolElement::read_list(r, start_size)?,
            end_elements: OcadSymbolElement::read_list(r, end_size)?,
        })
    }

    pub fn uses_secondary_symbol(&self) -> bool {
        self.use_symbol_flags & 8 != 0
    }

    pub fn uses_corner_symbol(&self) -> bool {
        self.use_symbol_flags & 4 != 0
    }

    pub fn uses_start_symbol(&self) -> bool {
        self.use_symbol_flags & 2 != 0
    }

    pub fn uses_end_symbol(&self) -> bool {
        self.use_symbol_flags & 1 != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadAreaSymbol {
    pub border_symbol: i64,
    pub fill_color: i64,
    pub hatch_mode: i64,
    pub hatch_color: i64,
    pub hatch_line_width: i64,
    pub hatch_distance: i64,
    pub hatch_angle1: i64,
    pub hatch_angle2: i64,
    pub fill_on: bool,
    pub border_on: bool,
    pub structure_mode: u8,
    pub structure_draw: u8,
    pub structure_width: i64,
    pub structure_height: i64,
    pub structure_angle: i64,
    pub structure_irregular_var_x: u8,
    pub structure_irregular_var_y: u8,
    pub structure_irregular_min_dist: i64,
    pub structure_elements: Vec<OcadSymbolElement>,
}

impl OcadAreaSymbol {
    pub(crate) fn read(r: &mut ByteReader) -> ReadResult<OcadAreaSymbol> {
        let border_symbol = r.i32()? as i64;
        let fill_color = r.i16()? as i64;
        let hatch_mode = r.i16()? as i64;
        let hatch_color = r.i16()? as i64;
        let hatch_line_width = r.i16()? as i64;
        let hatch_distance = r.i16()? as i64;
        let hatch_angle1 = r.i16()? as i64;
        let hatch_angle2 = r.i16()? as i64;
        let fill_on = r.u8()? != 0;
        let border_on = r.u8()? != 0;
        let structure_mode = r.u8()?;
        let structure_draw = r.u8()?;
        let structure_width = r.i16()? as i64;
        let structure_height = r.i16()? as i64;
        let structure_angle = r.i16()? as i64;
        let structure_irregular_var_x = r.u8()?;
        let structure_irregular_var_y = r.u8()?;
        let structure_irregular_min_dist = r.i16()? as i64;
        r.skip(2)?;
        let data_size = r.u16()? as i64;
        Ok(OcadAreaSymbol {
            border_symbol,
            fill_color,
            hatch_mode,
            hatch_color,
            hatch_line_width,
            hatch_distance,
            hatch_angle1,
            hatch_angle2,
            fill_on,
            border_on,
            structure_mode,
            structure_draw,
            structure_width,
            structure_height,
            structure_angle,
            structure_irregular_var_x,
            structure_irregular_var_y,
            structure_irregular_min_dist,
            structure_elements: OcadSymbolElement::read_list(r, data_size)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadTextSymbol {
    pub font_name: String,
    pub font_color: i64,
    pub font_size_tenths_point: i64,
    pub weight: i64,
    pub italic: bool,
    pub char_set: u8,
    pub char_space_percent: i64,
    pub word_space_percent: i64,
    pub alignment: i64,
    pub line_space_percent: i64,
    pub framing_mode: u8,
    pub framing_color: i64,
    pub framing_width: i64,
    pub point_symbol_on: bool,
    pub point_symbol: i64,
}

impl OcadTextSymbol {
    pub(crate) fn read(r: &mut ByteReader) -> ReadResult<OcadTextSymbol> {
        let font_name = r.short_string(31)?;
        let font_color = r.i16()? as i64;
        let font_size_tenths_point = r.i16()? as i64;
        let weight = r.i16()? as i64;
        let italic = r.u8()? != 0;
        let char_set = r.u8()?;
        let char_space_percent = r.i16()? as i64;
        let word_space_percent = r.i16()? as i64;
        let alignment = r.i16()? as i64;
        let line_space_percent = r.i16()? as i64;
        r.skip(2 * 4)?;
        r.skip(4 * 32)?;
        r.skip(2 * 5)?;
        let framing_mode = r.u8()?;
        r.u8()?;
        let point_symbol_on = r.u8()? != 0;
        let point_symbol = r.i32()? as i64;
        r.short_string(18)?;
        r.skip(2 * 4)?;
        let framing_color = r.i16()? as i64;
        let framing_width = r.i16()? as i64;
        r.skip(2 * 4)?;
        Ok(OcadTextSymbol {
            font_name,
            font_color,
            font_size_tenths_point,
            weight,
            italic,
            char_set,
            char_space_percent,
            word_space_percent,
            alignment,
            line_space_percent,
            framing_mode,
            framing_color,
            framing_width,
            point_symbol_on,
            point_symbol,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadLineTextSymbol {
    pub font_name: String,
    pub font_color: i64,
    pub font_size_tenths_point: i64,
    pub weight: i64,
    pub italic: bool,
    pub alignment: i64,
}

impl OcadLineTextSymbol {
    pub(crate) fn read(r: &mut ByteReader) -> ReadResult<OcadLineTextSymbol> {
        let font_name = r.short_string(31)?;
        let font_color = r.i16()? as i64;
        let font_size_tenths_point = r.i16()? as i64;
        let weight = r.i16()? as i64;
        let italic = r.u8()? != 0;
        r.u8()?;
        r.skip(4)?;
        let alignment = r.i16()? as i64;
        r.skip(2)?;
        r.short_string(31)?;
        r.skip(2 * 6)?;
        Ok(OcadLineTextSymbol { font_name, font_color, font_size_tenths_point, weight, italic, alignment })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadRectangleSymbol {
    pub line_color: i64,
    pub line_width: i64,
    pub radius: i64,
}

impl OcadRectangleSymbol {
    pub(crate) fn read(r: &mut ByteReader) -> ReadResult<OcadRectangleSymbol> {
        let line_color = r.i16()? as i64;
        let line_width = r.i16()? as i64;
        let radius = r.i16()? as i64;
        r.skip(2 * 6)?;
        r.short_string(3)?;
        r.skip(2)?;
        r.short_string(31)?;
        r.skip(2 * 6)?;
        Ok(OcadRectangleSymbol { line_color, line_width, radius })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OcadSymbolKind {
    Point(Vec<OcadSymbolElement>),
    Line(OcadLineSymbol),
    Area(OcadAreaSymbol),
    Text(OcadTextSymbol),
    LineText(OcadLineTextSymbol),
    Rectangle(OcadRectangleSymbol),
}

impl OcadSymbolKind {
    pub fn name(&self) -> &'static str {
        match self {
            OcadSymbolKind::Point(_) => "point",
            OcadSymbolKind::Line(_) => "line",
            OcadSymbolKind::Area(_) => "area",
            OcadSymbolKind::Text(_) => "text",
            OcadSymbolKind::LineText(_) => "lineText",
            OcadSymbolKind::Rectangle(_) => "rectangle",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadSymbol {
    pub number: i64,
    pub otp: i64,
    pub flags: u8,
    pub status: u8,
    pub description: String,
    pub colors_used: Vec<i64>,
    pub kind: OcadSymbolKind,
    pub declared_size: i64,
    pub parsed_size: i64,
}

impl OcadSymbol {
    pub const BASE_BYTE_SIZE: i64 = 4 + 4 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 4 + 4 + 2 + 2 + 28 + 128 + 484 + 128;

    pub fn code(&self) -> String {
        format!("{}.{}", self.number / 1000, self.number % 1000)
    }

    pub fn is_hidden(&self) -> bool {
        self.status & 2 != 0
    }

    pub fn is_rotatable(&self) -> bool {
        self.flags & 1 != 0
    }

    pub(crate) fn read(r: &mut ByteReader, offset: i64) -> ReadResult<OcadSymbol> {
        r.seek(offset)?;
        let declared_size = r.i32()? as i64;
        let number = r.i32()? as i64;
        let otp = r.u8()? as i64;
        let flags = r.u8()?;
        r.u8()?;
        let status = r.u8()?;
        r.skip(4)?;
        r.skip(4)?;
        r.skip(4)?;
        r.skip(2)?;
        let n_colors = r.i16()? as i64;
        let mut colors_used = Vec::new();
        for i in 0..14 {
            let c = r.i16()? as i64;
            if i < n_colors {
                colors_used.push(c);
            }
        }
        let description = r.utf16_fixed_string(64)?;
        r.skip(484)?;
        r.skip(128)?;
        let kind = match otp {
            1 => {
                let data_size = r.u16()? as i64;
                r.u16()?;
                OcadSymbolKind::Point(OcadSymbolElement::read_list(r, data_size)?)
            }
            2 => OcadSymbolKind::Line(OcadLineSymbol::read(r)?),
            3 => OcadSymbolKind::Area(OcadAreaSymbol::read(r)?),
            4 => OcadSymbolKind::Text(OcadTextSymbol::read(r)?),
            6 => OcadSymbolKind::LineText(OcadLineTextSymbol::read(r)?),
            7 => OcadSymbolKind::Rectangle(OcadRectangleSymbol::read(r)?),
            _ => return Err(OcadReadError::ImplausibleCount { what: "symbol type", count: otp, offset }),
        };
        Ok(OcadSymbol {
            number,
            otp,
            flags,
            status,
            description,
            colors_used,
            kind,
            declared_size,
            parsed_size: r.position() - offset,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OcadObjectType {
    Point = 1,
    Line,
    Area,
    UnformattedText,
    FormattedText,
    LineText,
    Rectangle,
}

impl OcadObjectType {
    pub const ALL: [OcadObjectType; 7] = [
        OcadObjectType::Point,
        OcadObjectType::Line,
        OcadObjectType::Area,
        OcadObjectType::UnformattedText,
        OcadObjectType::FormattedText,
        OcadObjectType::LineText,
        OcadObjectType::Rectangle,
    ];

    pub fn raw(self) -> i64 {
        self as i64
    }

    pub fn from_raw(raw: i64) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.raw() == raw)
    }

    pub fn name(self) -> &'static str {
        match self {
            OcadObjectType::Point => "point",
            OcadObjectType::Line => "line",
            OcadObjectType::Area => "area",
            OcadObjectType::UnformattedText => "unformattedText",
            OcadObjectType::FormattedText => "formattedText",
            OcadObjectType::LineText => "lineText",
            OcadObjectType::Rectangle => "rectangle",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OcadObjectStatus {
    Deleted,
    Normal,
    Hidden,
    DeletedForUndo,
    Other(u8),
}

impl OcadObjectStatus {
    pub fn from_raw(raw: u8) -> Self {
        match raw {
            0 => OcadObjectStatus::Deleted,
            1 => OcadObjectStatus::Normal,
            2 => OcadObjectStatus::Hidden,
            3 => OcadObjectStatus::DeletedForUndo,
            other => OcadObjectStatus::Other(other),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadIndexEntry {
    pub object_index: i64,
    pub lower_left: OcadCoordinate,
    pub upper_right: OcadCoordinate,
    pub position: i64,
    pub length: i64,
    pub symbol: i64,
    pub object_type: i64,
    pub status: OcadObjectStatus,
    pub view_type: i64,
    pub color: i64,
}

impl OcadIndexEntry {
    pub const BYTE_SIZE: i64 = 40;

    pub(crate) fn read(r: &mut ByteReader, object_index: i64) -> ReadResult<OcadIndexEntry> {
        let lower_left = OcadCoordinate::new(r.i32()?, r.i32()?);
        let upper_right = OcadCoordinate::new(r.i32()?, r.i32()?);
        let position = r.i32()? as i64;
        let length = r.i32()? as i64;
        let symbol = r.i32()? as i64;
        let object_type = r.u8()? as i64;
        r.u8()?;
        let status = OcadObjectStatus::from_raw(r.u8()?);
        let view_type = r.u8()? as i64;
        let color = r.i16()? as i64;
        r.skip(2 + 2 + 1 + 1)?;
        Ok(OcadIndexEntry {
            object_index,
            lower_left,
            upper_right,
            position,
            length,
            symbol,
            object_type,
            status,
            view_type,
            color,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadObject {
    pub object_index: i64,
    pub symbol: i64,
    pub object_type: i64,
    pub angle_tenths_degree: i64,
    pub coordinates: Vec<OcadCoordinate>,
    pub text: String,
    pub object_string: String,
    pub status: OcadObjectStatus,
    pub view_type: i64,
}

impl OcadObject {
    pub const HEADER_BYTE_SIZE: i64 = 56;

    pub fn angle_degrees(&self) -> f64 {
        (self.angle_tenths_degree % 3600) as f64 / 10.0
    }

    pub fn placed_coordinates(&self) -> &[OcadCoordinate] {
        if self.object_type == OcadObjectType::Point.raw() {
            &self.coordinates[..self.coordinates.len().min(1)]
        } else {
            &self.coordinates
        }
    }

    pub(crate) fn read(r: &mut ByteReader, entry: &OcadIndexEntry) -> ReadResult<OcadObject> {
        r.seek(entry.position)?;
        let symbol = r.i32()? as i64;
        let object_type = r.u8()? as i64;
        r.u8()?;
        let angle_tenths_degree = r.i16()? as i64;
        r.skip(4 + 2 + 2 + 4 + 4 + 8 + 4 + 8)?;
        let n_item = r.u32()? as i64;
        let n_text = r.u16()? as i64;
        let n_object_string = r.u16()? as i64;
        let n_database_string = r.u16()? as i64;
        r.skip(2)?;
        let coordinates = OcadCoordinate::read_array(r, n_item)?;
        let text = crate::byte_reader::decode_utf16(r.raw(n_text * 8)?);
        let object_string = crate::byte_reader::decode_utf16(r.raw(n_object_string * 8)?);
        r.raw(n_database_string * 8)?;
        Ok(OcadObject {
            object_index: entry.object_index,
            symbol,
            object_type,
            angle_tenths_degree,
            coordinates,
            text,
            object_string,
            status: entry.status,
            view_type: entry.view_type,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadParameterString {
    pub string_type: i64,
    pub object_index: i64,
    pub first_field: String,
    pub fields: Vec<(String, String)>,
}

impl OcadParameterString {
    pub fn value(&self, code: char) -> Option<&str> {
        self.fields.iter().find(|(c, _)| field_code_matches(c, code)).map(|(_, v)| v.as_str())
    }

    pub fn double(&self, code: char) -> Option<f64> {
        self.value(code).and_then(|v| parse_double(trim_whitespaces(v)))
    }

    pub fn int(&self, code: char) -> Option<i64> {
        self.value(code).and_then(|v| parse_int(trim_whitespaces(v)))
    }

    pub fn parse(string_type: i64, object_index: i64, text: &str) -> OcadParameterString {
        let mut parts = text.split('\t');
        let first_field = parts.next().unwrap_or("").to_string();
        let fields = parts
            .filter_map(split_field_code)
            .map(|(code, value)| (code.to_string(), value.to_string()))
            .collect();
        OcadParameterString { string_type, object_index, first_field, fields }
    }
}
