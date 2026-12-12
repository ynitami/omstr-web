#[path = "support/canvas_harness.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod canvas_harness;

use std::collections::{BTreeMap, BTreeSet};

use canvas_harness::Canvas;
use omstr_edit::picking::{CourseDisplay, CourseView};
use omstr_export::canvas_scene::{canvas_print_area, custom_painting, drawn_north_line_painting, TileWhitening, LAYER_TIERS};
use omstr_export::composer::{ComposeStep, CourseItems, CourseMapComposer, InWhiteScene, UnderlaySceneKind, UnderlayWhite};
use omstr_export::mark::Blend;
use omstr_export::mask_painting::MaskPainting;
use omstr_export::north_line_choice::north_line_symbols;
use omstr_export::symbol_hiding::{HiddenPaintingPlan, HiddenSymbolPlans};
use omstr_model::course_mask::{MaskEdit, MaskEditID, MaskEditOperation, MaskShape};
use omstr_model::custom_objects::LayerTier;
use omstr_model::event::{Course, CourseID, Event, UnderlayID};
use omstr_model::north_lines::{DrawnNorthLineExtent, NorthLineSymbols, PurpleSide};
use omstr_model::primitives::MapRect;
use omstr_model::symbol_hiding::{UnderlaySymbolHiding, WhiteContent};
use omstr_path::{Fill, Rect};

fn opened(scene: &str, course: &str) -> Canvas {
    let mut canvas = Canvas::open_scene(scene);
    canvas.show(Some(course), CourseDisplay::Variation);
    canvas
}

fn course(event: &Event, id: &str) -> Course {
    event.course(&CourseID::new(id)).expect("the course").clone()
}

fn composer_steps(canvas: &Canvas, has_custom: bool) -> Vec<ComposeStep> {
    let event = canvas.state.event();
    let shown = canvas.state.view().shown_course.expect("a shown course");
    let painting = plans(canvas).painting(&shown, canvas.cache.mask().is_some_and(MaskPainting::hides));
    let drawn = drawn_north_line_painting(event, &shown, canvas_print_area(&canvas.state).flatten(), canvas.cache.mask(), underlays_have_north_lines(canvas));
    let mask = canvas.cache.mask().map(|mask| MaskPainting { north_lines: painting.north_lines.keys().cloned().collect(), reduced_maps: painting.reduced.keys().cloned().collect(), ..mask.clone() });
    CourseMapComposer {
        underlays: &canvas.maps.underlays,
        has_layout: true,
        mask: mask.as_ref(),
        drawn_north_lines: drawn.map(|drawn| drawn.purple_side),
        has_custom,
        hidden_outside: painting.outside.keys().cloned().collect(),
    }
    .steps()
}

fn underlays_have_north_lines(canvas: &Canvas) -> bool {
    let event = canvas.state.event();
    canvas.cache.mask().is_some_and(MaskPainting::hides)
        && canvas.maps.underlays.iter().any(|underlay| {
            let choice = event.underlays.iter().find(|candidate| candidate.id == underlay.id).expect("the underlay").north_line_symbols.clone();
            underlay.is_ocad() && !north_line_symbols(&choice, underlay).is_empty()
        })
}

fn plans(canvas: &Canvas) -> HiddenSymbolPlans<'_> {
    HiddenSymbolPlans { underlays: &canvas.maps.underlays, choices: Box::leak(Box::new(choices(canvas.state.event()))) }
}

fn choices(event: &Event) -> impl Fn(&UnderlayID) -> NorthLineSymbols + use<> {
    let known: BTreeMap<UnderlayID, NorthLineSymbols> = event.underlays.iter().map(|underlay| (underlay.id.clone(), underlay.north_line_symbols.clone())).collect();
    move |id: &UnderlayID| known.get(id).cloned().unwrap_or(NorthLineSymbols::Automatic)
}

fn position(steps: &[ComposeStep], wanted: impl Fn(&ComposeStep) -> bool) -> usize {
    steps.iter().position(wanted).unwrap_or_else(|| panic!("a step in {steps:?}"))
}

fn band(steps: &[ComposeStep], lower: bool) -> usize {
    position(steps, |step| matches!(step, ComposeStep::Underlay { positions: Some(range), .. } if (range.start > 0) == lower))
}

#[test]
fn each_tier_sits_at_its_place_among_the_underlay_bands_and_the_purple() {
    let canvas = opened("custom-insert", "A");
    let steps = composer_steps(&canvas, true);
    let custom = |tier: LayerTier| position(&steps, |step| step == &ComposeStep::Custom(tier));
    let course_lower = position(&steps, |step| step == &ComposeStep::Course { items: CourseItems::Lower, blend: Blend::Normal });
    assert!(custom(LayerTier::BelowUnderlay) < band(&steps, true), "the lower band covers the object below the underlay");
    assert!(band(&steps, true) < custom(LayerTier::BetweenUnderlayBands), "between the bands the object covers the lower band");
    assert!(custom(LayerTier::BetweenUnderlayBands) < course_lower);
    assert!(course_lower < band(&steps, false) && band(&steps, false) < custom(LayerTier::AboveUnderlayBelowUpperPurple), "the upper band covers the object between, and the line above covers the upper band");
    let elsewhere: Vec<_> = canvas.state.event().custom.objects.iter().filter(|object| object.courses.as_ref().is_some_and(|courses| !courses.contains(&CourseID::new("A")))).map(|object| object.id.clone()).collect();
    assert!(!elsewhere.is_empty());
    let painting = custom_painting(&canvas.state, canvas.fonts);
    assert!(LAYER_TIERS.iter().flat_map(|tier| painting.pieces_in(*tier)).all(|piece| !elsewhere.contains(&piece.object)), "an object shown only on another course is not drawn");

    let mut white = Canvas::open_scene("custom-insert");
    let section = Canvas::open_scene("white-window-100-ocad-insert").state.event().courses.iter().find(|course| course.id == CourseID::new("A")).expect("A").mask.clone();
    white.edit(|event: &mut Event| event.courses.iter_mut().find(|course| course.id == CourseID::new("A")).expect("A").mask = section);
    white.show(Some("A"), CourseDisplay::Variation);
    assert!(white.cache.mask().is_some_and(MaskPainting::hides));
    let steps = composer_steps(&white, true);
    assert!(steps.iter().any(|step| matches!(step, ComposeStep::Underlay { white: UnderlayWhite::OutsideWhite { opacity_in_white: None }, .. })), "inside 100 % white nothing of the underlay covers the object below it");
    assert!(white.layers().iter().filter(|layer| layer.id.starts_with("custom-")).all(|layer| layer.whitening == TileWhitening::None), "the white is not put on custom objects");
}

#[test]
fn without_purple_insertion_the_tiers_stay_in_order_above_the_image() {
    let mut canvas = Canvas::open_scene("custom-multiply");
    let image = Canvas::open_scene("image-course-A");
    canvas.maps = image.maps;
    let underlay = canvas.maps.underlays[0].clone();
    canvas.edit(|event: &mut Event| event.underlays = vec![image.state.event().underlays[0].clone()]);
    canvas.show(Some("A"), CourseDisplay::Variation);
    let steps = composer_steps(&canvas, true);
    let expected = vec![
        ComposeStep::Custom(LayerTier::BelowUnderlay),
        ComposeStep::Underlay { underlay: underlay.id.clone(), positions: None, scene: UnderlaySceneKind::Whole, white: UnderlayWhite::Unmasked },
        ComposeStep::Custom(LayerTier::BetweenUnderlayBands),
        ComposeStep::Custom(LayerTier::AboveUnderlayBelowUpperPurple),
        ComposeStep::Frame,
        ComposeStep::Course { items: CourseItems::LowerThenUpper, blend: Blend::Multiply },
        ComposeStep::Custom(LayerTier::Top),
    ];
    assert_eq!(steps, expected);
}

#[test]
fn changing_the_white_never_redraws_the_underlay_tiles() {
    let mut canvas = opened("white-window-100-ocad-insert", "A");
    let underlay_generations = |canvas: &mut Canvas| -> Vec<(String, u64)> {
        canvas.layers().into_iter().filter(|layer| layer.id.starts_with("underlay-")).map(|layer| (layer.id, layer.generation)).collect()
    };
    let before = underlay_generations(&mut canvas);
    assert!(before.iter().any(|(id, _)| id.ends_with("-north")));
    assert!(before.iter().any(|(id, _)| !id.ends_with("-north")));
    let generation = canvas.cache.mask_generation();
    let course = CourseID::new("A");

    canvas.state.set_white_opacity(50.0, &course);
    canvas.refresh();
    assert!(canvas.cache.mask_generation() > generation);
    let dimmed = canvas.white().expect("the white").area;

    let edit = MaskEdit { id: MaskEditID::new("edit"), operation: MaskEditOperation::AddWhite, shape: MaskShape::Rectangle(MapRect::new(70.0, -100.0, 100.0, -70.0)), is_enabled: true };
    canvas.state.add_mask_edit(edit, &course, None);
    canvas.refresh();
    assert_ne!(canvas.white().expect("the white").area, dimmed);

    let moved = canvas.state.event().course(&course).expect("A").course_controls()[2].control_id.clone();
    canvas.edit(|event: &mut Event| event.controls.iter_mut().find(|control| control.id == moved).expect("the control").position.x += 4.0);
    canvas.refresh();
    assert_eq!(underlay_generations(&mut canvas), before);

    let underlay = canvas.underlay_id();
    canvas.state.set_north_line_symbols(NorthLineSymbols::None, &underlay);
    canvas.refresh();
    let after: Vec<(String, u64)> = underlay_generations(&mut canvas).into_iter().filter(|(id, _)| !id.ends_with("-north")).collect();
    assert_eq!(after, before.into_iter().filter(|(id, _)| !id.ends_with("-north")).collect::<Vec<_>>());
}

#[test]
fn a_forked_course_shows_the_chosen_variations_white_and_its_overview_shows_none() {
    let mut canvas = opened("white-variation-RA", "RA");
    assert!(canvas.white().is_some());
    assert!(canvas.ids().iter().any(|id| id.ends_with("-north")));
    canvas.show(Some("RA"), CourseDisplay::Overview);
    assert!(canvas.white().is_none());
}

#[test]
fn the_canvas_whitens_like_the_pdf_inside_and_outside_the_white() {
    let mut compared = 0;
    for scene in ["white-corridor-100-ocad-insert", "white-corridor-50-ocad-insert", "white-window-100-ocad-insert", "white-corridor-100-image", "white-corridor-50-image", "white-window-100-image"] {
        let canvas = opened(scene, "A");
        let event = canvas.state.event();
        let course = course(event, "A");
        let frame = event.print_page(&course).and_then(|page| page.printed_area).expect("a printed area");
        let pdf = MaskPainting::make(event, &course, frame, None).expect("the PDF white");
        let white = canvas.white().expect("the canvas white");
        assert_eq!(white.area, pdf.white, "{scene}");
        assert_eq!(f64::from(white.opacity), pdf.opacity, "{scene}");
        compared += 1;
    }
    assert_eq!(compared, 6);
}

fn hidden(canvas: &mut Canvas, course: &str, everywhere: &[&str], in_white: &[&str], content: Option<WhiteContent>, opacity: Option<f64>) {
    let underlay = canvas.underlay_id();
    let id = CourseID::new(course);
    let mask = Canvas::open_scene("white-window-100-ocad-insert").state.event().course(&CourseID::new("A")).expect("A").mask.clone();
    canvas.edit(|event: &mut Event| {
        let target = event.courses.iter_mut().find(|candidate| candidate.id == id).expect("the course");
        if let Some(content) = content {
            let mut mask = mask.clone().expect("a mask");
            let sections = target.elements.iter().filter_map(|element| element.control()).map(|placed| placed.id.clone()).collect::<Vec<_>>();
            mask.sections[0].first = sections.first().expect("a first control").clone();
            mask.sections[0].last = sections.last().expect("a last control").clone();
            mask.white_content = content;
            mask.white_opacity_percent = opacity.unwrap_or(100.0);
            target.mask = Some(mask);
        }
        target.symbol_hiding = vec![UnderlaySymbolHiding {
            underlay: underlay.clone(),
            hidden_everywhere: everywhere.iter().map(|code| (*code).to_owned()).collect(),
            hidden_in_white: in_white.iter().map(|code| (*code).to_owned()).collect(),
        }];
    });
    canvas.refresh();
}

fn set(codes: &[&str]) -> BTreeSet<String> {
    codes.iter().map(|code| (*code).to_owned()).collect()
}

fn painting(canvas: &Canvas, course: &Course) -> HiddenPaintingPlan {
    let whitens = canvas.state.event().mask_geometry(course, Rect::new(0.0, -120.0, 120.0, 120.0), None).is_some_and(|geometry| geometry.opacity > 0.0 && !geometry.white.is_empty());
    plans(canvas).painting(course, whitens)
}

#[test]
fn hidden_everywhere_leaves_no_ink_inside_or_outside_the_white_and_the_reduced_map_drops_the_white_list() {
    for scene in ["ocad-insert-course-A", "ocad-multiply-course-A"] {
        let mut canvas = opened(scene, "A");
        let map = canvas.underlay_id();
        hidden(&mut canvas, "A", &[], &[], Some(WhiteContent::MapWithoutHiddenSymbols), None);
        let before = painting(&canvas, &course(canvas.state.event(), "A"));
        assert!(before.outside.is_empty(), "{scene}");
        assert_eq!(before.reduced.get(&map), Some(&BTreeSet::new()), "with nothing hidden in white the reduced map is the whole map");

        hidden(&mut canvas, "A", &["406.0"], &["403.0"], Some(WhiteContent::MapWithoutHiddenSymbols), None);
        let plan = painting(&canvas, &course(canvas.state.event(), "A"));
        assert_eq!(plan.outside.get(&map), Some(&set(&["406.0"])), "{scene}");
        assert_eq!(plan.reduced.get(&map), Some(&set(&["403.0", "406.0"])), "{scene}");
        assert!(plan.north_lines.is_empty(), "{scene}: the reduced map keeps the roads and north lines");
    }
}

#[test]
fn a_reduced_map_at_half_opacity_keeps_half_the_ink_of_the_white_list() {
    let mut canvas = opened("ocad-multiply-course-A", "A");
    let map = canvas.underlay_id();
    hidden(&mut canvas, "A", &["406.0"], &["403.0"], Some(WhiteContent::MapWithoutHiddenSymbols), Some(50.0));
    assert_eq!(canvas.cache.mask().expect("the white").opacity, 0.5);
    assert_eq!(painting(&canvas, &course(canvas.state.event(), "A")).reduced.get(&map), Some(&set(&["403.0", "406.0"])));
    let steps = composer_steps(&canvas, false);
    assert!(steps.iter().any(|step| matches!(step, ComposeStep::Underlay { white: UnderlayWhite::OutsideWhite { opacity_in_white: Some(o) }, .. } if *o == 0.5)));
    assert!(steps.iter().any(|step| matches!(step, ComposeStep::UnderlayInWhite { scene: InWhiteScene::ReducedMap, .. })));
}

#[test]
fn painting_white_redraws_only_the_north_lines_that_are_not_hidden_everywhere() {
    let mut canvas = opened("ocad-insert-course-A", "A");
    let map = canvas.underlay_id();
    hidden(&mut canvas, "A", &[], &[], Some(WhiteContent::White), None);
    let all = painting(&canvas, &course(canvas.state.event(), "A")).north_lines.get(&map).cloned().expect("the north lines redrawn in white");
    assert_eq!(all, set(&["601.0", "601.1"]));
    hidden(&mut canvas, "A", &["601.1", "601.2"], &[], Some(WhiteContent::White), None);
    let plan = painting(&canvas, &course(canvas.state.event(), "A"));
    assert_eq!(plan.north_lines.get(&map), Some(&set(&["601.0"])), "the black north lines stay and the hidden blue ones are not redrawn");
    assert_eq!(plan.outside.get(&map), Some(&set(&["601.1", "601.2"])));
    assert!(plan.reduced.is_empty());
}

#[test]
fn the_overview_hides_only_everywhere_while_variations_and_team_pages_hide_both() {
    let mut canvas = opened("ocad-multiply-course-A", "A");
    let map = canvas.underlay_id();
    hidden(&mut canvas, "RA", &["406.0"], &["403.0"], Some(WhiteContent::MapWithoutHiddenSymbols), None);
    let event = canvas.state.event().clone();
    let overview = course(&event, "RA");
    assert!(event.mask_geometry(&overview, Rect::new(0.0, -120.0, 120.0, 120.0), None).is_none());
    let plan = painting(&canvas, &overview);
    assert_eq!(plan.outside.get(&map), Some(&set(&["406.0"])));
    assert!(plan.reduced.is_empty());
    let view = CourseView::with(&event, Some(&CourseID::new("RA")), CourseDisplay::Variation, None, true);
    let variation = view.shown_course.expect("a variation");
    assert_eq!(variation.symbol_hiding, overview.symbol_hiding);
    let plan = painting(&canvas, &variation);
    assert_eq!(plan.outside.get(&map), Some(&set(&["406.0"])));
    assert_eq!(plan.reduced.get(&map), Some(&set(&["403.0", "406.0"])));
}

#[test]
fn an_underlay_without_north_lines_still_gets_the_reduced_map_in_the_white() {
    let mut canvas = opened("ocad-insert-course-A", "A");
    let map = canvas.underlay_id();
    canvas.state.set_north_line_symbols(NorthLineSymbols::None, &map);
    hidden(&mut canvas, "A", &[], &["403.0"], Some(WhiteContent::MapWithoutHiddenSymbols), None);
    let plan = painting(&canvas, &course(canvas.state.event(), "A"));
    assert_eq!(plan.reduced.get(&map), Some(&set(&["403.0"])));
    assert!(plan.north_lines.is_empty());
}

#[test]
fn an_image_underlay_is_only_whitened_when_the_course_shows_the_reduced_map() {
    let mut canvas = opened("white-window-100-image", "A");
    let image = canvas.underlay_id();
    let steps = composer_steps(&canvas, false);
    assert!(steps.iter().any(|step| matches!(step, ComposeStep::Underlay { underlay, white: UnderlayWhite::OutsideWhite { opacity_in_white: None }, .. } if *underlay == image)));
    assert!(!steps.iter().any(|step| matches!(step, ComposeStep::UnderlayInWhite { underlay, .. } if *underlay == image)));
    canvas.refresh();
    assert!(canvas.layers().iter().all(|layer| !layer.id.ends_with("-reduced")));
}

#[test]
fn hiding_every_north_line_symbol_still_counts_as_an_underlay_with_north_lines() {
    for (choice, appears) in [(NorthLineSymbols::Automatic, false), (NorthLineSymbols::None, true)] {
        let mut canvas = opened("ocad-insert-course-A", "A");
        let map = canvas.underlay_id();
        canvas.state.set_north_line_symbols(choice.clone(), &map);
        let mut settings = canvas.state.event().drawn_north_lines;
        settings.extent = DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone;
        settings.purple_side = PurpleSide::AbovePurple;
        canvas.state.set_drawn_north_lines(settings);
        hidden(&mut canvas, "A", &["601.0", "601.1"], &[], Some(WhiteContent::White), None);
        let shown = canvas.state.view().shown_course.expect("A");
        let drawn = drawn_north_line_painting(canvas.state.event(), &shown, canvas_print_area(&canvas.state).flatten(), canvas.cache.mask(), underlays_have_north_lines(&canvas));
        assert_eq!(drawn.is_some(), appears, "{choice:?}");
    }
}

#[test]
fn white_hides_the_underlay_at_full_and_partial_opacity_but_keeps_the_visible_area_unchanged() {
    for (scene, opacity) in [("white-corridor-100-ocad-insert", 1.0), ("white-corridor-50-ocad-insert", 0.5), ("white-corridor-100-image", 1.0), ("white-corridor-50-image", 0.5)] {
        let canvas = opened(scene, "A");
        let steps = composer_steps(&canvas, false);
        let whites: Vec<UnderlayWhite> = steps.iter().filter_map(|step| if let ComposeStep::Underlay { white, .. } = step { Some(*white) } else { None }).collect();
        assert!(!whites.is_empty());
        let in_white = (opacity < 1.0).then_some(1.0 - opacity);
        assert!(whites.iter().all(|white| *white == UnderlayWhite::OutsideWhite { opacity_in_white: in_white }), "{scene}: {whites:?}");
        let geometry = canvas.state.event().mask_geometry(&course(canvas.state.event(), "A"), canvas_print_area(&canvas.state).flatten().expect("a printed area"), None).expect("the white");
        assert!(!geometry.visible_area.is_empty());
        assert!(geometry.visible_area.intersection(&geometry.white, Fill::WINDING).bounding_box().is_none_or(|bounds| bounds.width * bounds.height < 1e-6), "{scene}: the visible area stays out of the white");
    }
}

#[test]
fn purple_stays_on_top_of_the_white_and_north_lines_are_redrawn_or_drawn_on_it() {
    for scene in ["white-window-100-ocad-insert", "white-window-100-image"] {
        let canvas = opened(scene, "A");
        let steps = composer_steps(&canvas, false);
        let last_underlay = steps.iter().rposition(|step| matches!(step, ComposeStep::Underlay { .. } | ComposeStep::UnderlayInWhite { .. })).expect("an underlay step");
        let last_course = steps.iter().rposition(|step| matches!(step, ComposeStep::Course { .. })).expect("a course step");
        assert!(last_underlay < last_course, "{scene}: {steps:?}");
        let redrawn = steps.iter().any(|step| matches!(step, ComposeStep::UnderlayInWhite { scene: InWhiteScene::NorthLines, .. }));
        let drawn = steps.iter().any(|step| matches!(step, ComposeStep::NorthLines(_)));
        assert_eq!((redrawn, drawn), if scene.ends_with("image") { (false, true) } else { (true, false) }, "{scene}");
    }
}

#[test]
fn at_partial_opacity_the_lower_band_north_lines_stay_dark_under_the_lower_purple() {
    let mut canvas = opened("white-window-100-ocad-insert", "A");
    canvas.state.set_white_opacity(50.0, &CourseID::new("A"));
    canvas.refresh();
    let steps = composer_steps(&canvas, false);
    let lower_north = position(&steps, |step| matches!(step, ComposeStep::UnderlayInWhite { positions: Some(range), scene: InWhiteScene::NorthLines, .. } if range.start > 0));
    let lower_outside = band(&steps, true);
    let course_lower = position(&steps, |step| step == &ComposeStep::Course { items: CourseItems::Lower, blend: Blend::Normal });
    assert!(lower_outside < lower_north && lower_north < course_lower);
    assert!(matches!(steps[lower_outside], ComposeStep::Underlay { white: UnderlayWhite::OutsideWhite { opacity_in_white: Some(o) }, .. } if o == 0.5));
}

#[test]
fn forked_overviews_stay_unmasked_and_variations_and_team_pages_are_masked() {
    let canvas = opened("white-variation-RA", "RA");
    let event = canvas.state.event();
    let frame = Rect::new(0.0, -120.0, 120.0, 120.0);
    assert!(MaskPainting::make(event, &course(event, "RA"), frame, None).is_none());
    let view = CourseView::with(event, Some(&CourseID::new("RA")), CourseDisplay::Variation, None, true);
    assert!(MaskPainting::make(event, &view.shown_course.expect("a variation"), frame, None).is_some_and(|mask| mask.hides()));
}
