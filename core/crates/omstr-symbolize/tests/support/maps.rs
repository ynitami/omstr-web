use omstr_ocad::OcadFile;
use omstr_path::Point;

pub fn fixture_path(relative: &str) -> String {
    format!("{}/../../../fixtures/{relative}", env!("CARGO_MANIFEST_DIR"))
}

pub fn fixture_bytes(relative: &str) -> Vec<u8> {
    std::fs::read(fixture_path(relative)).expect("fixture is in the repository")
}

pub fn fixture(relative: &str) -> OcadFile {
    OcadFile::parse(&fixture_bytes(relative)).expect("fixture parses")
}

pub fn signed_area(ring: &[Point]) -> f64 {
    let n = ring.len();
    (0..n).map(|i| ring[i].cross(ring[(i + 1) % n])).sum::<f64>() / 2.0
}

pub fn triangle_area(t: &[Point; 3]) -> f64 {
    ((t[1] - t[0]).cross(t[2] - t[0]) / 2.0).abs()
}
