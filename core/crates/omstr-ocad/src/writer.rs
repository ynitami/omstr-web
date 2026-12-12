/* Ported from Purple Pen, src/MapModel/MapModel/OcadFileFormat.cs and OcadExport.cs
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

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::color::{Cmyk, OcadColor};
use crate::file::{OcadFile, OcadParameterType, OcadRect};
use crate::structures::{
    OcadAreaSymbol, OcadCoordinate, OcadElementKind, OcadFileType, OcadHeader, OcadIndexEntry, OcadLineSymbol,
    OcadObject, OcadObjectStatus, OcadObjectType, OcadParameterString, OcadSymbol, OcadSymbolElement, OcadSymbolKind,
    OcadTextSymbol,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OcadWriteError {
    UnsupportedSymbolKind { number: i64, kind: &'static str },
}

impl fmt::Display for OcadWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OcadWriteError::UnsupportedSymbolKind { number, kind } => write!(
                f,
                "omstr writes point, line, area and text symbols only (symbol {number} is {kind})"
            ),
        }
    }
}

impl std::error::Error for OcadWriteError {}

#[derive(Default)]
struct OcadByteWriter {
    bytes: Vec<u8>,
}

fn clamp_to_u8(v: i64) -> u8 {
    v.clamp(0, u8::MAX as i64) as u8
}

fn clamp_to_u16(v: i64) -> u16 {
    v.clamp(0, u16::MAX as i64) as u16
}

fn clamp_to_i16(v: i64) -> i16 {
    v.clamp(i16::MIN as i64, i16::MAX as i64) as i16
}

fn clamp_to_i32(v: i64) -> i32 {
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

impl OcadByteWriter {
    fn position(&self) -> i64 {
        self.bytes.len() as i64
    }

    fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    fn u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    fn i16(&mut self, v: i64) {
        self.bytes.extend_from_slice(&clamp_to_i16(v).to_le_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    fn i32(&mut self, v: i64) {
        self.bytes.extend_from_slice(&clamp_to_i32(v).to_le_bytes());
    }

    fn raw(&mut self, v: &[u8]) {
        self.bytes.extend_from_slice(v);
    }

    fn zeros(&mut self, n: i64) {
        self.bytes.resize(self.bytes.len() + n.max(0) as usize, 0);
    }

    fn short_string(&mut self, s: &str, capacity: i64) {
        let encoded: Vec<u8> = single_byte(s).into_iter().take(capacity as usize).collect();
        self.u8(encoded.len() as u8);
        self.raw(&encoded);
        self.zeros(capacity - encoded.len() as i64);
    }

    fn utf16_fixed(&mut self, s: &str, units: i64) {
        let encoded: Vec<u16> = s.encode_utf16().take((units - 1) as usize).collect();
        for &unit in &encoded {
            self.u16(unit);
        }
        self.zeros((units - encoded.len() as i64) * 2);
    }

    fn coordinates(&mut self, coordinates: &[OcadCoordinate]) {
        for c in coordinates {
            self.i32(c.raw_x as i64);
            self.i32(c.raw_y as i64);
        }
    }

    fn patch_i32(&mut self, v: i64, offset: i64) {
        let offset = offset as usize;
        self.bytes[offset..offset + 4].copy_from_slice(&clamp_to_i32(v).to_le_bytes());
    }
}

fn single_byte(s: &str) -> Vec<u8> {
    s.chars().map(|c| if c.is_ascii() { c as u8 } else { b'?' }).collect()
}

impl OcadHeader {
    fn write(&self, w: &mut OcadByteWriter) {
        w.u16(0x0CAD);
        w.u8(self.file_type.raw());
        w.u8(0);
        w.i16(self.version);
        w.u8(clamp_to_u8(self.subversion));
        w.u8(clamp_to_u8(self.sub_subversion));
        w.i32(self.first_symbol_block);
        w.i32(self.first_object_index_block);
        w.zeros(16);
        w.i32(self.first_string_index_block);
        w.zeros(OcadHeader::BYTE_SIZE - 36);
    }
}

impl OcadSymbolElement {
    pub fn new(kind: OcadElementKind, color: i64, coordinates: Vec<OcadCoordinate>) -> Self {
        OcadSymbolElement { kind, flags: 0, color, line_width: 0, diameter: 0, coordinates }
    }

    fn units(&self) -> i64 {
        2 + self.coordinates.len() as i64
    }

    fn write(&self, w: &mut OcadByteWriter) {
        w.i16(self.kind.raw() as i64);
        w.u16(self.flags);
        w.i16(self.color);
        w.i16(self.line_width);
        w.i16(self.diameter);
        w.i16(self.coordinates.len() as i64);
        w.zeros(4);
        w.coordinates(&self.coordinates);
    }

    fn write_all(elements: &[OcadSymbolElement], w: &mut OcadByteWriter) {
        for e in elements {
            e.write(w);
        }
    }

    fn total_units(elements: &[OcadSymbolElement]) -> i64 {
        elements.iter().map(OcadSymbolElement::units).sum()
    }

    fn reach(&self) -> i64 {
        let farthest = self
            .coordinates
            .iter()
            .map(|c| (c.x_hundredths() as f64).hypot(c.y_hundredths() as f64).ceil() as i64)
            .max()
            .unwrap_or(0);
        farthest + self.line_width.max(self.diameter) / 2
    }
}

impl OcadLineSymbol {
    pub fn plain(color: i64, width: i64) -> OcadLineSymbol {
        OcadLineSymbol {
            line_color: color,
            line_width: width,
            line_ends: 0,
            dist_from_start: 0,
            dist_to_end: 0,
            main_length: 0,
            end_length: 0,
            main_gap: 0,
            sec_gap: 0,
            end_gap: 0,
            min_sym: -1,
            n_prim_sym: 0,
            prim_sym_dist: 0,
            dbl_mode: 0,
            dbl_flags: 0,
            dbl_fill_color: 0,
            dbl_left_color: 0,
            dbl_right_color: 0,
            dbl_width: 0,
            dbl_left_width: 0,
            dbl_right_width: 0,
            dbl_length: 0,
            dbl_gap: 0,
            dec_mode: 0,
            dec_last: 0,
            fr_color: 0,
            fr_width: 0,
            fr_style: 0,
            use_symbol_flags: 0,
            primary_elements: Vec::new(),
            secondary_elements: Vec::new(),
            corner_elements: Vec::new(),
            start_elements: Vec::new(),
            end_elements: Vec::new(),
        }
    }

    pub fn dashed(color: i64, width: i64, dash: i64, gap: i64) -> OcadLineSymbol {
        OcadLineSymbol { main_length: dash, end_length: dash, main_gap: gap, ..Self::plain(color, width) }
    }

    fn element_lists(&self) -> [&[OcadSymbolElement]; 5] {
        [
            &self.primary_elements,
            &self.secondary_elements,
            &self.corner_elements,
            &self.start_elements,
            &self.end_elements,
        ]
    }

    fn write(&self, w: &mut OcadByteWriter) {
        w.i16(self.line_color);
        w.i16(self.line_width);
        w.u16(self.line_ends);
        w.i16(self.dist_from_start);
        w.i16(self.dist_to_end);
        w.i16(self.main_length);
        w.i16(self.end_length);
        w.i16(self.main_gap);
        w.i16(self.sec_gap);
        w.i16(self.end_gap);
        w.i16(self.min_sym);
        w.i16(self.n_prim_sym);
        w.i16(self.prim_sym_dist);
        w.u16(self.dbl_mode);
        w.u16(self.dbl_flags);
        w.i16(self.dbl_fill_color);
        w.i16(self.dbl_left_color);
        w.i16(self.dbl_right_color);
        w.i16(self.dbl_width);
        w.i16(self.dbl_left_width);
        w.i16(self.dbl_right_width);
        w.i16(self.dbl_length);
        w.i16(self.dbl_gap);
        w.zeros(6);
        w.u16(self.dec_mode);
        w.i16(self.dec_last);
        w.zeros(2);
        w.i16(self.fr_color);
        w.i16(self.fr_width);
        w.i16(self.fr_style);
        for list in self.element_lists() {
            w.i16(OcadSymbolElement::total_units(list));
        }
        w.u8(self.use_symbol_flags);
        w.u8(0);
        for list in self.element_lists() {
            OcadSymbolElement::write_all(list, w);
        }
    }

    fn colors(&self) -> Vec<i64> {
        let mut result = vec![self.line_color];
        if self.dbl_mode != 0 {
            result.extend([self.dbl_fill_color, self.dbl_left_color, self.dbl_right_color]);
        }
        if self.fr_width > 0 {
            result.push(self.fr_color);
        }
        for list in self.element_lists() {
            result.extend(list.iter().map(|e| e.color));
        }
        result
    }

    fn reach(&self) -> i64 {
        let elements = self.element_lists().into_iter().flatten().map(OcadSymbolElement::reach).max().unwrap_or(0);
        let double_line =
            if self.dbl_mode != 0 { self.dbl_width / 2 + self.dbl_left_width.max(self.dbl_right_width) } else { 0 };
        (self.line_width / 2).max(double_line).max(self.fr_width / 2).max(elements)
    }
}

impl OcadAreaSymbol {
    pub fn filled(color: i64) -> OcadAreaSymbol {
        OcadAreaSymbol {
            border_symbol: 0,
            fill_color: color,
            hatch_mode: 0,
            hatch_color: 0,
            hatch_line_width: 0,
            hatch_distance: 0,
            hatch_angle1: 0,
            hatch_angle2: 0,
            fill_on: true,
            border_on: false,
            structure_mode: 0,
            structure_draw: 0,
            structure_width: 0,
            structure_height: 0,
            structure_angle: 0,
            structure_irregular_var_x: 0,
            structure_irregular_var_y: 0,
            structure_irregular_min_dist: 0,
            structure_elements: Vec::new(),
        }
    }

    fn write(&self, w: &mut OcadByteWriter) {
        w.i32(self.border_symbol);
        w.i16(self.fill_color);
        w.i16(self.hatch_mode);
        w.i16(self.hatch_color);
        w.i16(self.hatch_line_width);
        w.i16(self.hatch_distance);
        w.i16(self.hatch_angle1);
        w.i16(self.hatch_angle2);
        w.u8(self.fill_on as u8);
        w.u8(self.border_on as u8);
        w.u8(self.structure_mode);
        w.u8(self.structure_draw);
        w.i16(self.structure_width);
        w.i16(self.structure_height);
        w.i16(self.structure_angle);
        w.u8(self.structure_irregular_var_x);
        w.u8(self.structure_irregular_var_y);
        w.i16(self.structure_irregular_min_dist);
        w.zeros(2);
        w.u16(clamp_to_u16(OcadSymbolElement::total_units(&self.structure_elements)));
        OcadSymbolElement::write_all(&self.structure_elements, w);
    }

    fn colors(&self) -> Vec<i64> {
        let mut result = Vec::new();
        if self.fill_on {
            result.push(self.fill_color);
        }
        if self.hatch_mode != 0 {
            result.push(self.hatch_color);
        }
        result.extend(self.structure_elements.iter().map(|e| e.color));
        result
    }
}

impl OcadTextSymbol {
    pub fn new(font_name: impl Into<String>, color: i64, size_tenths_point: i64) -> OcadTextSymbol {
        OcadTextSymbol {
            font_name: font_name.into(),
            font_color: color,
            font_size_tenths_point: size_tenths_point,
            weight: 400,
            italic: false,
            char_set: 0,
            char_space_percent: 0,
            word_space_percent: 100,
            alignment: 0,
            line_space_percent: 120,
            framing_mode: 0,
            framing_color: 0,
            framing_width: 0,
            point_symbol_on: false,
            point_symbol: 0,
        }
    }

    fn write(&self, w: &mut OcadByteWriter) {
        w.short_string(&self.font_name, 31);
        w.i16(self.font_color);
        w.i16(self.font_size_tenths_point);
        w.i16(self.weight);
        w.u8(self.italic as u8);
        w.u8(self.char_set);
        w.i16(self.char_space_percent);
        w.i16(self.word_space_percent);
        w.i16(self.alignment);
        w.i16(self.line_space_percent);
        w.zeros(2 * 4);
        w.zeros(4 * 32);
        w.zeros(2 * 5);
        w.u8(self.framing_mode);
        w.u8(0);
        w.u8(self.point_symbol_on as u8);
        w.i32(self.point_symbol);
        w.short_string("", 18);
        w.zeros(2 * 4);
        w.i16(self.framing_color);
        w.i16(self.framing_width);
        w.i16(400);
        w.zeros(2 * 3);
    }

    fn colors(&self) -> Vec<i64> {
        if self.framing_mode != 0 {
            vec![self.font_color, self.framing_color]
        } else {
            vec![self.font_color]
        }
    }
}

impl OcadSymbolKind {
    pub fn otp(&self) -> i64 {
        match self {
            OcadSymbolKind::Point(_) => 1,
            OcadSymbolKind::Line(_) => 2,
            OcadSymbolKind::Area(_) => 3,
            OcadSymbolKind::Text(_) => 4,
            OcadSymbolKind::LineText(_) => 6,
            OcadSymbolKind::Rectangle(_) => 7,
        }
    }

    fn colors(&self) -> Vec<i64> {
        match self {
            OcadSymbolKind::Point(elements) => elements.iter().map(|e| e.color).collect(),
            OcadSymbolKind::Line(line) => line.colors(),
            OcadSymbolKind::Area(area) => area.colors(),
            OcadSymbolKind::Text(text) => text.colors(),
            OcadSymbolKind::LineText(text) => vec![text.font_color],
            OcadSymbolKind::Rectangle(rectangle) => vec![rectangle.line_color],
        }
    }

    fn reach(&self) -> i64 {
        match self {
            OcadSymbolKind::Point(elements) => elements.iter().map(OcadSymbolElement::reach).max().unwrap_or(0),
            OcadSymbolKind::Line(line) => line.reach(),
            OcadSymbolKind::Area(_)
            | OcadSymbolKind::Text(_)
            | OcadSymbolKind::LineText(_)
            | OcadSymbolKind::Rectangle(_) => 0,
        }
    }
}

impl OcadSymbol {
    pub fn new(number: i64, description: impl Into<String>, kind: OcadSymbolKind) -> OcadSymbol {
        let mut seen = HashSet::new();
        let colors_used = kind.colors().into_iter().filter(|&c| c >= 0 && seen.insert(c)).take(14).collect();
        OcadSymbol {
            number,
            otp: kind.otp(),
            flags: 0,
            status: 0,
            description: description.into(),
            colors_used,
            kind,
            declared_size: 0,
            parsed_size: 0,
        }
    }

    fn single_color(&self) -> i64 {
        if self.colors_used.len() == 1 {
            self.colors_used[0]
        } else {
            -1
        }
    }

    fn write(&self, w: &mut OcadByteWriter) -> Result<(), OcadWriteError> {
        let start = w.position();
        w.i32(0);
        w.i32(self.number);
        w.u8(self.kind.otp() as u8);
        w.u8(self.flags);
        w.u8(0);
        w.u8(self.status);
        w.zeros(4);
        w.i32(self.kind.reach());
        w.i32(0);
        w.i16(0);
        w.i16(self.colors_used.len() as i64);
        for i in 0..14 {
            w.i16(self.colors_used.get(i).copied().unwrap_or(0));
        }
        w.utf16_fixed(&self.description, 64);
        w.zeros(484);
        w.zeros(128);
        match &self.kind {
            OcadSymbolKind::Point(elements) => {
                w.u16(clamp_to_u16(OcadSymbolElement::total_units(elements)));
                w.u16(0);
                OcadSymbolElement::write_all(elements, w);
            }
            OcadSymbolKind::Line(line) => line.write(w),
            OcadSymbolKind::Area(area) => area.write(w),
            OcadSymbolKind::Text(text) => text.write(w),
            OcadSymbolKind::LineText(_) | OcadSymbolKind::Rectangle(_) => {
                return Err(OcadWriteError::UnsupportedSymbolKind { number: self.number, kind: self.kind.name() })
            }
        }
        let size = w.position() - start;
        w.patch_i32(size, start);
        Ok(())
    }
}

impl OcadObject {
    pub fn new(symbol: i64, object_type: OcadObjectType, coordinates: Vec<OcadCoordinate>) -> OcadObject {
        OcadObject {
            object_index: 0,
            symbol,
            object_type: object_type.raw(),
            angle_tenths_degree: 0,
            coordinates,
            text: String::new(),
            object_string: String::new(),
            status: OcadObjectStatus::Normal,
            view_type: 0,
        }
    }

    fn text_units(&self) -> i64 {
        if self.text.is_empty() {
            0
        } else {
            self.text.encode_utf16().count() as i64 / 4 + 1
        }
    }

    fn byte_length(&self) -> i64 {
        OcadObject::HEADER_BYTE_SIZE + 8 * (self.coordinates.len() as i64 + self.text_units())
    }

    fn write(&self, w: &mut OcadByteWriter) {
        w.i32(self.symbol);
        w.u8(clamp_to_u8(self.object_type));
        w.u8(0);
        w.i16(self.angle_tenths_degree);
        w.zeros(4 + 2 + 2 + 4 + 4 + 8 + 4 + 8);
        w.u32(self.coordinates.len() as u32);
        w.u16(clamp_to_u16(self.text_units()));
        w.u16(0);
        w.u16(0);
        w.u8(0);
        w.u8(0);
        w.coordinates(&self.coordinates);
        let units: Vec<u16> = self.text.encode_utf16().collect();
        for &unit in &units {
            w.u16(unit);
        }
        w.zeros((self.text_units() * 4 - units.len() as i64) * 2);
    }
}

impl OcadParameterString {
    pub fn new(string_type: i64, first_field: impl Into<String>, fields: Vec<(String, String)>) -> OcadParameterString {
        OcadParameterString { string_type, object_index: 0, first_field: first_field.into(), fields }
    }

    pub fn text(&self) -> String {
        std::iter::once(self.first_field.clone())
            .chain(self.fields.iter().map(|(code, value)| format!("{code}{value}")))
            .collect::<Vec<_>>()
            .join("\t")
    }

    fn encoded(&self) -> Vec<u8> {
        let mut body = self.text().into_bytes();
        body.push(0);
        if !body.len().is_multiple_of(2) {
            body.push(0);
        }
        body
    }
}

impl OcadColor {
    pub fn new(number: i64, name: impl Into<String>, cmyk: Cmyk) -> OcadColor {
        OcadColor {
            number,
            name: name.into(),
            cmyk,
            overprint: false,
            opacity_percent: 100.0,
            blend: None,
            table_position: 0,
        }
    }

    fn parameter_string(&self) -> OcadParameterString {
        let mut fields: Vec<(String, String)> = [
            ("n", self.number.to_string()),
            ("c", percent(self.cmyk.c)),
            ("m", percent(self.cmyk.m)),
            ("y", percent(self.cmyk.y)),
            ("k", percent(self.cmyk.k)),
            ("o", if self.overprint { "1" } else { "0" }.to_string()),
            ("t", percent(self.opacity_percent)),
        ]
        .into_iter()
        .map(|(code, value)| (code.to_string(), value))
        .collect();
        if let Some(blend) = &self.blend {
            fields.push(("b".to_string(), blend.clone()));
        }
        OcadParameterString::new(OcadParameterType::COLOR, self.name.clone(), fields)
    }
}

fn percent(v: f64) -> String {
    let rounded = (v * 10.0).round() / 10.0;
    if rounded.is_nan() {
        "nan".to_string()
    } else if rounded == rounded.round() {
        (rounded as i64).to_string()
    } else {
        format!("{rounded:.1}")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OcadMapWriterPlaced {
    pub object: OcadObject,
    pub bounds: Option<OcadRect>,
}

impl OcadMapWriterPlaced {
    pub fn new(object: OcadObject, bounds: Option<OcadRect>) -> Self {
        OcadMapWriterPlaced { object, bounds }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OcadMapWriter {
    pub colors: Vec<OcadColor>,
    pub symbols: Vec<OcadSymbol>,
    pub objects: Vec<OcadMapWriterPlaced>,
    pub parameter_strings: Vec<OcadParameterString>,
}

impl OcadMapWriter {
    pub const SUBVERSION: i64 = 0;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, object: OcadObject, bounds: Option<OcadRect>) {
        self.objects.push(OcadMapWriterPlaced::new(object, bounds));
    }

    pub fn bytes(&self) -> Result<Vec<u8>, OcadWriteError> {
        let mut w = OcadByteWriter::default();
        w.zeros(OcadHeader::BYTE_SIZE);
        let first_string = self.write_strings(&mut w);
        let first_symbol = self.write_symbols(&mut w)?;
        let first_index = self.write_objects(&mut w);
        let mut header = OcadByteWriter::default();
        OcadHeader {
            file_type: OcadFileType::Map,
            version: OcadFile::NEWEST_VERIFIED_VERSION,
            subversion: Self::SUBVERSION,
            sub_subversion: 0,
            first_symbol_block: first_symbol,
            first_object_index_block: first_index,
            first_string_index_block: first_string,
        }
        .write(&mut header);
        let mut result = w.bytes;
        result[..OcadHeader::BYTE_SIZE as usize].copy_from_slice(&header.bytes);
        Ok(result)
    }

    fn write_strings(&self, w: &mut OcadByteWriter) -> i64 {
        let strings: Vec<OcadParameterString> =
            self.colors.iter().map(OcadColor::parameter_string).chain(self.parameter_strings.iter().cloned()).collect();
        let slots = strings
            .iter()
            .map(|string| {
                let encoded = string.encoded();
                let position = w.position();
                w.raw(&encoded);
                let mut slot = OcadByteWriter::default();
                slot.i32(position);
                slot.i32(encoded.len() as i64);
                slot.i32(string.string_type);
                slot.i32(string.object_index);
                slot.bytes
            })
            .collect::<Vec<_>>();
        write_blocks(w, &slots, 16)
    }

    fn write_symbols(&self, w: &mut OcadByteWriter) -> Result<i64, OcadWriteError> {
        let mut slots = Vec::with_capacity(self.symbols.len());
        for symbol in &self.symbols {
            let position = w.position();
            symbol.write(w)?;
            let mut slot = OcadByteWriter::default();
            slot.i32(position);
            slots.push(slot.bytes);
        }
        Ok(write_blocks(w, &slots, 4))
    }

    fn write_objects(&self, w: &mut OcadByteWriter) -> i64 {
        let mut symbols_by_number: HashMap<i64, &OcadSymbol> = HashMap::new();
        for symbol in &self.symbols {
            symbols_by_number.entry(symbol.number).or_insert(symbol);
        }
        let slots = self
            .objects
            .iter()
            .map(|placed| {
                let object = &placed.object;
                let symbol = symbols_by_number.get(&object.symbol);
                let position = w.position();
                object.write(w);
                let (lower_left, upper_right) = Self::bounds(placed, symbol.map_or(0, |s| s.kind.reach()));
                let mut slot = OcadByteWriter::default();
                slot.coordinates(&[lower_left, upper_right]);
                slot.i32(position);
                slot.i32(object.byte_length());
                slot.i32(object.symbol);
                slot.u8(clamp_to_u8(object.object_type));
                slot.u8(0);
                slot.u8(1);
                slot.u8(0);
                slot.i16(symbol.map_or(-1, |s| s.single_color()));
                slot.bytes
            })
            .collect::<Vec<_>>();
        write_blocks(w, &slots, OcadIndexEntry::BYTE_SIZE)
    }

    fn bounds(placed: &OcadMapWriterPlaced, reach: i64) -> (OcadCoordinate, OcadCoordinate) {
        let xs = placed.object.coordinates.iter().map(|c| c.x_hundredths() as i64);
        let ys = placed.object.coordinates.iter().map(|c| c.y_hundredths() as i64);
        let mut min_x = xs.clone().min().unwrap_or(0) - reach;
        let mut max_x = xs.max().unwrap_or(0) + reach;
        let mut min_y = ys.clone().min().unwrap_or(0) - reach;
        let mut max_y = ys.max().unwrap_or(0) + reach;
        if let Some(b) = placed.bounds {
            min_x = min_x.min((b.min_x * 100.0).floor() as i64);
            min_y = min_y.min((b.min_y * 100.0).floor() as i64);
            max_x = max_x.max((b.max_x * 100.0).ceil() as i64);
            max_y = max_y.max((b.max_y * 100.0).ceil() as i64);
        }
        (
            OcadCoordinate::from_hundredths(clamp_to_i32(min_x), clamp_to_i32(min_y), 0, 0),
            OcadCoordinate::from_hundredths(clamp_to_i32(max_x), clamp_to_i32(max_y), 0, 0),
        )
    }
}

fn write_blocks(w: &mut OcadByteWriter, slots: &[Vec<u8>], slot_size: i64) -> i64 {
    let mut first = 0;
    let mut previous_block: Option<i64> = None;
    for chunk in slots.chunks(256) {
        let block = w.position();
        match previous_block {
            Some(previous) => w.patch_i32(block, previous),
            None => first = block,
        }
        w.i32(0);
        for slot in 0..256 {
            let start = w.position();
            if let Some(bytes) = chunk.get(slot) {
                w.raw(bytes);
            }
            w.zeros(slot_size - (w.position() - start));
        }
        previous_block = Some(block);
    }
    first
}
