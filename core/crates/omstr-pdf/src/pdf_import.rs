use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub enum PdfObject {
    Null,
    Bool(bool),
    Integer(i64),
    Real(f64),
    String(Vec<u8>),
    Name(Vec<u8>),
    Array(Vec<PdfObject>),
    Dictionary(Vec<(Vec<u8>, PdfObject)>),
    Reference(u32, u16),
    Stream {
        dictionary: Vec<(Vec<u8>, PdfObject)>,
        data: Vec<u8>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PdfImportError {
    Unreadable,
    Encrypted,
    NoSuchPage,
    UnsupportedFilter(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportedPage {
    pub media_box: [f64; 4],
    pub rotate: i64,
    pub content: Vec<u8>,
    pub resources: PdfObject,
    pub objects: BTreeMap<(u32, u16), PdfObject>,
}

pub fn page_count(bytes: &[u8]) -> Result<usize, PdfImportError> {
    let mut document = Document::open(bytes)?;
    Ok(document.walk_pages(None).leaf_count)
}

pub fn import_page(bytes: &[u8], page_index: usize) -> Result<ImportedPage, PdfImportError> {
    let mut document = Document::open(bytes)?;
    let (page, inherited) = document
        .walk_pages(Some(page_index))
        .found
        .ok_or(PdfImportError::NoSuchPage)?;
    document.import(&page, &inherited)
}

type Dictionary = Vec<(Vec<u8>, PdfObject)>;

const MAX_NESTING: usize = 64;
const MAX_RESOLVE_DEPTH: usize = 16;
const MAX_PAGE_TREE_DEPTH: usize = 64;
const MAX_XREF_SECTIONS: usize = 512;
const MAX_PREDICTOR_ROW: usize = 1 << 24;
const US_LETTER_MEDIA_BOX: [f64; 4] = [0.0, 0.0, 612.0, 792.0];

fn lookup<'a>(dictionary: &'a [(Vec<u8>, PdfObject)], key: &[u8]) -> Option<&'a PdfObject> {
    dictionary
        .iter()
        .find(|(name, _)| name.as_slice() == key)
        .map(|(_, value)| value)
}

fn lookup_integer(dictionary: &[(Vec<u8>, PdfObject)], key: &[u8]) -> Option<i64> {
    match lookup(dictionary, key)? {
        PdfObject::Integer(value) => Some(*value),
        _ => None,
    }
}

fn is_name(object: Option<&PdfObject>, name: &[u8]) -> bool {
    matches!(object, Some(PdfObject::Name(value)) if value.as_slice() == name)
}

fn with_actual_length(mut dictionary: Dictionary, length: usize) -> Dictionary {
    let length = PdfObject::Integer(i64::try_from(length).unwrap_or(i64::MAX));
    match dictionary.iter_mut().find(|(name, _)| name.as_slice() == b"Length") {
        Some((_, value)) => *value = length,
        None => dictionary.push((b"Length".to_vec(), length)),
    }
    dictionary
}

fn merge_missing_keys(target: &mut Dictionary, source: Dictionary) {
    for (key, value) in source {
        if lookup(target, &key).is_none() {
            target.push((key, value));
        }
    }
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn rfind_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|window| window == needle)
}

fn is_whitespace(byte: u8) -> bool {
    matches!(byte, 0 | b'\t' | b'\n' | 0x0c | b'\r' | b' ')
}

fn is_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

fn is_regular(byte: u8) -> bool {
    !is_whitespace(byte) && !is_delimiter(byte)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

struct Lexer<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    fn new(bytes: &'a [u8], pos: usize) -> Self {
        Self { bytes, pos }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.pos.checked_add(ahead)?).copied()
    }

    fn skip_whitespace(&mut self) {
        while let Some(byte) = self.peek() {
            if is_whitespace(byte) {
                self.pos += 1;
            } else if byte == b'%' {
                while let Some(byte) = self.peek() {
                    if byte == b'\n' || byte == b'\r' {
                        break;
                    }
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    fn read_keyword(&mut self) -> &'a [u8] {
        let start = self.pos;
        while self.peek().is_some_and(is_regular) {
            self.pos += 1;
        }
        self.bytes.get(start..self.pos).unwrap_or_default()
    }

    fn next_keyword_is(&mut self, keyword: &[u8]) -> bool {
        self.skip_whitespace();
        let saved = self.pos;
        if self.read_keyword() == keyword {
            true
        } else {
            self.pos = saved;
            false
        }
    }

    fn read_unsigned(&mut self) -> Option<u64> {
        self.skip_whitespace();
        let mut value: u64 = 0;
        let start = self.pos;
        while let Some(byte @ b'0'..=b'9') = self.peek() {
            value = value.checked_mul(10)?.checked_add(u64::from(byte - b'0'))?;
            self.pos += 1;
        }
        (self.pos > start).then_some(value)
    }

    fn skip_stream_keyword_line_end(&mut self) {
        if self.peek() == Some(b'\r') {
            self.pos += 1;
        }
        if self.peek() == Some(b'\n') {
            self.pos += 1;
        }
    }

    fn parse_indirect_header(&mut self) -> Option<(u32, u16)> {
        let number = u32::try_from(self.read_unsigned()?).ok()?;
        let generation = u16::try_from(self.read_unsigned()?).ok()?;
        self.next_keyword_is(b"obj").then_some((number, generation))
    }

    fn parse_object(&mut self, nesting: usize) -> Option<PdfObject> {
        if nesting > MAX_NESTING {
            return None;
        }
        self.skip_whitespace();
        match self.peek()? {
            b'/' => {
                self.pos += 1;
                Some(PdfObject::Name(self.read_name_body()))
            }
            b'(' => {
                self.pos += 1;
                self.read_literal_string().map(PdfObject::String)
            }
            b'<' if self.peek_at(1) == Some(b'<') => {
                self.pos += 2;
                self.parse_dictionary_body(nesting).map(PdfObject::Dictionary)
            }
            b'<' => {
                self.pos += 1;
                self.read_hex_string().map(PdfObject::String)
            }
            b'[' => {
                self.pos += 1;
                self.parse_array_body(nesting).map(PdfObject::Array)
            }
            b'0'..=b'9' | b'+' | b'-' | b'.' => self.parse_number_or_reference(),
            _ => match self.read_keyword() {
                b"true" => Some(PdfObject::Bool(true)),
                b"false" => Some(PdfObject::Bool(false)),
                b"null" => Some(PdfObject::Null),
                _ => None,
            },
        }
    }

    fn parse_dictionary_body(&mut self, nesting: usize) -> Option<Dictionary> {
        let mut entries = Vec::new();
        loop {
            self.skip_whitespace();
            if self.peek()? == b'>' {
                if self.peek_at(1) != Some(b'>') {
                    return None;
                }
                self.pos += 2;
                return Some(entries);
            }
            if self.peek()? != b'/' {
                return None;
            }
            self.pos += 1;
            let key = self.read_name_body();
            let value = self.parse_object(nesting + 1)?;
            entries.push((key, value));
        }
    }

    fn parse_array_body(&mut self, nesting: usize) -> Option<Vec<PdfObject>> {
        let mut items = Vec::new();
        loop {
            self.skip_whitespace();
            if self.peek()? == b']' {
                self.pos += 1;
                return Some(items);
            }
            items.push(self.parse_object(nesting + 1)?);
        }
    }

    fn parse_number_or_reference(&mut self) -> Option<PdfObject> {
        let start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9' | b'+' | b'-' | b'.')) {
            self.pos += 1;
        }
        let text = std::str::from_utf8(self.bytes.get(start..self.pos)?).ok()?;
        if text.contains('.') {
            return text.parse::<f64>().ok().map(PdfObject::Real);
        }
        let Ok(integer) = text.parse::<i64>() else {
            return text.parse::<f64>().ok().map(PdfObject::Real);
        };
        if text.bytes().all(|byte| byte.is_ascii_digit()) {
            if let Some(reference) = self.try_reference_tail(integer) {
                return Some(reference);
            }
        }
        Some(PdfObject::Integer(integer))
    }

    fn try_reference_tail(&mut self, number: i64) -> Option<PdfObject> {
        let saved = self.pos;
        let reference = (|| {
            let number = u32::try_from(number).ok()?;
            let generation = u16::try_from(self.read_unsigned()?).ok()?;
            self.next_keyword_is(b"R")
                .then_some(PdfObject::Reference(number, generation))
        })();
        if reference.is_none() {
            self.pos = saved;
        }
        reference
    }

    fn read_name_body(&mut self) -> Vec<u8> {
        let mut name = Vec::new();
        while let Some(byte) = self.peek().filter(|byte| is_regular(*byte)) {
            let escaped = (byte == b'#')
                .then(|| {
                    let high = hex_value(self.peek_at(1)?)?;
                    let low = hex_value(self.peek_at(2)?)?;
                    Some(high * 16 + low)
                })
                .flatten();
            match escaped {
                Some(decoded) => {
                    name.push(decoded);
                    self.pos += 3;
                }
                None => {
                    name.push(byte);
                    self.pos += 1;
                }
            }
        }
        name
    }

    fn read_literal_string(&mut self) -> Option<Vec<u8>> {
        let mut text = Vec::new();
        let mut open_parentheses = 1usize;
        loop {
            let byte = self.peek()?;
            self.pos += 1;
            match byte {
                b'\\' => self.read_string_escape(&mut text)?,
                b'(' => {
                    open_parentheses += 1;
                    text.push(byte);
                }
                b')' => {
                    open_parentheses -= 1;
                    if open_parentheses == 0 {
                        return Some(text);
                    }
                    text.push(byte);
                }
                b'\r' => {
                    if self.peek() == Some(b'\n') {
                        self.pos += 1;
                    }
                    text.push(b'\n');
                }
                _ => text.push(byte),
            }
        }
    }

    fn read_string_escape(&mut self, text: &mut Vec<u8>) -> Option<()> {
        let escaped = self.peek()?;
        self.pos += 1;
        match escaped {
            b'n' => text.push(b'\n'),
            b'r' => text.push(b'\r'),
            b't' => text.push(b'\t'),
            b'b' => text.push(0x08),
            b'f' => text.push(0x0c),
            b'\r' => {
                if self.peek() == Some(b'\n') {
                    self.pos += 1;
                }
            }
            b'\n' => {}
            b'0'..=b'7' => {
                let mut value = u32::from(escaped - b'0');
                for _ in 0..2 {
                    match self.peek() {
                        Some(digit @ b'0'..=b'7') => {
                            value = value * 8 + u32::from(digit - b'0');
                            self.pos += 1;
                        }
                        _ => break,
                    }
                }
                text.push(u8::try_from(value & 0xff).unwrap_or_default());
            }
            other => text.push(other),
        }
        Some(())
    }

    fn read_hex_string(&mut self) -> Option<Vec<u8>> {
        let mut nibbles = Vec::new();
        loop {
            let byte = self.peek()?;
            self.pos += 1;
            if byte == b'>' {
                break;
            }
            if is_whitespace(byte) {
                continue;
            }
            nibbles.push(hex_value(byte)?);
        }
        if nibbles.len() % 2 == 1 {
            nibbles.push(0);
        }
        Some(
            nibbles
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[high, low]| high * 16 + low)
                .collect(),
        )
    }
}

struct ParsedIndirect {
    number: u32,
    object: PdfObject,
    stream_start: Option<usize>,
}

fn parse_indirect_at(bytes: &[u8], offset: usize) -> Option<ParsedIndirect> {
    let mut lexer = Lexer::new(bytes, offset);
    let (number, _) = lexer.parse_indirect_header()?;
    let object = lexer.parse_object(0)?;
    let stream_start = if matches!(object, PdfObject::Dictionary(_)) && lexer.next_keyword_is(b"stream") {
        lexer.skip_stream_keyword_line_end();
        Some(lexer.pos)
    } else {
        None
    };
    Some(ParsedIndirect {
        number,
        object,
        stream_start,
    })
}

fn raw_stream_data(bytes: &[u8], start: usize, declared_length: Option<i64>) -> Option<Vec<u8>> {
    if let Some(end) = declared_length
        .and_then(|length| usize::try_from(length).ok())
        .and_then(|length| start.checked_add(length))
        .filter(|end| *end <= bytes.len())
    {
        if Lexer::new(bytes, end).next_keyword_is(b"endstream") {
            return bytes.get(start..end).map(<[u8]>::to_vec);
        }
    }
    let rest = bytes.get(start..)?;
    let mut end = find_subslice(rest, b"endstream")?;
    let before = rest.get(..end)?;
    if before.ends_with(b"\r\n") {
        end -= 2;
    } else if before.ends_with(b"\n") || before.ends_with(b"\r") {
        end -= 1;
    }
    rest.get(..end).map(<[u8]>::to_vec)
}

fn names_of(object: Option<&PdfObject>) -> Result<Vec<Vec<u8>>, PdfImportError> {
    match object {
        None | Some(PdfObject::Null) => Ok(Vec::new()),
        Some(PdfObject::Name(name)) => Ok(vec![name.clone()]),
        Some(PdfObject::Array(items)) => items
            .iter()
            .map(|item| match item {
                PdfObject::Name(name) => Ok(name.clone()),
                _ => Err(PdfImportError::Unreadable),
            })
            .collect(),
        Some(_) => Err(PdfImportError::Unreadable),
    }
}

fn decode_parameters_of(object: Option<&PdfObject>, filter_count: usize) -> Vec<Option<Dictionary>> {
    match object {
        Some(PdfObject::Dictionary(parameters)) => vec![Some(parameters.clone())],
        Some(PdfObject::Array(items)) => items
            .iter()
            .map(|item| match item {
                PdfObject::Dictionary(parameters) => Some(parameters.clone()),
                _ => None,
            })
            .collect(),
        _ => vec![None; filter_count],
    }
}

fn decode_stream(dictionary: &[(Vec<u8>, PdfObject)], data: &[u8]) -> Result<Vec<u8>, PdfImportError> {
    let filters = names_of(lookup(dictionary, b"Filter"))?;
    let parameters = decode_parameters_of(
        lookup(dictionary, b"DecodeParms").or_else(|| lookup(dictionary, b"DP")),
        filters.len(),
    );
    let mut decoded = data.to_vec();
    for (index, filter) in filters.iter().enumerate() {
        match filter.as_slice() {
            b"FlateDecode" | b"Fl" => {
                decoded = inflate(&decoded)?;
                if let Some(Some(parameters)) = parameters.get(index) {
                    decoded = undo_predictor(decoded, parameters)?;
                }
            }
            other => {
                return Err(PdfImportError::UnsupportedFilter(
                    String::from_utf8_lossy(other).into_owned(),
                ))
            }
        }
    }
    Ok(decoded)
}

fn inflate(data: &[u8]) -> Result<Vec<u8>, PdfImportError> {
    miniz_oxide::inflate::decompress_to_vec_zlib(data)
        .or_else(|_| miniz_oxide::inflate::decompress_to_vec(data))
        .map_err(|_| PdfImportError::Unreadable)
}

fn positive_parameter(parameters: &[(Vec<u8>, PdfObject)], key: &[u8], default: usize) -> Result<usize, PdfImportError> {
    match lookup_integer(parameters, key) {
        None => Ok(default),
        Some(value) => usize::try_from(value)
            .ok()
            .filter(|value| *value > 0)
            .ok_or(PdfImportError::Unreadable),
    }
}

fn undo_predictor(data: Vec<u8>, parameters: &[(Vec<u8>, PdfObject)]) -> Result<Vec<u8>, PdfImportError> {
    let predictor = lookup_integer(parameters, b"Predictor").unwrap_or(1);
    let colors = positive_parameter(parameters, b"Colors", 1)?;
    let bits_per_component = positive_parameter(parameters, b"BitsPerComponent", 8)?;
    let columns = positive_parameter(parameters, b"Columns", 1)?;
    let bits_per_pixel = colors
        .checked_mul(bits_per_component)
        .ok_or(PdfImportError::Unreadable)?;
    let row_length = bits_per_pixel
        .checked_mul(columns)
        .and_then(|bits| bits.checked_add(7))
        .map(|bits| bits / 8)
        .filter(|length| *length <= MAX_PREDICTOR_ROW)
        .ok_or(PdfImportError::Unreadable)?;
    match predictor {
        1 => Ok(data),
        2 if bits_per_component == 8 => Ok(undo_tiff_predictor(data, colors, row_length)),
        10..=15 => undo_png_predictor(&data, bits_per_pixel.div_ceil(8).max(1), row_length),
        other => Err(PdfImportError::UnsupportedFilter(format!(
            "FlateDecode Predictor {other}"
        ))),
    }
}

fn undo_tiff_predictor(mut data: Vec<u8>, colors: usize, row_length: usize) -> Vec<u8> {
    for row in data.chunks_mut(row_length) {
        for index in colors..row.len() {
            row[index] = row[index].wrapping_add(row[index - colors]);
        }
    }
    data
}

fn paeth(left: u8, up: u8, up_left: u8) -> u8 {
    let estimate = i16::from(left) + i16::from(up) - i16::from(up_left);
    let distance_left = (estimate - i16::from(left)).abs();
    let distance_up = (estimate - i16::from(up)).abs();
    let distance_up_left = (estimate - i16::from(up_left)).abs();
    if distance_left <= distance_up && distance_left <= distance_up_left {
        left
    } else if distance_up <= distance_up_left {
        up
    } else {
        up_left
    }
}

fn undo_png_predictor(data: &[u8], bytes_per_pixel: usize, row_length: usize) -> Result<Vec<u8>, PdfImportError> {
    let mut decoded = Vec::with_capacity(data.len());
    let mut previous = vec![0u8; row_length];
    for chunk in data.chunks(row_length + 1) {
        let Some((&row_filter, encoded)) = chunk.split_first() else {
            continue;
        };
        let mut row = encoded.to_vec();
        for index in 0..row.len() {
            let left = if index >= bytes_per_pixel { row[index - bytes_per_pixel] } else { 0 };
            let up = previous[index];
            let up_left = if index >= bytes_per_pixel { previous[index - bytes_per_pixel] } else { 0 };
            let prediction = match row_filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => u8::try_from((u16::from(left) + u16::from(up)) / 2).unwrap_or_default(),
                4 => paeth(left, up, up_left),
                _ => return Err(PdfImportError::Unreadable),
            };
            row[index] = row[index].wrapping_add(prediction);
        }
        previous[..row.len()].copy_from_slice(&row);
        decoded.extend_from_slice(&row);
    }
    Ok(decoded)
}

#[derive(Clone, Copy)]
enum XrefEntry {
    Offset(usize),
    Compressed { stream: u32, index: usize },
}

type XrefEntries = Vec<(u32, XrefEntry)>;

fn last_startxref(bytes: &[u8]) -> Option<usize> {
    let keyword = rfind_subslice(bytes, b"startxref")?;
    let mut lexer = Lexer::new(bytes, keyword + b"startxref".len());
    usize::try_from(lexer.read_unsigned()?).ok()
}

fn read_xref_table(bytes: &[u8], offset: usize) -> Option<(XrefEntries, Dictionary)> {
    let mut lexer = Lexer::new(bytes, offset);
    if !lexer.next_keyword_is(b"xref") {
        return None;
    }
    let mut entries = Vec::new();
    while !lexer.next_keyword_is(b"trailer") {
        let first = lexer.read_unsigned()?;
        let count = lexer.read_unsigned()?;
        for position in 0..count {
            let entry_offset = lexer.read_unsigned()?;
            lexer.read_unsigned()?;
            lexer.skip_whitespace();
            match lexer.read_keyword() {
                b"n" => {
                    let number = first.checked_add(position).and_then(|n| u32::try_from(n).ok());
                    let entry_offset = usize::try_from(entry_offset).ok();
                    if let (Some(number), Some(entry_offset)) = (number, entry_offset) {
                        entries.push((number, XrefEntry::Offset(entry_offset)));
                    }
                }
                b"f" => {}
                _ => return None,
            }
        }
    }
    match lexer.parse_object(0)? {
        PdfObject::Dictionary(trailer) => Some((entries, trailer)),
        _ => None,
    }
}

fn big_endian(field: &[u8]) -> u64 {
    field.iter().fold(0u64, |value, byte| (value << 8) | u64::from(*byte))
}

fn read_xref_stream(bytes: &[u8], offset: usize) -> Option<(XrefEntries, Dictionary)> {
    let parsed = parse_indirect_at(bytes, offset)?;
    let PdfObject::Dictionary(dictionary) = parsed.object else {
        return None;
    };
    let data = raw_stream_data(bytes, parsed.stream_start?, lookup_integer(&dictionary, b"Length"))?;
    let decoded = decode_stream(&dictionary, &data).ok()?;
    let PdfObject::Array(widths) = lookup(&dictionary, b"W")? else {
        return None;
    };
    let widths = widths
        .iter()
        .map(|width| match width {
            PdfObject::Integer(width) => usize::try_from(*width).ok().filter(|width| *width <= 8),
            _ => None,
        })
        .collect::<Option<Vec<usize>>>()?;
    let [type_width, second_width, third_width] = widths.as_slice() else {
        return None;
    };
    let (type_width, second_width) = (*type_width, *second_width);
    let entry_length = type_width + second_width + third_width;
    if entry_length == 0 {
        return None;
    }
    let ranges = match lookup(&dictionary, b"Index") {
        Some(PdfObject::Array(index)) => index
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| match pair {
                [PdfObject::Integer(first), PdfObject::Integer(count)] => Some((*first, *count)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?,
        _ => vec![(0, lookup_integer(&dictionary, b"Size")?)],
    };
    let mut rows = decoded.chunks_exact(entry_length);
    let mut entries = Vec::new();
    'ranges: for (first, count) in ranges {
        for position in 0..count.max(0) {
            let Some(row) = rows.next() else {
                break 'ranges;
            };
            let entry_type = if type_width == 0 { 1 } else { big_endian(&row[..type_width]) };
            let second = big_endian(&row[type_width..type_width + second_width]);
            let third = big_endian(&row[type_width + second_width..]);
            let Some(number) = first.checked_add(position).and_then(|n| u32::try_from(n).ok()) else {
                continue;
            };
            let entry = match entry_type {
                1 => usize::try_from(second).ok().map(XrefEntry::Offset),
                2 => u32::try_from(second)
                    .ok()
                    .zip(usize::try_from(third).ok())
                    .map(|(stream, index)| XrefEntry::Compressed { stream, index }),
                _ => None,
            };
            if let Some(entry) = entry {
                entries.push((number, entry));
            }
        }
    }
    Some((entries, dictionary))
}

fn read_xref_section(bytes: &[u8], offset: usize) -> Option<(XrefEntries, Dictionary)> {
    read_xref_table(bytes, offset).or_else(|| read_xref_stream(bytes, offset))
}

fn load_xref_chain(bytes: &[u8]) -> Option<(HashMap<u32, XrefEntry>, Dictionary)> {
    let mut xref = HashMap::new();
    let mut trailer: Option<Dictionary> = None;
    let mut visited = HashSet::new();
    let mut next = Some(last_startxref(bytes)?);
    while let Some(offset) = next {
        if visited.len() >= MAX_XREF_SECTIONS || !visited.insert(offset) {
            break;
        }
        let Some((entries, dictionary)) = read_xref_section(bytes, offset) else {
            break;
        };
        let mut sections = vec![entries];
        if let Some(hybrid_offset) = lookup_integer(&dictionary, b"XRefStm").and_then(|o| usize::try_from(o).ok()) {
            if let Some((hybrid_entries, _)) = read_xref_stream(bytes, hybrid_offset) {
                sections.push(hybrid_entries);
            }
        }
        for (number, entry) in sections.into_iter().flatten() {
            xref.entry(number).or_insert(entry);
        }
        next = lookup_integer(&dictionary, b"Prev").and_then(|o| usize::try_from(o).ok());
        match trailer.as_mut() {
            Some(trailer) => merge_missing_keys(trailer, dictionary),
            None => trailer = Some(dictionary),
        }
    }
    Some((xref, trailer?))
}

fn scan_object_headers(bytes: &[u8]) -> Vec<(u32, usize)> {
    let mut found = Vec::new();
    for (index, window) in bytes.windows(3).enumerate() {
        if window != b"obj" {
            continue;
        }
        if bytes.get(index + 3).is_some_and(|byte| is_regular(*byte)) {
            continue;
        }
        let Some(start) = header_start_before(bytes, index) else {
            continue;
        };
        if let Some((number, _)) = Lexer::new(bytes, start).parse_indirect_header() {
            found.push((number, start));
        }
    }
    found
}

fn header_start_before(bytes: &[u8], keyword: usize) -> Option<usize> {
    let mut position = keyword;
    let skip_back = |position: &mut usize, accept: fn(u8) -> bool| {
        let end = *position;
        while *position > 0 && accept(bytes[*position - 1]) {
            *position -= 1;
        }
        *position < end
    };
    if !skip_back(&mut position, is_whitespace) {
        return None;
    }
    if !skip_back(&mut position, |byte| byte.is_ascii_digit()) {
        return None;
    }
    if !skip_back(&mut position, is_whitespace) {
        return None;
    }
    if !skip_back(&mut position, |byte| byte.is_ascii_digit()) {
        return None;
    }
    if position > 0 && is_regular(bytes[position - 1]) {
        return None;
    }
    Some(position)
}

struct ObjectStream {
    data: Vec<u8>,
    members: Vec<(u32, usize)>,
}

#[derive(Clone, Default)]
struct Inherited {
    resources: Option<PdfObject>,
    media_box: Option<PdfObject>,
    rotate: Option<PdfObject>,
}

struct PageWalk {
    leaf_count: usize,
    found: Option<(Dictionary, Inherited)>,
}

struct Document<'a> {
    bytes: &'a [u8],
    xref: HashMap<u32, XrefEntry>,
    trailer: Dictionary,
    scanned_offsets: Option<HashMap<u32, usize>>,
    object_streams: HashMap<u32, Option<ObjectStream>>,
}

impl<'a> Document<'a> {
    fn new(bytes: &'a [u8], xref: HashMap<u32, XrefEntry>, trailer: Dictionary) -> Self {
        Self {
            bytes,
            xref,
            trailer,
            scanned_offsets: None,
            object_streams: HashMap::new(),
        }
    }

    fn open(bytes: &'a [u8]) -> Result<Self, PdfImportError> {
        if let Some((xref, trailer)) = load_xref_chain(bytes) {
            let mut document = Self::new(bytes, xref, trailer);
            if document.is_encrypted() {
                return Err(PdfImportError::Encrypted);
            }
            if document.page_tree_root().is_some() {
                return Ok(document);
            }
        }
        let mut document = Self::from_scan(bytes);
        if document.is_encrypted() {
            return Err(PdfImportError::Encrypted);
        }
        if document.page_tree_root().is_none() {
            return Err(PdfImportError::Unreadable);
        }
        Ok(document)
    }

    fn from_scan(bytes: &'a [u8]) -> Self {
        let headers = scan_object_headers(bytes);
        let mut document = Self::new(bytes, HashMap::new(), Vec::new());
        for (number, offset) in &headers {
            document.xref.insert(*number, XrefEntry::Offset(*offset));
        }
        document.scanned_offsets = Some(headers.iter().copied().collect());
        let mut trailers = Vec::new();
        let mut catalog = None;
        let mut search_from = 0;
        while let Some(found) = bytes.get(search_from..).and_then(|rest| find_subslice(rest, b"trailer")) {
            let keyword = search_from + found;
            search_from = keyword + 1;
            if let Some(PdfObject::Dictionary(trailer)) = Lexer::new(bytes, keyword + b"trailer".len()).parse_object(0) {
                trailers.push(trailer);
            }
        }
        for (number, offset) in headers {
            let Some(parsed) = parse_indirect_at(bytes, offset) else {
                continue;
            };
            let PdfObject::Dictionary(dictionary) = parsed.object else {
                continue;
            };
            if is_name(lookup(&dictionary, b"Type"), b"Catalog") {
                catalog = Some(number);
            } else if is_name(lookup(&dictionary, b"Type"), b"XRef") {
                trailers.push(dictionary);
            } else if is_name(lookup(&dictionary, b"Type"), b"ObjStm") {
                document.register_object_stream_members(number);
            }
        }
        for trailer in trailers.into_iter().rev() {
            merge_missing_keys(&mut document.trailer, trailer);
        }
        if let (None, Some(catalog)) = (lookup(&document.trailer, b"Root"), catalog) {
            document.trailer.push((b"Root".to_vec(), PdfObject::Reference(catalog, 0)));
        }
        document
    }

    fn register_object_stream_members(&mut self, stream: u32) {
        self.load_object_stream(stream, 0);
        let members = self
            .object_streams
            .get(&stream)
            .and_then(Option::as_ref)
            .map(|object_stream| object_stream.members.clone())
            .unwrap_or_default();
        for (index, (number, _)) in members.into_iter().enumerate() {
            self.xref
                .entry(number)
                .or_insert(XrefEntry::Compressed { stream, index });
        }
    }

    fn is_encrypted(&self) -> bool {
        lookup(&self.trailer, b"Encrypt").is_some_and(|encrypt| *encrypt != PdfObject::Null)
    }

    fn page_tree_root(&mut self) -> Option<PdfObject> {
        let catalog = self.direct(lookup(&self.trailer.clone(), b"Root"), 0)?;
        let PdfObject::Dictionary(catalog) = catalog else {
            return None;
        };
        let pages = lookup(&catalog, b"Pages")?.clone();
        matches!(self.direct(Some(&pages), 0)?, PdfObject::Dictionary(_)).then_some(pages)
    }

    fn direct(&mut self, object: Option<&PdfObject>, depth: usize) -> Option<PdfObject> {
        match object? {
            PdfObject::Reference(number, _) => self.resolve(*number, depth + 1),
            other => Some(other.clone()),
        }
    }

    fn resolve(&mut self, number: u32, depth: usize) -> Option<PdfObject> {
        if depth > MAX_RESOLVE_DEPTH {
            return None;
        }
        let resolved = match self.xref.get(&number).copied() {
            Some(XrefEntry::Offset(offset)) => self.object_at(offset, number, depth),
            Some(XrefEntry::Compressed { stream, index }) => self.compressed_object(stream, index, number, depth),
            None => None,
        };
        resolved.or_else(|| {
            let offset = *self.scanned_offsets().get(&number)?;
            self.object_at(offset, number, depth)
        })
    }

    fn scanned_offsets(&mut self) -> &HashMap<u32, usize> {
        let bytes = self.bytes;
        self.scanned_offsets
            .get_or_insert_with(|| scan_object_headers(bytes).into_iter().collect())
    }

    fn object_at(&mut self, offset: usize, number: u32, depth: usize) -> Option<PdfObject> {
        let parsed = parse_indirect_at(self.bytes, offset)?;
        if parsed.number != number {
            return None;
        }
        let Some(stream_start) = parsed.stream_start else {
            return Some(parsed.object);
        };
        let PdfObject::Dictionary(dictionary) = parsed.object else {
            return None;
        };
        let declared_length = match self.direct(lookup(&dictionary, b"Length"), depth)? {
            PdfObject::Integer(length) => Some(length),
            _ => None,
        };
        let data = raw_stream_data(self.bytes, stream_start, declared_length)?;
        Some(PdfObject::Stream {
            dictionary: with_actual_length(dictionary, data.len()),
            data,
        })
    }

    fn compressed_object(&mut self, stream: u32, index: usize, number: u32, depth: usize) -> Option<PdfObject> {
        self.load_object_stream(stream, depth + 1);
        let object_stream = self.object_streams.get(&stream)?.as_ref()?;
        let offset = match object_stream.members.get(index) {
            Some((member, offset)) if *member == number => *offset,
            _ => object_stream
                .members
                .iter()
                .find(|(member, _)| *member == number)
                .map(|(_, offset)| *offset)?,
        };
        Lexer::new(&object_stream.data, offset).parse_object(0)
    }

    fn load_object_stream(&mut self, stream: u32, depth: usize) {
        if self.object_streams.contains_key(&stream) {
            return;
        }
        let loaded = self.read_object_stream(stream, depth);
        self.object_streams.insert(stream, loaded);
    }

    fn read_object_stream(&mut self, stream: u32, depth: usize) -> Option<ObjectStream> {
        let PdfObject::Stream { dictionary, data } = self.resolve(stream, depth)? else {
            return None;
        };
        let data = self.decode(&dictionary, &data, depth).ok()?;
        let count = usize::try_from(lookup_integer(&dictionary, b"N")?).ok()?;
        let first = usize::try_from(lookup_integer(&dictionary, b"First")?).ok()?;
        let mut lexer = Lexer::new(&data, 0);
        let mut members = Vec::new();
        for _ in 0..count {
            let (Some(number), Some(offset)) = (lexer.read_unsigned(), lexer.read_unsigned()) else {
                break;
            };
            let number = u32::try_from(number).ok();
            let offset = usize::try_from(offset).ok().and_then(|offset| offset.checked_add(first));
            if let (Some(number), Some(offset)) = (number, offset) {
                members.push((number, offset));
            }
        }
        Some(ObjectStream { data, members })
    }

    fn decode(&mut self, dictionary: &[(Vec<u8>, PdfObject)], data: &[u8], depth: usize) -> Result<Vec<u8>, PdfImportError> {
        let mut direct_dictionary = Vec::new();
        for key in [b"Filter".as_slice(), b"DecodeParms", b"DP"] {
            let Some(value) = self.direct(lookup(dictionary, key), depth) else {
                continue;
            };
            let value = match value {
                PdfObject::Array(items) => PdfObject::Array(
                    items
                        .iter()
                        .map(|item| self.direct(Some(item), depth).unwrap_or(PdfObject::Null))
                        .collect(),
                ),
                other => other,
            };
            direct_dictionary.push((key.to_vec(), value));
        }
        decode_stream(&direct_dictionary, data)
    }

    fn walk_pages(&mut self, target: Option<usize>) -> PageWalk {
        let mut walk = PageWalk {
            leaf_count: 0,
            found: None,
        };
        let Some(root) = self.page_tree_root() else {
            return walk;
        };
        let mut visited = HashSet::new();
        let mut pending = vec![(root, Inherited::default(), 0usize)];
        while let Some((node, inherited, depth)) = pending.pop() {
            if let PdfObject::Reference(number, _) = node {
                if !visited.insert(number) {
                    continue;
                }
            }
            let Some(PdfObject::Dictionary(node)) = self.direct(Some(&node), 0) else {
                continue;
            };
            let inherited = Inherited {
                resources: lookup(&node, b"Resources").cloned().or(inherited.resources),
                media_box: lookup(&node, b"MediaBox").cloned().or(inherited.media_box),
                rotate: lookup(&node, b"Rotate").cloned().or(inherited.rotate),
            };
            let kids = self.direct(lookup(&node, b"Kids"), 0);
            if kids.is_some() || is_name(lookup(&node, b"Type"), b"Pages") {
                if let (Some(PdfObject::Array(kids)), true) = (kids, depth < MAX_PAGE_TREE_DEPTH) {
                    for kid in kids.into_iter().rev() {
                        pending.push((kid, inherited.clone(), depth + 1));
                    }
                }
                continue;
            }
            if target == Some(walk.leaf_count) {
                walk.found = Some((node, inherited));
                return walk;
            }
            walk.leaf_count += 1;
        }
        walk
    }

    fn import(&mut self, page: &[(Vec<u8>, PdfObject)], inherited: &Inherited) -> Result<ImportedPage, PdfImportError> {
        let resources = match self.direct(inherited.resources.as_ref(), 0) {
            Some(resources @ PdfObject::Dictionary(_)) => resources,
            _ => PdfObject::Dictionary(Vec::new()),
        };
        let media_box = self.media_box(inherited.media_box.as_ref());
        let rotate = match self.direct(inherited.rotate.as_ref(), 0) {
            Some(PdfObject::Integer(rotate)) => rotate,
            Some(PdfObject::Real(rotate)) => rotate as i64,
            _ => 0,
        };
        let content = self.content(page)?;
        let objects = self.reachable_objects(&resources);
        Ok(ImportedPage {
            media_box,
            rotate,
            content,
            resources,
            objects,
        })
    }

    fn media_box(&mut self, media_box: Option<&PdfObject>) -> [f64; 4] {
        let Some(PdfObject::Array(corners)) = self.direct(media_box, 0) else {
            return US_LETTER_MEDIA_BOX;
        };
        let numbers: Vec<f64> = corners
            .iter()
            .filter_map(|corner| match self.direct(Some(corner), 0)? {
                PdfObject::Integer(value) => Some(value as f64),
                PdfObject::Real(value) => Some(value),
                _ => None,
            })
            .collect();
        let [x0, y0, x1, y1] = numbers.as_slice() else {
            return US_LETTER_MEDIA_BOX;
        };
        [x0.min(*x1), y0.min(*y1), x0.max(*x1), y0.max(*y1)]
    }

    fn content(&mut self, page: &[(Vec<u8>, PdfObject)]) -> Result<Vec<u8>, PdfImportError> {
        let streams = match self.direct(lookup(page, b"Contents"), 0) {
            Some(PdfObject::Array(items)) => items
                .iter()
                .filter_map(|item| self.direct(Some(item), 0))
                .collect(),
            Some(stream @ PdfObject::Stream { .. }) => vec![stream],
            _ => Vec::new(),
        };
        let mut parts = Vec::new();
        for stream in streams {
            if let PdfObject::Stream { dictionary, data } = stream {
                parts.push(self.decode(&dictionary, &data, 0)?);
            }
        }
        Ok(parts.join(b"\n".as_slice()))
    }

    fn reachable_objects(&mut self, root: &PdfObject) -> BTreeMap<(u32, u16), PdfObject> {
        let mut objects = BTreeMap::new();
        let mut pending = Vec::new();
        collect_references(root, &mut pending);
        while let Some((number, generation)) = pending.pop() {
            if objects.contains_key(&(number, generation)) {
                continue;
            }
            let object = self.resolve(number, 0).unwrap_or(PdfObject::Null);
            collect_references(&object, &mut pending);
            objects.insert((number, generation), object);
        }
        objects
    }
}

fn collect_references(object: &PdfObject, references: &mut Vec<(u32, u16)>) {
    match object {
        PdfObject::Reference(number, generation) => references.push((*number, *generation)),
        PdfObject::Array(items) => {
            for item in items {
                collect_references(item, references);
            }
        }
        PdfObject::Dictionary(entries) | PdfObject::Stream { dictionary: entries, .. } => {
            for (_, value) in entries {
                collect_references(value, references);
            }
        }
        _ => {}
    }
}
