use std::collections::BTreeSet;
use std::ops::Range;

use omstr_model::course_layout::{CourseLayout, LayoutItem};
use omstr_model::symbology::PurpleLayer;
use omstr_model::custom_objects::LayerTier;
use omstr_model::event::UnderlayID;
use omstr_model::north_lines::PurpleSide;
pub use omstr_underlay::PurpleMode;

use crate::loaded_underlay::LoadedUnderlay;
use crate::mark::Blend;
use crate::mask_painting::MaskPainting;

pub fn purple_mode(underlays: &[LoadedUnderlay]) -> PurpleMode {
    underlays
        .iter()
        .find(|underlay| underlay.supports_purple_insertion() && underlay.purple_blend == omstr_model::event::PurpleBlend::Insert)
        .map_or(PurpleMode::MultiplyOnTop, |underlay| PurpleMode::Insert { split: underlay.lower_purple_position.unwrap_or(0) })
}

pub fn below_purple_positions(split: i64, count: i64) -> Range<i64> {
    split.min(count)..count
}

pub fn above_purple_positions(split: i64, count: i64) -> Range<i64> {
    0..split.min(count)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseItems {
    Lower,
    Upper,
    LowerThenUpper,
}

impl CourseItems {
    pub fn items<'l>(self, layout: &'l CourseLayout) -> Vec<&'l LayoutItem> {
        match self {
            CourseItems::Lower => layout.items_in(PurpleLayer::Lower),
            CourseItems::Upper => layout.items_in(PurpleLayer::Upper),
            CourseItems::LowerThenUpper => {
                let mut items = layout.items_in(PurpleLayer::Lower);
                items.extend(layout.items_in(PurpleLayer::Upper));
                items
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnderlaySceneKind {
    Whole,
    WithoutHiddenSymbols,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnderlayWhite {
    Unmasked,
    OutsideWhite { opacity_in_white: Option<f64> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InWhiteScene {
    ReducedMap,
    NorthLines,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ComposeStep {
    Custom(LayerTier),
    Underlay { underlay: UnderlayID, positions: Option<Range<i64>>, scene: UnderlaySceneKind, white: UnderlayWhite },
    UnderlayInWhite { underlay: UnderlayID, positions: Option<Range<i64>>, scene: InWhiteScene },
    NorthLines(PurpleSide),
    Course { items: CourseItems, blend: Blend },
    Frame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepGroup {
    Map,
    Course,
    Frame,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComposeGroup {
    pub kind: StepGroup,
    pub steps: Vec<ComposeStep>,
}

#[derive(Clone, Debug, Default)]
pub struct CourseMapComposer<'a> {
    pub underlays: &'a [LoadedUnderlay],
    pub has_layout: bool,
    pub mask: Option<&'a MaskPainting>,
    pub drawn_north_lines: Option<PurpleSide>,
    pub has_custom: bool,
    pub hidden_outside: BTreeSet<UnderlayID>,
}

impl CourseMapComposer<'_> {
    pub fn purple_mode(&self) -> PurpleMode {
        purple_mode(self.underlays)
    }

    fn underlay(&self, underlay: &LoadedUnderlay, positions: Option<Range<i64>>, steps: &mut Vec<ComposeStep>) {
        let scene = if self.hidden_outside.contains(&underlay.id) { UnderlaySceneKind::WithoutHiddenSymbols } else { UnderlaySceneKind::Whole };
        let Some(mask) = self.mask.filter(|mask| mask.hides()) else {
            steps.push(ComposeStep::Underlay { underlay: underlay.id.clone(), positions, scene, white: UnderlayWhite::Unmasked });
            return;
        };
        steps.push(ComposeStep::Underlay {
            underlay: underlay.id.clone(),
            positions: positions.clone(),
            scene,
            white: UnderlayWhite::OutsideWhite { opacity_in_white: mask.underlay_opacity_in_white() },
        });
        let in_white = if mask.reduced_maps.contains(&underlay.id) {
            Some(InWhiteScene::ReducedMap)
        } else if mask.north_lines.contains(&underlay.id) {
            Some(InWhiteScene::NorthLines)
        } else {
            None
        };
        if let Some(scene) = in_white {
            steps.push(ComposeStep::UnderlayInWhite { underlay: underlay.id.clone(), positions, scene });
        }
    }

    fn north_lines(&self, side: PurpleSide, steps: &mut Vec<ComposeStep>) {
        if self.drawn_north_lines == Some(side) {
            steps.push(ComposeStep::NorthLines(side));
        }
    }

    fn custom(&self, tier: LayerTier, steps: &mut Vec<ComposeStep>) {
        if self.has_custom {
            steps.push(ComposeStep::Custom(tier));
        }
    }

    fn course(&self, items: CourseItems, blend: Blend, groups: &mut Vec<ComposeGroup>) {
        if self.has_layout {
            groups.push(ComposeGroup { kind: StepGroup::Course, steps: vec![ComposeStep::Course { items, blend }] });
        }
    }

    pub fn groups(&self) -> Vec<ComposeGroup> {
        let mut groups = Vec::new();
        let frame = ComposeGroup { kind: StepGroup::Frame, steps: vec![ComposeStep::Frame] };
        match self.purple_mode() {
            PurpleMode::Insert { split } => {
                let inserted: Vec<&LoadedUnderlay> = self.underlays.iter().filter(|underlay| underlay.supports_purple_insertion()).collect();
                let mut below = Vec::new();
                self.custom(LayerTier::BelowUnderlay, &mut below);
                for underlay in self.underlays.iter().filter(|underlay| !underlay.supports_purple_insertion()) {
                    self.underlay(underlay, None, &mut below);
                }
                for underlay in &inserted {
                    self.underlay(underlay, Some(below_purple_positions(split, underlay.color_table_count)), &mut below);
                }
                self.north_lines(PurpleSide::BelowPurple, &mut below);
                self.custom(LayerTier::BetweenUnderlayBands, &mut below);
                groups.push(ComposeGroup { kind: StepGroup::Map, steps: below });
                self.course(CourseItems::Lower, Blend::Normal, &mut groups);
                let mut above = Vec::new();
                for underlay in &inserted {
                    self.underlay(underlay, Some(above_purple_positions(split, underlay.color_table_count)), &mut above);
                }
                self.custom(LayerTier::AboveUnderlayBelowUpperPurple, &mut above);
                groups.push(ComposeGroup { kind: StepGroup::Map, steps: above });
                groups.push(frame);
                self.course(CourseItems::Upper, Blend::Normal, &mut groups);
            }
            PurpleMode::MultiplyOnTop => {
                let mut map = Vec::new();
                self.custom(LayerTier::BelowUnderlay, &mut map);
                for underlay in self.underlays {
                    self.underlay(underlay, None, &mut map);
                }
                self.north_lines(PurpleSide::BelowPurple, &mut map);
                self.custom(LayerTier::BetweenUnderlayBands, &mut map);
                self.custom(LayerTier::AboveUnderlayBelowUpperPurple, &mut map);
                groups.push(ComposeGroup { kind: StepGroup::Map, steps: map });
                groups.push(frame);
                self.course(CourseItems::LowerThenUpper, Blend::Multiply, &mut groups);
            }
        }
        let mut top = Vec::new();
        self.north_lines(PurpleSide::AbovePurple, &mut top);
        self.custom(LayerTier::Top, &mut top);
        groups.push(ComposeGroup { kind: StepGroup::Map, steps: top });
        groups
    }

    pub fn steps(&self) -> Vec<ComposeStep> {
        self.groups().into_iter().flat_map(|group| group.steps).collect()
    }
}
