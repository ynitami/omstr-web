use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const JAPANESE: &str = "Meiryo";
pub const FALLBACK: &str = "Arial";

const FIXED_MAC_TO_WINDOWS: [(&str, &str); 22] = [
    ("ArialMT", "Arial"),
    ("Arial-BoldMT", "Arial"),
    ("Helvetica", "Arial"),
    ("Helvetica-Bold", "Arial"),
    ("Helvetica Neue", "Arial"),
    ("HelveticaNeue", "Arial"),
    ("HelveticaNeue-Bold", "Arial"),
    ("Hiragino Sans", JAPANESE),
    ("Hiragino Kaku Gothic ProN", JAPANESE),
    ("Hiragino Kaku Gothic Pro", JAPANESE),
    ("Hiragino Kaku Gothic StdN", JAPANESE),
    ("Hiragino Maru Gothic ProN", JAPANESE),
    ("Hiragino Mincho ProN", "MS Mincho"),
    ("Hiragino Mincho Pro", "MS Mincho"),
    ("HiraKakuProN-W3", JAPANESE),
    ("HiraKakuProN-W6", JAPANESE),
    ("HiraKakuPro-W3", JAPANESE),
    ("HiraKakuPro-W6", JAPANESE),
    ("HiraKakuStdN-W8", JAPANESE),
    ("HiraMaruProN-W4", JAPANESE),
    ("HiraMinProN-W3", "MS Mincho"),
    ("HiraMinProN-W6", "MS Mincho"),
];

const HIRAGINO_SANS_WEIGHTS: [&str; 10] = [
    "HiraginoSans-W0",
    "HiraginoSans-W1",
    "HiraginoSans-W2",
    "HiraginoSans-W3",
    "HiraginoSans-W4",
    "HiraginoSans-W5",
    "HiraginoSans-W6",
    "HiraginoSans-W7",
    "HiraginoSans-W8",
    "HiraginoSans-W9",
];

pub const JAPANESE_WINDOWS_FONTS: [&str; 14] = [
    "MS Gothic",
    "MS PGothic",
    "MS UI Gothic",
    "MS Mincho",
    "MS PMincho",
    "Meiryo",
    "Meiryo UI",
    "Yu Gothic",
    "Yu Gothic UI",
    "Yu Mincho",
    "BIZ UDGothic",
    "BIZ UDPGothic",
    "BIZ UDMincho",
    "BIZ UDPMincho",
];

pub const CJK_RANGES: [(u32, u32); 5] = [(0x3000, 0x30FF), (0x3400, 0x4DBF), (0x4E00, 0x9FFF), (0xF900, 0xFAFF), (0xFF00, 0xFFEF)];

pub fn mac_to_windows() -> &'static BTreeMap<&'static str, &'static str> {
    static TABLE: OnceLock<BTreeMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| FIXED_MAC_TO_WINDOWS.into_iter().chain(HIRAGINO_SANS_WEIGHTS.map(|name| (name, JAPANESE))).collect())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    pub notice: Option<String>,
}

pub fn windows_name(requested: &str, text: &str) -> Choice {
    let mapped = mac_to_windows().get(requested).copied();
    if contains_cjk(text) {
        if is_japanese_windows_font(requested) {
            return Choice { name: requested.to_owned(), notice: None };
        }
        let name = mapped.filter(|name| is_japanese_windows_font(name)).unwrap_or(JAPANESE);
        return Choice {
            name: name.to_owned(),
            notice: Some(format!("日本語の文字「{text}」のフォント {requested} を、Windows の {name} にしました")),
        };
    }
    if let Some(mapped) = mapped {
        return Choice { name: mapped.to_owned(), notice: None };
    }
    if requested.is_ascii() {
        return Choice { name: requested.to_owned(), notice: None };
    }
    Choice {
        name: FALLBACK.to_owned(),
        notice: Some(format!("フォント名 {requested} は OCAD の欄に書けないので、{FALLBACK} にしました")),
    }
}

pub fn is_japanese_windows_font(name: &str) -> bool {
    JAPANESE_WINDOWS_FONTS.contains(&name)
}

pub fn contains_cjk(text: &str) -> bool {
    text.chars().any(|character| CJK_RANGES.iter().any(|&(first, last)| (first..=last).contains(&u32::from(character))))
}
