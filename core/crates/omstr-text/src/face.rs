use std::borrow::Cow;

use crate::metrics::{FontMetrics, MetricsSource};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Script {
    Latin,
    Japanese,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
}

impl Style {
    pub const REGULAR: Style = Style { bold: false, italic: false };
    pub const BOLD: Style = Style { bold: true, italic: false };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BundledFace {
    LatinRegular,
    LatinBold,
    LatinItalic,
    LatinBoldItalic,
    JapaneseRegular,
    JapaneseBold,
}

impl BundledFace {
    pub const ALL: [BundledFace; 6] = [
        BundledFace::LatinRegular,
        BundledFace::LatinBold,
        BundledFace::LatinItalic,
        BundledFace::LatinBoldItalic,
        BundledFace::JapaneseRegular,
        BundledFace::JapaneseBold,
    ];

    pub fn of(script: Script, style: Style) -> BundledFace {
        match (script, style.bold, style.italic) {
            (Script::Latin, false, false) => BundledFace::LatinRegular,
            (Script::Latin, true, false) => BundledFace::LatinBold,
            (Script::Latin, false, true) => BundledFace::LatinItalic,
            (Script::Latin, true, true) => BundledFace::LatinBoldItalic,
            (Script::Japanese, false, _) => BundledFace::JapaneseRegular,
            (Script::Japanese, true, _) => BundledFace::JapaneseBold,
        }
    }

    pub fn script(self) -> Script {
        match self {
            BundledFace::JapaneseRegular | BundledFace::JapaneseBold => Script::Japanese,
            _ => Script::Latin,
        }
    }

    pub fn style(self) -> Style {
        match self {
            BundledFace::LatinRegular | BundledFace::JapaneseRegular => Style::REGULAR,
            BundledFace::LatinBold | BundledFace::JapaneseBold => Style::BOLD,
            BundledFace::LatinItalic => Style { bold: false, italic: true },
            BundledFace::LatinBoldItalic => Style { bold: true, italic: true },
        }
    }

    pub fn with_script(self, script: Script) -> BundledFace {
        BundledFace::of(script, self.style())
    }

    pub fn file_name(self) -> &'static str {
        match self {
            BundledFace::LatinRegular => "Arimo-Regular.ttf",
            BundledFace::LatinBold => "Arimo-Bold.ttf",
            BundledFace::LatinItalic => "Arimo-Italic.ttf",
            BundledFace::LatinBoldItalic => "Arimo-BoldItalic.ttf",
            BundledFace::JapaneseRegular => "BIZUDGothic-Regular.ttf",
            BundledFace::JapaneseBold => "BIZUDGothic-Bold.ttf",
        }
    }

    pub fn metrics_source(self) -> MetricsSource {
        MetricsSource::Hhea
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontError {
    Unreadable(BundledFace),
}

#[derive(Clone, Debug)]
pub struct FontData {
    bytes: Cow<'static, [u8]>,
    units_per_em: f64,
    metrics: FontMetrics,
}

impl FontData {
    pub fn new(face: BundledFace, bytes: Cow<'static, [u8]>) -> Result<FontData, FontError> {
        let parsed = ttf_parser::Face::parse(&bytes, 0).map_err(|_| FontError::Unreadable(face))?;
        let units_per_em = f64::from(parsed.units_per_em());
        let metrics = FontMetrics::read(&parsed, face.metrics_source());
        Ok(FontData { bytes, units_per_em, metrics })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn face(&self) -> ttf_parser::Face<'_> {
        ttf_parser::Face::parse(&self.bytes, 0).expect("checked when the font was loaded")
    }

    pub fn units_per_em(&self) -> f64 {
        self.units_per_em
    }

    pub fn metrics(&self) -> FontMetrics {
        self.metrics
    }

    pub fn glyph(&self, character: char) -> Option<u16> {
        self.face().glyph_index(character).map(|glyph| glyph.0)
    }

    pub fn advance(&self, glyph: u16) -> f64 {
        f64::from(self.face().glyph_hor_advance(ttf_parser::GlyphId(glyph)).unwrap_or(0)) / self.units_per_em
    }

    pub fn glyph_count(&self) -> u16 {
        self.face().number_of_glyphs()
    }
}
