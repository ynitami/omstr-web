use std::collections::HashMap;

use omstr_edit::document_state::DocumentState;
use omstr_edit::picking::CourseDisplay;
use omstr_edit::map_press::PressInput;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_export::canvas_hits::{canvas_press_input, hover_target, later_stage_hits, CanvasHitSources};
use omstr_export::canvas_scene::{custom_painting, CanvasCache, CanvasWhite, LayerContent, TileBlend, TileLayer, TileWhitening, UnderlayScene};
use omstr_export::course_painter::{course_marks, purple};
use omstr_export::custom_painting::PieceShape;
use omstr_export::hidden_scenes::HiddenSceneKey;
use omstr_export::mark::MarkShape;
use omstr_model::symbology::PurpleLayer;
use omstr_model::event::PurpleBlend;
use omstr_export::canvas_tags::{map_window_tags, split_tags, BundledTagFont};
use omstr_edit::map_press::Gesture;
use omstr_export::canvas_overlay::{canvas_overlay, FillRule, MovedGapEnd, OverlayInputs, OverlayItem, OverlayPart, OverlayStroke, Rgba, HIGHLIGHT, PRINT_AREA_BORDER, PRINT_AREA_DASH};
use omstr_export::paper_notice_tags::paper_notice_tags;
use omstr_edit::sheet_notices::{sheet_notices_with, SheetNotice, SheetNoticeContext};
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_symbolize::omstr_path::Path;
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_export::mark::{Blend, Mark};
use omstr_model::course_layout::LayoutOwner;
use omstr_edit::mask_editing::set_white_opacity;
use omstr_model::event::{ControlKind, CourseID, Event, UnderlayID, UnderlayKind};
use omstr_model::primitives::{AffineTransform2D, MapPoint, MapRect};
use omstr_model::project_format::ProjectFormat;
use omstr_ocad::OcadFile;
use omstr_symbolize::map_scene::winding;
use omstr_symbolize::omstr_path::Rect;
use omstr_symbolize::scene_mesh::triangles;
use omstr_text::FontLibrary;
use omstr_underlay::{native_bounds, reference_bounds, NativeSize};
use serde_json::{json, Value};
use omstr_edit::document_state::RandomBytes;
use overlay_json::overlay_json;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::canvas_scenes::{area_triangles, hidden_kind_name, whole_scene_name};
use crate::dock::DockChoices;

macro_rules! sheet_context {
    ($session:expr) => {
        omstr_edit::sheet_notices::SheetNoticeContext {
            library: &$session.fonts,
            measures: &omstr_model::sheet_title::TitleMeasures::BUNDLED,
            catalog: omstr_model::symbology::CourseSymbolCatalog::isom2017_2(),
        }
    };
}

pub mod card;
pub mod course_pages;
pub mod custom_page;
pub mod descriptions;
pub mod editor;
pub mod class_page;
pub mod findings_page;
pub mod fork_page;
pub mod georeference_page;
pub mod pages;
pub mod underlay_page;
pub mod white_page;
pub mod map_symbols_page;
pub mod map_scale;
pub mod north_lines_page;
pub mod print_area_page;
mod printed_page;
pub mod sheets_page;
pub mod splits_page;
mod overlay_json;
mod probe;
pub mod status;
pub mod views;

pub use probe::CanvasProbe;

pub fn counting_ids() -> RandomBytes {
    let mut next = 0u128;
    Box::new(move || {
        next += 1;
        next.to_be_bytes()
    })
}

fn crypto_ids() -> Result<RandomBytes, JsError> {
    let unreachable = |what: &str| JsError::new(&format!("乱数の口が無い: {what}"));
    let crypto = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("crypto")).map_err(|_| unreachable("crypto"))?;
    let fill: js_sys::Function =
        js_sys::Reflect::get(&crypto, &JsValue::from_str("getRandomValues")).map_err(|_| unreachable("getRandomValues"))?.dyn_into().map_err(|_| unreachable("getRandomValues"))?;
    Ok(Box::new(move || {
        let bytes = js_sys::Uint8Array::new_with_length(16);
        fill.call1(&crypto, &bytes).expect("crypto.getRandomValues fills 16 bytes");
        let mut out = [0u8; 16];
        bytes.copy_to(&mut out);
        out
    }))
}

pub(crate) fn decoded(project: &[u8]) -> Result<Event, JsError> {
    ProjectFormat::decode(project).map_err(|error| JsError::new(&format!("文書を読めない: {error:?}")))
}

fn rect_json(rect: &Rect) -> Value {
    json!([rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()])
}

const MARQUEE_DASH: [f64; 2] = [4.0, 3.0];
const MARQUEE_FILL: Rgba = HIGHLIGHT.with_alpha(0.08);

fn drag_box(gesture: Option<&Gesture>) -> Option<OverlayItem> {
    let (kind, start, current, fill, stroke) = match gesture? {
        Gesture::Marquee { start, current } => ("marquee-draft", start, current, Some((MARQUEE_FILL, FillRule::Winding)), OverlayStroke { color: HIGHLIGHT, width: 1.0, dash: MARQUEE_DASH.to_vec(), round: false }),
        Gesture::PrintArea { start, current } => ("print-area-draft", start, current, None, OverlayStroke { color: PRINT_AREA_BORDER, width: 1.0, dash: PRINT_AREA_DASH.to_vec(), round: false }),
        _ => return None,
    };
    let mut path = Path::new();
    path.add_rect(Rect::new(start.x.min(current.x), start.y.min(current.y), (current.x - start.x).abs(), (current.y - start.y).abs()));
    Some(OverlayItem { kind, parts: vec![OverlayPart::Map(path)], fill, stroke: Some(stroke), clip_out: Vec::new() })
}

fn stage_of(number: u32) -> Result<Stage, JsError> {
    match number {
        1 => Ok(Stage::Map),
        2 => Ok(Stage::Course),
        3 => Ok(Stage::WhiteAndSpecial),
        4 => Ok(Stage::Output),
        _ => Err(JsError::new(&format!("段階 {number} は無い"))),
    }
}

fn blend_name(blend: TileBlend) -> &'static str {
    match blend {
        TileBlend::Normal => "normal",
        TileBlend::Multiply => "multiply",
    }
}

fn whitening_name(whitening: TileWhitening) -> &'static str {
    match whitening {
        TileWhitening::None => "none",
        TileWhitening::DimmedInWhite => "dimmedInWhite",
        TileWhitening::OnlyInWhite => "onlyInWhite",
        TileWhitening::OutsideWhite => "outsideWhite",
    }
}

fn hidden_request(key: &HiddenSceneKey) -> Value {
    json!({ "kind": "hidden", "hiddenKind": hidden_kind_name(key.kind), "generation": key.generation, "codes": key.codes })
}

fn hidden_name(key: &HiddenSceneKey) -> String {
    format!("{}:{}:{}:{}", key.underlay.raw_value(), hidden_kind_name(key.kind), key.generation, key.codes.join(","))
}

fn scene_json(event: &Event, underlay: &UnderlayID, scene: &UnderlayScene) -> Value {
    match scene {
        UnderlayScene::Whole => {
            let to_reference = event.underlay(underlay).map_or(AffineTransform2D::IDENTITY, |found| found.to_reference);
            json!({ "name": whole_scene_name(underlay, &to_reference), "request": { "kind": "whole" } })
        }
        UnderlayScene::Hidden(key) => json!({ "name": hidden_name(key), "request": hidden_request(key) }),
        UnderlayScene::NorthLines { generation, choice } => json!({
            "name": format!("{}:north:{generation}:{choice:?}", underlay.raw_value()),
            "request": { "kind": "northLines", "generation": generation },
        }),
    }
}

fn layer_json(event: &Event, layer: &TileLayer) -> Value {
    let content = match &layer.content {
        LayerContent::Underlay { underlay, scene, positions } => json!({
            "kind": "underlay",
            "underlay": underlay.raw_value(),
            "scene": scene_json(event, underlay, scene),
            "positions": positions.as_ref().map(|range| json!([range.start, range.end])),
        }),
        LayerContent::Marks(marks) => json!({ "kind": "marks", "count": marks.len() }),
    };
    json!({
        "id": layer.id,
        "generation": layer.generation,
        "extent": layer.extent.as_ref().map(rect_json),
        "opacity": layer.opacity,
        "blend": blend_name(layer.blend),
        "whitening": whitening_name(layer.whitening),
        "clips": layer.clip.is_some(),
        "content": content,
    })
}

#[wasm_bindgen]
pub struct MarkMesh {
    vertices: Vec<f32>,
    ranges: Vec<u32>,
    colors: Vec<f32>,
    multiplies: Vec<u8>,
}

#[wasm_bindgen]
impl MarkMesh {
    pub fn vertices(&self) -> js_sys::Float32Array {
        js_sys::Float32Array::from(self.vertices.as_slice())
    }

    pub fn ranges(&self) -> Vec<u32> {
        self.ranges.clone()
    }

    pub fn colors(&self) -> Vec<f32> {
        self.colors.clone()
    }

    pub fn multiplies(&self) -> Vec<u8> {
        self.multiplies.clone()
    }
}

impl MarkMesh {
    pub fn triangle_vertices(&self) -> &[f32] {
        &self.vertices
    }
}

fn is_text(mark: &Mark) -> bool {
    matches!(mark.shape, MarkShape::Text(_))
}

pub fn mark_mesh(marks: &[Mark], fonts: &FontLibrary) -> MarkMesh {
    let mut mesh = MarkMesh { vertices: Vec::new(), ranges: Vec::new(), colors: Vec::new(), multiplies: Vec::new() };
    for mark in marks {
        let first = (mesh.vertices.len() / 2) as u32;
        for triangle in triangles(&mark.ink(fonts).components_separated(winding())) {
            for point in triangle {
                mesh.vertices.extend([point.x as f32, point.y as f32]);
            }
        }
        mesh.ranges.extend([first, (mesh.vertices.len() / 2) as u32 - first]);
        let color = mark.color;
        mesh.colors.extend([color.red as f32, color.green as f32, color.blue as f32, color.alpha as f32]);
        mesh.multiplies.push(u8::from(mark.blend == Blend::Multiply));
    }
    mesh
}

#[wasm_bindgen]
pub struct CanvasSession {
    state: DocumentState,
    cache: CanvasCache<u32>,
    underlays: Vec<LoadedUnderlay>,
    files: HashMap<UnderlayID, OcadFile>,
    native_bounds: HashMap<UnderlayID, MapRect>,
    placements: HashMap<UnderlayID, AffineTransform2D>,
    generations: HashMap<UnderlayID, u64>,
    fonts: FontLibrary,
    layers: Vec<TileLayer>,
    pending: Vec<HiddenSceneKey>,
    menu: Option<editor::OpenMenu>,
    dock_choices: DockChoices,
    hover: Option<status::Hover>,
    pages: pages::PagePlace,
    open_info: Option<String>,
    missing_descriptions: std::collections::HashSet<omstr_model::event::ControlID>,
    underlay_files: HashMap<UnderlayID, omstr_underlay::UnderlayFileState>,
    every_course: Option<omstr_edit::document_state::finding_rows::EveryCourseFindings>,
    hiding_underlay: Option<UnderlayID>,
    map_scale_announced: bool,
    printed_page: Option<printed_page::ScreenPrintedPage>,
    printed_underlays: printed_page::PrintedUnderlays,
}

impl CanvasSession {
    pub fn open(event: Event, ids: RandomBytes) -> CanvasSession {
        let state = DocumentState::new(event, ids);
        let pages = pages::PagePlace::new(state.stage(), state.tool().clone());
        CanvasSession {
            state,
            cache: CanvasCache::default(),
            underlays: Vec::new(),
            files: HashMap::new(),
            native_bounds: HashMap::new(),
            placements: HashMap::new(),
            generations: HashMap::new(),
            fonts: FontLibrary::latin_only(),
            layers: Vec::new(),
            pending: Vec::new(),
            menu: None,
            dock_choices: DockChoices::default(),
            hover: None,
            pages,
            open_info: None,
            missing_descriptions: std::collections::HashSet::new(),
            underlay_files: HashMap::new(),
            every_course: None,
            hiding_underlay: None,
            map_scale_announced: false,
            printed_page: None,
            printed_underlays: printed_page::PrintedUnderlays::default(),
        }
    }

    pub fn state(&self) -> &DocumentState {
        &self.state
    }

    pub fn canvas_white(&self) -> Option<CanvasWhite> {
        self.cache.white(&self.state)
    }

    fn underlay(&self, id: &str) -> Result<&omstr_model::event::Underlay, JsError> {
        self.state.event().underlays.iter().find(|underlay| underlay.id.raw_value() == id).ok_or_else(|| JsError::new(&format!("下絵 {id} は文書に無い")))
    }

    fn replace_loaded(&mut self, loaded: LoadedUnderlay) {
        match self.underlays.iter_mut().find(|underlay| underlay.id == loaded.id) {
            Some(known) => *known = loaded,
            None => self.underlays.push(loaded),
        }
    }

    fn next_generation(&mut self, id: &UnderlayID) -> u64 {
        let generation = self.generations.entry(id.clone()).or_insert(0);
        *generation += 1;
        *generation
    }

    fn load(&mut self, id: &str) -> Result<(), JsError> {
        let underlay = self.underlay(id)?.clone();
        let native = *self.native_bounds.get(&underlay.id).ok_or_else(|| JsError::new(&format!("下絵 {id} の範囲を知らない")))?;
        let placed = reference_bounds(native, &underlay.to_reference);
        let bounds = Rect::new(placed.min_x, placed.min_y, placed.max_x - placed.min_x, placed.max_y - placed.min_y);
        self.placements.insert(underlay.id.clone(), underlay.to_reference);
        let generation = self.next_generation(&underlay.id);
        let loaded = match self.files.get(&underlay.id) {
            Some(file) => LoadedUnderlay::ocad(&underlay, file, bounds, generation),
            None => LoadedUnderlay::raster(&underlay, bounds, generation),
        };
        self.replace_loaded(loaded);
        Ok(())
    }

    pub(crate) fn underlay_id(&self, id: &str) -> Result<UnderlayID, JsError> {
        Ok(self.underlay(id)?.id.clone())
    }

    pub(crate) fn press_input(&self, x: f64, y: f64, tolerance: f64) -> Result<PressInput, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table_area() };
        canvas_press_input(&self.state, &sources, MapPoint::new(x, y), tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))
    }

    fn course_marks_without_numbers(&self, id: &str) -> Option<Vec<Mark>> {
        let view = self.state.view();
        let layout = view.layout.as_ref()?;
        let items: Vec<_> = match id {
            "course-lower" => layout.items_in(PurpleLayer::Lower),
            "course-upper" => layout.items_in(PurpleLayer::Upper),
            "course" => layout.items.iter().collect(),
            _ => return None,
        };
        Some(course_marks(items.into_iter().filter(|item| !matches!(item.owner, LayoutOwner::Number(_))), purple(), Blend::Normal))
    }

    fn sheet_notices(&self) -> Vec<SheetNotice> {
        let context = SheetNoticeContext { library: &self.fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
        sheet_notices_with(self.state.event(), Some(&self.underlay_north_line_symbols()), &context, &|sheet| self.state.window_layouts(sheet))
    }

    pub(crate) fn hit_report(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table_area() };
        let point = MapPoint::new(x, y);
        let hits = later_stage_hits(&self.state, &sources, point, tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))?;
        Ok(format!("{hits:?}"))
    }

    pub(crate) fn found_hover(&mut self, x: f64, y: f64, tolerance: f64) -> Result<Option<omstr_edit::picking::Selection>, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table_area() };
        hover_target(&mut self.state, &sources, MapPoint::new(x, y), tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))
    }
}

#[wasm_bindgen]
impl CanvasSession {
    #[wasm_bindgen(constructor)]
    pub fn new(project: &[u8]) -> Result<CanvasSession, JsError> {
        Ok(CanvasSession::open(decoded(project)?, crypto_ids()?))
    }

    pub fn use_japanese_fonts(&mut self, regular: Vec<u8>, bold: Vec<u8>) -> Result<(), JsError> {
        self.fonts = FontLibrary::with_japanese(regular, bold).map_err(|error| JsError::new(&format!("{error:?}")))?;
        Ok(())
    }

    pub fn underlays(&self) -> String {
        let list: Vec<Value> = self
            .state
            .event()
            .underlays
            .iter()
            .map(|underlay| {
                json!({
                    "id": underlay.id.raw_value(),
                    "kind": match underlay.kind { UnderlayKind::Ocad => "ocad", UnderlayKind::Pdf => "pdf", UnderlayKind::Image => "image" },
                    "relativePath": underlay.relative_path,
                    "pixelsPerMillimetre": underlay.pixels_per_millimetre,
                    "toReference": [underlay.to_reference.a, underlay.to_reference.b, underlay.to_reference.c, underlay.to_reference.d, underlay.to_reference.tx, underlay.to_reference.ty],
                    "dimPercent": underlay.display.dim_percent,
                    "grayscale": underlay.display.grayscale,
                })
            })
            .collect();
        Value::Array(list).to_string()
    }

    pub fn load_raster_underlay(&mut self, id: &str, width: u32, height: u32) -> Result<Vec<f64>, JsError> {
        let underlay = self.underlay(id)?.clone();
        let native = native_bounds(NativeSize::Image { width, height }, underlay.pixels_per_millimetre);
        self.native_bounds.insert(underlay.id.clone(), native);
        self.load(id)?;
        let placed = reference_bounds(native, &underlay.to_reference);
        Ok(vec![placed.min_x, placed.min_y, placed.max_x, placed.max_y])
    }

    pub fn load_ocad_underlay(&mut self, id: &str, bytes: &[u8], native_bounds: Vec<f64>) -> Result<(), JsError> {
        let underlay_id = self.underlay_id(id)?;
        let file = OcadFile::parse(bytes).map_err(|error| JsError::new(&format!("OCAD を読めない: {error:?}")))?;
        let [min_x, min_y, max_x, max_y] = <[f64; 4]>::try_from(native_bounds).map_err(|_| JsError::new("範囲は 4 つの数"))?;
        self.files.insert(underlay_id.clone(), file);
        self.native_bounds.insert(underlay_id.clone(), MapRect { min_x, min_y, max_x, max_y });
        self.load(id)?;
        self.announce_map_scale_once(&underlay_id);
        Ok(())
    }

    pub fn reload_underlay(&mut self, id: &str) -> Result<(), JsError> {
        self.load(id)
    }

    pub fn underlay_generation(&self, id: &str) -> Result<u64, JsError> {
        let underlay_id = self.underlay_id(id)?;
        Ok(self.underlays.iter().find(|underlay| underlay.id == underlay_id).map_or(0, |underlay| underlay.generation))
    }

    pub fn set_display(&mut self, id: &str, dim_percent: f64, grayscale: bool) -> Result<(), JsError> {
        let underlay_id = self.underlay_id(id)?;
        self.state.set_display(&underlay_id, false, |display| {
            display.dim_percent = dim_percent;
            display.grayscale = grayscale;
        });
        self.after_change();
        Ok(())
    }

    pub fn set_purple_blend(&mut self, id: &str, multiply: bool) -> Result<(), JsError> {
        let underlay_id = self.underlay_id(id)?;
        self.state.set_purple_blend(&underlay_id, if multiply { PurpleBlend::Multiply } else { PurpleBlend::Insert });
        self.after_change();
        Ok(())
    }

    pub fn set_lower_purple_position(&mut self, id: &str, position: Option<i32>) -> Result<(), JsError> {
        let underlay_id = self.underlay_id(id)?;
        self.state.set_lower_purple_position(&underlay_id, position.map(i64::from));
        self.after_change();
        Ok(())
    }

    pub fn project(&self) -> Result<Vec<u8>, JsError> {
        ProjectFormat::encode(self.state.event()).map_err(|error| JsError::new(&format!("文書を書けない: {error:?}")))
    }

    pub fn show(&mut self, course: Option<String>, overview: bool) {
        self.state.set_course_id(course.map(CourseID::new));
        self.state.set_course_display(if overview { CourseDisplay::Overview } else { CourseDisplay::Variation });
        self.cache.refresh(&self.state);
    }

    pub fn set_stage(&mut self, stage: u32) -> Result<(), JsError> {
        self.state.set_stage(stage_of(stage)?);
        self.cache.refresh(&self.state);
        Ok(())
    }

    pub fn use_print_area_tool(&mut self, on: bool) {
        self.state.set_tool(if on { Tool::PrintArea } else { Tool::Select });
        self.cache.refresh(&self.state);
    }

    pub fn use_add_tool(&mut self, kind: &str) -> Result<(), JsError> {
        let kind = match kind {
            "start" => ControlKind::Start,
            "control" => ControlKind::Control,
            "finish" => ControlKind::Finish,
            other => return Err(JsError::new(&format!("置く物 {other} は知らない"))),
        };
        self.state.set_tool(Tool::Add(kind));
        self.cache.refresh(&self.state);
        Ok(())
    }

    pub fn refresh(&mut self) {
        self.cache.refresh(&self.state);
    }

    pub fn layers(&mut self) -> String {
        let made = self.cache.layers(&self.state, &self.underlays, &self.fonts);
        for key in made.requests {
            if !self.pending.contains(&key) {
                self.pending.push(key);
            }
        }
        self.layers = made.layers;
        let event = self.state.event();
        Value::Array(self.layers.iter().map(|layer| layer_json(event, layer)).collect()).to_string()
    }

    pub fn hidden_scene_requests(&self) -> usize {
        self.pending.len()
    }

    pub fn pending_scenes(&self) -> String {
        Value::Array(self.pending.iter().map(|key| json!({ "underlay": key.underlay.raw_value(), "name": hidden_name(key), "request": hidden_request(key) })).collect()).to_string()
    }

    pub fn finish_scene(&mut self, name: &str, built: bool) -> Result<(), JsError> {
        let at = self.pending.iter().position(|key| hidden_name(key) == name).ok_or_else(|| JsError::new(&format!("場面 {name} は頼んでいない")))?;
        let key = self.pending.remove(at);
        self.cache.finish_hidden_scene(&key, built.then_some(0), &self.underlays);
        Ok(())
    }

    pub fn is_building_hidden_symbols(&self) -> bool {
        self.cache.is_building_hidden_symbols()
    }

    pub fn layer_marks(&self, id: &str, without_text: bool) -> Result<MarkMesh, JsError> {
        let layer = self.layers.iter().find(|layer| layer.id == id).ok_or_else(|| JsError::new(&format!("層 {id} は無い")))?;
        let LayerContent::Marks(marks) = &layer.content else { return Err(JsError::new(&format!("層 {id} は下絵の層"))) };
        if !without_text {
            return Ok(mark_mesh(marks, &self.fonts));
        }
        let kept = self.course_marks_without_numbers(id).unwrap_or_else(|| marks.iter().filter(|mark| !is_text(mark)).cloned().collect());
        Ok(mark_mesh(&kept, &self.fonts))
    }

    pub fn layer_clip_triangles(&self, id: &str) -> Result<js_sys::Float32Array, JsError> {
        let layer = self.layers.iter().find(|layer| layer.id == id).ok_or_else(|| JsError::new(&format!("層 {id} は無い")))?;
        let clip = layer.clip.as_ref().ok_or_else(|| JsError::new(&format!("層 {id} は切り抜かない")))?;
        Ok(js_sys::Float32Array::from(area_triangles(clip).as_slice()))
    }

    pub fn white(&self) -> String {
        let Some(white) = self.cache.white(&self.state) else { return Value::Null.to_string() };
        json!({
            "opacity": white.opacity,
            "generation": white.generation,
            "change": white.change.as_ref().map(|change| json!({ "since": change.since, "bounds": change.bounds.as_ref().map(rect_json) })),
            "bounds": white.area.bounding_box().as_ref().map(rect_json),
        })
        .to_string()
    }

    pub fn white_triangles(&self) -> js_sys::Float32Array {
        let triangles = self.cache.white(&self.state).map(|white| area_triangles(&white.area)).unwrap_or_default();
        js_sys::Float32Array::from(triangles.as_slice())
    }

    pub(crate) fn edited(&mut self, edit: impl FnOnce(&mut Event) -> Result<(), String>) -> Result<(), JsError> {
        let mut event = self.state.event().clone();
        edit(&mut event).map_err(|error| JsError::new(&error))?;
        self.state.replace_without_undo(event);
        self.cache.refresh(&self.state);
        Ok(())
    }

    pub fn set_white_opacity(&mut self, course: &str, percent: f64) -> Result<(), JsError> {
        self.edited(|event| set_white_opacity(event, percent, &CourseID::new(course)).map_err(|error| format!("{error:?}")))
    }

    pub fn custom_missing_glyphs(&self) -> usize {
        custom_painting(&self.state, &self.fonts).missing_glyphs
    }

    pub fn custom_texts(&self) -> String {
        let custom = custom_painting(&self.state, &self.fonts);
        let texts: Vec<Value> = custom
            .pieces
            .iter()
            .filter_map(|piece| match &piece.shape {
                PieceShape::Text(text) => Some(json!({
                    "object": piece.object.raw_value(),
                    "anchor": [text.anchor.x, text.anchor.y],
                    "alignmentFactor": text.alignment_factor,
                    "lineSpacing": text.line_spacing,
                    "rotationDegrees": text.rotation_degrees,
                    "color": [piece.color.red, piece.color.green, piece.color.blue, piece.color.alpha],
                    "lines": text.lines.iter().map(|line| json!({ "width": line.width(), "size": line.layout.size, "glyphs": line.layout.glyphs.len() })).collect::<Vec<_>>(),
                })),
                _ => None,
            })
            .collect();
        Value::Array(texts).to_string()
    }

    pub fn press_down(&mut self, x: f64, y: f64, tolerance: f64) -> Result<(), JsError> {
        let input = self.press_input(x, y, tolerance)?;
        self.state.press_down(&input);
        Ok(())
    }

    pub fn press_moved(&mut self, x: f64, y: f64) {
        self.state.press_moved(MapPoint::new(x, y));
        self.cache.update_canvas_mask(&self.state);
    }

    pub fn lightens_white(&self) -> bool {
        self.state.lightens_white()
    }

    pub fn number_boxes(&self) -> Vec<f64> {
        let view = self.state.view();
        let Some(layout) = view.layout.as_ref() else { return Vec::new() };
        layout
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| matches!(item.owner, LayoutOwner::Number(_)))
            .filter_map(|(index, item)| item.bounding_box().map(|rect| [index as f64, rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()]))
            .flatten()
            .collect()
    }

    pub fn window_tags(&self, points_per_mm: f64) -> Result<String, JsError> {
        let tags = map_window_tags(&self.state, &BundledTagFont(&self.fonts), points_per_mm).map_err(|missing| JsError::new(&format!("{missing:?}")))?;
        Ok(Value::Array(tags.iter().map(|tag| json!({ "text": tag.text, "rect": rect_json(&tag.rect), "selected": tag.selected })).collect()).to_string())
    }

    pub fn split_tags(&self, points_per_mm: f64) -> Result<String, JsError> {
        let tags = split_tags(&self.state, &BundledTagFont(&self.fonts), points_per_mm).map_err(|missing| JsError::new(&format!("{missing:?}")))?;
        Ok(Value::Array(tags.iter().map(|tag| json!({ "text": tag.text, "rect": rect_json(&tag.rect), "number": tag.number })).collect()).to_string())
    }

    pub fn overlay(&mut self, points_per_mm: f64, viewport: Vec<f64>, hover_at: Vec<f64>) -> Result<String, JsError> {
        let glyphs = |missing| JsError::new(&format!("字形の無い字: {missing:?}"));
        let custom = custom_painting(&self.state, &self.fonts);
        let hover = match hover_at.as_slice() {
            [x, y] if !self.state.is_paper() => {
                let measure = BundledTagFont(&self.fonts);
                let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table_area() };
                hover_target(&mut self.state, &sources, MapPoint::new(*x, *y), 4.0 / points_per_mm).map_err(glyphs)?
            }
            _ => {
                self.state.leave_hover();
                None
            }
        };
        let moved_gap_ends: Vec<MovedGapEnd> = self.state.moved_gap_ends().into_iter().map(|(point, angle)| MovedGapEnd { point, angle }).collect();
        let finding_markers = self.finding_markers();
        let notices = self.sheet_notices();
        let [min_x, min_y, max_x, max_y] = viewport.as_slice() else { return Err(JsError::new("見える範囲は 4 つの数")) };
        let inputs = OverlayInputs {
            points_per_mm,
            viewport: Rect::new(*min_x, *min_y, max_x - min_x, max_y - min_y),
            hover: hover.as_ref(),
            finding_markers: &finding_markers,
            moved_gap_ends: &moved_gap_ends,
            custom: &custom,
            fonts: &self.fonts,
            sheet_notices: &notices,
        };
        let mut items = canvas_overlay(&self.state, &inputs).map_err(glyphs)?;
        let (over_map, outline) = self.printed_page_items(points_per_mm);
        let after_frame = items.iter().position(|item| item.kind == "print-frame").map_or(items.len(), |at| at + 1);
        items.splice(after_frame..after_frame, over_map.into_iter().chain(outline));
        items.extend(drag_box(self.state.gesture()));
        Ok(overlay_json(&items))
    }

    pub fn paper_notice_tags(&self, points_per_mm: f64) -> Result<String, JsError> {
        let notices = self.sheet_notices();
        let tags = paper_notice_tags(&self.state, &notices, &self.fonts, &TitleMeasures::BUNDLED, &BundledTagFont(&self.fonts), points_per_mm)
            .map_err(|missing| JsError::new(&format!("{missing:?}")))?;
        Ok(Value::Array(
            tags.iter()
                .map(|tag| json!({ "text": tag.text, "placement": format!("{:?}", tag.placement), "rect": rect_json(&tag.rect), "windowRect": rect_json(&tag.window_rect) }))
                .collect(),
        )
        .to_string())
    }

    pub fn sheets(&self) -> String {
        Value::Array(
            self.state
                .event()
                .sheets
                .iter()
                .map(|sheet| json!({ "id": sheet.id.raw_value(), "windows": sheet.windows.iter().map(|window| window.id.raw_value()).collect::<Vec<_>>() }))
                .collect(),
        )
        .to_string()
    }

    pub fn show_paper(&mut self, sheet: &str, window: Option<String>) {
        let window = window.map(SheetWindowID::new);
        self.state.show_paper(&SheetID::new(sheet), window.as_ref());
    }

    pub fn show_map_view(&mut self) {
        self.state.show_map_view();
    }

    pub fn is_paper(&self) -> bool {
        self.state.is_paper()
    }

    pub fn select_window(&mut self, sheet: &str, window: Option<String>) {
        let window = window.map(SheetWindowID::new);
        self.state.select_window(window.as_ref(), Some(&SheetID::new(sheet)), omstr_edit::document_state::pages::SidebarPage::Sheets);
    }
}
