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

use std::collections::{HashMap, HashSet};

use crate::byte_reader::{decode_single_byte, ByteReader, OcadReadError, ReadResult};
use crate::color::OcadColor;
use crate::structures::{OcadHeader, OcadIndexEntry, OcadObject, OcadObjectStatus, OcadParameterString, OcadSymbol};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OcadDiagnostic {
    pub category: String,
    pub detail: String,
}

impl OcadDiagnostic {
    fn new(category: &str, detail: String) -> Self {
        OcadDiagnostic { category: category.to_string(), detail }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OcadRect {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl OcadRect {
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Self {
        OcadRect { min_x, min_y, max_x, max_y }
    }

    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    pub fn height(&self) -> f64 {
        self.max_y - self.min_y
    }

    pub fn union(&self, o: &OcadRect) -> OcadRect {
        OcadRect {
            min_x: swift_min(self.min_x, o.min_x),
            min_y: swift_min(self.min_y, o.min_y),
            max_x: swift_max(self.max_x, o.max_x),
            max_y: swift_max(self.max_y, o.max_y),
        }
    }
}

fn swift_min(x: f64, y: f64) -> f64 {
    if y < x {
        y
    } else {
        x
    }
}

fn swift_max(x: f64, y: f64) -> f64 {
    if y >= x {
        y
    } else {
        x
    }
}

pub struct OcadParameterType;

impl OcadParameterType {
    pub const COLOR: i64 = 9;
    pub const SPOT_COLOR: i64 = 10;
    pub const FILE_INFO: i64 = 11;
    pub const TEMPLATE: i64 = 8;
    pub const COURSE: i64 = 2;
    pub const COURSE_CLASS: i64 = 3;
    pub const CS_OBJECT: i64 = 1;
    pub const PRINT_PARAMETERS: i64 = 1026;
    pub const SCALE_PARAMETERS: i64 = 1039;
    pub const DISPLAY_PARAMETERS: i64 = 1024;
    pub const VIEW_PARAMETERS: i64 = 1030;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcadRawParameterString {
    pub string_type: i64,
    pub object_index: i64,
    pub bytes: Vec<u8>,
}

impl OcadRawParameterString {
    pub fn is_ascii(&self) -> bool {
        self.bytes.is_ascii()
    }

    pub fn is_valid_utf8(&self) -> bool {
        std::str::from_utf8(&self.bytes).is_ok()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OcadFile {
    pub header: OcadHeader,
    pub colors: Vec<OcadColor>,
    pub symbols: Vec<OcadSymbol>,
    pub index_entries: Vec<OcadIndexEntry>,
    pub objects: Vec<OcadObject>,
    pub parameter_strings: Vec<OcadParameterString>,
    pub diagnostics: Vec<OcadDiagnostic>,
}

const STRING_BLOCK_SIZE: i64 = 4 + 256 * 16;
pub(crate) const SYMBOL_BLOCK_SIZE: i64 = 4 + 256 * 4;
const INDEX_BLOCK_SIZE: i64 = 4 + 256 * OcadIndexEntry::BYTE_SIZE;

impl OcadFile {
    pub const FIRST_VERSION_WITH_CURRENT_LAYOUT: i64 = 12;
    pub const NEWEST_VERIFIED_VERSION: i64 = 2018;

    pub fn parse(bytes: &[u8]) -> Result<OcadFile, OcadReadError> {
        let mut reader = ByteReader::new(bytes);
        let mut diagnostics = Vec::new();
        let header = OcadHeader::read(&mut reader)?;
        if header.version < Self::FIRST_VERSION_WITH_CURRENT_LAYOUT {
            return Err(OcadReadError::UnsupportedVersion(header.version));
        }
        if header.version > Self::NEWEST_VERIFIED_VERSION || (header.version > 12 && header.version < 2018) {
            diagnostics.push(OcadDiagnostic::new(
                "version",
                format!("version {} read with the 2018 layout without verification", header.version),
            ));
        }
        let parameter_strings =
            Self::read_parameter_strings(&mut reader, header.first_string_index_block, &mut diagnostics)?;
        let symbols = Self::read_symbols(&mut reader, header.first_symbol_block, &mut diagnostics)?;
        let index_entries = Self::read_index_entries(&mut reader, header.first_object_index_block)?;
        let objects = Self::read_objects(&mut reader, &index_entries, &mut diagnostics);
        Ok(OcadFile {
            header,
            colors: OcadColor::colors_from(&parameter_strings),
            symbols,
            index_entries,
            objects,
            parameter_strings,
            diagnostics,
        })
    }

    pub(crate) fn block_chain(r: &mut ByteReader, first: i64, block_size: i64) -> ReadResult<Vec<i64>> {
        let mut offsets = Vec::new();
        let mut visited = HashSet::new();
        let mut next = first;
        while next != 0 {
            if !visited.insert(next) {
                return Err(OcadReadError::BlockChainCycle { offset: next });
            }
            if !(next > 0 && next <= r.count() - block_size) {
                return Err(OcadReadError::OutOfBounds { offset: next, length: block_size, file_size: r.count() });
            }
            offsets.push(next);
            r.seek(next)?;
            next = r.i32()? as i64;
        }
        Ok(offsets)
    }

    fn read_parameter_strings(
        r: &mut ByteReader,
        first_block: i64,
        diagnostics: &mut Vec<OcadDiagnostic>,
    ) -> ReadResult<Vec<OcadParameterString>> {
        Ok(Self::read_raw_parameter_strings(r, first_block, diagnostics)?
            .into_iter()
            .map(|raw| OcadParameterString::parse(raw.string_type, raw.object_index, &decode_single_byte(&raw.bytes)))
            .collect())
    }

    pub fn raw_parameter_strings(bytes: &[u8]) -> Result<Vec<OcadRawParameterString>, OcadReadError> {
        let mut reader = ByteReader::new(bytes);
        let mut diagnostics = Vec::new();
        let header = OcadHeader::read(&mut reader)?;
        Self::read_raw_parameter_strings(&mut reader, header.first_string_index_block, &mut diagnostics)
    }

    fn read_raw_parameter_strings(
        r: &mut ByteReader,
        first_block: i64,
        diagnostics: &mut Vec<OcadDiagnostic>,
    ) -> ReadResult<Vec<OcadRawParameterString>> {
        let mut result = Vec::new();
        for block in Self::block_chain(r, first_block, STRING_BLOCK_SIZE)? {
            for slot in 0..256 {
                r.seek(block + 4 + slot * 16)?;
                let position = r.i32()? as i64;
                let length = r.i32()? as i64;
                let string_type = r.i32()? as i64;
                let object_index = r.i32()? as i64;
                if string_type <= 0 {
                    continue;
                }
                let body = r.seek(position).and_then(|_| r.raw(length));
                match body {
                    Ok(body) => result.push(OcadRawParameterString {
                        string_type,
                        object_index,
                        bytes: body.iter().copied().take_while(|&b| b != 0).collect(),
                    }),
                    Err(error) => diagnostics.push(OcadDiagnostic::new(
                        "parameter string unreadable",
                        format!("type {string_type}: {error}"),
                    )),
                }
            }
        }
        Ok(result)
    }

    fn read_symbols(
        r: &mut ByteReader,
        first_block: i64,
        diagnostics: &mut Vec<OcadDiagnostic>,
    ) -> ReadResult<Vec<OcadSymbol>> {
        let mut result = Vec::new();
        for block in Self::block_chain(r, first_block, SYMBOL_BLOCK_SIZE)? {
            for slot in 0..256 {
                r.seek(block + 4 + slot * 4)?;
                let position = r.i32()? as i64;
                if position == 0 {
                    continue;
                }
                match OcadSymbol::read(r, position) {
                    Ok(symbol) => {
                        if symbol.parsed_size > symbol.declared_size {
                            diagnostics.push(OcadDiagnostic::new(
                                "symbol overruns declared size",
                                format!(
                                    "{} {}: parsed {} > declared {}",
                                    symbol.code(),
                                    symbol.kind.name(),
                                    symbol.parsed_size,
                                    symbol.declared_size
                                ),
                            ));
                        } else if symbol.parsed_size < symbol.declared_size {
                            diagnostics.push(OcadDiagnostic::new(
                                "symbol has uninterpreted trailing bytes",
                                format!("{}: {} bytes", symbol.kind.name(), symbol.declared_size - symbol.parsed_size),
                            ));
                        }
                        result.push(symbol);
                    }
                    Err(error) => {
                        diagnostics.push(OcadDiagnostic::new("symbol unreadable", format!("at {position}: {error}")))
                    }
                }
            }
        }
        Ok(result)
    }

    fn read_index_entries(r: &mut ByteReader, first_block: i64) -> ReadResult<Vec<OcadIndexEntry>> {
        let mut result = Vec::new();
        let mut object_index = 1;
        for block in Self::block_chain(r, first_block, INDEX_BLOCK_SIZE)? {
            r.seek(block + 4)?;
            for _ in 0..256 {
                let entry = OcadIndexEntry::read(r, object_index)?;
                object_index += 1;
                if entry.symbol != 0 || entry.position != 0 {
                    result.push(entry);
                }
            }
        }
        Ok(result)
    }

    fn read_objects(
        r: &mut ByteReader,
        entries: &[OcadIndexEntry],
        diagnostics: &mut Vec<OcadDiagnostic>,
    ) -> Vec<OcadObject> {
        let mut result = Vec::with_capacity(entries.len());
        for entry in entries
            .iter()
            .filter(|e| matches!(e.status, OcadObjectStatus::Normal | OcadObjectStatus::Hidden))
        {
            match OcadObject::read(r, entry) {
                Ok(object) => {
                    if object.symbol != entry.symbol || object.object_type != entry.object_type {
                        diagnostics.push(OcadDiagnostic::new(
                            "object disagrees with its index entry",
                            format!(
                                "symbol {}/{} type {}/{}",
                                entry.symbol, object.symbol, entry.object_type, object.object_type
                            ),
                        ));
                    }
                    result.push(object);
                }
                Err(error) => diagnostics.push(OcadDiagnostic::new(
                    "object unreadable",
                    format!("index {}: {error}", entry.object_index),
                )),
            }
        }
        result
    }

    pub fn parameter_strings_of_type(&self, string_type: i64) -> Vec<&OcadParameterString> {
        self.parameter_strings.iter().filter(|s| s.string_type == string_type).collect()
    }

    pub fn map_scale(&self) -> Option<f64> {
        self.parameter_strings_of_type(OcadParameterType::SCALE_PARAMETERS).first()?.double('m')
    }

    pub fn print_area(&self) -> Option<OcadRect> {
        let p = *self.parameter_strings_of_type(OcadParameterType::PRINT_PARAMETERS).first()?;
        Some(OcadRect::new(p.double('L')?, p.double('B')?, p.double('R')?, p.double('T')?))
    }

    pub fn symbols_by_number(&self) -> HashMap<i64, &OcadSymbol> {
        let mut map = HashMap::with_capacity(self.symbols.len());
        for symbol in &self.symbols {
            map.entry(symbol.number).or_insert(symbol);
        }
        map
    }

    pub fn extent<'a>(objects: impl IntoIterator<Item = &'a OcadObject>) -> Option<OcadRect> {
        let mut rect: Option<OcadRect> = None;
        for object in objects {
            for c in object.placed_coordinates() {
                let p = OcadRect::new(c.x_mm(), c.y_mm(), c.x_mm(), c.y_mm());
                rect = Some(rect.map_or(p, |r| r.union(&p)));
            }
        }
        rect
    }

    pub fn visible_objects(&self) -> Vec<&OcadObject> {
        self.objects.iter().filter(|o| o.status == OcadObjectStatus::Normal).collect()
    }
}
