use std::collections::BTreeSet;

use omstr_model::event::{Course, Event, UnderlayID};
use omstr_model::split_ranges::SplitRangeDrawing;
use omstr_path::{region, Fill, Path, Rect};

#[derive(Clone, Debug, PartialEq)]
pub struct MaskPainting {
    pub white: Path,
    pub opacity: f64,
    pub north_lines: BTreeSet<UnderlayID>,
    pub reduced_maps: BTreeSet<UnderlayID>,
}

impl MaskPainting {
    pub fn make(event: &Event, course: &Course, frame: Rect, drawing: Option<&SplitRangeDrawing>) -> Option<MaskPainting> {
        let geometry = event.mask_geometry(course, frame, drawing)?;
        (geometry.opacity > 0.0).then(|| MaskPainting {
            white: geometry.white,
            opacity: geometry.opacity,
            north_lines: BTreeSet::new(),
            reduced_maps: BTreeSet::new(),
        })
    }

    pub fn hides(&self) -> bool {
        self.opacity > 0.0 && !self.white.is_empty()
    }

    pub fn shown_area(&self, visible: Rect) -> Path {
        region::rectangle(visible.inset_by(-1.0, -1.0)).subtracting(&self.white, Fill::WINDING)
    }

    pub fn underlay_opacity_in_white(&self) -> Option<f64> {
        (self.hides() && self.opacity < 1.0).then_some(1.0 - self.opacity)
    }
}
