use std::collections::BTreeMap;

use crate::face::{BundledFace, Script, Style};
use crate::mac_families::MAC_FONT_FAMILIES;

pub const FALLBACK_FAMILIES: [&str; 3] = ["Arial", "Helvetica Neue", "Helvetica"];
pub const LAST_RESORT_FAMILY: &str = "Helvetica";

pub const JAPANESE_FAMILIES: &[&str] = &[
    "AoyagiSosekiFont2OTF",
    "Apple SD Gothic Neo",
    "AppleGothic",
    "AppleMyungjo",
    "BIZ UDGothic",
    "BIZ UDMincho",
    "Dejima",
    "ERIJI",
    "FOT-Cezanne Pro",
    "GB18030 Bitmap",
    "GL-Tsukiji-2go",
    "Genkaimincho",
    "Heiti SC",
    "Heiti TC",
    "Hiragino Maru Gothic ProN",
    "Hiragino Mincho ProN",
    "Hiragino Sans",
    "Hiragino Sans GB",
    "Honoka Mincho",
    "IPAexGothic",
    "IPAexMincho",
    "KizunaDrops",
    "Klee",
    "KouzanBrushFontGyousyoOTF",
    "KouzanBrushFontOTF",
    "KouzanBrushFontSousyoOTF",
    "Kozuka Gothic Pro",
    "M+ 1p",
    "Nagomi Gokuboso Gothic",
    "Nagurigaki Crayon",
    "Osaka",
    "PingFang HK",
    "PingFang MO",
    "PingFang SC",
    "PingFang TC",
    "PixelMplus10",
    "PixelMplus12",
    "Ricty Diminished",
    "Ricty Diminished Discord",
    "STSong",
    "Songti SC",
    "Songti TC",
    "Toppan Bunkyu Gothic",
    "Toppan Bunkyu Midashi Gothic",
    "Toppan Bunkyu Midashi Mincho",
    "Toppan Bunkyu Mincho",
    "Tsukushi A Round Gothic",
    "Tsukushi B Round Gothic",
    "YuGothic",
    "YuKyokasho",
    "YuKyokasho Yoko",
    "YuMincho",
    "YuMincho +36p Kana",
    "acgyosyo",
    "ackaisyo",
    "guzuri_font_1nensei",
    "hkgokukaikk",
    "hkkaikk",
];

pub fn is_installed(family: &str) -> bool {
    installed_family(family).is_some()
}

fn installed_family(family: &str) -> Option<&'static str> {
    MAC_FONT_FAMILIES.iter().copied().find(|known| known.to_lowercase() == family.to_lowercase())
}

pub fn bundled_script(family: &str) -> Script {
    let japanese = JAPANESE_FAMILIES.iter().any(|known| known.to_lowercase() == family.to_lowercase());
    if japanese {
        Script::Japanese
    } else {
        Script::Latin
    }
}

pub fn postscript_face(name: &str) -> Option<BundledFace> {
    match name {
        "ArialMT" => Some(BundledFace::LatinRegular),
        "Arial-BoldMT" => Some(BundledFace::LatinBold),
        "Arial-ItalicMT" => Some(BundledFace::LatinItalic),
        "Arial-BoldItalicMT" => Some(BundledFace::LatinBoldItalic),
        "HiraginoSans-W3" => Some(BundledFace::JapaneseRegular),
        "HiraginoSans-W6" => Some(BundledFace::JapaneseBold),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FontRequest<'a> {
    pub family: &'a str,
    pub size: f64,
    pub style: Style,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFont {
    pub family: String,
    pub face: BundledFace,
    pub size: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontResolver {
    substitutions: BTreeMap<String, String>,
}

impl FontResolver {
    pub fn new() -> FontResolver {
        FontResolver::default()
    }

    pub fn resolve(&mut self, request: &FontRequest) -> ResolvedFont {
        let family = std::iter::once(request.family)
            .chain(FALLBACK_FAMILIES)
            .find(|candidate| is_installed(candidate))
            .unwrap_or(LAST_RESORT_FAMILY);
        if family != request.family {
            self.substitutions.insert(request.family.to_owned(), family.to_owned());
        }
        let face = BundledFace::of(bundled_script(family), request.style);
        ResolvedFont { family: family.to_owned(), face, size: request.size }
    }

    pub fn substitutions(&self) -> &BTreeMap<String, String> {
        &self.substitutions
    }
}
