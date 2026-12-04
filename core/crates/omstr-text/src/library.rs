use std::borrow::Cow;
use std::sync::OnceLock;

use crate::face::{BundledFace, FontData, FontError, Script};

const LATIN_REGULAR: &[u8] = include_bytes!("../../../../fonts/Arimo-Regular.ttf");
const LATIN_BOLD: &[u8] = include_bytes!("../../../../fonts/Arimo-Bold.ttf");
const LATIN_ITALIC: &[u8] = include_bytes!("../../../../fonts/Arimo-Italic.ttf");
const LATIN_BOLD_ITALIC: &[u8] = include_bytes!("../../../../fonts/Arimo-BoldItalic.ttf");

#[derive(Clone, Debug)]
pub struct FontLibrary {
    latin: [FontData; 4],
    japanese: Option<[FontData; 2]>,
}

fn embedded(face: BundledFace, bytes: &'static [u8]) -> FontData {
    FontData::new(face, Cow::Borrowed(bytes)).expect("the embedded Latin fonts are readable")
}

impl FontLibrary {
    pub fn latin_only() -> FontLibrary {
        FontLibrary {
            latin: [
                embedded(BundledFace::LatinRegular, LATIN_REGULAR),
                embedded(BundledFace::LatinBold, LATIN_BOLD),
                embedded(BundledFace::LatinItalic, LATIN_ITALIC),
                embedded(BundledFace::LatinBoldItalic, LATIN_BOLD_ITALIC),
            ],
            japanese: None,
        }
    }

    pub fn shared_latin() -> &'static FontLibrary {
        static LIBRARY: OnceLock<FontLibrary> = OnceLock::new();
        LIBRARY.get_or_init(FontLibrary::latin_only)
    }

    pub fn with_japanese(regular: Vec<u8>, bold: Vec<u8>) -> Result<FontLibrary, FontError> {
        let mut library = FontLibrary::latin_only();
        library.japanese = Some([
            FontData::new(BundledFace::JapaneseRegular, Cow::Owned(regular))?,
            FontData::new(BundledFace::JapaneseBold, Cow::Owned(bold))?,
        ]);
        Ok(library)
    }

    pub fn has_japanese(&self) -> bool {
        self.japanese.is_some()
    }

    pub fn font(&self, face: BundledFace) -> Option<&FontData> {
        match face {
            BundledFace::LatinRegular => Some(&self.latin[0]),
            BundledFace::LatinBold => Some(&self.latin[1]),
            BundledFace::LatinItalic => Some(&self.latin[2]),
            BundledFace::LatinBoldItalic => Some(&self.latin[3]),
            BundledFace::JapaneseRegular => self.japanese.as_ref().map(|faces| &faces[0]),
            BundledFace::JapaneseBold => self.japanese.as_ref().map(|faces| &faces[1]),
        }
    }

    pub fn glyph_for(&self, character: char, face: BundledFace) -> Option<(BundledFace, u16)> {
        [Script::Latin, Script::Japanese]
            .into_iter()
            .map(|script| face.with_script(script))
            .find_map(|candidate| self.font(candidate)?.glyph(character).map(|glyph| (candidate, glyph)))
    }
}
