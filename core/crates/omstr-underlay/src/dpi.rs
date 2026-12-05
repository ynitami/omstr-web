use crate::tiff_fields::TiffFields;

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const METRES_PER_INCH: f64 = 0.0254;
const PNG_UNIT_METRE: u8 = 1;

pub fn pixels_per_millimetre(bytes: &[u8]) -> Option<f64> {
    let dpi = if bytes.starts_with(PNG_SIGNATURE) {
        png_dots_per_inch(bytes)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        jpeg_dots_per_inch(bytes)
    } else {
        TiffFields::parse(bytes).and_then(|fields| fields.dots_per_inch())
    }?;
    (dpi > 0.0).then(|| dpi / 25.4)
}

fn png_dots_per_inch(bytes: &[u8]) -> Option<f64> {
    let mut exif = None;
    let mut physical = None;
    let mut at = PNG_SIGNATURE.len();
    while let Some(header) = bytes.get(at..at + 8) {
        let length = u32::from_be_bytes(header[0..4].try_into().ok()?) as usize;
        let Some(data) = bytes.get(at + 8..at + 8 + length) else { break };
        match &header[4..8] {
            b"eXIf" => exif = TiffFields::parse(data).and_then(|fields| fields.dots_per_inch()),
            b"pHYs" if length == 9 && data[8] == PNG_UNIT_METRE => {
                let per_metre = u32::from_be_bytes(data[0..4].try_into().ok()?);
                physical = Some((f64::from(per_metre) * METRES_PER_INCH).round());
            }
            b"IEND" => break,
            _ => {}
        }
        at += 12 + length;
    }
    exif.or(physical)
}

pub(crate) struct JpegSegment {
    pub marker: u8,
    pub data: std::ops::Range<usize>,
}

pub(crate) fn jpeg_segments(bytes: &[u8]) -> impl Iterator<Item = JpegSegment> + '_ {
    let mut at = 2;
    std::iter::from_fn(move || {
        if bytes.get(at) != Some(&0xFF) {
            return None;
        }
        let marker = *bytes.get(at + 1)?;
        if marker == 0xDA || marker == 0xD9 {
            return None;
        }
        let length = u16::from_be_bytes(bytes.get(at + 2..at + 4)?.try_into().ok()?) as usize;
        let segment = JpegSegment { marker, data: at + 4..at + 2 + length };
        bytes.get(segment.data.clone())?;
        at += 2 + length;
        Some(segment)
    })
}

pub(crate) fn exif_tiff(bytes: &[u8], segment: &JpegSegment) -> Option<std::ops::Range<usize>> {
    (segment.marker == 0xE1 && bytes[segment.data.clone()].starts_with(b"Exif\0\0")).then(|| segment.data.start + 6..segment.data.end)
}

fn jpeg_dots_per_inch(bytes: &[u8]) -> Option<f64> {
    let mut jfif = None;
    let mut exif = None;
    for segment in jpeg_segments(bytes) {
        let data = &bytes[segment.data.clone()];
        if segment.marker == 0xE0 && data.starts_with(b"JFIF\0") && data.len() >= 12 {
            let density = f32::from(u16::from_be_bytes([data[8], data[9]]));
            jfif = match data[7] {
                1 => Some(f64::from(density)),
                2 => Some(f64::from(density * 2.54)),
                _ => None,
            };
        } else if let Some(range) = exif_tiff(bytes, &segment) {
            exif = exif.or_else(|| TiffFields::parse(&bytes[range]).and_then(|fields| fields.dots_per_inch()));
        }
    }
    exif.or(jfif)
}
