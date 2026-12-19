mod canvas;
mod canvas_scenes;
mod course_pdf;
pub mod dock;
mod every_course;
mod project_file;
pub mod track;
mod underlay;

pub use canvas::editor::{dock_view, is_georeferenced, stage_number};
pub use canvas::status::{canvas_cursor, canvas_status};
pub use canvas::views::CanvasCursor;
pub use canvas::{counting_ids, mark_mesh, CanvasProbe, CanvasSession, MarkMesh};
pub use every_course::{check_every_course, every_course_report, every_course_report_with, CheckUnderlays};
pub use course_pdf::{CoursePdfWork, WrittenPdf};
pub use canvas_scenes::{area_triangles, build_underlay_scene, BuiltUnderlayScene};
pub use project_file::{ArchiveBuilder, ArchiveContents, ProjectFile, ProjectFileError, NEW_PROJECT_MAP_SCALE};
pub use track::{choose_plan_candidate, TrackSession};

use std::cell::OnceCell;

use omstr_ocad::OcadFile;
use omstr_symbolize::omstr_path::Rect;
use omstr_symbolize::map_scene::MapScene;
use omstr_symbolize::purple_insertion::PurpleInsertion;
use omstr_symbolize::raster_frame::RasterFrame;
use omstr_symbolize::scene_mesh::{SceneMesh, FLOATS_PER_VERTEX};
use omstr_symbolize::symbolizer::Symbolizer;
use omstr_symbolize::map_scene::DrawOp;
use omstr_symbolize::map_scene::winding;
use omstr_symbolize::omstr_path::Point;
use omstr_symbolize::scene_mesh::rings;
use omstr_symbolize::text_run::{map_text, missing_characters, needs_japanese_font, TextSetting};
use omstr_text::{glyph_outline, FontLibrary, Script};
use wasm_bindgen::prelude::*;

const TEXT_GLYPH_FIELDS: usize = 18;

fn signed_area(ring: &[Point]) -> f64 {
    let n = ring.len();
    (0..n).map(|i| ring[i].cross(ring[(i + 1) % n])).sum::<f64>() / 2.0
}

#[wasm_bindgen]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub struct MapDocument {
    file: OcadFile,
    fonts: FontLibrary,
    scene: OnceCell<MapScene>,
}

impl MapDocument {
    pub fn parse(bytes: &[u8]) -> Result<MapDocument, String> {
        OcadFile::parse(bytes).map(|file| MapDocument { file, fonts: FontLibrary::latin_only(), scene: OnceCell::new() }).map_err(|e| e.to_string())
    }

    pub fn scene(&self) -> &MapScene {
        self.scene.get_or_init(|| Symbolizer::scene_with_fonts(&self.file, &self.fonts))
    }

    pub fn with_japanese_fonts(&mut self, regular: Vec<u8>, bold: Vec<u8>) -> Result<(), String> {
        self.fonts = FontLibrary::with_japanese(regular, bold).map_err(|e| format!("{e:?}"))?;
        self.scene = OnceCell::new();
        Ok(())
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

    pub fn needs_japanese_fonts(&self) -> bool {
        needs_japanese_font(&self.file)
    }

    pub fn use_japanese_fonts(&mut self, regular: Vec<u8>, bold: Vec<u8>) -> Result<(), JsError> {
        self.with_japanese_fonts(regular, bold).map_err(|e| JsError::new(&e))
    }

    pub fn has_japanese_fonts(&self) -> bool {
        self.fonts.has_japanese()
    }

    pub fn missing_characters(&self) -> usize {
        missing_characters(&self.file, &TextSetting::bundled(&self.fonts))
    }

    pub fn text_glyph_count(&self) -> usize {
        self.scene().layers.iter().flat_map(|layer| &layer.ops).map(|op| if let DrawOp::Text(text) = op { text.glyphs.len() } else { 0 }).sum()
    }

    pub fn text_glyph_fields(&self) -> usize {
        TEXT_GLYPH_FIELDS
    }

    pub fn text_glyphs(&self) -> Vec<f64> {
        let setting = TextSetting::bundled(&self.fonts);
        let rgb_of = |color: i64| self.scene().layers.iter().find(|layer| layer.color.number == color).map_or([0.0; 3], |layer| layer.rgb);
        let mut fields = Vec::new();
        for object in map_text(&self.file, &setting).objects {
            for (run_index, run) in object.runs.iter().enumerate() {
                for (line_index, line) in run.layout_lines(&setting).iter().enumerate() {
                    let start = run.origin.x - line.width * run.alignment_factor();
                    let y = run.origin.y - line_index as f64 * run.line_spacing;
                    for placed in &line.glyphs {
                        let font = self.fonts.font(placed.face).expect("a laid out glyph has a loaded face");
                        let ink = glyph_outline(font, placed.glyph, line.size, Point::new(0.0, 0.0)).components_separated(winding());
                        let area: f64 = ink.iter().map(|shape| rings(shape).iter().map(|ring| signed_area(ring)).sum::<f64>().abs()).sum();
                        let script = if placed.face.script() == Script::Japanese { 1.0 } else { 0.0 };
                        fields.extend_from_slice(&[
                            object.index as f64,
                            run_index as f64,
                            line_index as f64,
                            placed.utf16_index as f64,
                            script,
                            start + placed.x,
                            y,
                            placed.advance,
                            line.size,
                            run.angle_degrees,
                            run.anchor.x,
                            run.anchor.y,
                            area,
                            run.outline_width,
                            run.color as f64,
                        ]);
                        fields.extend_from_slice(&rgb_of(run.color));
                    }
                }
            }
        }
        fields
    }

    pub fn tessellate(&self) -> MapMesh {
        MapMesh { mesh: self.scene().triangulate() }
    }

    pub fn underlay_facts(&self) -> String {
        let extent = self.scene().extent;
        canvas::editor::to_json(&canvas::views::UnderlayFactsView {
            native_bounds: [extent.min_x(), extent.min_y(), extent.max_x(), extent.max_y()],
            map_scale: self.file.map_scale(),
            lower_purple_position: PurpleInsertion::estimate(&self.file).split_position,
            grid_reference: omstr_rules::ocad_grid_reference(&self.file).map(|reference| canvas::views::GridReferenceView {
                origin_easting: reference.origin_easting,
                origin_northing: reference.origin_northing,
                rotation_degrees: reference.rotation_degrees,
                map_scale: reference.map_scale,
                epsg: reference.epsg,
                ocad_grid: reference.ocad_grid,
                local_offset_easting: reference.local_offset_easting,
                local_offset_northing: reference.local_offset_northing,
            }),
        })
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

    #[expect(unsafe_code, reason = "Rust の頂点の列を写さずに JS へ見せる。見せた配列は WASM のメモリが伸びる前に使い終える")]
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
