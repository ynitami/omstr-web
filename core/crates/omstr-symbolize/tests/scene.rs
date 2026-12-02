use omstr_ocad::OcadFile;
use omstr_symbolize::scene::Symbolizer;

#[test]
fn file_without_objects_yields_no_vertices_or_layers() {
    let mut bytes = vec![0u8; 36];
    bytes[0..2].copy_from_slice(&0x0CADu16.to_le_bytes());
    bytes[4..6].copy_from_slice(&12i16.to_le_bytes());
    let file = OcadFile::parse(&bytes).expect("header-only file parses");

    let scene = Symbolizer::new(&file).build();

    assert!(scene.vertices.is_empty());
    assert!(scene.layers.is_empty());
}

fn synthetic_with_text() -> OcadFile {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/ocad/synthetic-with-text.ocd");
    OcadFile::parse(&std::fs::read(path).expect("synthetic map is in fixtures")).expect("synthetic map parses")
}

#[test]
fn origin_plus_relative_extent_is_the_absolute_extent_including_text_anchors() {
    let scene = Symbolizer::new(&synthetic_with_text()).build();

    let absolute = [
        scene.extent[0] + scene.origin[0],
        scene.extent[1] + scene.origin[1],
        scene.extent[2] + scene.origin[0],
        scene.extent[3] + scene.origin[1],
    ];

    assert_eq!(absolute, [5.0, 3.0, 98.0, 97.0]);
    assert_eq!(scene.origin, [51.5, 50.0]);
}
