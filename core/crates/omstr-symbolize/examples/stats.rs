use std::time::Instant;

use omstr_ocad::OcadFile;
use omstr_symbolize::symbolizer::Symbolizer;

fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("readable file");
        let t0 = Instant::now();
        let file = OcadFile::parse(&bytes).expect("parsable OCAD file");
        let t1 = Instant::now();
        let scene = Symbolizer::scene(&file);
        let t2 = Instant::now();
        let mesh = scene.triangulate();
        let t3 = Instant::now();
        println!(
            "{path}\n  version {} objects {} symbols {} colors {} diagnostics {}\n  parse {:?} symbolize {:?} triangulate {:?}\n  vertices {} ({:.1} MB) layers {} chunks {}",
            file.header.version,
            file.visible_objects().len(),
            file.symbols.len(),
            file.colors.len(),
            file.diagnostics.len(),
            t1 - t0,
            t2 - t1,
            t3 - t2,
            mesh.vertex_count(),
            (mesh.vertices.len() * 4) as f64 / 1e6,
            mesh.layers.len(),
            mesh.chunks.len()
        );
        for (k, v) in &mesh.notes {
            println!("  note {k}: {v}");
        }
    }
}
