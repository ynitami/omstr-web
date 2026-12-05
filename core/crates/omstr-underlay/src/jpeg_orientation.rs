use std::borrow::Cow;

use crate::dpi::{exif_tiff, jpeg_segments};
use crate::tiff_fields::{TiffFields, ORIENTATION};

pub fn without_orientation(bytes: &[u8]) -> Cow<'_, [u8]> {
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return Cow::Borrowed(bytes);
    }
    let mut patches = Vec::new();
    for segment in jpeg_segments(bytes) {
        let Some(range) = exif_tiff(bytes, &segment) else { continue };
        let Some(fields) = TiffFields::parse(&bytes[range.clone()]) else { continue };
        let Some(entry) = fields.entry(ORIENTATION) else { continue };
        if fields.u16_at(entry.value_offset) != Some(1) {
            let one = if bytes[range.start] == b'I' { [1, 0] } else { [0, 1] };
            patches.push((range.start + entry.value_offset, one));
        }
    }
    if patches.is_empty() {
        return Cow::Borrowed(bytes);
    }
    let mut patched = bytes.to_vec();
    for (at, value) in patches {
        patched[at..at + 2].copy_from_slice(&value);
    }
    Cow::Owned(patched)
}
