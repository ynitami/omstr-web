use omstr_wasm::MapDocument;

fn synthetic() -> MapDocument {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/ocad/synthetic-without-text.ocd");
    MapDocument::parse(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn every_color_table_entry_has_one_layer_and_its_chunks_cover_its_vertices() {
    let document = synthetic();
    let mesh = document.tessellate();
    let colors = document.color_count();
    let ranges = mesh.layer_ranges();
    let layer_chunks = mesh.layer_chunks();
    let chunk_ranges = mesh.chunk_ranges();
    assert_eq!(ranges.len(), colors * 2);
    assert_eq!(mesh.layer_colors().len(), colors * 4);
    assert_eq!(layer_chunks.len(), colors * 2);
    assert_eq!(mesh.chunk_bounds().len(), chunk_ranges.len() * 2);
    assert_eq!(mesh.chunk_opacities().len(), chunk_ranges.len() / 2);
    for layer in 0..colors {
        let (first_chunk, chunk_count) = (layer_chunks[2 * layer] as usize, layer_chunks[2 * layer + 1] as usize);
        let covered: u32 = (first_chunk..first_chunk + chunk_count).map(|c| chunk_ranges[2 * c + 1]).sum();
        assert_eq!(covered, ranges[2 * layer + 1]);
        if chunk_count > 0 {
            assert_eq!(chunk_ranges[2 * first_chunk], ranges[2 * layer]);
        }
    }
    let total: u32 = ranges.chunks(2).map(|r| r[1]).sum();
    assert_eq!(total as usize, mesh.vertex_count());
}

#[test]
fn draw_inserting_splits_the_layers_below_and_above_the_position() {
    let mesh = synthetic().tessellate();
    let layers = mesh.layer_ranges().len() as u32 / 2;
    assert_eq!(mesh.draw_inserting(1), vec![1, layers, 0, 1]);
    assert_eq!(mesh.draw_inserting(layers + 5), vec![layers, layers, 0, layers]);
}

#[test]
fn svg_draws_only_the_requested_layers() {
    let document = synthetic();
    let all: Vec<u32> = (0..document.color_count() as u32).collect();
    let every = document.svg(-0.8, -0.8, 100.8, 100.8, 800, all.clone());
    let fewer = document.svg(-0.8, -0.8, 100.8, 100.8, 800, all[1..].to_vec());
    assert!(every.starts_with("<svg") && every.contains("width=\"800\" height=\"800\""));
    assert!(every.matches("<path").count() > fewer.matches("<path").count());
    assert_eq!(document.svg(-0.8, -0.8, 100.8, 100.8, 800, Vec::new()).matches("<path").count(), 0);
}
