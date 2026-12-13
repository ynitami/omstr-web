use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use omstr_path::{AffineTransform, Path, PathElement, Point};

use crate::map_scene::{winding, DrawOp, Ink, MapScene};
use crate::text_op::{GlyphKey, TextOp};

pub const FLOATS_PER_VERTEX: usize = 2;
pub const CHUNK_SIZE_MM: f64 = 25.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshChunk {
    pub first_vertex: usize,
    pub vertex_count: usize,
    pub bounds: [f32; 4],
    pub opacity: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshLayer {
    pub rgb: [f64; 3],
    pub opacity: f64,
    pub first_vertex: usize,
    pub vertex_count: usize,
    pub first_chunk: usize,
    pub chunk_count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneMesh {
    pub origin: Point,
    pub relative_extent: [f32; 4],
    pub vertices: Vec<f32>,
    pub layers: Vec<MeshLayer>,
    pub chunks: Vec<MeshChunk>,
    pub notes: BTreeMap<String, i64>,
}

impl SceneMesh {
    pub fn vertex_count(&self) -> usize {
        self.vertices.len() / FLOATS_PER_VERTEX
    }

    pub fn transformed(&self, transform: &AffineTransform) -> SceneMesh {
        let origin = transform.apply(self.origin);
        let moved = |x: f32, y: f32| {
            let p = transform.apply(Point::new(self.origin.x + f64::from(x), self.origin.y + f64::from(y)));
            [(p.x - origin.x) as f32, (p.y - origin.y) as f32]
        };
        let vertices: Vec<f32> = self.vertices.as_chunks::<2>().0.iter().flat_map(|v| moved(v[0], v[1])).collect();
        let extent_corners = [
            moved(self.relative_extent[0], self.relative_extent[1]),
            moved(self.relative_extent[2], self.relative_extent[1]),
            moved(self.relative_extent[0], self.relative_extent[3]),
            moved(self.relative_extent[2], self.relative_extent[3]),
        ];
        let chunks = self
            .chunks
            .iter()
            .map(|chunk| {
                let range = chunk.first_vertex * FLOATS_PER_VERTEX..(chunk.first_vertex + chunk.vertex_count) * FLOATS_PER_VERTEX;
                MeshChunk { bounds: bounds_of(vertices[range].as_chunks::<2>().0), ..*chunk }
            })
            .collect();
        SceneMesh {
            origin,
            relative_extent: bounds_of(&extent_corners),
            vertices,
            layers: self.layers.clone(),
            chunks,
            notes: self.notes.clone(),
        }
    }
}

fn bounds_of(points: &[[f32; 2]]) -> [f32; 4] {
    points.iter().fold([f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY], |b, v| [b[0].min(v[0]), b[1].min(v[1]), b[2].max(v[0]), b[3].max(v[1])])
}

pub fn rings(shape: &Path) -> Vec<Vec<Point>> {
    shape
        .loops()
        .into_iter()
        .filter(|l| l.closed)
        .map(|l| {
            let mut points: Vec<Point> = l
                .path
                .elements()
                .iter()
                .filter_map(|e| match *e {
                    PathElement::MoveTo(p) | PathElement::LineTo(p) => Some(p),
                    _ => None,
                })
                .collect();
            if points.len() > 1 && points.first() == points.last() {
                points.pop();
            }
            points
        })
        .filter(|ring| ring.len() >= 3)
        .collect()
}

pub fn triangles(shapes: &[Path]) -> Vec<[Point; 3]> {
    let mut result = Vec::new();
    for shape in shapes {
        let mut flat = Vec::new();
        let mut holes = Vec::new();
        for (i, ring) in rings(shape).iter().enumerate() {
            if i > 0 {
                holes.push(flat.len() / 2);
            }
            for p in ring {
                flat.push(p.x);
                flat.push(p.y);
            }
        }
        if flat.len() < 6 {
            continue;
        }
        let Ok(indices) = earcutr::earcut(&flat, &holes, 2) else { continue };
        let point = |i: usize| Point::new(flat[2 * i], flat[2 * i + 1]);
        for t in indices.as_chunks::<3>().0 {
            result.push([point(t[0]), point(t[1]), point(t[2])]);
        }
    }
    result
}

#[derive(Default)]
pub struct GlyphTriangles {
    local: HashMap<GlyphKey, Arc<Vec<[Point; 3]>>>,
}

impl GlyphTriangles {
    pub fn of(&mut self, text: &TextOp) -> Vec<[Point; 3]> {
        if !text.glyphs_apart() {
            return triangles(&text.ink().shapes);
        }
        let mut placed = Vec::new();
        for glyph in &text.glyphs {
            let local = self.local.entry(glyph.key).or_insert_with(|| Arc::new(triangles(&glyph.ink.components_separated(winding()))));
            placed.extend(local.iter().map(|triangle| triangle.map(|p| glyph.transform.apply(p))));
        }
        placed
    }
}

fn op_triangles(op: &DrawOp, glyph_triangles: &mut GlyphTriangles) -> (Vec<[Point; 3]>, f32) {
    match op {
        DrawOp::Text(text) => (glyph_triangles.of(text), 1.0),
        _ => {
            let Ink { shapes, opacity } = op.ink();
            (triangles(&shapes), opacity as f32)
        }
    }
}

#[derive(Default)]
struct ChunkBuilder {
    vertices: Vec<f32>,
    opacity: f32,
}

impl MapScene {
    pub fn triangulate(&self) -> SceneMesh {
        let origin = self.origin();
        let relative = |p: Point| [(p.x - origin.x) as f32, (p.y - origin.y) as f32];
        let mut mesh = SceneMesh {
            origin,
            relative_extent: [
                (self.extent.min_x() - origin.x) as f32,
                (self.extent.min_y() - origin.y) as f32,
                (self.extent.max_x() - origin.x) as f32,
                (self.extent.max_y() - origin.y) as f32,
            ],
            vertices: Vec::new(),
            layers: Vec::with_capacity(self.layers.len()),
            chunks: Vec::new(),
            notes: self.notes.clone(),
        };
        let mut glyph_triangles = GlyphTriangles::default();
        for layer in &self.layers {
            let mut chunks: BTreeMap<(i64, i64, u32), ChunkBuilder> = BTreeMap::new();
            for op in &layer.ops {
                let (op_triangles, opacity) = op_triangles(op, &mut glyph_triangles);
                for triangle in op_triangles {
                    let cx = (triangle[0].x + triangle[1].x + triangle[2].x) / 3.0;
                    let cy = (triangle[0].y + triangle[1].y + triangle[2].y) / 3.0;
                    let key = ((cx / CHUNK_SIZE_MM).floor() as i64, (cy / CHUNK_SIZE_MM).floor() as i64, opacity.to_bits());
                    let chunk = chunks.entry(key).or_insert_with(|| ChunkBuilder { vertices: Vec::new(), opacity });
                    for p in triangle {
                        chunk.vertices.extend_from_slice(&relative(p));
                    }
                }
            }
            let first_vertex = mesh.vertex_count();
            let first_chunk = mesh.chunks.len();
            for chunk in chunks.into_values() {
                let bounds = bounds_of(chunk.vertices.as_chunks::<2>().0);
                mesh.chunks.push(MeshChunk {
                    first_vertex: mesh.vertex_count(),
                    vertex_count: chunk.vertices.len() / FLOATS_PER_VERTEX,
                    bounds,
                    opacity: chunk.opacity,
                });
                mesh.vertices.extend_from_slice(&chunk.vertices);
            }
            mesh.layers.push(MeshLayer {
                rgb: layer.rgb,
                opacity: layer.opacity(),
                first_vertex,
                vertex_count: mesh.vertex_count() - first_vertex,
                first_chunk,
                chunk_count: mesh.chunks.len() - first_chunk,
            });
        }
        mesh
    }
}
