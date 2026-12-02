pub(crate) fn split_field_code(part: &str) -> Option<(&str, &str)> {
    let mut chars = part.char_indices();
    chars.next()?;
    let end = chars.find(|&(_, c)| !extends_grapheme(c)).map_or(part.len(), |(i, _)| i);
    Some(part.split_at(end))
}

fn extends_grapheme(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036F}'
        | '\u{1AB0}'..='\u{1AFF}'
        | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{FE20}'..='\u{FE2F}'
        | '\u{FE00}'..='\u{FE0F}'
        | '\u{200D}')
}

pub(crate) fn field_code_matches(code: &str, query: char) -> bool {
    let mut chars = code.chars();
    let (Some(first), None) = (chars.next(), chars.next()) else {
        return false;
    };
    canonical_singleton(first) == query
}

fn canonical_singleton(c: char) -> char {
    match c {
        '\u{212A}' => 'K',
        '\u{037E}' => ';',
        '\u{1FEF}' => '`',
        other => other,
    }
}

fn is_swift_whitespace(c: char) -> bool {
    matches!(c,
        '\t' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}')
}

pub(crate) fn trim_whitespaces(s: &str) -> &str {
    s.trim_matches(is_swift_whitespace)
}

pub(crate) fn parse_int(s: &str) -> Option<i64> {
    s.parse().ok()
}

pub(crate) fn parse_double(s: &str) -> Option<f64> {
    let (negative, rest) = match s.as_bytes().first()? {
        b'+' => (false, &s[1..]),
        b'-' => (true, &s[1..]),
        _ => (false, s),
    };
    let magnitude = parse_unsigned_double(rest)?;
    Some(if negative { -magnitude } else { magnitude })
}

fn parse_unsigned_double(s: &str) -> Option<f64> {
    let lower = s.to_ascii_lowercase();
    if lower == "inf" || lower == "infinity" {
        return Some(f64::INFINITY);
    }
    if is_nan_spelling(&lower) {
        return Some(f64::NAN);
    }
    if let Some(hex) = s.strip_prefix("0x") {
        return parse_hex_double(hex);
    }
    let decimal = s.bytes().next().is_some_and(|b| b.is_ascii_digit() || b == b'.')
        && s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'));
    if decimal {
        s.parse().ok()
    } else {
        None
    }
}

fn is_nan_spelling(lower: &str) -> bool {
    let Some(rest) = lower.strip_prefix("nan").or_else(|| lower.strip_prefix("snan")) else {
        return false;
    };
    if rest.is_empty() {
        return true;
    }
    let Some(payload) = rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')) else {
        return false;
    };
    match payload.strip_prefix("0x") {
        Some(hex) => !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()),
        None => payload.bytes().all(|b| b.is_ascii_digit()),
    }
}

const BINARY_EXPONENT_LIMIT: i64 = 100_000;

fn parse_hex_double(s: &str) -> Option<f64> {
    let (digits, exponent) = match s.find(['p', 'P']) {
        Some(at) => (&s[..at], Some(&s[at + 1..])),
        None => (s, None),
    };
    let (whole, fraction) = match digits.split_once('.') {
        Some((w, f)) => (w, f),
        None => (digits, ""),
    };
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let mut mantissa: u64 = 0;
    let mut scale: i64 = 0;
    let mut sticky = false;
    for (b, fractional) in whole.bytes().map(|b| (b, false)).chain(fraction.bytes().map(|b| (b, true))) {
        let digit = (b as char).to_digit(16)? as u64;
        if mantissa >> 60 == 0 {
            mantissa = mantissa << 4 | digit;
            if fractional {
                scale -= 4;
            }
        } else {
            sticky |= digit != 0;
            if !fractional {
                scale += 4;
            }
        }
    }
    if let Some(exponent) = exponent {
        let (negative, digits) = match exponent.as_bytes().first()? {
            b'+' => (false, &exponent[1..]),
            b'-' => (true, &exponent[1..]),
            _ => (false, exponent),
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let value = digits.bytes().fold(0i64, |acc, b| (acc * 10 + (b - b'0') as i64).min(BINARY_EXPONENT_LIMIT));
        scale += if negative { -value } else { value };
    }
    Some(scaled_binary(mantissa, scale, sticky))
}

fn scaled_binary(mantissa: u64, scale: i64, sticky: bool) -> f64 {
    if mantissa == 0 {
        return 0.0;
    }
    let bits = 64 - mantissa.leading_zeros() as i64;
    let mut exponent = scale + bits - 1;
    if exponent > 1023 {
        return f64::INFINITY;
    }
    let precision = if exponent >= -1022 { 53 } else { exponent + 1075 };
    if precision < 0 {
        return 0.0;
    }
    if precision == 0 {
        let exactly_half = mantissa.is_power_of_two() && !sticky;
        return if exactly_half { 0.0 } else { f64::from_bits(1) };
    }
    let shift = bits - precision;
    let mut kept = if shift > 0 {
        let dropped = mantissa & ((1u64 << shift) - 1);
        let half = 1u64 << (shift - 1);
        let kept = mantissa >> shift;
        let round_up = dropped > half || (dropped == half && (sticky || kept & 1 == 1));
        kept + round_up as u64
    } else {
        mantissa << -shift
    };
    if exponent >= -1022 {
        if kept == 1u64 << 53 {
            kept >>= 1;
            exponent += 1;
            if exponent > 1023 {
                return f64::INFINITY;
            }
        }
        f64::from_bits(((exponent + 1023) as u64) << 52 | (kept & ((1u64 << 52) - 1)))
    } else {
        f64::from_bits(kept)
    }
}
