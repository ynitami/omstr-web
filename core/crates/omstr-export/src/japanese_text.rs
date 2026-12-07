use omstr_edit::swift_text::is_newline;
use omstr_text::{BundledFace, FontLibrary};

pub fn needs_japanese_text(text: &str) -> bool {
    let latin = FontLibrary::shared_latin();
    text.chars().filter(|character| !character.is_control() && !is_newline(*character)).any(|character| latin.glyph_for(character, BundledFace::LatinRegular).is_none())
}
