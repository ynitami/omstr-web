use std::collections::HashSet;

use omstr_export::hidden_scenes::{build_hidden_scene, build_north_line_scene, HiddenSceneKey, HiddenSceneKind};
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_model::event::{Event, Underlay};
use omstr_model::primitives::{AffineTransform2D, MapPoint};
use omstr_model::project_format::ProjectFormat;
use omstr_ocad::OcadFile;
use omstr_symbolize::map_scene::{winding, MapScene};
use omstr_symbolize::omstr_path::{Path, Point, Rect};
use omstr_symbolize::scene_mesh::{triangles, SceneMesh};
use omstr_symbolize::symbolizer::Symbolizer;
use serde_json::Value;
use wasm_bindgen::prelude::*;

use crate::MapMesh;

pub fn hidden_kind_name(kind: HiddenSceneKind) -> &'static str {
    match kind {
        HiddenSceneKind::Outside => "outside",
        HiddenSceneKind::Reduced => "reduced",
        HiddenSceneKind::NorthLines => "northLines",
    }
}

fn hidden_kind_of(name: &str) -> Result<HiddenSceneKind, JsError> {
    match name {
        "outside" => Ok(HiddenSceneKind::Outside),
        "reduced" => Ok(HiddenSceneKind::Reduced),
        "northLines" => Ok(HiddenSceneKind::NorthLines),
        other => Err(JsError::new(&format!("隠した場面の種類 {other} は無い"))),
    }
}

pub fn area_triangles(area: &Path) -> Vec<f32> {
    let mut vertices = Vec::new();
    for triangle in triangles(&area.normalized(winding()).components_separated(winding())) {
        for point in triangle {
            vertices.extend([point.x as f32, point.y as f32]);
        }
    }
    vertices
}

pub fn scene_reference_bounds(scene: &MapScene, underlay: &Underlay) -> Rect {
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
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

pub fn placed_mesh(scene: &MapScene, underlay: &Underlay) -> SceneMesh {
    let mesh = scene.triangulate();
    if underlay.to_reference == AffineTransform2D::IDENTITY {
        return mesh;
    }
    mesh.transformed(&underlay.to_reference.affine_transform())
}

fn underlay_of<'a>(event: &'a Event, id: &str) -> Result<&'a Underlay, JsError> {
    event.underlays.iter().find(|underlay| underlay.id.raw_value() == id).ok_or_else(|| JsError::new(&format!("下絵 {id} は文書に無い")))
}

fn built_scene(file: &OcadFile, underlay: &Underlay, request: &Value) -> Result<(Option<MapScene>, Rect), JsError> {
    if request["kind"].as_str() == Some("whole") {
        let whole = Symbolizer::scene(file);
        let bounds = scene_reference_bounds(&whole, underlay);
        return Ok((Some(whole.adjusted(&underlay.display)), bounds));
    }
    let generation = request["generation"].as_u64().unwrap_or(0);
    let unused_bounds = Rect::new(0.0, 0.0, 0.0, 0.0);
    let loaded = LoadedUnderlay::ocad(underlay, file, unused_bounds, generation);
    let scene = match request["kind"].as_str() {
        Some("northLines") => build_north_line_scene(file, &loaded, &underlay.north_line_symbols),
        Some("hidden") => {
            let kind = hidden_kind_of(request["hiddenKind"].as_str().unwrap_or_default())?;
            let codes: HashSet<String> = request["codes"].as_array().into_iter().flatten().filter_map(|code| code.as_str().map(str::to_owned)).collect();
            build_hidden_scene(file, &loaded, &HiddenSceneKey::new(underlay.id.clone(), generation, kind, &codes))
        }
        other => return Err(JsError::new(&format!("場面の頼み {other:?} は読めない"))),
    };
    Ok((scene.map(|scene| scene.adjusted(&underlay.display)), unused_bounds))
}

#[wasm_bindgen]
pub struct BuiltUnderlayScene {
    mesh: Option<SceneMesh>,
    bounds: Rect,
}

#[wasm_bindgen]
impl BuiltUnderlayScene {
    pub fn built(&self) -> bool {
        self.mesh.is_some()
    }

    pub fn bounds(&self) -> Vec<f64> {
        vec![self.bounds.min_x(), self.bounds.min_y(), self.bounds.max_x(), self.bounds.max_y()]
    }

    pub fn take_mesh(&mut self) -> Option<MapMesh> {
        self.mesh.take().map(|mesh| MapMesh { mesh })
    }
}

#[wasm_bindgen]
pub fn build_underlay_scene(project: &[u8], underlay: &str, ocad: &[u8], request: &str) -> Result<BuiltUnderlayScene, JsError> {
    let event = ProjectFormat::decode(project).map_err(|error| JsError::new(&format!("文書を読めない: {error:?}")))?;
    let found = underlay_of(&event, underlay)?;
    let file = OcadFile::parse(ocad).map_err(|error| JsError::new(&format!("OCAD を読めない: {error:?}")))?;
    let request: Value = serde_json::from_str(request).map_err(|error| JsError::new(&format!("場面の頼みを読めない: {error}")))?;
    let (scene, bounds) = built_scene(&file, found, &request)?;
    Ok(BuiltUnderlayScene { mesh: scene.map(|scene| placed_mesh(&scene, found)), bounds })
}

#[wasm_bindgen]
pub fn area_triangles_of_rings(points: Vec<f64>, ring_lengths: Vec<u32>) -> js_sys::Float32Array {
    let mut area = Path::new();
    let mut at = 0usize;
    for length in ring_lengths {
        let ring = &points[at * 2..(at + length as usize) * 2];
        for (index, pair) in ring.chunks(2).enumerate() {
            let point = Point::new(pair[0], pair[1]);
            if index == 0 {
                area.move_to(point);
            } else {
                area.line_to(point);
            }
        }
        area.close();
        at += length as usize;
    }
    js_sys::Float32Array::from(area_triangles(&area).as_slice())
}
