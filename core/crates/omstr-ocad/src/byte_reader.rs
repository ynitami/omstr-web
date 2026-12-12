use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OcadReadError {
    NotOcadFile,
    UnsupportedVersion(i64),
    OutOfBounds { offset: i64, length: i64, file_size: i64 },
    BlockChainCycle { offset: i64 },
    ImplausibleCount { what: &'static str, count: i64, offset: i64 },
}

impl fmt::Display for OcadReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OcadReadError::NotOcadFile => write!(f, "not an OCAD file (mark 0x0CAD missing)"),
            OcadReadError::UnsupportedVersion(v) => write!(f, "unsupported OCAD version {v}"),
            OcadReadError::OutOfBounds { offset, length, file_size } => {
                write!(f, "read of {length} bytes at {offset} exceeds file size {file_size}")
            }
            OcadReadError::BlockChainCycle { offset } => write!(f, "block chain loops back to offset {offset}"),
            OcadReadError::ImplausibleCount { what, count, offset } => {
                write!(f, "implausible {what} count {count} at {offset}")
            }
        }
    }
}

impl std::error::Error for OcadReadError {}

pub(crate) type ReadResult<T> = Result<T, OcadReadError>;

pub(crate) struct ByteReader<'a> {
    bytes: &'a [u8],
    position: i64,
}

impl<'a> ByteReader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        ByteReader { bytes, position: 0 }
    }

    pub(crate) fn count(&self) -> i64 {
        self.bytes.len() as i64
    }

    pub(crate) fn position(&self) -> i64 {
        self.position
    }

    pub(crate) fn seek(&mut self, offset: i64) -> ReadResult<()> {
        if offset < 0 || offset > self.count() {
            return Err(OcadReadError::OutOfBounds { offset, length: 0, file_size: self.count() });
        }
        self.position = offset;
        Ok(())
    }

    pub(crate) fn skip(&mut self, n: i64) -> ReadResult<()> {
        self.ensure(n)?;
        self.position += n;
        Ok(())
    }

    fn ensure(&self, n: i64) -> ReadResult<()> {
        if n < 0 || self.position > self.count() || n > self.count() - self.position {
            return Err(OcadReadError::OutOfBounds { offset: self.position, length: n, file_size: self.count() });
        }
        Ok(())
    }

    pub(crate) fn raw(&mut self, n: i64) -> ReadResult<&'a [u8]> {
        self.ensure(n)?;
        let start = self.position as usize;
        self.position += n;
        Ok(&self.bytes[start..self.position as usize])
    }

    fn array<const N: usize>(&mut self) -> ReadResult<[u8; N]> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.raw(N as i64)?);
        Ok(out)
    }

    pub(crate) fn u8(&mut self) -> ReadResult<u8> {
        Ok(self.array::<1>()?[0])
    }

    pub(crate) fn u16(&mut self) -> ReadResult<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    pub(crate) fn i16(&mut self) -> ReadResult<i16> {
        Ok(i16::from_le_bytes(self.array()?))
    }

    pub(crate) fn u32(&mut self) -> ReadResult<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub(crate) fn i32(&mut self) -> ReadResult<i32> {
        Ok(i32::from_le_bytes(self.array()?))
    }

    pub(crate) fn short_string(&mut self, capacity: i64) -> ReadResult<String> {
        let length = self.u8()? as i64;
        let body = self.raw(capacity)?;
        Ok(decode_single_byte(&body[..length.min(capacity) as usize]))
    }

    pub(crate) fn utf16_fixed_string(&mut self, units: i64) -> ReadResult<String> {
        let body = self.raw(units.saturating_mul(2))?;
        Ok(decode_utf16(body))
    }
}

pub fn decode_utf16(body: &[u8]) -> String {
    let units: Vec<u16> = body
        .as_chunks::<2>().0.iter()
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|&unit| unit != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

const BYTE_ORDER_MARK: char = '\u{FEFF}';

pub fn decode_single_byte(body: &[u8]) -> String {
    if let Ok(utf8) = std::str::from_utf8(body) {
        return utf8.strip_prefix(BYTE_ORDER_MARK).unwrap_or(utf8).to_string();
    }
    decode_windows_1252(body).unwrap_or_else(|| String::from_utf8_lossy(body).into_owned())
}

const WINDOWS_1252_HIGH_CONTROLS: [Option<char>; 32] = [
    Some('\u{20AC}'),
    None,
    Some('\u{201A}'),
    Some('\u{0192}'),
    Some('\u{201E}'),
    Some('\u{2026}'),
    Some('\u{2020}'),
    Some('\u{2021}'),
    Some('\u{02C6}'),
    Some('\u{2030}'),
    Some('\u{0160}'),
    Some('\u{2039}'),
    Some('\u{0152}'),
    None,
    Some('\u{017D}'),
    None,
    None,
    Some('\u{2018}'),
    Some('\u{2019}'),
    Some('\u{201C}'),
    Some('\u{201D}'),
    Some('\u{2022}'),
    Some('\u{2013}'),
    Some('\u{2014}'),
    Some('\u{02DC}'),
    Some('\u{2122}'),
    Some('\u{0161}'),
    Some('\u{203A}'),
    Some('\u{0153}'),
    None,
    Some('\u{017E}'),
    Some('\u{0178}'),
];

fn decode_windows_1252(body: &[u8]) -> Option<String> {
    body.iter()
        .map(|&b| match b {
            0x80..=0x9F => WINDOWS_1252_HIGH_CONTROLS[(b - 0x80) as usize],
            _ => Some(char::from(b)),
        })
        .collect()
}
