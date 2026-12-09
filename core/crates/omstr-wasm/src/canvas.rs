use std::collections::HashMap;

use omstr_edit::document_state::DocumentState;
use omstr_edit::picking::CourseDisplay;
use omstr_edit::map_press::PressInput;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_export::canvas_hits::{canvas_press_input, hover_target, later_stage_hits, CanvasHitSources};
use omstr_export::canvas_scene::{custom_painting, CanvasCache, LayerContent, TileBlend, TileLayer, TileWhitening, UnderlayScene};
use omstr_export::canvas_tags::{map_window_tags, split_tags, BundledTagFont};
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_export::mark::{Blend, Mark};
use omstr_model::course_layout::LayoutOwner;
use omstr_model::event::{CourseID, Event, UnderlayID, UnderlayKind};
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::ProjectFormat;
use omstr_ocad::OcadFile;
use omstr_symbolize::map_scene::{winding, MapScene};
use omstr_symbolize::omstr_path::Rect;
use omstr_symbolize::scene_mesh::triangles;
use omstr_symbolize::symbolizer::Symbolizer;
use omstr_text::FontLibrary;
use omstr_underlay::{native_bounds, reference_bounds, NativeSize};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use crate::MapMesh;

const UNDERLAY_GENERATION: u64 = 1;

fn counting_ids() -> omstr_edit::document_state::RandomBytes {
    let mut next = 0u128;
    Box::new(move || {
        next += 1;
        next.to_be_bytes()
    })
}

fn rect_json(rect: &Rect) -> Value {
    json!([rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()])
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
    }
}

fn scene_json(scene: &UnderlayScene) -> Value {
    match scene {
        UnderlayScene::Whole => json!({ "kind": "whole" }),
        UnderlayScene::Hidden(key) => json!({ "kind": "hidden", "underlay": key.underlay.raw_value(), "generation": key.generation, "codes": key.codes }),
        UnderlayScene::NorthLines { generation, .. } => json!({ "kind": "northLines", "generation": generation }),
    }
}

fn layer_json(layer: &TileLayer) -> Value {
    let content = match &layer.content {
        LayerContent::Underlay { underlay, scene, positions } => json!({
            "kind": "underlay",
            "underlay": underlay.raw_value(),
            "scene": scene_json(scene),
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
    fonts: FontLibrary,
    layers: Vec<TileLayer>,
    requests: usize,
}

impl CanvasSession {
    pub fn open(event: Event) -> CanvasSession {
        CanvasSession {
            state: DocumentState::new(event, counting_ids()),
            cache: CanvasCache::default(),
            underlays: Vec::new(),
            files: HashMap::new(),
            fonts: FontLibrary::latin_only(),
            layers: Vec::new(),
            requests: 0,
        }
    }

    pub fn state(&self) -> &DocumentState {
        &self.state
    }

    fn underlay(&self, id: &str) -> Result<&omstr_model::event::Underlay, JsError> {
        self.state.event().underlays.iter().find(|underlay| underlay.id.raw_value() == id).ok_or_else(|| JsError::new(&format!("下絵 {id} は文書に無い")))
    }

    fn replace_loaded(&mut self, loaded: LoadedUnderlay) {
        self.underlays.retain(|underlay| underlay.id != loaded.id);
        self.underlays.push(loaded);
    }

    fn hit_report(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: None };
        let point = MapPoint::new(x, y);
        let hits = later_stage_hits(&self.state, &sources, point, tolerance).map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))?;
        Ok(format!("{hits:?}"))
    }

    pub fn ocad_scene(&self, id: &str) -> Result<MapScene, JsError> {
        let underlay = self.underlay(id)?;
        let file = self.files.get(&underlay.id).ok_or_else(|| JsError::new(&format!("下絵 {id} は OCAD でない")))?;
        Ok(Symbolizer::scene(file).adjusted(&underlay.display))
    }
}

#[wasm_bindgen]
impl CanvasSession {
    #[wasm_bindgen(constructor)]
    pub fn new(project: &[u8]) -> Result<CanvasSession, JsError> {
        let event = ProjectFormat::decode(project).map_err(|error| JsError::new(&format!("文書を読めない: {error:?}")))?;
        Ok(CanvasSession::open(event))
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
        let native = reference_bounds(native_bounds(NativeSize::Image { width, height }, underlay.pixels_per_millimetre), &underlay.to_reference);
        let bounds = Rect::new(native.min_x, native.min_y, native.max_x - native.min_x, native.max_y - native.min_y);
        self.replace_loaded(LoadedUnderlay::raster(&underlay, bounds, UNDERLAY_GENERATION));
        Ok(vec![bounds.min_x(), bounds.min_y(), bounds.max_x(), bounds.max_y()])
    }

    pub fn load_ocad_underlay(&mut self, id: &str, bytes: &[u8]) -> Result<MapMesh, JsError> {
        let underlay = self.underlay(id)?.clone();
        let file = OcadFile::parse(bytes).map_err(|error| JsError::new(&format!("OCAD を読めない: {error:?}")))?;
        let scene = Symbolizer::scene(&file);
        let corners = [
            (scene.extent.min_x(), scene.extent.min_y()),
            (scene.extent.max_x(), scene.extent.min_y()),
            (scene.extent.min_x(), scene.extent.max_y()),
            (scene.extent.max_x(), scene.extent.max_y()),
        ]
        .map(|(x, y)| underlay.to_reference.apply(MapPoint { x, y }));
        let min_x = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let min_y = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let max_x = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let max_y = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        self.replace_loaded(LoadedUnderlay::ocad(&underlay, &file, Rect::new(min_x, min_y, max_x - min_x, max_y - min_y), UNDERLAY_GENERATION));
        let mesh = scene.adjusted(&underlay.display).triangulate();
        self.files.insert(underlay.id.clone(), file);
        Ok(MapMesh { mesh })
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

    pub fn snapshot(&self) -> String {
        format!("{:?}\n{:?}\n{}", self.state.event(), self.state.selection(), self.state.undo_count())
    }

    pub fn refresh(&mut self) {
        self.cache.refresh(&self.state);
    }

    pub fn layers(&mut self) -> String {
        let made = self.cache.layers(&self.state, &self.underlays, &self.fonts);
        self.requests = made.requests.len();
        self.layers = made.layers;
        Value::Array(self.layers.iter().map(layer_json).collect()).to_string()
    }

    pub fn hidden_scene_requests(&self) -> usize {
        self.requests
    }

    pub fn layer_marks(&self, id: &str) -> Result<MarkMesh, JsError> {
        let layer = self.layers.iter().find(|layer| layer.id == id).ok_or_else(|| JsError::new(&format!("層 {id} は無い")))?;
        match &layer.content {
            LayerContent::Marks(marks) => Ok(mark_mesh(marks, &self.fonts)),
            LayerContent::Underlay { .. } => Err(JsError::new(&format!("層 {id} は下絵の層"))),
        }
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

    pub fn hits(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        self.hit_report(x, y, tolerance)
    }

    pub fn hover(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: None };
        let found = hover_target(&mut self.state, &sources, MapPoint::new(x, y), tolerance)
            .map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))?;
        Ok(format!("{found:?}"))
    }

    pub fn hover_without_hits(&mut self, x: f64, y: f64, tolerance: f64) -> String {
        format!("{:?}", self.state.hover_target(&PressInput::new(MapPoint::new(x, y), tolerance)))
    }

    pub fn click(&mut self, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let hits = self.hit_report(x, y, tolerance)?;
        let custom = custom_painting(&self.state, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: None };
        let input = canvas_press_input(&self.state, &sources, MapPoint::new(x, y), tolerance)
            .map_err(|missing| JsError::new(&format!("字形の無い字: {missing:?}")))?;
        self.state.press_down(&input);
        let outcome = self.state.press_up();
        self.cache.refresh(&self.state);
        Ok(format!("hits {hits}\noutcome {outcome:?}\nselection {:?}", self.state.selection()))
    }

    pub fn window_tags(&self, points_per_mm: f64) -> Result<String, JsError> {
        let tags = map_window_tags(&self.state, &BundledTagFont(&self.fonts), points_per_mm).map_err(|missing| JsError::new(&format!("{missing:?}")))?;
        Ok(Value::Array(tags.iter().map(|tag| json!({ "text": tag.text, "rect": rect_json(&tag.rect), "selected": tag.selected })).collect()).to_string())
    }

    pub fn split_tags(&self, points_per_mm: f64) -> Result<String, JsError> {
        let tags = split_tags(&self.state, &BundledTagFont(&self.fonts), points_per_mm).map_err(|missing| JsError::new(&format!("{missing:?}")))?;
        Ok(Value::Array(tags.iter().map(|tag| json!({ "text": tag.text, "rect": rect_json(&tag.rect), "number": tag.number })).collect()).to_string())
    }
}
