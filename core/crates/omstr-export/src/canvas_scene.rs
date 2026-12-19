use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

use omstr_edit::custom_editing::CustomLayersReading;
use omstr_edit::document_state::DocumentState;
use omstr_edit::north_line_rules::shown_course;
use omstr_edit::press_rules::Stage;
use omstr_edit::swift_text::canonical;
use omstr_edit::symbol_hiding_editing::{plan, StagePlanInput};
use omstr_model::course_layout::{CourseLayout, LayoutItem};
use omstr_model::custom_objects::LayerTier;
use omstr_model::paper_frame::PaperFrameSource;
use omstr_model::event::{Course, Event, UnderlayID};
use omstr_model::north_line_omission::DrawnNorthLineRules;
use omstr_model::north_lines::{DrawnNorthLineExtent, NorthLineSymbols, PurpleSide};
use omstr_model::symbol_hiding_rules::SymbolHidingPlan;
use omstr_model::symbology::{CourseSymbolCatalog, PurpleLayer};
use omstr_path::{Path, Rect};
use omstr_text::FontLibrary;

use crate::composer::{above_purple_positions, below_purple_positions, purple_mode, PurpleMode};
use crate::course_painter::{course_marks, purple};
use crate::custom_painting::CustomObjectPainting;
use crate::drawn_north_lines::{north_direction, DrawnNorthLinePainting};
use crate::hidden_scenes::{HiddenSceneKey, HiddenSceneKind, HiddenSceneStore};
use crate::loaded_underlay::LoadedUnderlay;
use crate::mark::{Blend, Mark, PaintColor};
use crate::mask_painting::MaskPainting;
use crate::north_line_choice::{north_line_codes, north_line_symbols};

pub const OTHER_STAGE_OPACITY: f32 = 0.4;
pub const REGISTERING_OPACITY: f32 = 0.5;
pub const LIGHTENED_WHITE_OPACITY: f64 = 0.5;
pub const COURSE_EXTENT_MARGIN: f64 = 2.0;
pub const NULL_FRAME: Rect = Rect { x: f64::INFINITY, y: f64::INFINITY, width: 0.0, height: 0.0 };

pub const LAYER_TIERS: [LayerTier; 4] = [LayerTier::BelowUnderlay, LayerTier::BetweenUnderlayBands, LayerTier::AboveUnderlayBelowUpperPurple, LayerTier::Top];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileBlend {
    Normal,
    Multiply,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileWhitening {
    None,
    DimmedInWhite,
    OnlyInWhite,
    OutsideWhite,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnderlayScene {
    Whole,
    Hidden(HiddenSceneKey),
    NorthLines { generation: u64, choice: NorthLineSymbols },
}

#[derive(Clone, Debug, PartialEq)]
pub enum LayerContent {
    Underlay { underlay: UnderlayID, scene: UnderlayScene, positions: Option<Range<i64>> },
    Marks(Vec<Mark>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TileLayer {
    pub id: String,
    pub generation: u64,
    pub extent: Option<Rect>,
    pub opacity: f32,
    pub blend: TileBlend,
    pub whitening: TileWhitening,
    pub clip: Option<Path>,
    pub content: LayerContent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasWhiteChange {
    pub since: u64,
    pub bounds: Option<Rect>,
}

impl CanvasWhiteChange {
    pub fn between(since: u64, old: Option<&MaskPainting>, new: Option<&MaskPainting>) -> CanvasWhiteChange {
        let bounds = match (old, new) {
            (Some(old), Some(new)) if old.opacity == new.opacity => old.white.fill_difference_bounds(&new.white),
            _ => None,
        };
        CanvasWhiteChange { since, bounds }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasWhite {
    pub area: Path,
    pub opacity: f32,
    pub generation: u64,
    pub change: Option<CanvasWhiteChange>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawnLayer {
    pub painting: DrawnNorthLinePainting,
    pub layer: TileLayer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasLayers {
    pub layers: Vec<TileLayer>,
    pub requests: Vec<HiddenSceneKey>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LayerGeneration {
    content: String,
    generation: u64,
}

pub fn canvas_mask_course(state: &DocumentState) -> Option<Course> {
    let view = state.view();
    if view.shows_overview {
        None
    } else {
        view.shown_course
    }
}

pub fn canvas_print_area(state: &DocumentState) -> Option<Option<Rect>> {
    let course = state.course()?;
    Some(match state.paper_frame() {
        Some(frame) if frame.source != PaperFrameSource::Unmatched => Some(frame.rect),
        _ => state.print_page(course).and_then(|page| page.printed_area),
    })
}

pub fn canvas_hiding_course(state: &DocumentState) -> Option<Course> {
    state.view().shown_course.or_else(|| state.course().cloned())
}

pub fn make_canvas_mask(event: &Event, course: &Course, frame: Option<Rect>) -> Option<MaskPainting> {
    match frame {
        Some(frame) => MaskPainting::make(event, course, frame, None),
        None => MaskPainting::make(event, course, Rect::new(0.0, 0.0, 0.0, 0.0), None).map(|mask| MaskPainting { white: Path::new(), ..mask }),
    }
}

pub fn drawn_north_line_painting(event: &Event, course: &Course, frame: Option<Rect>, mask: Option<&MaskPainting>, underlays_have_north_lines: bool) -> Option<DrawnNorthLinePainting> {
    if let Some(frame) = frame {
        return DrawnNorthLinePainting::make(event, course, frame, mask, underlays_have_north_lines);
    }
    let settings = &event.drawn_north_lines;
    if !DrawnNorthLineRules::appear(event, course, mask.is_some_and(MaskPainting::hides), underlays_have_north_lines) {
        return None;
    }
    let catalog = CourseSymbolCatalog::isom2017_2();
    let spacing = settings.spacing.map_millimetres(event.map_scale, course.print_scale, course.symbol_size_percent, catalog);
    if !(spacing > 0.0) {
        return None;
    }
    north_direction(event, NULL_FRAME)?;
    Some(DrawnNorthLinePainting {
        lines: Path::new(),
        clip: if settings.extent == DrawnNorthLineExtent::WholeMap { None } else { mask.map(|mask| mask.white.clone()) },
        width: settings.line_width.map_millimetres(event.map_scale, course.print_scale, course.symbol_size_percent, catalog),
        color: PaintColor::opaque(settings.color.red, settings.color.green, settings.color.blue),
        purple_side: settings.purple_side,
    })
}

pub fn custom_painting(state: &DocumentState, fonts: &FontLibrary) -> CustomObjectPainting {
    let event = state.event();
    let course = state.course();
    CustomObjectPainting::make(&event.custom, course.map(|course| &course.id), event.map_scale, course.map_or(event.map_scale, |course| course.print_scale), fonts)
}

fn course_extent(layout: Option<&CourseLayout>) -> Option<Rect> {
    let union = layout?.items.iter().filter_map(LayoutItem::bounding_box).reduce(|a, b| a.union(&b))?;
    Some(union.inset_by(-COURSE_EXTENT_MARGIN, -COURSE_EXTENT_MARGIN))
}

fn same_codes(a: &HashSet<String>, b: &HashSet<String>) -> bool {
    let canonical_set = |codes: &HashSet<String>| codes.iter().map(|code| canonical(code)).collect::<HashSet<String>>();
    canonical_set(a) == canonical_set(b)
}

fn north_line_choice(event: &Event, underlay: &UnderlayID) -> NorthLineSymbols {
    event.underlays.iter().find(|candidate| &candidate.id == underlay).map(|found| found.north_line_symbols.clone()).unwrap_or(NorthLineSymbols::Automatic)
}

#[derive(Clone, Debug)]
pub struct CanvasCache<S> {
    mask: Option<MaskPainting>,
    mask_generation: u64,
    mask_change: Option<CanvasWhiteChange>,
    layer_generations: HashMap<String, LayerGeneration>,
    hidden: HiddenSceneStore<S>,
    course_generation: u64,
    course_layers: HashMap<String, CourseLayerMarks>,
}

#[derive(Clone, Debug)]
struct CourseLayerMarks {
    generation: u64,
    compared_at: u64,
    marks: Vec<Mark>,
}

impl<S> Default for CanvasCache<S> {
    fn default() -> Self {
        CanvasCache { mask: None, mask_generation: 0, mask_change: None, layer_generations: HashMap::new(), hidden: HiddenSceneStore::default(), course_generation: 0, course_layers: HashMap::new() }
    }
}

impl<S> CanvasCache<S> {
    pub fn mask(&self) -> Option<&MaskPainting> {
        self.mask.as_ref()
    }

    pub fn mask_generation(&self) -> u64 {
        self.mask_generation
    }

    pub fn mask_change(&self) -> Option<&CanvasWhiteChange> {
        self.mask_change.as_ref()
    }

    pub fn course_generation(&self) -> u64 {
        self.course_generation
    }

    pub fn hidden_scenes(&self) -> &HiddenSceneStore<S> {
        &self.hidden
    }

    pub fn layer_content(&self, id: &str) -> Option<&str> {
        self.layer_generations.get(id).map(|known| known.content.as_str())
    }

    pub fn is_building_hidden_symbols(&self) -> bool {
        self.hidden.is_building()
    }

    pub fn refresh(&mut self, state: &DocumentState) {
        self.course_generation += 1;
        self.update_canvas_mask(state);
    }

    pub fn update_canvas_mask(&mut self, state: &DocumentState) {
        let made = canvas_mask_course(state).and_then(|shown| canvas_print_area(state).and_then(|frame| make_canvas_mask(state.event(), &shown, frame)));
        let changed = match (&self.mask, &made) {
            (None, None) => false,
            (Some(old), Some(new)) => old.opacity != new.opacity || old.white != new.white,
            _ => true,
        };
        if changed {
            self.mask_change = Some(CanvasWhiteChange::between(self.mask_generation, self.mask.as_ref(), made.as_ref()));
            self.mask_generation += 1;
        }
        self.mask = made;
    }

    pub fn finish_hidden_scene(&mut self, key: &HiddenSceneKey, scene: Option<S>, underlays: &[LoadedUnderlay]) {
        let current = underlays.iter().find(|underlay| underlay.id == key.underlay).map_or(0, |underlay| underlay.generation);
        self.hidden.finish(key, scene, current);
    }

    pub fn white(&self, state: &DocumentState) -> Option<CanvasWhite> {
        if state.is_paper() {
            return None;
        }
        let mask = self.mask.as_ref().filter(|mask| mask.hides())?;
        let opacity = if state.lightens_white() { mask.opacity.min(LIGHTENED_WHITE_OPACITY) } else { mask.opacity };
        Some(CanvasWhite { area: mask.white.clone(), opacity: opacity as f32, generation: self.mask_generation, change: self.mask_change.clone() })
    }

    fn course_layer_generation(&mut self, id: &str, marks: &[Mark]) -> u64 {
        let course_generation = self.course_generation;
        let known = self.course_layers.get_mut(id);
        if let Some(known) = known {
            if known.compared_at == course_generation || known.marks == marks {
                known.compared_at = course_generation;
                return known.generation;
            }
            let generation = course_generation.max(known.generation + 1);
            *known = CourseLayerMarks { generation, compared_at: course_generation, marks: marks.to_vec() };
            return generation;
        }
        self.course_layers.insert(id.to_owned(), CourseLayerMarks { generation: course_generation, compared_at: course_generation, marks: marks.to_vec() });
        course_generation
    }

    fn layer_generation(&mut self, id: &str, content: String) -> u64 {
        if let Some(known) = self.layer_generations.get(id) {
            if known.content == content {
                return known.generation;
            }
        }
        let next = self.layer_generations.get(id).map_or(0, |known| known.generation) + 1;
        self.layer_generations.insert(id.to_owned(), LayerGeneration { content, generation: next });
        next
    }

    fn hidden_scene(&mut self, underlay: &LoadedUnderlay, kind: HiddenSceneKind, codes: &HashSet<String>, requests: &mut Vec<HiddenSceneKey>) -> Option<HiddenSceneKey> {
        if codes.is_empty() {
            return None;
        }
        let key = HiddenSceneKey::new(underlay.id.clone(), underlay.generation, kind, codes);
        if self.hidden.scene(&key).is_some() {
            self.hidden.show(&key);
            return Some(key);
        }
        if self.hidden.request(&key) {
            requests.push(key.clone());
        }
        self.hidden.fallback(&key).cloned()
    }

    fn symbol_hiding_plan(&self, state: &DocumentState, underlay: &LoadedUnderlay) -> Option<SymbolHidingPlan> {
        if !underlay.is_ocad() {
            return None;
        }
        let course = canvas_hiding_course(state)?;
        let codes = north_line_codes(&north_line_choice(state.event(), &underlay.id), underlay);
        Some(plan(StagePlanInput {
            stage: state.stage(),
            draws_hidden_symbols: state.draws_hidden_symbols(),
            course: &course,
            underlay: &underlay.id,
            symbols: &underlay.symbols,
            north_line_codes: &codes,
            is_overview: canvas_mask_course(state).is_none(),
        }))
    }

    pub fn canvas_hidden_everywhere(&self, state: &DocumentState, underlays: &[LoadedUnderlay]) -> BTreeMap<UnderlayID, BTreeSet<String>> {
        let mut hidden = BTreeMap::new();
        for underlay in underlays {
            let Some(plan) = self.symbol_hiding_plan(state, underlay) else { continue };
            if !plan.outside_white.is_empty() && !hidden.contains_key(&underlay.id) {
                hidden.insert(underlay.id.clone(), plan.outside_white.iter().map(|code| canonical(code)).collect());
            }
        }
        hidden
    }

    pub fn layers(&mut self, state: &DocumentState, underlays: &[LoadedUnderlay], fonts: &FontLibrary) -> CanvasLayers {
        let mut requests = Vec::new();
        if state.is_paper() {
            return CanvasLayers { layers: Vec::new(), requests };
        }
        let event = state.event();
        let registering = state.registration().map(|session| session.underlay.clone());
        let base: Vec<&LoadedUnderlay> = underlays.iter().filter(|underlay| Some(&underlay.id) != registering.as_ref()).collect();
        let view = state.view();
        let layout = view.layout.as_ref();
        let extent = course_extent(layout);
        let whitens = self.mask.as_ref().is_some_and(MaskPainting::hides);
        let has_north_scene = |underlay: &LoadedUnderlay| underlay.is_ocad() && !north_line_symbols(&north_line_choice(event, &underlay.id), underlay).is_empty();
        let underlays_have_north_lines = whitens && base.iter().any(|underlay| has_north_scene(underlay));
        let circle_area = layout.and_then(|layout| layout.whole_map_area(None));
        let plans: HashMap<UnderlayID, SymbolHidingPlan> = base.iter().filter_map(|underlay| self.symbol_hiding_plan(state, underlay).map(|plan| (underlay.id.clone(), plan))).collect();

        let underlay_layers = |cache: &mut CanvasCache<S>, requests: &mut Vec<HiddenSceneKey>, underlay: &LoadedUnderlay, suffix: &str, positions: Option<Range<i64>>| -> Vec<TileLayer> {
            let id = format!("underlay-{}{suffix}", underlay.id.raw_value());
            let plan = plans.get(&underlay.id);
            let outside = cache.hidden_scene(underlay, HiddenSceneKind::Outside, &plan.map(|plan| plan.outside_white.clone()).unwrap_or_default(), requests);
            let content = format!("{} {:?}", underlay.generation, outside.as_ref().map(|key| key.codes.clone()).unwrap_or_default());
            let generation = cache.layer_generation(&id, content);
            let scene_layer = |id: String, generation: u64, scene: UnderlayScene, whitening: TileWhitening| TileLayer {
                id,
                generation,
                extent: Some(underlay.reference_bounds),
                opacity: 1.0,
                blend: TileBlend::Normal,
                whitening,
                clip: None,
                content: LayerContent::Underlay { underlay: underlay.id.clone(), scene, positions: positions.clone() },
            };
            let mut layers = vec![scene_layer(id.clone(), generation, outside.map_or(UnderlayScene::Whole, UnderlayScene::Hidden), TileWhitening::DimmedInWhite)];
            if let (Some(area), Some(inside)) = (circle_area.as_ref(), plan.and_then(|plan| plan.inside_circles.as_ref())) {
                let scene = cache.hidden_scene(underlay, HiddenSceneKind::InsideCircles, inside, requests);
                if inside.is_empty() || scene.is_some() {
                    let circles_id = format!("{id}-circles");
                    let content = format!("{} {:?} {}", underlay.generation, scene.as_ref().map(|key| key.codes.clone()).unwrap_or_default(), cache.course_generation);
                    let generation = cache.layer_generation(&circles_id, content);
                    layers.push(TileLayer {
                        extent: area.bounding_box(),
                        clip: Some(area.clone()),
                        ..scene_layer(circles_id, generation, scene.map_or(UnderlayScene::Whole, UnderlayScene::Hidden), TileWhitening::OutsideWhite)
                    });
                }
            }
            if !whitens {
                return layers;
            }
            if let Some(plan) = plan.filter(|plan| plan.draws_reduced_map_in_white()) {
                let reduced = cache.hidden_scene(underlay, HiddenSceneKind::Reduced, &plan.inside_white, requests);
                if !plan.inside_white.is_empty() && reduced.is_none() {
                    return layers;
                }
                let reduced_id = format!("{id}-reduced");
                let content = format!("{} {:?}", underlay.generation, reduced.as_ref().map(|key| key.codes.clone()).unwrap_or_default());
                let generation = cache.layer_generation(&reduced_id, content);
                layers.push(scene_layer(reduced_id, generation, reduced.map_or(UnderlayScene::Whole, UnderlayScene::Hidden), TileWhitening::OnlyInWhite));
                return layers;
            }
            let choice = north_line_choice(event, &underlay.id);
            let all_north_codes = if underlay.is_ocad() { north_line_codes(&choice, underlay) } else { HashSet::new() };
            let redrawn = plan.map_or_else(|| all_north_codes.clone(), |plan| plan.redrawn_north_lines.clone());
            let north = if same_codes(&redrawn, &all_north_codes) {
                has_north_scene(underlay).then(|| (UnderlayScene::NorthLines { generation: underlay.generation, choice: choice.clone() }, Vec::new()))
            } else {
                cache.hidden_scene(underlay, HiddenSceneKind::NorthLines, &redrawn, requests).map(|key| {
                    let codes = key.codes.clone();
                    (UnderlayScene::Hidden(key), codes)
                })
            };
            if let Some((scene, codes)) = north {
                let north_id = format!("{id}-north");
                let content = format!("{} {:?} {:?}", underlay.generation, choice, codes);
                let generation = cache.layer_generation(&north_id, content);
                layers.push(scene_layer(north_id, generation, scene, TileWhitening::OnlyInWhite));
            }
            layers
        };

        let course_layer = |cache: &mut CanvasCache<S>, id: &str, items: Vec<&LayoutItem>, blend: TileBlend| -> Vec<TileLayer> {
            if items.is_empty() {
                return Vec::new();
            }
            let marks = course_marks(items, purple(), Blend::Normal);
            vec![TileLayer {
                id: id.to_owned(),
                generation: cache.course_layer_generation(id, &marks),
                extent,
                opacity: 1.0,
                blend,
                whitening: TileWhitening::None,
                clip: None,
                content: LayerContent::Marks(marks),
            }]
        };

        let drawn = self.drawn_north_lines(state, underlays_have_north_lines);
        let drawn_layer = |side: PurpleSide| -> Vec<TileLayer> { drawn.iter().filter(|drawn| drawn.painting.purple_side == side).map(|drawn| drawn.layer.clone()).collect() };
        let mut custom = self.custom_layers(state, fonts);
        let mut custom_layer = |tier: LayerTier| -> Vec<TileLayer> { custom.remove(&tier).into_iter().collect() };

        let mut layers = custom_layer(LayerTier::BelowUnderlay);
        let loaded: Vec<LoadedUnderlay> = base.iter().map(|underlay| (*underlay).clone()).collect();
        match purple_mode(&loaded) {
            PurpleMode::Insert { split } => {
                for underlay in base.iter().filter(|underlay| !underlay.supports_purple_insertion()) {
                    layers.extend(underlay_layers(self, &mut requests, underlay, "", None));
                }
                let inserted: Vec<&&LoadedUnderlay> = base.iter().filter(|underlay| underlay.supports_purple_insertion()).collect();
                for underlay in &inserted {
                    layers.extend(underlay_layers(self, &mut requests, underlay, "-below", Some(below_purple_positions(split, underlay.color_table_count))));
                }
                layers.extend(drawn_layer(PurpleSide::BelowPurple));
                layers.extend(custom_layer(LayerTier::BetweenUnderlayBands));
                layers.extend(course_layer(self, "course-lower", layout.map(|layout| layout.items_in(PurpleLayer::Lower)).unwrap_or_default(), TileBlend::Normal));
                for underlay in &inserted {
                    layers.extend(underlay_layers(self, &mut requests, underlay, "-above", Some(above_purple_positions(split, underlay.color_table_count))));
                }
                layers.extend(custom_layer(LayerTier::AboveUnderlayBelowUpperPurple));
                layers.extend(course_layer(self, "course-upper", layout.map(|layout| layout.items_in(PurpleLayer::Upper)).unwrap_or_default(), TileBlend::Normal));
            }
            PurpleMode::MultiplyOnTop => {
                for underlay in &base {
                    layers.extend(underlay_layers(self, &mut requests, underlay, "", None));
                }
                layers.extend(drawn_layer(PurpleSide::BelowPurple));
                layers.extend(custom_layer(LayerTier::BetweenUnderlayBands));
                layers.extend(custom_layer(LayerTier::AboveUnderlayBelowUpperPurple));
                layers.extend(course_layer(self, "course", layout.map(|layout| layout.items.iter().collect()).unwrap_or_default(), TileBlend::Multiply));
            }
        }
        layers.extend(drawn_layer(PurpleSide::AbovePurple));
        layers.extend(custom_layer(LayerTier::Top));
        if let Some(underlay) = registering.and_then(|id| underlays.iter().find(|underlay| underlay.id == id)) {
            layers.push(TileLayer {
                id: format!("underlay-{}-registering", underlay.id.raw_value()),
                generation: underlay.generation,
                extent: Some(underlay.reference_bounds),
                opacity: REGISTERING_OPACITY,
                blend: TileBlend::Normal,
                whitening: TileWhitening::None,
                clip: None,
                content: LayerContent::Underlay { underlay: underlay.id.clone(), scene: UnderlayScene::Whole, positions: None },
            });
        }
        CanvasLayers { layers, requests }
    }

    pub fn custom_layers(&mut self, state: &DocumentState, fonts: &FontLibrary) -> HashMap<LayerTier, TileLayer> {
        let event = state.event();
        let custom = &event.custom;
        let mut layers = HashMap::new();
        if custom.objects.is_empty() {
            return layers;
        }
        let painting = custom_painting(state, fonts);
        let course = state.course();
        let scales = format!("{} {} {}", course.map_or("", |course| course.id.raw_value()), course.map_or(0, |course| course.print_scale), event.map_scale);
        let opacity = if matches!(state.stage(), Stage::Course | Stage::Output) { OTHER_STAGE_OPACITY } else { 1.0 };
        for tier in LAYER_TIERS {
            let pieces = painting.pieces_in(tier);
            if pieces.is_empty() {
                continue;
            }
            let shown: HashSet<_> = pieces.iter().map(|piece| piece.object.clone()).collect();
            let objects: Vec<_> = custom.objects.iter().filter(|object| shown.contains(&object.id)).collect();
            let symbols: HashSet<_> = objects.iter().map(|object| object.symbol.clone()).collect();
            let used: Vec<_> = custom.symbols.iter().filter(|symbol| symbols.contains(&symbol.id)).collect();
            let content = format!("{scales} {:?} {:?} {:?}", custom.colors_in(tier), used, objects);
            let id = format!("custom-{}", tier_name(tier));
            let generation = self.layer_generation(&id, content);
            layers.insert(
                tier,
                TileLayer {
                    id,
                    generation,
                    extent: painting.extent(tier),
                    opacity,
                    blend: TileBlend::Normal,
                    whitening: TileWhitening::None,
                    clip: None,
                    content: LayerContent::Marks(painting.marks(tier)),
                },
            );
        }
        layers
    }

    pub fn drawn_north_lines(&mut self, state: &DocumentState, underlays_have_north_lines: bool) -> Option<DrawnLayer> {
        let masked = canvas_mask_course(state)?;
        let frame = canvas_print_area(state)?;
        let event = state.event();
        let course = shown_course(&masked, state.stage(), state.draws_hidden_symbols());
        let painting = drawn_north_line_painting(event, &course, frame, self.mask.as_ref(), underlays_have_north_lines)?;
        let in_white_only = painting.clip.is_some();
        let unclipped = painting.unclipped();
        let content = format!(
            "{:?} {} {} {} {:?} {}",
            event.drawn_north_lines, event.map_scale, course.print_scale, course.symbol_size_percent, frame, course.omits_north_lines
        );
        let generation = self.layer_generation("drawn-north-lines", content);
        let layer = TileLayer {
            id: "drawn-north-lines".to_owned(),
            generation,
            extent: frame,
            opacity: 1.0,
            blend: TileBlend::Normal,
            whitening: if in_white_only { TileWhitening::OnlyInWhite } else { TileWhitening::None },
            clip: None,
            content: LayerContent::Marks(vec![unclipped.mark()]),
        };
        Some(DrawnLayer { painting, layer })
    }
}

pub fn tier_name(tier: LayerTier) -> &'static str {
    match tier {
        LayerTier::BelowUnderlay => "belowUnderlay",
        LayerTier::BetweenUnderlayBands => "betweenUnderlayBands",
        LayerTier::AboveUnderlayBelowUpperPurple => "aboveUnderlayBelowUpperPurple",
        LayerTier::Top => "top",
    }
}
