use omstr_model::text::trimming_whitespaces;
use unicode_normalization::UnicodeNormalization;

pub fn is_newline(c: char) -> bool {
    matches!(c, '\u{000A}'..='\u{000D}' | '\u{0085}' | '\u{2028}' | '\u{2029}')
}

pub fn statement_lines(text: &str) -> impl Iterator<Item = (usize, Vec<String>)> + '_ {
    text.split(is_newline).enumerate().map(|(index, raw)| {
        let line = trimming_whitespaces(raw.split('#').next().unwrap_or(""));
        (index + 1, line.split(' ').filter(|word| !word.is_empty()).map(str::to_string).collect())
    })
}

pub fn non_empty_parts(word: &str, separator: char) -> Vec<&str> {
    word.split(separator).filter(|part| !part.is_empty()).collect()
}

pub fn canonical(text: &str) -> String {
    text.nfc().collect()
}

pub fn same(a: &str, b: &str) -> bool {
    canonical(a) == canonical(b)
}

pub fn canonical_order(a: &str, b: &str) -> std::cmp::Ordering {
    canonical(a).cmp(&canonical(b))
}

pub fn swift_double(word: &str) -> Option<f64> {
    hexadecimal(word).or_else(|| decimal(word))
}

fn decimal(word: &str) -> Option<f64> {
    if word.chars().any(|c| c.is_whitespace()) {
        return None;
    }
    word.parse::<f64>().ok()
}

fn hexadecimal(word: &str) -> Option<f64> {
    let (sign, rest) = match word.as_bytes().first() {
        Some(b'-') => (-1.0, &word[1..]),
        Some(b'+') => (1.0, &word[1..]),
        _ => (1.0, word),
    };
    let digits = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X"))?;
    let (mantissa, exponent) = match digits.find(['p', 'P']) {
        Some(at) => (&digits[..at], Some(&digits[at + 1..])),
        None => (digits, None),
    };
    let (whole, fraction) = match mantissa.find('.') {
        Some(at) => (&mantissa[..at], &mantissa[at + 1..]),
        None => (mantissa, ""),
    };
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let mut value = 0.0f64;
    for c in whole.chars() {
        value = value * 16.0 + f64::from(c.to_digit(16)?);
    }
    let mut scale = 1.0 / 16.0;
    for c in fraction.chars() {
        value += f64::from(c.to_digit(16)?) * scale;
        scale /= 16.0;
    }
    let power = match exponent {
        Some(text) => {
            let unsigned = text.strip_prefix('+').unwrap_or(text);
            if unsigned.is_empty() || unsigned.starts_with('+') {
                return None;
            }
            unsigned.parse::<i32>().ok()?
        }
        None => 0,
    };
    Some(sign * value * 2f64.powi(power))
}

pub fn swift_int(value: f64) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    let truncated = value.trunc();
    if truncated < i64::MIN as f64 || truncated >= i64::MAX as f64 {
        return None;
    }
    Some(truncated as i64)
}

pub fn swift_double_description(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let text = format!("{value:?}");
    match text.find('e') {
        Some(at) if !text[at + 1..].starts_with('-') => format!("{}e+{}", &text[..at], &text[at + 1..]),
        _ => text,
    }
}
