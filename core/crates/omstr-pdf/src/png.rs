use miniz_oxide::inflate::decompress_to_vec_zlib;

use crate::writer::RgbImage;

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PngError {
    NotPng,
    Truncated,
    Unsupported,
    Corrupt,
}

fn read_u32(bytes: &[u8], at: usize) -> Result<u32, PngError> {
    let slice = bytes.get(at..at + 4).ok_or(PngError::Truncated)?;
    Ok(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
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

pub fn decode_png(bytes: &[u8]) -> Result<RgbImage, PngError> {
    if !bytes.starts_with(SIGNATURE) {
        return Err(PngError::NotPng);
    }
    let mut at = SIGNATURE.len();
    let mut header: Option<(u32, u32, u8, u8, u8)> = None;
    let mut palette: Vec<u8> = Vec::new();
    let mut transparency: Vec<u8> = Vec::new();
    let mut data: Vec<u8> = Vec::new();
    while at + 8 <= bytes.len() {
        let length = read_u32(bytes, at)? as usize;
        let kind = bytes.get(at + 4..at + 8).ok_or(PngError::Truncated)?;
        let body = bytes.get(at + 8..at + 8 + length).ok_or(PngError::Truncated)?;
        match kind {
            b"IHDR" => {
                header = Some((read_u32(body, 0)?, read_u32(body, 4)?, *body.get(8).ok_or(PngError::Truncated)?, *body.get(9).ok_or(PngError::Truncated)?, *body.get(12).ok_or(PngError::Truncated)?));
            }
            b"PLTE" => palette = body.to_vec(),
            b"tRNS" => transparency = body.to_vec(),
            b"IDAT" => data.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        at += 12 + length;
    }
    let (width, height, depth, color, interlace) = header.ok_or(PngError::Corrupt)?;
    if depth != 8 || interlace != 0 {
        return Err(PngError::Unsupported);
    }
    let channels = match color {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => return Err(PngError::Unsupported),
    };
    let raw = decompress_to_vec_zlib(&data).map_err(|_| PngError::Corrupt)?;
    let stride = width as usize * channels;
    let rows = height as usize;
    if raw.len() < rows * (stride + 1) {
        return Err(PngError::Truncated);
    }
    let mut pixels = vec![0_u8; rows * stride];
    for row in 0..rows {
        let filter = raw[row * (stride + 1)];
        let line = &raw[row * (stride + 1) + 1..(row + 1) * (stride + 1)];
        for column in 0..stride {
            let left = if column >= channels { pixels[row * stride + column - channels] } else { 0 };
            let up = if row > 0 { pixels[(row - 1) * stride + column] } else { 0 };
            let up_left = if row > 0 && column >= channels { pixels[(row - 1) * stride + column - channels] } else { 0 };
            let value = line[column];
            pixels[row * stride + column] = match filter {
                0 => value,
                1 => value.wrapping_add(left),
                2 => value.wrapping_add(up),
                3 => value.wrapping_add(((u16::from(left) + u16::from(up)) / 2) as u8),
                4 => value.wrapping_add(paeth(left, up, up_left)),
                _ => return Err(PngError::Corrupt),
            };
        }
    }
    let count = width as usize * rows;
    let mut rgb = Vec::with_capacity(count * 3);
    let mut alpha = Vec::with_capacity(count);
    for index in 0..count {
        let pixel = &pixels[index * channels..(index + 1) * channels];
        let (r, g, b, a) = match color {
            0 => (pixel[0], pixel[0], pixel[0], 255),
            2 => (pixel[0], pixel[1], pixel[2], 255),
            3 => {
                let entry = usize::from(pixel[0]);
                let color = palette.get(entry * 3..entry * 3 + 3).ok_or(PngError::Corrupt)?;
                (color[0], color[1], color[2], transparency.get(entry).copied().unwrap_or(255))
            }
            4 => (pixel[0], pixel[0], pixel[0], pixel[1]),
            _ => (pixel[0], pixel[1], pixel[2], pixel[3]),
        };
        rgb.extend_from_slice(&[r, g, b]);
        alpha.push(a);
    }
    let opaque = alpha.iter().all(|value| *value == 255);
    Ok(RgbImage { width, height, rgb, alpha: (!opaque).then_some(alpha) })
}
