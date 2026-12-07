use std::collections::BTreeSet;

use omstr_export::composer::{ComposeStep, CourseItems, CourseMapComposer, InWhiteScene, StepGroup, UnderlaySceneKind, UnderlayWhite};
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_export::mark::Blend;
use omstr_export::mask_painting::MaskPainting;
use omstr_model::custom_objects::LayerTier;
use omstr_model::event::{PurpleBlend, Underlay, UnderlayID, UnderlayKind};
use omstr_model::north_lines::PurpleSide;
use omstr_path::{Path, Rect};

fn loaded(id: &str, kind: UnderlayKind, blend: PurpleBlend, split: Option<i64>, colors: i64) -> LoadedUnderlay {
    let mut underlay = Underlay::new(UnderlayID::new(id), kind, format!("{id}.file"));
    underlay.purple_blend = blend;
    underlay.lower_purple_position = split;
    LoadedUnderlay { color_table_count: colors, ..LoadedUnderlay::raster(&underlay, Rect::new(0.0, 0.0, 1.0, 1.0), 1) }
}

fn id(raw: &str) -> UnderlayID {
    UnderlayID::new(raw)
}

fn plain(underlay: &str, positions: Option<std::ops::Range<i64>>) -> ComposeStep {
    ComposeStep::Underlay { underlay: id(underlay), positions, scene: UnderlaySceneKind::Whole, white: UnderlayWhite::Unmasked }
}

fn underlays() -> Vec<LoadedUnderlay> {
    vec![loaded("map", UnderlayKind::Ocad, PurpleBlend::Insert, Some(9), 7), loaded("photo", UnderlayKind::Image, PurpleBlend::Insert, None, 0)]
}

#[test]
fn inserted_purple_splits_the_map_with_the_image_below_and_the_upper_purple_over_the_frame() {
    let underlays = underlays();
    let composer = CourseMapComposer { underlays: &underlays, has_layout: true, mask: None, drawn_north_lines: Some(PurpleSide::BelowPurple), has_custom: true, hidden_outside: BTreeSet::new() };
    let expected = vec![
        ComposeStep::Custom(LayerTier::BelowUnderlay),
        plain("photo", None),
        plain("map", Some(7..7)),
        ComposeStep::NorthLines(PurpleSide::BelowPurple),
        ComposeStep::Custom(LayerTier::BetweenUnderlayBands),
        ComposeStep::Course { items: CourseItems::Lower, blend: Blend::Normal },
        plain("map", Some(0..7)),
        ComposeStep::Custom(LayerTier::AboveUnderlayBelowUpperPurple),
        ComposeStep::Frame,
        ComposeStep::Course { items: CourseItems::Upper, blend: Blend::Normal },
        ComposeStep::Custom(LayerTier::Top),
    ];
    assert_eq!(composer.steps(), expected);
    let kinds: Vec<StepGroup> = composer.groups().iter().map(|group| group.kind).collect();
    assert_eq!(kinds, vec![StepGroup::Map, StepGroup::Course, StepGroup::Map, StepGroup::Frame, StepGroup::Course, StepGroup::Map]);
}

#[test]
fn multiplied_purple_goes_over_every_map_layer_and_the_frame() {
    let underlays = vec![loaded("map", UnderlayKind::Ocad, PurpleBlend::Multiply, Some(3), 7)];
    let composer = CourseMapComposer { underlays: &underlays, has_layout: true, mask: None, drawn_north_lines: Some(PurpleSide::AbovePurple), has_custom: true, hidden_outside: BTreeSet::new() };
    let expected = vec![
        ComposeStep::Custom(LayerTier::BelowUnderlay),
        plain("map", None),
        ComposeStep::Custom(LayerTier::BetweenUnderlayBands),
        ComposeStep::Custom(LayerTier::AboveUnderlayBelowUpperPurple),
        ComposeStep::Frame,
        ComposeStep::Course { items: CourseItems::LowerThenUpper, blend: Blend::Multiply },
        ComposeStep::NorthLines(PurpleSide::AbovePurple),
        ComposeStep::Custom(LayerTier::Top),
    ];
    assert_eq!(composer.steps(), expected);
}

#[test]
fn white_in_an_inserted_map_adds_the_reduced_map_or_the_north_lines_after_each_band() {
    let underlays = vec![loaded("map", UnderlayKind::Ocad, PurpleBlend::Insert, Some(3), 7), loaded("other", UnderlayKind::Ocad, PurpleBlend::Insert, Some(3), 5)];
    let mut white = Path::new();
    white.add_rect(Rect::new(0.0, 0.0, 10.0, 10.0));
    let mask = MaskPainting { white, opacity: 0.75, north_lines: [id("map"), id("other")].into(), reduced_maps: [id("other")].into() };
    let composer = CourseMapComposer { underlays: &underlays, has_layout: true, mask: Some(&mask), drawn_north_lines: None, has_custom: false, hidden_outside: [id("map")].into() };
    let outside = |underlay: &str, positions: std::ops::Range<i64>, scene: UnderlaySceneKind| ComposeStep::Underlay { underlay: id(underlay), positions: Some(positions), scene, white: UnderlayWhite::OutsideWhite { opacity_in_white: Some(0.25) } };
    let inside = |underlay: &str, positions: std::ops::Range<i64>, scene: InWhiteScene| ComposeStep::UnderlayInWhite { underlay: id(underlay), positions: Some(positions), scene };
    let expected = vec![
        outside("map", 3..7, UnderlaySceneKind::WithoutHiddenSymbols),
        inside("map", 3..7, InWhiteScene::NorthLines),
        outside("other", 3..5, UnderlaySceneKind::Whole),
        inside("other", 3..5, InWhiteScene::ReducedMap),
        ComposeStep::Course { items: CourseItems::Lower, blend: Blend::Normal },
        outside("map", 0..3, UnderlaySceneKind::WithoutHiddenSymbols),
        inside("map", 0..3, InWhiteScene::NorthLines),
        outside("other", 0..3, UnderlaySceneKind::Whole),
        inside("other", 0..3, InWhiteScene::ReducedMap),
        ComposeStep::Frame,
        ComposeStep::Course { items: CourseItems::Upper, blend: Blend::Normal },
    ];
    assert_eq!(composer.steps(), expected);
}

#[test]
fn without_a_course_layout_or_custom_objects_only_the_maps_and_frame_remain() {
    let underlays = underlays();
    let composer = CourseMapComposer { underlays: &underlays, ..Default::default() };
    assert_eq!(composer.steps(), vec![plain("photo", None), plain("map", Some(7..7)), plain("map", Some(0..7)), ComposeStep::Frame]);
}
