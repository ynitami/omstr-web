use omstr_ocad::{Cmyk, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadFile, OcadLineSymbol, OcadMapWriter, OcadObject, OcadObjectType, OcadSymbol, OcadSymbolKind};

pub const SIZE: f64 = 120.0;
pub const BLACK_NORTH_LINE: i64 = 601_000;
pub const BLUE_NORTH_LINE: i64 = 601_001;
pub const BLUE_SHORT_LINES: i64 = 601_002;
pub const BEARING_LINES: i64 = 609_000;
pub const UNEVEN_PARALLELS: i64 = 610_000;
pub const BLACK_ROAD: i64 = 505_000;
pub const BLACK_NORTH_LINE_XS: [f64; 4] = [10.0, 40.0, 70.0, 100.0];
pub const BLUE_NORTH_LINE_XS: [f64; 4] = [25.0, 55.0, 85.0, 115.0];
pub const BLACK_ROAD_YS: [f64; 3] = [-30.0, -60.0, -90.0];
pub const NORTH_LINE_CROSSES: [(f64, f64); 3] = [(18.0, -12.0), (48.0, -72.0), (92.0, -108.0)];

pub fn point(x: f64, y: f64) -> OcadCoordinate {
    OcadCoordinate::from_hundredths((x * 100.0).round() as i32, (y * 100.0).round() as i32, 0, 0)
}

fn line(symbol: i64, points: &[(f64, f64)]) -> OcadObject {
    OcadObject::new(symbol, OcadObjectType::Line, points.iter().map(|(x, y)| point(*x, *y)).collect())
}

fn rectangle(symbol: i64, min_x: f64, min_y: f64, width: f64, height: f64) -> OcadObject {
    let (max_x, max_y) = (min_x + width, min_y + height);
    OcadObject::new(symbol, OcadObjectType::Area, vec![point(min_x, min_y), point(max_x, min_y), point(max_x, max_y), point(min_x, max_y)])
}

fn stride_to(start: f64, end: f64, step: f64) -> Vec<f64> {
    (0..).map(|index| (index as f64).mul_add(step, start)).take_while(|value| *value < end).collect()
}

pub fn objects() -> Vec<OcadObject> {
    let mut objects = vec![rectangle(403_000, 0.0, -SIZE, SIZE, SIZE), rectangle(406_000, 60.0, -60.0, 60.0, 60.0)];
    objects.extend(BLACK_ROAD_YS.iter().map(|y| line(BLACK_ROAD, &[(0.0, *y), (SIZE, *y)])));
    objects.extend(BLACK_NORTH_LINE_XS.iter().map(|x| line(BLACK_NORTH_LINE, &[(*x, -SIZE), (*x, 0.0)])));
    for (x, y) in NORTH_LINE_CROSSES {
        objects.push(line(BLACK_NORTH_LINE, &[(x - 0.6, y), (x + 0.6, y)]));
        objects.push(line(BLACK_NORTH_LINE, &[(x, y - 0.6), (x, y + 0.6)]));
    }
    for x in BLUE_NORTH_LINE_XS {
        objects.extend(stride_to(-SIZE, 0.0, 15.0).into_iter().map(|y| line(BLUE_NORTH_LINE, &[(x, y + 1.0), (x, y + 13.0)])));
    }
    for (x, y) in [(8.0, -50.0), (33.0, -112.0), (64.0, -20.0), (96.0, -66.0)] {
        objects.push(line(BLUE_SHORT_LINES, &[(x, y), (x + 6.5, y + 0.4)]));
    }
    for (x, y) in [(30.0, -40.0), (78.0, -84.0)] {
        objects.push(line(BEARING_LINES, &[(x, y), (x + 1.2, y + 0.8)]));
    }
    for offset in [0.0, 10.0, 27.0, 58.0] {
        objects.push(line(UNEVEN_PARALLELS, &[(5.0 + offset, -115.0), (5.0 + offset, -100.0)]));
    }
    objects
}

pub fn colors() -> Vec<OcadColor> {
    [("Upper purple", 50, (35.0, 85.0, 0.0, 0.0)), ("Black", 1, (0.0, 0.0, 0.0, 100.0)), ("Blue", 3, (100.0, 0.0, 0.0, 0.0)), ("Lower purple", 51, (35.0, 85.0, 0.0, 0.0)), ("North black", 4, (0.0, 0.0, 0.0, 100.0)), ("Green", 5, (76.0, 0.0, 91.0, 0.0)), ("Yellow", 2, (0.0, 27.0, 79.0, 0.0))]
        .into_iter()
        .map(|(name, number, (c, m, y, k))| OcadColor::new(number, name, Cmyk::new(c, m, y, k)))
        .collect()
}

pub fn symbols() -> Vec<OcadSymbol> {
    let line_symbol = |number: i64, color: i64, width: i64| OcadSymbol::new(number, format!("{number}"), OcadSymbolKind::Line(OcadLineSymbol::plain(color, width)));
    vec![
        OcadSymbol::new(403_000, "403000", OcadSymbolKind::Area(OcadAreaSymbol::filled(2))),
        OcadSymbol::new(406_000, "406000", OcadSymbolKind::Area(OcadAreaSymbol::filled(5))),
        line_symbol(BLACK_ROAD, 1, 50),
        line_symbol(BLACK_NORTH_LINE, 4, 30),
        line_symbol(BLUE_NORTH_LINE, 3, 30),
        line_symbol(BLUE_SHORT_LINES, 3, 30),
        line_symbol(BEARING_LINES, 1, 20),
        line_symbol(UNEVEN_PARALLELS, 1, 20),
    ]
}

pub fn ocad_file_with(symbols: Vec<OcadSymbol>, objects: Vec<OcadObject>) -> OcadFile {
    let mut writer = OcadMapWriter::new();
    writer.colors = colors();
    writer.symbols = symbols;
    for object in objects {
        writer.add(object, None);
    }
    OcadFile::parse(&writer.bytes().expect("the synthetic map writes")).expect("the synthetic map reads back")
}

pub fn ocad_file() -> OcadFile {
    ocad_file_with(symbols(), objects())
}
