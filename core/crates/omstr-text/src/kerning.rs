use ttf_parser::gpos::{PairAdjustment, PositioningSubtable};
use ttf_parser::{GlyphId, Tag};

use crate::face::FontData;

const KERN: Tag = Tag::from_bytes(b"kern");

pub fn pair(font: &FontData, left: u16, right: u16) -> f64 {
    let face = font.face();
    let units = gpos_pair(&face, GlyphId(left), GlyphId(right)).or_else(|| kern_table_pair(&face, GlyphId(left), GlyphId(right)));
    f64::from(units.unwrap_or(0)) / font.units_per_em()
}

fn gpos_pair(face: &ttf_parser::Face<'_>, left: GlyphId, right: GlyphId) -> Option<i16> {
    let gpos = face.tables().gpos?;
    let mut lookups: Vec<u16> = gpos.features.into_iter().filter(|feature| feature.tag == KERN).flat_map(|feature| feature.lookup_indices).collect();
    lookups.sort_unstable();
    lookups.dedup();
    let mut total: Option<i16> = None;
    for index in lookups {
        let Some(lookup) = gpos.lookups.get(index) else { continue };
        for subtable in lookup.subtables.into_iter::<PositioningSubtable>() {
            let PositioningSubtable::Pair(adjustment) = subtable else { continue };
            if let Some(value) = adjustment_value(&adjustment, left, right) {
                total = Some(total.unwrap_or(0) + value);
                break;
            }
        }
    }
    total
}

fn adjustment_value(adjustment: &PairAdjustment<'_>, left: GlyphId, right: GlyphId) -> Option<i16> {
    match adjustment {
        PairAdjustment::Format1 { coverage, sets } => {
            let index = coverage.get(left)?;
            let (first, _) = sets.get(index)?.get(right)?;
            Some(first.x_advance)
        }
        PairAdjustment::Format2 { coverage, classes, matrix } => {
            coverage.get(left)?;
            let (first, _) = matrix.get((classes.0.get(left), classes.1.get(right)))?;
            Some(first.x_advance)
        }
    }
}

fn kern_table_pair(face: &ttf_parser::Face<'_>, left: GlyphId, right: GlyphId) -> Option<i16> {
    let kern = face.tables().kern?;
    kern.subtables.into_iter().filter(|subtable| subtable.horizontal && !subtable.variable).find_map(|subtable| subtable.glyphs_kerning(left, right))
}
