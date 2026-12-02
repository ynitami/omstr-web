use omstr_ocad as ocd;
use omstr_symbolize::{geometry, scene};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub struct MapDocument {
    file: ocd::OcadFile,
}

#[wasm_bindgen]
impl MapDocument {
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<MapDocument, JsError> {
        ocd::OcadFile::parse(bytes).map(|file| MapDocument { file }).map_err(|e| JsError::new(&e.to_string()))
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
        MapMesh { scene: scene::Symbolizer::new(&self.file).build() }
    }
}

#[wasm_bindgen]
pub struct MapMesh {
    scene: scene::Scene,
}

#[wasm_bindgen]
impl MapMesh {
    pub fn floats_per_vertex(&self) -> usize {
        geometry::FLOATS_PER_VERTEX
    }

    pub fn vertex_count(&self) -> usize {
        self.scene.vertices.len() / geometry::FLOATS_PER_VERTEX
    }

    pub fn vertices_view(&self) -> js_sys::Float32Array {
        unsafe { js_sys::Float32Array::view(&self.scene.vertices) }
    }

    pub fn layer_ranges(&self) -> Vec<u32> {
        self.scene.layers.iter().flat_map(|l| [l.first_vertex, l.vertex_count]).collect()
    }

    pub fn layer_colors(&self) -> Vec<f32> {
        self.scene.layers.iter().flat_map(|l| l.rgba).collect()
    }

    pub fn extent(&self) -> Vec<f32> {
        self.scene.extent.to_vec()
    }

    pub fn origin(&self) -> Vec<f32> {
        self.scene.origin.to_vec()
    }

    pub fn notes(&self) -> Vec<String> {
        self.scene.notes.iter().map(|(k, v)| format!("{k}: {v}")).collect()
    }
}
