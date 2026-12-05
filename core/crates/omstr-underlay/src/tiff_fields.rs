#[derive(Clone, Copy)]
pub struct TiffFields<'a> {
    bytes: &'a [u8],
    little_endian: bool,
    ifd: usize,
}

pub const X_RESOLUTION: u16 = 0x011A;
pub const RESOLUTION_UNIT: u16 = 0x0128;
pub const ORIENTATION: u16 = 0x0112;

const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;

pub struct Entry {
    pub field_type: u16,
    pub value_offset: usize,
}

impl<'a> TiffFields<'a> {
    pub fn parse(bytes: &'a [u8]) -> Option<TiffFields<'a>> {
        let little_endian = match bytes.get(0..4)? {
            [b'I', b'I', 42, 0] => true,
            [b'M', b'M', 0, 42] => false,
            _ => return None,
        };
        let reader = TiffFields { bytes, little_endian, ifd: 0 };
        let ifd = reader.u32_at(4)? as usize;
        Some(TiffFields { ifd, ..reader })
    }

    pub fn u16_at(&self, at: usize) -> Option<u16> {
        let b: [u8; 2] = self.bytes.get(at..at + 2)?.try_into().ok()?;
        Some(if self.little_endian { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })
    }

    fn u32_at(&self, at: usize) -> Option<u32> {
        let b: [u8; 4] = self.bytes.get(at..at + 4)?.try_into().ok()?;
        Some(if self.little_endian { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) })
    }

    pub fn entry(&self, tag: u16) -> Option<Entry> {
        let count = self.u16_at(self.ifd)? as usize;
        (0..count).map(|i| self.ifd + 2 + i * 12).find(|&at| self.u16_at(at) == Some(tag)).map(|at| Entry {
            field_type: self.u16_at(at + 2).unwrap_or(0),
            value_offset: at + 8,
        })
    }

    pub fn unsigned(&self, tag: u16) -> Option<u32> {
        let entry = self.entry(tag)?;
        match entry.field_type {
            SHORT => self.u16_at(entry.value_offset).map(u32::from),
            LONG => self.u32_at(entry.value_offset),
            _ => None,
        }
    }

    pub fn rational(&self, tag: u16) -> Option<f32> {
        let entry = self.entry(tag)?;
        if entry.field_type != RATIONAL {
            return None;
        }
        let at = self.u32_at(entry.value_offset)? as usize;
        let (numerator, denominator) = (self.u32_at(at)?, self.u32_at(at + 4)?);
        (denominator != 0).then(|| numerator as f32 / denominator as f32)
    }

    pub fn dots_per_inch(&self) -> Option<f64> {
        let resolution = self.rational(X_RESOLUTION)?;
        Some(match self.unsigned(RESOLUTION_UNIT) {
            Some(3) => f64::from((resolution * 2.54).round()),
            _ => f64::from(resolution),
        })
    }
}
