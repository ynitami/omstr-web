#[path = "support/canvas_harness.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod canvas_harness;

use std::collections::{BTreeMap, BTreeSet};

use canvas_harness::{counting_ids, Canvas, UNDERLAY_GENERATION};
use omstr_edit::document_state::DocumentState;
use omstr_edit::picking::CourseDisplay;
use omstr_edit::press_rules::Stage;
use omstr_edit::symbol_hiding_list::HidingColumn;
use omstr_edit::tool::CustomSymbolShape;
use omstr_export::canvas_scene::{
    canvas_mask_course, drawn_north_line_painting, make_canvas_mask, CanvasCache, CanvasWhiteChange, LayerContent, TileBlend, TileLayer, TileWhitening, UnderlayScene,
};
use omstr_export::course_painter::{course_marks, purple};
use omstr_export::hidden_scenes::{HiddenSceneKey, HiddenSceneKind, HiddenSceneStore};
use omstr_export::label_background::{map_key, LabelBackgroundKey};
use omstr_export::mark::Blend;
use omstr_export::mask_painting::MaskPainting;
use omstr_export::north_line_choice::north_line_options;
use omstr_model::custom_objects::{CustomSymbolKind, LayerTier, LineDash};
use omstr_edit::map_press::PressInput;
use omstr_edit::tool::Tool;
use omstr_model::course_mask::{CourseMask, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegID, LegSegment, UnderlayID};
use omstr_model::north_lines::{DrawnNorthLineExtent, NorthAngleReference, NorthLineSymbols, PurpleSide};
use omstr_model::georeferencing::{GeoreferenceMode, GeoreferencePoint, Georeferencing};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::project_format::ProjectFormat;
use omstr_model::symbol_hiding::WhiteContent;
use omstr_model::symbology::PurpleLayer;
use omstr_path::Rect;

fn point(x: f64, y: f64) -> MapPoint {
    MapPoint { x, y }
}

fn ids(layers: &[TileLayer]) -> Vec<&str> {
    layers.iter().map(|layer| layer.id.as_str()).collect()
}

fn positions(layer: &TileLayer) -> Option<std::ops::Range<i64>> {
    match &layer.content {
        LayerContent::Underlay { positions, .. } => positions.clone(),
        LayerContent::Marks(_) => panic!("{} is not an underlay layer", layer.id),
    }
}

fn layer<'a>(layers: &'a [TileLayer], id: &str) -> &'a TileLayer {
    layers.iter().find(|layer| layer.id == id).unwrap_or_else(|| panic!("{id} in {:?}", ids(layers)))
}

fn plain_event_with_print_area() -> Event {
    let mut event = Event::new("Plain", 10000);
    event.controls = [(10.0, -30.0), (40.0, -20.0), (70.0, -40.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| {
            let kind = if offset == 0 { ControlKind::Start } else if offset == 2 { ControlKind::Finish } else { ControlKind::Control };
            Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), kind, point(*x, *y))
        })
        .collect();
    let mut course = Course::new(CourseID::new("plain"), "Plain", 10000);
    course.elements = (0..3).map(|index| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("cc{index}")), ControlID::new(format!("c{index}"))))).collect();
    course.print_area = Some(MapRect::new(0.0, -60.0, 100.0, 0.0));
    event.courses = vec![course];
    event
}

#[test]
fn the_course_is_drawn_at_full_strength_in_every_stage() {
    let mut state = DocumentState::new(plain_event_with_print_area(), counting_ids());
    state.set_course_id(Some(CourseID::new("plain")));
    let mut cache: CanvasCache<()> = CanvasCache::default();
    for stage in [Stage::Map, Stage::Course, Stage::WhiteAndSpecial, Stage::Output] {
        state.enter(stage);
        cache.refresh(&state);
        let layers = cache.layers(&state, &[], omstr_text::FontLibrary::shared_latin()).layers;
        let course: Vec<&TileLayer> = layers.iter().filter(|layer| layer.id.starts_with("course")).collect();
        assert!(!course.is_empty(), "{stage:?}");
        assert!(course.iter().all(|layer| layer.opacity == 1.0), "{stage:?}");
    }
}

#[test]
fn a_course_layer_keeps_its_generation_until_its_marks_change() {
    let mut state = DocumentState::new(plain_event_with_print_area(), counting_ids());
    state.set_course_id(Some(CourseID::new("plain")));
    state.enter(Stage::Course);
    let mut cache: CanvasCache<()> = CanvasCache::default();
    let mut course_generation = |state: &DocumentState| {
        cache.refresh(state);
        let layers = cache.layers(state, &[], omstr_text::FontLibrary::shared_latin()).layers;
        layers.iter().find(|layer| layer.id.starts_with("course")).expect("a course layer").generation
    };
    let first = course_generation(&state);
    assert_eq!(course_generation(&state), first);
    let mut moved = state.event().clone();
    moved.controls[1].position = point(45.0, -25.0);
    state.replace_without_undo(moved);
    let after_move = course_generation(&state);
    assert_ne!(after_move, first);
    assert_eq!(course_generation(&state), after_move);
    let mut back = state.event().clone();
    back.controls[1].position = point(40.0, -20.0);
    state.replace_without_undo(back);
    let after_return = course_generation(&state);
    assert_ne!(after_return, after_move);
    assert_ne!(after_return, first);
}

#[test]
fn a_course_layer_keeps_its_generation_between_refreshes_even_while_its_marks_change() {
    let mut state = DocumentState::new(plain_event_with_print_area(), counting_ids());
    state.set_course_id(Some(CourseID::new("plain")));
    state.enter(Stage::Course);
    let mut cache: CanvasCache<()> = CanvasCache::default();
    cache.refresh(&state);
    let course_generation = |state: &DocumentState, cache: &mut CanvasCache<()>| {
        let layers = cache.layers(state, &[], omstr_text::FontLibrary::shared_latin()).layers;
        layers.iter().find(|layer| layer.id.starts_with("course")).expect("a course layer").generation
    };
    let before = course_generation(&state, &mut cache);
    let mut dragged = state.event().clone();
    dragged.controls[1].position = point(45.0, -25.0);
    state.replace_without_undo(dragged);
    assert_eq!(course_generation(&state, &mut cache), before);
    cache.refresh(&state);
    assert_ne!(course_generation(&state, &mut cache), before);
}

fn opened(content: WhiteContent) -> Canvas {
    let mut canvas = Canvas::open_scene("white-window-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    canvas.state.set_white_content(content);
    canvas.enter(Stage::WhiteAndSpecial);
    canvas
}

fn hidden_everywhere(canvas: &Canvas) -> BTreeMap<UnderlayID, BTreeSet<String>> {
    canvas.cache.canvas_hidden_everywhere(&canvas.state, &canvas.maps.underlays)
}

#[test]
fn changing_the_hidden_symbols_redraws_the_underlay_and_only_the_stages_that_hide_use_them() {
    let mut canvas = opened(WhiteContent::MapWithoutHiddenSymbols);
    let underlay = canvas.underlay_id();
    let below = format!("underlay-{}-below", underlay.raw_value());
    let reduced = format!("{below}-reduced");
    let before = canvas.generation(&below).expect("the lower band");
    assert!(canvas.ids().contains(&reduced), "a reduced map with nothing hidden in white is the whole map");

    canvas.set_symbols_hidden(&["406.0"], true, HidingColumn::Everywhere);
    let (_, requested) = canvas.layers_now();
    assert!(requested > 0);
    assert!(canvas.cache.is_building_hidden_symbols());
    let hidden = canvas.generation(&below).expect("the lower band");
    assert_ne!(hidden, before);
    assert!(!canvas.cache.is_building_hidden_symbols());
    assert_eq!(hidden_everywhere(&canvas).get(&underlay), Some(&BTreeSet::from(["406.0".to_owned()])));

    canvas.set_symbols_hidden(&["403.0"], true, HidingColumn::InWhite);
    let reduced_before = canvas.generation(&reduced).expect("the reduced map");
    canvas.set_symbols_hidden(&["505.0"], true, HidingColumn::InWhite);
    assert_ne!(canvas.generation(&reduced).expect("the reduced map"), reduced_before);
    assert_eq!(canvas.generation(&below), Some(hidden));

    for draws_everything in [0, 1] {
        if draws_everything == 0 {
            canvas.enter(Stage::Map);
        } else {
            canvas.enter(Stage::WhiteAndSpecial);
            canvas.state.toggle_draws_hidden_symbols();
            canvas.refresh();
        }
        let ids = canvas.ids();
        assert!(!ids.iter().any(|id| id.ends_with("-reduced")), "{ids:?}");
        assert!(ids.iter().any(|id| id.ends_with("-north")), "the white stays white and its north lines are redrawn");
        assert_eq!(hidden_everywhere(&canvas), BTreeMap::new());
        assert!(canvas.white().is_some());
    }
    canvas.state.toggle_draws_hidden_symbols();
    canvas.refresh();
    assert!(!canvas.state.draws_hidden_symbols());
    assert_ne!(canvas.generation(&below), Some(before));
    assert_eq!(hidden_everywhere(&canvas).get(&underlay), Some(&BTreeSet::from(["406.0".to_owned()])));
}

#[test]
fn an_underlay_without_north_lines_still_gets_the_reduced_map_layer() {
    let mut canvas = opened(WhiteContent::MapWithoutHiddenSymbols);
    let underlay = canvas.underlay_id();
    canvas.state.set_north_line_symbols(NorthLineSymbols::None, &underlay);
    canvas.set_symbols_hidden(&["403.0"], true, HidingColumn::InWhite);
    let ids = canvas.ids();
    assert!(!ids.iter().any(|id| id.ends_with("-north")));
    assert!(ids.contains(&format!("underlay-{}-below-reduced", underlay.raw_value())), "{ids:?}");
    assert!(ids.contains(&format!("underlay-{}-above-reduced", underlay.raw_value())), "{ids:?}");
}

#[test]
fn hiding_every_north_line_symbol_still_counts_as_an_underlay_with_north_lines() {
    let mut canvas = opened(WhiteContent::White);
    let underlay = canvas.underlay_id();
    let mut settings = canvas.state.event().drawn_north_lines;
    settings.extent = DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone;
    canvas.state.set_drawn_north_lines(settings);
    canvas.set_symbols_hidden(&["601.0", "601.1"], true, HidingColumn::Everywhere);
    let ids = canvas.ids();
    assert!(!ids.contains(&"drawn-north-lines".to_owned()), "{ids:?}");
    assert!(!ids.iter().any(|id| id.ends_with("-north")), "nothing is left to redraw");

    canvas.state.set_north_line_symbols(NorthLineSymbols::None, &underlay);
    canvas.refresh();
    assert!(canvas.ids().contains(&"drawn-north-lines".to_owned()));
}

#[test]
fn north_line_choices_and_drawn_north_lines_reach_the_canvas_layers() {
    let mut canvas = Canvas::open_scene("white-window-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let underlay = canvas.underlay_id();
    assert!(canvas.ids().iter().any(|id| id.ends_with("-north")));
    let detected: Vec<String> = north_line_options(canvas.loaded(&underlay)).into_iter().filter(|option| option.detected).map(|option| option.code).collect();
    assert!(!detected.is_empty());

    canvas.state.set_north_line_symbols(NorthLineSymbols::None, &underlay);
    canvas.refresh();
    let ids = canvas.ids();
    assert!(!ids.iter().any(|id| id.ends_with("-north")));
    assert!(ids.contains(&"drawn-north-lines".to_owned()));

    canvas.state.set_north_line_symbols(NorthLineSymbols::Chosen(detected), &underlay);
    canvas.refresh();
    assert!(canvas.ids().iter().any(|id| id.ends_with("-north")));

    let mut settings = canvas.state.event().drawn_north_lines;
    settings.extent = DrawnNorthLineExtent::WholeMap;
    settings.purple_side = PurpleSide::AbovePurple;
    canvas.state.set_drawn_north_lines(settings);
    canvas.refresh();
    let layers = canvas.layers();
    let drawn = layers.iter().position(|layer| layer.id == "drawn-north-lines").expect("the drawn north lines");
    assert_eq!(layers[drawn].whitening, TileWhitening::None);
    assert!(drawn > layers.iter().rposition(|layer| layer.id.starts_with("course")).expect("a course layer"));

    settings.extent = DrawnNorthLineExtent::Off;
    canvas.state.set_drawn_north_lines(settings);
    canvas.refresh();
    assert!(!canvas.ids().contains(&"drawn-north-lines".to_owned()));
    canvas.state.undo();
    canvas.refresh();
    assert!(canvas.ids().contains(&"drawn-north-lines".to_owned()));
}

#[test]
fn custom_layers_reach_the_canvas_at_their_tier_without_white_and_follow_the_course() {
    let mut canvas = Canvas::open_scene("white-window-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let state = &mut canvas.state;
    let below = state.add_custom_color(LayerTier::BelowUnderlay).expect("a colour");
    let above = state.add_custom_color(LayerTier::AboveUnderlayBelowUpperPurple).expect("a colour");
    let top = state.add_custom_color(LayerTier::Top).expect("a colour");
    let area = state.add_custom_symbol(CustomSymbolShape::Area).expect("a symbol");
    let line = state.add_custom_symbol(CustomSymbolShape::Line).expect("a symbol");
    let dot = state.add_custom_symbol(CustomSymbolShape::Point).expect("a symbol");
    state.update_custom_symbol(&area, |symbol| symbol.kind = CustomSymbolKind::Area { fill: Some(below.clone()), border: None, border_width: 0.0 });
    state.update_custom_symbol(&line, |symbol| symbol.kind = CustomSymbolKind::Line { color: above.clone(), width: 0.5, dash: LineDash::Solid });
    state.update_custom_symbol(&dot, |symbol| symbol.kind = CustomSymbolKind::Point { color: top.clone(), diameter: 2.0 });
    state.place_custom_object(&area, &[point(5.0, -50.0), point(25.0, -50.0), point(25.0, -40.0)]);
    state.place_custom_object(&line, &[point(5.0, -60.0), point(50.0, -60.0)]);
    state.place_custom_object(&dot, &[point(30.0, -70.0)]);
    canvas.refresh();

    let layers = canvas.layers();
    let ids = ids(&layers);
    assert_eq!(ids.first(), Some(&"custom-belowUnderlay"));
    let above_index = ids.iter().position(|id| *id == "custom-aboveUnderlayBelowUpperPurple").expect("the tier above the underlay");
    assert!(ids[above_index - 1].starts_with("underlay-"));
    assert!(ids.iter().position(|id| *id == "course-lower").expect("the lower purple") < above_index);
    assert!(ids[above_index + 1..].iter().all(|id| !id.starts_with("underlay-")));
    assert_eq!(ids.last(), Some(&"custom-top"));
    assert!(layers.iter().filter(|layer| layer.id.starts_with("custom-")).all(|layer| layer.whitening == TileWhitening::None));
    assert!(canvas.state.below_underlay_notice().starts_with("下絵より下の色は"));

    let point_object = canvas.state.event().custom.objects.last().expect("the point").id.clone();
    canvas.state.update_custom_object(&point_object, "コースを変える", |object| object.courses = Some(Vec::new()));
    canvas.refresh();
    let after = canvas.layers();
    assert!(!after.iter().any(|layer| layer.id == "custom-top"));
    assert_eq!(layer(&after, "custom-belowUnderlay").generation, layers[0].generation, "a change on another tier keeps the tiles");

    let reopened = ProjectFormat::decode(&ProjectFormat::encode(canvas.state.event()).expect("encoded")).expect("decoded");
    assert_eq!(reopened.custom, canvas.state.event().custom);
    assert_eq!(reopened.custom.objects.len(), 3);
}

#[test]
fn the_layers_stack_in_the_hand_written_order_for_insertion_multiplication_and_white() {
    let mut inserted = Canvas::open_scene("ocad-insert-course-A");
    inserted.show(Some("A"), CourseDisplay::Variation);
    let id = inserted.underlay_id().raw_value().to_owned();
    let n = inserted.loaded(&inserted.underlay_id()).color_table_count;
    assert!(n > 3, "{n}");
    let layers = inserted.layers();
    assert_eq!(ids(&layers), vec![format!("underlay-{id}-below"), "course-lower".to_owned(), format!("underlay-{id}-above")]);
    assert_eq!(positions(&layers[0]), Some(3..n));
    assert_eq!(positions(&layers[2]), Some(0..3));
    assert_eq!(layers[1].blend, TileBlend::Normal);

    let mut beyond = inserted.maps.underlays[0].clone();
    beyond.lower_purple_position = Some(n + 5);
    inserted.maps.underlays = vec![beyond];
    let layers = inserted.layers();
    assert_eq!(positions(layer(&layers, &format!("underlay-{id}-below"))), Some(n..n));
    assert_eq!(positions(layer(&layers, &format!("underlay-{id}-above"))), Some(0..n));

    let mut multiplied = Canvas::open_scene("ocad-multiply-course-A");
    multiplied.show(Some("A"), CourseDisplay::Variation);
    let id = multiplied.underlay_id().raw_value().to_owned();
    let layers = multiplied.layers();
    assert_eq!(ids(&layers), vec![format!("underlay-{id}"), "course".to_owned()]);
    assert_eq!(positions(&layers[0]), None);
    assert_eq!(layers[1].blend, TileBlend::Multiply);
    let view = multiplied.state.view();
    let layout = view.layout.as_ref().expect("a layout");
    let split = layout.items_in(PurpleLayer::Lower).len() + layout.items_in(PurpleLayer::Upper).len();
    assert_eq!(split, layout.items.len(), "every item of course A sits in the lower or the upper purple");
    assert_eq!(layers[1].content, LayerContent::Marks(course_marks(layout.items.iter().collect::<Vec<_>>(), purple(), Blend::Normal)));

    let mut white = Canvas::open_scene("white-window-100-ocad-insert");
    white.show(Some("A"), CourseDisplay::Variation);
    let id = white.underlay_id().raw_value().to_owned();
    let layers = white.layers();
    assert_eq!(
        ids(&layers),
        vec![format!("underlay-{id}-below"), format!("underlay-{id}-below-north"), "course-lower".to_owned(), format!("underlay-{id}-above"), format!("underlay-{id}-above-north")]
    );
    let whitening: Vec<TileWhitening> = layers.iter().map(|layer| layer.whitening).collect();
    assert_eq!(whitening, vec![TileWhitening::DimmedInWhite, TileWhitening::OnlyInWhite, TileWhitening::None, TileWhitening::DimmedInWhite, TileWhitening::OnlyInWhite]);
    assert_eq!(positions(&layers[1]), positions(&layers[0]));
    assert_eq!(positions(&layers[4]), positions(&layers[3]));

    let mut custom = Canvas::open_scene("custom-insert");
    custom.show(Some("A"), CourseDisplay::Variation);
    custom.enter(Stage::Map);
    let id = custom.underlay_id().raw_value().to_owned();
    assert_eq!(
        ids(&custom.layers()),
        vec![
            "custom-belowUnderlay".to_owned(),
            format!("underlay-{id}-below"),
            "custom-betweenUnderlayBands".to_owned(),
            "course-lower".to_owned(),
            format!("underlay-{id}-above"),
            "custom-aboveUnderlayBelowUpperPurple".to_owned(),
            "custom-top".to_owned(),
        ]
    );
}

#[test]
fn every_stage_draws_the_course_at_one_and_the_custom_objects_at_the_stage_strength() {
    let expected = [(Stage::Map, 1.0f32), (Stage::Course, 0.4), (Stage::WhiteAndSpecial, 1.0), (Stage::Output, 0.4)];
    let mut canvas = Canvas::open_scene("stage-1");
    canvas.show(Some("A"), CourseDisplay::Variation);
    for (stage, custom) in expected {
        canvas.enter(stage);
        let layers = canvas.layers();
        let course: Vec<f32> = layers.iter().filter(|layer| layer.id.starts_with("course")).map(|layer| layer.opacity).collect();
        let customs: Vec<f32> = layers.iter().filter(|layer| layer.id.starts_with("custom-")).map(|layer| layer.opacity).collect();
        assert_eq!(course, vec![1.0], "{stage:?}");
        assert_eq!(customs, vec![custom; 4], "{stage:?}");
    }
}

#[test]
fn the_white_generation_moves_only_when_the_white_changes_and_measures_the_change_at_the_same_strength() {
    let mut canvas = Canvas::open_scene("white-corridor-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let first = canvas.white().expect("the white");
    assert_eq!(first.generation, 1);
    assert_eq!(first.change, Some(CanvasWhiteChange { since: 0, bounds: None }));
    canvas.refresh();
    canvas.refresh();
    assert_eq!(canvas.white().expect("the white").generation, 1);

    let course = CourseID::new("A");
    let section = canvas.state.course().and_then(|course| course.mask.as_ref()).expect("a mask").sections[0].id.clone();
    canvas.state.update_mask_section(&section, &course, |section| section.width.value *= 0.5);
    canvas.refresh();
    let moved = canvas.white().expect("the white");
    assert_eq!(moved.generation, 2);
    let bounds = moved.change.as_ref().and_then(|change| change.bounds).expect("a measured change");
    assert_eq!(moved.change.as_ref().map(|change| change.since), Some(1));
    assert_eq!(Some(bounds), first.area.fill_difference_bounds(&moved.area));

    canvas.state.set_white_opacity(50.0, &course);
    canvas.refresh();
    let dimmed = canvas.white().expect("the white");
    assert_eq!(dimmed.generation, 3);
    assert_eq!(dimmed.change, Some(CanvasWhiteChange { since: 2, bounds: None }));
    assert_eq!(dimmed.opacity, 0.5);

    canvas.show(Some("A"), CourseDisplay::Overview);
    assert!(canvas_mask_course(&canvas.state).is_some(), "course A has no forks, so its overview is the course");
}

#[test]
fn a_change_against_a_missing_white_or_another_strength_covers_everything() {
    let mut canvas = Canvas::open_scene("white-corridor-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let mask = canvas.cache.mask().expect("the mask").clone();
    let mut window = Canvas::open_scene("white-window-100-ocad-insert");
    window.show(Some("A"), CourseDisplay::Variation);
    let moved = window.cache.mask().expect("the window mask").clone();
    let moved_bounds = mask.white.fill_difference_bounds(&moved.white);
    assert!(moved_bounds.is_some());
    assert_eq!(CanvasWhiteChange::between(4, Some(&mask), Some(&moved)).bounds, moved_bounds);
    let lighter = MaskPainting { opacity: 0.5, ..moved };
    assert_eq!(CanvasWhiteChange::between(4, Some(&mask), None), CanvasWhiteChange { since: 4, bounds: None });
    assert_eq!(CanvasWhiteChange::between(4, None, Some(&mask)), CanvasWhiteChange { since: 4, bounds: None });
    assert_eq!(CanvasWhiteChange::between(4, Some(&mask), Some(&lighter)), CanvasWhiteChange { since: 4, bounds: None });
    let same = CanvasWhiteChange::between(4, Some(&mask), Some(&mask));
    assert_eq!(same.since, 4);
    assert_eq!(same.bounds, mask.white.fill_difference_bounds(&mask.white));
}

#[test]
fn the_overview_of_a_forked_course_has_no_white_and_its_variation_has_one() {
    let mut canvas = Canvas::open_scene("ocad-insert-overview-RA");
    canvas.show(Some("RA"), CourseDisplay::Overview);
    assert!(canvas_mask_course(&canvas.state).is_none());
    canvas.show(Some("RA"), CourseDisplay::Variation);
    assert!(canvas_mask_course(&canvas.state).is_some());
}

#[test]
fn a_layer_keeps_its_generation_while_its_content_stays_the_same() {
    let mut canvas = Canvas::open_scene("white-window-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let first = canvas.layers();
    let again = canvas.layers();
    let generations = |layers: &[TileLayer]| layers.iter().map(|layer| (layer.id.clone(), layer.generation)).collect::<Vec<_>>();
    assert_eq!(generations(&first), generations(&again));
    assert!(!first.is_empty());
}

#[test]
fn changing_the_north_line_choice_changes_the_north_layer_content_and_generation() {
    let mut canvas = Canvas::open_scene("white-window-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let underlay = canvas.underlay_id();
    let north = format!("underlay-{}-below-north", underlay.raw_value());
    let before = canvas.generation(&north).expect("the north lines");
    let content = canvas.cache.layer_content(&north).expect("a content").to_owned();
    let detected: Vec<String> = north_line_options(canvas.loaded(&underlay)).into_iter().filter(|option| option.detected).map(|option| option.code).collect();
    canvas.state.set_north_line_symbols(NorthLineSymbols::Chosen(detected), &underlay);
    canvas.refresh();
    let after = canvas.generation(&north).expect("the north lines");
    assert_ne!(after, before);
    assert_ne!(canvas.cache.layer_content(&north).expect("a content"), content);
    let layers = canvas.layers();
    match &layer(&layers, &north).content {
        LayerContent::Underlay { scene: UnderlayScene::NorthLines { choice, generation }, .. } => {
            assert!(matches!(choice, NorthLineSymbols::Chosen(_)));
            assert_eq!(*generation, UNDERLAY_GENERATION);
        }
        other => panic!("{other:?}"),
    }
}

fn key(generation: u64, codes: &[&str]) -> HiddenSceneKey {
    HiddenSceneKey::new(UnderlayID::new("map"), generation, HiddenSceneKind::Outside, &codes.iter().map(|code| (*code).to_owned()).collect())
}

#[test]
fn a_hidden_scene_stands_in_only_for_the_same_generation_and_each_slot_keeps_two() {
    let mut store: HiddenSceneStore<&str> = HiddenSceneStore::default();
    assert!(store.fallback(&key(1, &["403.0"])).is_none());
    assert!(store.request(&key(1, &["403.0"])));
    assert!(!store.request(&key(1, &["403.0"])));
    assert!(store.is_building());
    store.finish(&key(1, &["403.0"]), Some("first"), 1);
    assert!(!store.is_building());
    assert_eq!(store.shown_key(&key(1, &[]).slot()), Some(&key(1, &["403.0"])));
    assert_eq!(store.fallback(&key(1, &["406.0"])), Some(&key(1, &["403.0"])));
    assert_eq!(store.fallback(&key(2, &["403.0"])), None);

    store.finish(&key(1, &["406.0"]), Some("second"), 1);
    assert_eq!(store.shown_key(&key(1, &[]).slot()), Some(&key(1, &["403.0"])), "a finished scene is shown only in an empty slot");
    store.show(&key(1, &["406.0"]));
    store.finish(&key(1, &["505.0"]), Some("third"), 1);
    store.show(&key(1, &["505.0"]));
    assert_eq!(store.scene(&key(1, &["403.0"])), None);
    assert_eq!(store.scene(&key(1, &["406.0"])), Some(&"second"));
    assert_eq!(store.scene(&key(1, &["505.0"])), Some(&"third"));

    store.finish(&key(1, &["601.0"]), Some("stale"), 2);
    assert_eq!(store.scene(&key(1, &["601.0"])), None);
    store.finish(&key(2, &["601.0"]), None, 2);
    assert_eq!(store.scene(&key(2, &["601.0"])), None);
}

#[test]
fn the_hidden_scene_key_treats_canonically_equivalent_codes_as_one_and_sorts_them_by_their_nfc_bytes() {
    let decomposed = "e\u{301}.0";
    let composed = "\u{e9}.0";
    assert_eq!(key(1, &[decomposed]), key(1, &[composed]));
    assert_eq!(key(1, &[decomposed, composed]).codes, vec![composed.to_owned()]);
    assert_eq!(key(1, &["b", composed, "a"]).codes, vec!["a".to_owned(), "b".to_owned(), composed.to_owned()]);
}

fn manual_georeferencing() -> Georeferencing {
    Georeferencing {
        mode: GeoreferenceMode::Manual,
        manual_points: vec![
            GeoreferencePoint { id: omstr_model::georeferencing::GeoreferencePointID::new("geo-1"), map: point(10.0, -110.0), latitude: 62.85, longitude: 27.6 },
            GeoreferencePoint { id: omstr_model::georeferencing::GeoreferencePointID::new("geo-2"), map: point(110.0, -10.0), latitude: 62.8512, longitude: 27.6031 },
        ],
    }
}

#[test]
fn without_a_printed_area_the_white_is_empty_and_only_the_whole_map_north_lines_appear() {
    let mut canvas = Canvas::open_scene("white-window-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let event = canvas.state.event().clone();
    let course = canvas.state.course().expect("course A").clone();
    let mask = make_canvas_mask(&event, &course, None).expect("a mask without a printed area");
    assert!(mask.white.is_empty());
    assert!(!mask.hides());
    let framed = make_canvas_mask(&event, &course, Some(Rect::new(0.0, -120.0, 120.0, 120.0))).expect("a mask");
    assert!(framed.hides());
    assert_eq!(mask.opacity, framed.opacity);

    for reference in [NorthAngleReference::MapUp, NorthAngleReference::TrueNorth] {
        let mut whole = event.clone();
        whole.drawn_north_lines.extent = DrawnNorthLineExtent::WholeMap;
        whole.drawn_north_lines.angle_reference = reference;
        whole.georeferencing = manual_georeferencing();
        let drawn = drawn_north_line_painting(&whole, &course, None, Some(&mask), false).expect("whole-map north lines");
        assert!(drawn.lines.is_empty());
        assert!(drawn.clip.is_none());
        let mut inside = whole.clone();
        inside.drawn_north_lines.extent = DrawnNorthLineExtent::WhiteArea;
        assert!(drawn_north_line_painting(&inside, &course, None, Some(&mask), false).is_none());
    }
    let mut unreferenced = event.clone();
    unreferenced.drawn_north_lines.extent = DrawnNorthLineExtent::WholeMap;
    unreferenced.drawn_north_lines.angle_reference = NorthAngleReference::TrueNorth;
    unreferenced.georeferencing = Default::default();
    assert!(drawn_north_line_painting(&unreferenced, &course, None, Some(&mask), false).is_none());
}

#[test]
fn the_label_background_keys_its_maps_by_the_hidden_symbols_and_ignores_their_ink() {
    let canvas = Canvas::open_scene("ocad-insert-course-A");
    let event = canvas.state.event();
    let page = event.print_page(event.course(&CourseID::new("A")).expect("course A")).expect("a page");
    let id = canvas.underlay_id();
    let hidden = |codes: &[&str]| BTreeMap::from([(id.clone(), codes.iter().map(|code| (*code).to_owned()).collect::<BTreeSet<String>>())]);
    assert_ne!(map_key(&page, &BTreeMap::new()), map_key(&page, &hidden(&["403.0"])));
    assert_eq!(map_key(&page, &BTreeMap::new()), map_key(&page, &hidden(&[])));
    assert_ne!(map_key(&page, &hidden(&["403.0"])), map_key(&page, &hidden(&["406.0"])));

    let underlays: Vec<_> = event.underlays.iter().collect();
    let key = LabelBackgroundKey::new(&underlays);
    assert!(key.serves(&underlays));
    let mut moved = event.underlays[0].clone();
    moved.content_hash = Some("another".to_owned());
    assert!(!key.serves(&[&moved]));
    assert!(!key.serves(&[]));
}

#[test]
fn the_canvas_white_is_the_mask_white_and_stays_off_without_one() {
    let mut canvas = Canvas::open_scene("white-window-100-ocad-insert");
    canvas.show(Some("A"), CourseDisplay::Variation);
    let white = canvas.white().expect("the white");
    assert_eq!(white.opacity, 1.0);
    assert_eq!(Some(&white.area), canvas.cache.mask().map(|mask| &mask.white));
    let mut plain = Canvas::open_scene("ocad-insert-course-A");
    plain.show(Some("A"), CourseDisplay::Variation);
    assert!(plain.white().is_none());
}

fn stage_three_event() -> Event {
    let mut event = Event::new("Stage three", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0), (90.0, -30.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), ControlKind::Control, point(*x, *y)))
        .collect();
    let mut leg = Leg::new(LegID::new("leg"), ControlID::new("c1"), ControlID::new("c2"));
    leg.shape = vec![LegSegment { bend: Some(point(40.0, -36.0)), ..LegSegment::default() }, LegSegment::default()];
    let mut course = Course::new(CourseID::new("plain"), "Plain", 10000);
    course.elements = (0..5).map(|index| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("cc{index}")), ControlID::new(format!("c{index}"))))).collect();
    course.legs = vec![leg];
    course.print_area = Some(MapRect::new(0.0, -60.0, 100.0, 0.0));
    course.mask = Some(CourseMask {
        sections: vec![MaskSection::new(MaskSectionID::new("k"), CourseControlID::new("cc0"), CourseControlID::new("cc3"), MaskStyle::Corridor)],
        ..CourseMask::default()
    });
    event.courses = vec![course];
    event
}

fn press(at: MapPoint) -> PressInput {
    PressInput::new(at, 4.0 / 6.0)
}

#[test]
fn bending_a_leg_in_stage_three_caps_the_white_at_half_and_only_a_new_white_moves_its_generation() {
    let mut state = DocumentState::new(stage_three_event(), counting_ids());
    state.set_course_id(Some(CourseID::new("plain")));
    state.enter(Stage::WhiteAndSpecial);
    state.set_tool(Tool::Select);
    let mut cache: CanvasCache<()> = CanvasCache::default();
    cache.refresh(&state);
    let full = cache.white(&state).expect("the white").opacity;
    assert!(full > 0.5);
    state.press_down(&press(point(45.0, -33.0)));
    state.press_up();
    let generation = cache.mask_generation();

    state.press_down(&press(point(40.0, -36.0)));
    for y in 37..=44 {
        state.press_moved(point(40.0, -(y as f64)));
    }
    cache.refresh(&state);
    assert!(state.lightens_white());
    assert!(cache.white(&state).expect("the white").opacity <= 0.5);
    assert!(cache.mask_generation() > generation);
    let dragged = cache.mask_generation();
    cache.refresh(&state);
    assert_eq!(cache.mask_generation(), dragged);

    state.press_up();
    cache.refresh(&state);
    assert!(!state.lightens_white());
    assert_eq!(cache.white(&state).expect("the white").opacity, full);
    assert_eq!(cache.mask_generation(), dragged, "lifting the cap alone keeps the white");
}
