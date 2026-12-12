use std::collections::HashMap;

use omstr_model::primitives::MapRect;

use crate::status::UnderlayLoadError;

const LETTER: MapRect = MapRect::new(0.0, 0.0, 612.0, 792.0);
const PAGE_TREE_DEPTH_LIMIT: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PdfPageBox {
    pub media_box: MapRect,
    pub rotate: i64,
    pub page_count: usize,
}

pub fn pdf_page_box(bytes: &[u8], index: i64) -> Result<PdfPageBox, UnderlayLoadError> {
    let unreadable = |reason: &str| UnderlayLoadError::Unreadable(reason.to_string());
    let document = Document::open(bytes).ok_or_else(|| unreadable("PDF の相互参照を読めない"))?;
    let root = document.trailer_value(b"Root").ok_or_else(|| unreadable("PDF に Root が無い"))?;
    let pages = document.resolve(&root).dict_value(b"Pages").cloned().ok_or_else(|| unreadable("PDF に Pages が無い"))?;
    let mut leaves = Vec::new();
    document.collect_pages(&pages, Inherited::default(), 0, &mut leaves);
    let page_count = leaves.len();
    let page = usize::try_from(index).ok().and_then(|i| leaves.get(i)).ok_or(UnderlayLoadError::NoPage(index))?;
    Ok(PdfPageBox { media_box: page.media_box.unwrap_or(LETTER), rotate: page.rotate.unwrap_or(0), page_count })
}

#[derive(Clone, Debug, PartialEq)]
enum Object {
    Null,
    Bool,
    Number(f64),
    Name(Vec<u8>),
    Text,
    Array(Vec<Object>),
    Dict(Vec<(Vec<u8>, Object)>),
    Ref(u32),
    Stream(Vec<(Vec<u8>, Object)>, std::ops::Range<usize>),
}

impl Object {
    fn dict(&self) -> Option<&[(Vec<u8>, Object)]> {
        match self {
            Object::Dict(entries) | Object::Stream(entries, _) => Some(entries),
            _ => None,
        }
    }

    fn dict_value(&self, key: &[u8]) -> Option<&Object> {
        self.dict()?.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn number(&self) -> Option<f64> {
        match self {
            Object::Number(n) => Some(*n),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
enum Location {
    At(usize),
    InStream { stream: u32, index: usize },
}

#[derive(Clone, Copy, Default)]
struct Inherited {
    media_box: Option<MapRect>,
    rotate: Option<i64>,
}

struct Document<'a> {
    bytes: &'a [u8],
    locations: HashMap<u32, Location>,
    trailer: Vec<(Vec<u8>, Object)>,
}

impl<'a> Document<'a> {
    fn open(bytes: &'a [u8]) -> Option<Document<'a>> {
        let mut document = Document { bytes, locations: HashMap::new(), trailer: Vec::new() };
        if document.read_xref_chain().is_none() || document.trailer_value(b"Root").is_none() {
            document = Document { bytes, locations: HashMap::new(), trailer: Vec::new() };
            document.reconstruct()?;
        }
        Some(document)
    }

    fn trailer_value(&self, key: &[u8]) -> Option<Object> {
        self.trailer.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    fn read_xref_chain(&mut self) -> Option<()> {
        let tail_start = self.bytes.len().saturating_sub(2048);
        let tail = &self.bytes[tail_start..];
        let keyword = tail.windows(9).rposition(|w| w == b"startxref")?;
        let mut lexer = Lexer::new(self.bytes, tail_start + keyword + 9);
        let mut next = Some(lexer.number()? as usize);
        let mut visited = Vec::new();
        while let Some(offset) = next.take() {
            if visited.contains(&offset) || visited.len() > 64 {
                break;
            }
            visited.push(offset);
            let trailer = self.read_xref_section(offset)?;
            if self.trailer.is_empty() {
                self.trailer = trailer.clone();
            }
            let value = |key: &[u8]| trailer.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.number());
            if let Some(stream) = value(b"XRefStm") {
                self.read_xref_section(stream as usize);
            }
            next = value(b"Prev").map(|prev| prev as usize);
        }
        Some(())
    }

    fn remember(&mut self, number: u32, location: Location) {
        self.locations.entry(number).or_insert(location);
    }

    fn read_xref_section(&mut self, offset: usize) -> Option<Vec<(Vec<u8>, Object)>> {
        let mut lexer = Lexer::new(self.bytes, offset);
        lexer.skip_space();
        if lexer.rest().starts_with(b"xref") {
            lexer.at += 4;
            loop {
                lexer.skip_space();
                if lexer.rest().starts_with(b"trailer") {
                    lexer.at += 7;
                    return lexer.object().and_then(|o| o.dict().map(<[_]>::to_vec));
                }
                let first = lexer.number()? as u32;
                let count = lexer.number()? as u32;
                for number in first..first + count {
                    let entry_offset = lexer.number()? as usize;
                    lexer.number()?;
                    let kind = lexer.keyword();
                    if kind == b"n" {
                        self.remember(number, Location::At(entry_offset));
                    }
                }
            }
        }
        lexer.number()?;
        lexer.number()?;
        if lexer.keyword() != b"obj" {
            return None;
        }
        let stream = lexer.object()?;
        let Object::Stream(dict, _) = &stream else { return None };
        let data = self.stream_data(&stream)?;
        let widths: Vec<usize> = match stream.dict_value(b"W")? {
            Object::Array(items) => items.iter().map(|o| o.number().unwrap_or(0.0) as usize).collect(),
            _ => return None,
        };
        let size = stream.dict_value(b"Size").and_then(Object::number).unwrap_or(0.0) as u32;
        let index: Vec<u32> = match stream.dict_value(b"Index") {
            Some(Object::Array(items)) => items.iter().map(|o| o.number().unwrap_or(0.0) as u32).collect(),
            _ => vec![0, size],
        };
        let row = widths.iter().sum::<usize>();
        if widths.len() != 3 || row == 0 {
            return None;
        }
        let field = |chunk: &[u8], i: usize| -> usize {
            let start = widths[..i].iter().sum::<usize>();
            chunk[start..start + widths[i]].iter().fold(0usize, |value, byte| (value << 8) | usize::from(*byte))
        };
        let mut rows = data.chunks_exact(row);
        for pair in index.as_chunks::<2>().0 {
            for number in pair[0]..pair[0] + pair[1] {
                let Some(chunk) = rows.next() else { break };
                let kind = if widths[0] == 0 { 1 } else { field(chunk, 0) };
                match kind {
                    1 => self.remember(number, Location::At(field(chunk, 1))),
                    2 => self.remember(number, Location::InStream { stream: field(chunk, 1) as u32, index: field(chunk, 2) }),
                    _ => {}
                }
            }
        }
        Some(dict.clone())
    }

    fn reconstruct(&mut self) -> Option<()> {
        let mut at = 0;
        while at < self.bytes.len() {
            let Some(found) = self.bytes[at..].windows(3).position(|w| w == b"obj") else { break };
            let keyword = at + found;
            at = keyword + 3;
            let header_start = self.bytes[..keyword].iter().rposition(|b| *b == b'\n' || *b == b'\r').map_or(0, |p| p + 1);
            let mut lexer = Lexer::new(self.bytes, header_start);
            let (Some(number), Some(_)) = (lexer.number(), lexer.number()) else { continue };
            if lexer.keyword() != b"obj" {
                continue;
            }
            self.locations.insert(number as u32, Location::At(header_start));
            if let Some(object) = lexer.object() {
                if object.dict_value(b"Root").is_some() {
                    self.trailer = object.dict().map(<[_]>::to_vec).unwrap_or_default();
                }
            }
        }
        if self.trailer.is_empty() {
            let keyword = self.bytes.windows(7).rposition(|w| w == b"trailer")?;
            self.trailer = Lexer::new(self.bytes, keyword + 7).object()?.dict()?.to_vec();
        }
        Some(())
    }

    fn object_at(&self, number: u32) -> Option<Object> {
        match *self.locations.get(&number)? {
            Location::At(offset) => {
                let mut lexer = Lexer::new(self.bytes, offset);
                lexer.number()?;
                lexer.number()?;
                (lexer.keyword() == b"obj").then(|| lexer.object()).flatten()
            }
            Location::InStream { stream, index } => {
                let container = self.object_at(stream)?;
                let data = self.stream_data(&container)?;
                let count = container.dict_value(b"N")?.number()? as usize;
                let first = container.dict_value(b"First")?.number()? as usize;
                let mut header = Lexer::new(&data, 0);
                let mut offset = None;
                for i in 0..count {
                    header.number()?;
                    let at = header.number()? as usize;
                    if i == index {
                        offset = Some(at);
                    }
                }
                Lexer::new(&data, first + offset?).object()
            }
        }
    }

    fn resolve(&self, object: &Object) -> Object {
        let mut current = object.clone();
        for _ in 0..16 {
            let Object::Ref(number) = current else { return current };
            current = self.object_at(number).unwrap_or(Object::Null);
        }
        Object::Null
    }

    fn stream_data(&self, stream: &Object) -> Option<Vec<u8>> {
        let Object::Stream(_, range) = stream else { return None };
        let declared = stream.dict_value(b"Length").map(|o| self.resolve(o)).and_then(|o| o.number()).map(|n| n as usize);
        let raw = match declared.and_then(|length| self.bytes.get(range.start..range.start + length)) {
            Some(raw) => raw,
            None => {
                let end = self.bytes[range.start..].windows(9).position(|w| w == b"endstream")?;
                &self.bytes[range.start..range.start + end]
            }
        };
        let filters = match stream.dict_value(b"Filter").map(|o| self.resolve(o)) {
            None | Some(Object::Null) => vec![],
            Some(Object::Name(name)) => vec![name],
            Some(Object::Array(names)) => names.into_iter().filter_map(|n| if let Object::Name(n) = n { Some(n) } else { None }).collect(),
            _ => return None,
        };
        let mut data = raw.to_vec();
        for filter in filters {
            if filter != b"FlateDecode" {
                return None;
            }
            data = miniz_oxide::inflate::decompress_to_vec_zlib(&data).ok()?;
        }
        let parameters = stream.dict_value(b"DecodeParms").map(|o| self.resolve(o));
        let predictor = parameters.as_ref().and_then(|p| p.dict_value(b"Predictor")).and_then(Object::number).unwrap_or(1.0);
        if predictor >= 10.0 {
            let columns = parameters.as_ref().and_then(|p| p.dict_value(b"Columns")).and_then(Object::number).unwrap_or(1.0) as usize;
            data = undo_png_predictor(&data, columns)?;
        }
        Some(data)
    }

    fn collect_pages(&self, node: &Object, inherited: Inherited, depth: usize, leaves: &mut Vec<Inherited>) {
        if depth > PAGE_TREE_DEPTH_LIMIT {
            return;
        }
        let resolved = self.resolve(node);
        let media_box = resolved.dict_value(b"MediaBox").and_then(|o| self.rect(o)).or(inherited.media_box);
        let rotate = resolved.dict_value(b"Rotate").map(|o| self.resolve(o)).and_then(|o| o.number()).map(|n| n as i64).or(inherited.rotate);
        let here = Inherited { media_box, rotate };
        match resolved.dict_value(b"Kids").map(|o| self.resolve(o)) {
            Some(Object::Array(kids)) => kids.iter().for_each(|kid| self.collect_pages(kid, here, depth + 1, leaves)),
            _ if resolved.dict().is_some() => leaves.push(here),
            _ => {}
        }
    }

    fn rect(&self, object: &Object) -> Option<MapRect> {
        let Object::Array(items) = self.resolve(object) else { return None };
        let numbers: Vec<f64> = items.iter().filter_map(|o| self.resolve(o).number()).collect();
        let [x0, y0, x1, y1] = numbers[..] else { return None };
        Some(MapRect::new(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)))
    }
}

fn undo_png_predictor(data: &[u8], columns: usize) -> Option<Vec<u8>> {
    let stride = columns;
    let mut out = Vec::with_capacity(data.len());
    let mut previous = vec![0u8; stride];
    for row in data.chunks(stride + 1) {
        let (&kind, encoded) = row.split_first()?;
        let mut decoded = vec![0u8; stride];
        for i in 0..encoded.len().min(stride) {
            let left = if i > 0 { decoded[i - 1] } else { 0 };
            let up = previous[i];
            let up_left = if i > 0 { previous[i - 1] } else { 0 };
            decoded[i] = encoded[i].wrapping_add(match kind {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => paeth(left, up, up_left),
                _ => return None,
            });
        }
        out.extend_from_slice(&decoded);
        previous = decoded;
    }
    Some(out)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = i16::from(a) + i16::from(b) - i16::from(c);
    let (pa, pb, pc) = ((p - i16::from(a)).abs(), (p - i16::from(b)).abs(), (p - i16::from(c)).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

struct Lexer<'a> {
    bytes: &'a [u8],
    at: usize,
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | b'\x0c' | b'\0')
}

fn is_delimiter(byte: u8) -> bool {
    matches!(byte, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

impl<'a> Lexer<'a> {
    fn new(bytes: &'a [u8], at: usize) -> Lexer<'a> {
        Lexer { bytes, at: at.min(bytes.len()) }
    }

    fn rest(&self) -> &'a [u8] {
        self.bytes.get(self.at..).unwrap_or(&[])
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while let Some(byte) = self.peek() {
            if is_space(byte) {
                self.at += 1;
            } else if byte == b'%' {
                while self.peek().is_some_and(|b| b != b'\n' && b != b'\r') {
                    self.at += 1;
                }
            } else {
                break;
            }
        }
    }

    fn keyword(&mut self) -> &'a [u8] {
        self.skip_space();
        let start = self.at;
        while self.peek().is_some_and(|b| !is_space(b) && !is_delimiter(b)) {
            self.at += 1;
        }
        &self.bytes[start..self.at]
    }

    fn number(&mut self) -> Option<f64> {
        let saved = self.at;
        let word = self.keyword();
        let parsed = std::str::from_utf8(word).ok().filter(|w| !w.is_empty()).and_then(|w| w.parse::<f64>().ok());
        if parsed.is_none() {
            self.at = saved;
        }
        parsed
    }

    fn object(&mut self) -> Option<Object> {
        self.skip_space();
        match self.peek()? {
            b'/' => {
                self.at += 1;
                Some(Object::Name(self.keyword().to_vec()))
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                loop {
                    self.skip_space();
                    if self.peek()? == b']' {
                        self.at += 1;
                        return Some(Object::Array(items));
                    }
                    items.push(self.object()?);
                }
            }
            b'<' if self.rest().starts_with(b"<<") => {
                self.at += 2;
                let mut entries = Vec::new();
                loop {
                    self.skip_space();
                    if self.rest().starts_with(b">>") {
                        self.at += 2;
                        break;
                    }
                    let Object::Name(key) = self.object()? else { return None };
                    entries.push((key, self.object()?));
                }
                let saved = self.at;
                if self.keyword() == b"stream" {
                    if self.rest().starts_with(b"\r\n") {
                        self.at += 2;
                    } else if self.peek().is_some_and(|b| b == b'\n' || b == b'\r') {
                        self.at += 1;
                    }
                    return Some(Object::Stream(entries, self.at..self.bytes.len()));
                }
                self.at = saved;
                Some(Object::Dict(entries))
            }
            b'<' => {
                let end = self.rest().iter().position(|b| *b == b'>')?;
                self.at += end + 1;
                Some(Object::Text)
            }
            b'(' => {
                let mut depth = 0usize;
                while let Some(byte) = self.peek() {
                    self.at += 1;
                    match byte {
                        b'\\' => self.at += 1,
                        b'(' => depth += 1,
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                return Some(Object::Text);
                            }
                        }
                        _ => {}
                    }
                }
                None
            }
            _ => {
                if let Some(first) = self.number() {
                    let saved = self.at;
                    if let (Some(_), b"R") = (self.number(), self.keyword()) {
                        return Some(Object::Ref(first as u32));
                    }
                    self.at = saved;
                    return Some(Object::Number(first));
                }
                match self.keyword() {
                    b"true" | b"false" => Some(Object::Bool),
                    b"null" => Some(Object::Null),
                    _ => None,
                }
            }
        }
    }
}
