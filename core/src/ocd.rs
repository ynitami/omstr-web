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

use std::collections::HashMap;

pub type ReadResult<T> = Result<T, String>;

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    fn seek(&mut self, offset: usize) -> ReadResult<()> {
        if offset > self.bytes.len() {
            return Err(format!("seek to {offset} beyond file size {}", self.bytes.len()));
        }
        self.pos = offset;
        Ok(())
    }

    fn take(&mut self, n: usize) -> ReadResult<&'a [u8]> {
        if n > self.bytes.len() - self.pos {
            return Err(format!("read of {n} bytes at {} exceeds file size {}", self.pos, self.bytes.len()));
        }
        let slice = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    fn skip(&mut self, n: usize) -> ReadResult<()> {
        self.take(n).map(|_| ())
    }

    fn u8(&mut self) -> ReadResult<u8> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> ReadResult<u16> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn i16(&mut self) -> ReadResult<i32> {
        Ok(self.u16()? as i16 as i32)
    }

    fn u32(&mut self) -> ReadResult<u32> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> ReadResult<i32> {
        Ok(self.u32()? as i32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coord {
    pub raw_x: i32,
    pub raw_y: i32,
}

impl Coord {
    pub fn x_mm(self) -> f32 {
        (self.raw_x >> 8) as f32 / 100.0
    }
    pub fn y_mm(self) -> f32 {
        (self.raw_y >> 8) as f32 / 100.0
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
    pub fn starts_hole(self) -> bool {
        self.raw_y & 2 != 0
    }

    fn read_array(r: &mut Reader, count: usize) -> ReadResult<Vec<Coord>> {
        let body = r.take(count * 8)?;
        Ok(body
            .chunks_exact(8)
            .map(|c| Coord {
                raw_x: i32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                raw_y: i32::from_le_bytes([c[4], c[5], c[6], c[7]]),
            })
            .collect())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ElementKind {
    Line,
    Area,
    Circle,
    Dot,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Element {
    pub kind: ElementKind,
    pub flags: u16,
    pub color: i32,
    pub line_width: i32,
    pub diameter: i32,
    pub coords: Vec<Coord>,
}

impl Element {
    fn read_list(r: &mut Reader, units: i32) -> ReadResult<Vec<Element>> {
        let mut remaining = units;
        let mut result = Vec::new();
        while remaining > 0 {
            let kind = match r.i16()? {
                1 => ElementKind::Line,
                2 => ElementKind::Area,
                3 => ElementKind::Circle,
                4 => ElementKind::Dot,
                _ => ElementKind::Unknown,
            };
            let flags = r.u16()?;
            let color = r.i16()?;
            let line_width = r.i16()?;
            let diameter = r.i16()?;
            let n_poly = r.i16()?;
            r.skip(4)?;
            if n_poly < 0 || n_poly + 2 > remaining {
                return Err(format!("implausible symbol element point count {n_poly}"));
            }
            let coords = Coord::read_array(r, n_poly as usize)?;
            result.push(Element { kind, flags, color, line_width, diameter, coords });
            remaining -= 2 + n_poly;
        }
        Ok(result)
    }
}

#[derive(Clone, Debug)]
pub struct LineSymbol {
    pub line_color: i32,
    pub line_width: i32,
    pub line_ends: u16,
    pub dist_from_start: i32,
    pub dist_to_end: i32,
    pub main_length: i32,
    pub end_length: i32,
    pub main_gap: i32,
    pub sec_gap: i32,
    pub dbl_mode: u16,
    pub dbl_flags: u16,
    pub dbl_fill_color: i32,
    pub dbl_left_color: i32,
    pub dbl_right_color: i32,
    pub dbl_width: i32,
    pub dbl_left_width: i32,
    pub dbl_right_width: i32,
    pub fr_color: i32,
    pub fr_width: i32,
    pub fr_style: i32,
    pub use_symbol_flags: u8,
    pub primary: Vec<Element>,
    pub start: Vec<Element>,
    pub end: Vec<Element>,
}

impl LineSymbol {
    fn read(r: &mut Reader) -> ReadResult<LineSymbol> {
        let line_color = r.i16()?;
        let line_width = r.i16()?;
        let line_ends = r.u16()?;
        let dist_from_start = r.i16()?;
        let dist_to_end = r.i16()?;
        let main_length = r.i16()?;
        let end_length = r.i16()?;
        let main_gap = r.i16()?;
        let sec_gap = r.i16()?;
        let _end_gap = r.i16()?;
        let _min_sym = r.i16()?;
        let _n_prim_sym = r.i16()?;
        let _prim_sym_dist = r.i16()?;
        let dbl_mode = r.u16()?;
        let dbl_flags = r.u16()?;
        let dbl_fill_color = r.i16()?;
        let dbl_left_color = r.i16()?;
        let dbl_right_color = r.i16()?;
        let dbl_width = r.i16()?;
        let dbl_left_width = r.i16()?;
        let dbl_right_width = r.i16()?;
        let _dbl_length = r.i16()?;
        let _dbl_gap = r.i16()?;
        r.skip(6)?;
        let _dec_mode = r.u16()?;
        let _dec_last = r.i16()?;
        r.skip(2)?;
        let fr_color = r.i16()?;
        let fr_width = r.i16()?;
        let fr_style = r.i16()?;
        let prim_size = r.i16()?;
        let sec_size = r.i16()?;
        let corner_size = r.i16()?;
        let start_size = r.i16()?;
        let end_size = r.i16()?;
        let use_symbol_flags = r.u8()?;
        r.u8()?;
        let primary = Element::read_list(r, prim_size)?;
        Element::read_list(r, sec_size)?;
        Element::read_list(r, corner_size)?;
        let start = Element::read_list(r, start_size)?;
        let end = Element::read_list(r, end_size)?;
        Ok(LineSymbol {
            line_color, line_width, line_ends, dist_from_start, dist_to_end, main_length, end_length,
            main_gap, sec_gap, dbl_mode, dbl_flags, dbl_fill_color, dbl_left_color, dbl_right_color,
            dbl_width, dbl_left_width, dbl_right_width, fr_color, fr_width, fr_style, use_symbol_flags,
            primary, start, end,
        })
    }

    pub fn uses_start_symbol(&self) -> bool {
        self.use_symbol_flags & 2 != 0
    }
    pub fn uses_end_symbol(&self) -> bool {
        self.use_symbol_flags & 1 != 0
    }
}

#[derive(Clone, Debug)]
pub struct AreaSymbol {
    pub border_symbol: i32,
    pub fill_color: i32,
    pub hatch_mode: i32,
    pub hatch_color: i32,
    pub hatch_line_width: i32,
    pub hatch_distance: i32,
    pub hatch_angle1: i32,
    pub hatch_angle2: i32,
    pub fill_on: bool,
    pub border_on: bool,
    pub structure_mode: u8,
    pub structure_width: i32,
    pub structure_height: i32,
    pub structure_angle: i32,
    pub structure: Vec<Element>,
}

impl AreaSymbol {
    fn read(r: &mut Reader) -> ReadResult<AreaSymbol> {
        let border_symbol = r.i32()?;
        let fill_color = r.i16()?;
        let hatch_mode = r.i16()?;
        let hatch_color = r.i16()?;
        let hatch_line_width = r.i16()?;
        let hatch_distance = r.i16()?;
        let hatch_angle1 = r.i16()?;
        let hatch_angle2 = r.i16()?;
        let fill_on = r.u8()? != 0;
        let border_on = r.u8()? != 0;
        let structure_mode = r.u8()?;
        let _structure_draw = r.u8()?;
        let structure_width = r.i16()?;
        let structure_height = r.i16()?;
        let structure_angle = r.i16()?;
        r.skip(2 + 2 + 2)?;
        let data_size = r.u16()? as i32;
        let structure = Element::read_list(r, data_size)?;
        Ok(AreaSymbol {
            border_symbol, fill_color, hatch_mode, hatch_color, hatch_line_width, hatch_distance,
            hatch_angle1, hatch_angle2, fill_on, border_on, structure_mode, structure_width,
            structure_height, structure_angle, structure,
        })
    }
}

#[derive(Clone, Debug)]
pub enum SymbolKind {
    Point(Vec<Element>),
    Line(LineSymbol),
    Area(AreaSymbol),
    Rectangle { line_color: i32, line_width: i32 },
    Text,
}

#[derive(Clone, Debug)]
pub struct Symbol {
    pub number: i32,
    pub status: u8,
    pub kind: SymbolKind,
}

impl Symbol {
    pub fn is_hidden(&self) -> bool {
        self.status & 2 != 0
    }

    fn read(r: &mut Reader, offset: usize) -> ReadResult<Symbol> {
        r.seek(offset)?;
        let _size = r.i32()?;
        let number = r.i32()?;
        let otp = r.u8()?;
        let _flags = r.u8()?;
        r.u8()?;
        let status = r.u8()?;
        r.skip(4 + 4 + 4 + 2 + 2 + 28 + 128 + 484 + 128)?;
        let kind = match otp {
            1 => {
                let data_size = r.u16()? as i32;
                r.u16()?;
                SymbolKind::Point(Element::read_list(r, data_size)?)
            }
            2 => SymbolKind::Line(LineSymbol::read(r)?),
            3 => SymbolKind::Area(AreaSymbol::read(r)?),
            4 | 6 => SymbolKind::Text,
            7 => {
                let line_color = r.i16()?;
                let line_width = r.i16()?;
                SymbolKind::Rectangle { line_color, line_width }
            }
            other => return Err(format!("unknown symbol type {other} at {offset}")),
        };
        Ok(Symbol { number, status, kind })
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub symbol: i32,
    pub object_type: u8,
    pub angle_tenths_degree: i32,
    pub coords: Vec<Coord>,
}

impl Object {
    pub fn angle_degrees(&self) -> f32 {
        (self.angle_tenths_degree % 3600) as f32 / 10.0
    }

    fn read(r: &mut Reader, offset: usize) -> ReadResult<Object> {
        r.seek(offset)?;
        let symbol = r.i32()?;
        let object_type = r.u8()?;
        r.u8()?;
        let angle_tenths_degree = r.i16()?;
        r.skip(4 + 2 + 2 + 4 + 4 + 8 + 4 + 8)?;
        let n_item = r.u32()? as usize;
        let _n_text = r.u16()?;
        let _n_object_string = r.u16()?;
        let _n_database_string = r.u16()?;
        r.skip(2)?;
        let coords = Coord::read_array(r, n_item)?;
        Ok(Object { symbol, object_type, angle_tenths_degree, coords })
    }
}

#[derive(Clone, Debug)]
pub struct Color {
    pub number: i32,
    pub cyan: f32,
    pub magenta: f32,
    pub yellow: f32,
    pub black: f32,
    pub opacity_percent: f32,
}

impl Color {
    pub fn rgba(&self) -> [f32; 4] {
        let k = 1.0 - self.black / 100.0;
        [
            (1.0 - self.cyan / 100.0) * k,
            (1.0 - self.magenta / 100.0) * k,
            (1.0 - self.yellow / 100.0) * k,
            (self.opacity_percent / 100.0).clamp(0.0, 1.0),
        ]
    }
}

pub struct ParameterString {
    pub kind: i32,
    pub text: String,
}

impl ParameterString {
    fn field(&self, code: char) -> Option<&str> {
        self.text.split('\t').skip(1).find(|part| part.starts_with(code)).map(|part| &part[code.len_utf8()..])
    }

    fn number(&self, code: char) -> Option<f32> {
        self.field(code).and_then(|v| v.trim().parse().ok())
    }
}

const COLOR_PARAMETER: i32 = 9;

pub struct OcdFile {
    pub version: i32,
    pub colors: Vec<Color>,
    pub symbols: HashMap<i32, Symbol>,
    pub objects: Vec<Object>,
    pub diagnostics: Vec<String>,
}

impl OcdFile {
    pub fn parse(bytes: &[u8]) -> ReadResult<OcdFile> {
        let mut r = Reader::new(bytes);
        if r.u16()? != 0x0CAD {
            return Err("not an OCAD file (mark 0x0CAD missing)".into());
        }
        r.u8()?;
        r.u8()?;
        let version = r.i16()?;
        if version < 12 {
            return Err(format!("unsupported OCAD version {version}"));
        }
        r.u8()?;
        r.u8()?;
        let first_symbol_block = r.u32()? as usize;
        let first_object_index_block = r.u32()? as usize;
        r.skip(16)?;
        let first_string_block = r.u32()? as usize;

        let mut diagnostics = Vec::new();
        let strings = read_parameter_strings(&mut r, first_string_block)?;
        let colors = strings
            .iter()
            .filter(|s| s.kind == COLOR_PARAMETER)
            .enumerate()
            .map(|(position, s)| Color {
                number: s.number('n').map(|n| n as i32).unwrap_or(position as i32),
                cyan: s.number('c').unwrap_or(0.0),
                magenta: s.number('m').unwrap_or(0.0),
                yellow: s.number('y').unwrap_or(0.0),
                black: s.number('k').unwrap_or(0.0),
                opacity_percent: s.number('t').unwrap_or(100.0),
            })
            .collect();

        let mut symbols = HashMap::new();
        for block in block_chain(&mut r, first_symbol_block, 4 + 256 * 4)? {
            for slot in 0..256 {
                r.seek(block + 4 + slot * 4)?;
                let pos = r.i32()?;
                if pos == 0 {
                    continue;
                }
                match Symbol::read(&mut r, pos as usize) {
                    Ok(symbol) => {
                        symbols.entry(symbol.number).or_insert(symbol);
                    }
                    Err(e) => diagnostics.push(format!("symbol unreadable: {e}")),
                }
            }
        }

        let mut objects = Vec::new();
        for block in block_chain(&mut r, first_object_index_block, 4 + 256 * 40)? {
            for slot in 0..256 {
                r.seek(block + 4 + slot * 40)?;
                r.skip(16)?;
                let pos = r.i32()?;
                r.skip(4 + 4 + 1 + 1)?;
                let status = r.u8()?;
                if status != 1 || pos <= 0 {
                    continue;
                }
                match Object::read(&mut r, pos as usize) {
                    Ok(object) => objects.push(object),
                    Err(e) => diagnostics.push(format!("object unreadable: {e}")),
                }
            }
        }

        Ok(OcdFile { version, colors, symbols, objects, diagnostics })
    }
}

fn block_chain(r: &mut Reader, first: usize, block_size: usize) -> ReadResult<Vec<usize>> {
    let mut offsets = Vec::new();
    let mut next = first;
    while next != 0 {
        if offsets.contains(&next) {
            return Err(format!("block chain loops back to offset {next}"));
        }
        if next + block_size > r.bytes.len() {
            return Err(format!("block at {next} exceeds file size"));
        }
        offsets.push(next);
        r.seek(next)?;
        next = r.i32()? as usize;
    }
    Ok(offsets)
}

fn read_parameter_strings(r: &mut Reader, first: usize) -> ReadResult<Vec<ParameterString>> {
    let mut result = Vec::new();
    for block in block_chain(r, first, 4 + 256 * 16)? {
        for slot in 0..256 {
            r.seek(block + 4 + slot * 16)?;
            let pos = r.i32()? as usize;
            let len = r.i32()? as usize;
            let kind = r.i32()?;
            if kind <= 0 {
                continue;
            }
            r.seek(pos)?;
            let body = r.take(len)?;
            let end = body.iter().position(|&b| b == 0).unwrap_or(body.len());
            result.push(ParameterString { kind, text: String::from_utf8_lossy(&body[..end]).into_owned() });
        }
    }
    Ok(result)
}
