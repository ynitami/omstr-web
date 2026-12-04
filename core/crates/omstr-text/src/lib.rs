mod face;
mod kerning;
mod layout;
mod library;
mod mac_families;
mod metrics;
mod outline;
mod resolve;

pub use face::{BundledFace, FontData, FontError, Script, Style};
pub use layout::{FontMeasures, LineLayout, Measures, PlacedGlyph, TableMeasures};
pub use library::FontLibrary;
pub use mac_families::MAC_FONT_FAMILIES;
pub use metrics::{FontMetrics, MetricsSource};
pub use outline::glyph_outline;
pub use resolve::{
    bundled_script, is_installed, JAPANESE_FAMILIES, postscript_face, FontRequest, FontResolver, ResolvedFont, FALLBACK_FAMILIES, LAST_RESORT_FAMILY,
};

pub fn millimetres(tenths_of_point: i32) -> f64 {
    f64::from(tenths_of_point) / 10.0 * 25.4 / 72.0
}
