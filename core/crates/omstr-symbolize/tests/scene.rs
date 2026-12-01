use omstr_ocad::OcdFile;
use omstr_symbolize::scene::Symbolizer;

#[test]
fn file_without_objects_yields_no_vertices_or_layers() {
    let mut bytes = vec![0u8; 36];
    bytes[0..2].copy_from_slice(&0x0CADu16.to_le_bytes());
    bytes[4..6].copy_from_slice(&12i16.to_le_bytes());
    let file = OcdFile::parse(&bytes).expect("header-only file parses");

    let scene = Symbolizer::new(&file).build();

    assert!(scene.vertices.is_empty());
    assert!(scene.layers.is_empty());
}
