use std::time::Instant;

use omstr_ocad::OcadFile;
use omstr_symbolize::symbolizer::Symbolizer;

#[test]
#[ignore = "needs OMSTR_RENDER_MAPS with real maps"]
fn real_maps_symbolize_and_triangulate_without_panicking() {
    let Ok(paths) = std::env::var("OMSTR_RENDER_MAPS") else {
        return;
    };
    for (i, path) in paths.split(':').filter(|p| !p.is_empty()).enumerate() {
        let bytes = std::fs::read(path).expect("readable map");
        let started = Instant::now();
        let file = OcadFile::parse(&bytes).expect("real map parses");
        let parsed = Instant::now();
        let scene = Symbolizer::scene(&file);
        let symbolized = Instant::now();
        let mesh = scene.triangulate();
        let triangulated = Instant::now();
        println!(
            "map {}: layers {} triangles {} vertices {} chunks {} notes {} ({} kinds) parse {:?} symbolize {:?} triangulate {:?}",
            i + 1,
            mesh.layers.len(),
            mesh.vertex_count() / 3,
            mesh.vertex_count(),
            mesh.chunks.len(),
            mesh.notes.values().sum::<i64>(),
            mesh.notes.len(),
            parsed - started,
            symbolized - parsed,
            triangulated - symbolized
        );
        for (key, count) in &mesh.notes {
            println!("  note {key}: {count}");
        }
        assert_eq!(mesh.layers.len(), file.colors.len());
    }
}
