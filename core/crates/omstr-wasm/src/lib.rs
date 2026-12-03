use std::cell::OnceCell;

use omstr_ocad::OcadFile;
use omstr_symbolize::omstr_path::Rect;
use omstr_symbolize::map_scene::MapScene;
use omstr_symbolize::purple_insertion::PurpleInsertion;
use omstr_symbolize::raster_frame::RasterFrame;
use omstr_symbolize::scene_mesh::{SceneMesh, FLOATS_PER_VERTEX};
use omstr_symbolize::symbolizer::Symbolizer;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub struct MapDocument {
    file: OcadFile,
    scene: OnceCell<MapScene>,
}

impl MapDocument {
    pub fn parse(bytes: &[u8]) -> Result<MapDocument, String> {
        OcadFile::parse(bytes).map(|file| MapDocument { file, scene: OnceCell::new() }).map_err(|e| e.to_string())
    }

    pub fn scene(&self) -> &MapScene {
        self.scene.get_or_init(|| Symbolizer::scene(&self.file))
    }
}

#[wasm_bindgen]
impl MapDocument {
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<MapDocument, JsError> {
        MapDocument::parse(bytes).map_err(|e| JsError::new(&e))
    }

    pub fn version(&self) -> i32 {
        self.file.header.version as i32
    }

    pub fn object_count(&self) -> usize {
        self.file.visible_objects().len()
    }

    pub fn symbol_count(&self) -> usize {
        self.file.symbols.len()
    }

    pub fn color_count(&self) -> usize {
        self.file.colors.len()
    }

    pub fn diagnostics(&self) -> Vec<String> {
        self.file.diagnostics.iter().map(|d| format!("{}: {}", d.category, d.detail)).collect()
    }

    pub fn tessellate(&self) -> MapMesh {
        MapMesh { mesh: self.scene().triangulate() }
    }

    pub fn purple_split(&self) -> u32 {
        PurpleInsertion::estimate(&self.file).split_position.max(0) as u32
    }

    pub fn svg(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64, width: u32, layers: Vec<u32>) -> String {
        let region = Rect::new(min_x, min_y, max_x - min_x, max_y - min_y);
        let frame = RasterFrame::new(region, width as f64 / region.width);
        self.scene().svg(&frame, |position| layers.contains(&(position as u32)))
    }
}

#[wasm_bindgen]
pub struct MapMesh {
    mesh: SceneMesh,
}

impl MapMesh {
    pub fn scene_mesh(&self) -> &SceneMesh {
        &self.mesh
    }
}

#[wasm_bindgen]
impl MapMesh {
    pub fn floats_per_vertex(&self) -> usize {
        FLOATS_PER_VERTEX
    }

    pub fn vertex_count(&self) -> usize {
        self.mesh.vertex_count()
    }

    pub fn vertices_view(&self) -> js_sys::Float32Array {
        unsafe { js_sys::Float32Array::view(&self.mesh.vertices) }
    }

    pub fn layer_ranges(&self) -> Vec<u32> {
        self.mesh.layers.iter().flat_map(|l| [l.first_vertex as u32, l.vertex_count as u32]).collect()
    }

    pub fn layer_colors(&self) -> Vec<f32> {
        self.mesh.layers.iter().flat_map(|l| [l.rgb[0] as f32, l.rgb[1] as f32, l.rgb[2] as f32, l.opacity as f32]).collect()
    }

    pub fn layer_chunks(&self) -> Vec<u32> {
        self.mesh.layers.iter().flat_map(|l| [l.first_chunk as u32, l.chunk_count as u32]).collect()
    }

    pub fn chunk_ranges(&self) -> Vec<u32> {
        self.mesh.chunks.iter().flat_map(|c| [c.first_vertex as u32, c.vertex_count as u32]).collect()
    }

    pub fn chunk_bounds(&self) -> Vec<f32> {
        self.mesh.chunks.iter().flat_map(|c| c.bounds).collect()
    }

    pub fn chunk_opacities(&self) -> Vec<f32> {
        self.mesh.chunks.iter().map(|c| c.opacity).collect()
    }

    pub fn draw_inserting(&self, split: u32) -> Vec<u32> {
        let layers = self.mesh.layers.len() as u32;
        let split = split.min(layers);
        vec![split, layers, 0, split]
    }

    pub fn extent(&self) -> Vec<f32> {
        self.mesh.relative_extent.to_vec()
    }

    pub fn origin(&self) -> Vec<f32> {
        vec![self.mesh.origin.x as f32, self.mesh.origin.y as f32]
    }

    pub fn notes(&self) -> Vec<String> {
        self.mesh.notes.iter().map(|(k, v)| format!("{k}: {v}")).collect()
    }
}
