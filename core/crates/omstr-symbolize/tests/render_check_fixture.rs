mod support;

use omstr_ocad::{Cmyk, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadMapWriter, OcadObject, OcadObjectType, OcadSymbol, OcadSymbolKind};
use support::maps::fixture_path;

const TRANSLUCENT_OVERLAP: &str = "render-check/translucent-overlap.ocd";

fn square(symbol: i64, x: i32, y: i32, size: i32) -> OcadObject {
    let corners = [(x, y), (x + size, y), (x + size, y + size), (x, y + size), (x, y)];
    OcadObject::new(symbol, OcadObjectType::Area, corners.iter().map(|&(x, y)| OcadCoordinate::from_hundredths(x * 100, y * 100, 0, 0)).collect())
}

fn translucent_overlap() -> Vec<u8> {
    let mut writer = OcadMapWriter::new();
    writer.colors = vec![
        OcadColor { opacity_percent: 50.0, ..OcadColor::new(1, "Red 50%", Cmyk::new(0.0, 100.0, 100.0, 0.0)) },
        OcadColor { table_position: 1, ..OcadColor::new(2, "Blue", Cmyk::new(100.0, 100.0, 0.0, 0.0)) },
    ];
    writer.symbols = vec![
        OcadSymbol::new(101000, "Red area", OcadSymbolKind::Area(OcadAreaSymbol::filled(1))),
        OcadSymbol::new(102000, "Blue area", OcadSymbolKind::Area(OcadAreaSymbol::filled(2))),
    ];
    writer.add(square(102000, 20, 20, 60), None);
    writer.add(square(101000, 10, 10, 50), None);
    writer.add(square(101000, 40, 40, 50), None);
    writer.bytes().expect("translucent overlap map writes")
}

#[test]
fn translucent_overlap_fixture_matches_the_map_writer_output() {
    let written = translucent_overlap();
    let path = fixture_path(TRANSLUCENT_OVERLAP);
    if std::env::var_os("OMSTR_REWRITE_RENDER_CHECK").is_some() {
        std::fs::write(&path, &written).expect("fixture writes");
    }
    assert_eq!(std::fs::read(&path).expect("fixture is committed"), written);
}
