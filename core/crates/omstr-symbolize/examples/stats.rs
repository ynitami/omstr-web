use std::time::Instant;

use omstr_ocad::OcadFile;
use omstr_symbolize::{geometry::FLOATS_PER_VERTEX, scene::Symbolizer};

fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("readable file");
        let t0 = Instant::now();
        let file = OcadFile::parse(&bytes).expect("parsable OCAD file");
        let t1 = Instant::now();
        let scene = Symbolizer::new(&file).build();
        let t2 = Instant::now();
        let vertices = scene.vertices.len() / FLOATS_PER_VERTEX;
        println!(
            "{path}\n  version {} objects {} symbols {} colors {} diagnostics {}\n  parse {:?} tessellate {:?}\n  vertices {} ({:.1} MB) layers {} extent {:?}",
            file.header.version, file.visible_objects().len(), file.symbols.len(), file.colors.len(), file.diagnostics.len(),
            t1 - t0, t2 - t1, vertices, (scene.vertices.len() * 4) as f64 / 1e6, scene.layers.len(), scene.extent
        );
        for (k, v) in &scene.notes {
            println!("  note {k}: {v}");
        }
    }
}
