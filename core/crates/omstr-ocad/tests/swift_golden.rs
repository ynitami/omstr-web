mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use omstr_ocad::{
    decode_single_byte, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadDiagnostic, OcadElementKind, OcadFile,
    OcadFileType, OcadHeader, OcadIndexEntry, OcadLineSymbol, OcadLineTextSymbol, OcadMapWriter, OcadObject,
    OcadObjectStatus, OcadObjectType, OcadParameterString, OcadParameterType, OcadRect, OcadRectangleSymbol, OcadScaleParameters,
    OcadSymbol, OcadSymbolElement, OcadSymbolKind, OcadTextSymbol,
};
use support::fixture::{self, ByteWriter, FixtureColor, FixtureObject, FixtureSymbol, OcadFixture};
use support::json::Json;

#[derive(Debug)]
enum Value {
    Null,
    Bool(bool),
    Integer(i64),
    Double(f64),
    Text(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

const EXACT_INTEGER_LIMIT: i64 = 1 << 53;

fn exact_integer(n: f64) -> Option<i64> {
    (n.fract() == 0.0 && n.abs() < EXACT_INTEGER_LIMIT as f64).then_some(n as i64)
}

fn field<'a>(fields: &'a [(String, Value)], key: &str) -> &'a Value {
    fields.iter().find(|(k, _)| k == key).map(|(_, v)| v).unwrap_or_else(|| panic!("missing key {key}"))
}

const QUERY_CODES: [char; 5] = ['m', 'x', 'K', ';', '`'];

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures")
}

fn ocad_read() -> PathBuf {
    fixtures().join("ocad-read")
}

fn object(fields: Vec<(&str, Value)>) -> Value {
    Value::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn int(v: impl Into<i64>) -> Value {
    Value::Integer(v.into())
}

fn count(v: usize) -> Value {
    Value::Integer(i64::try_from(v).expect("count fits in i64"))
}

fn double(v: f64) -> Value {
    if v.is_nan() {
        Value::Text("nan".to_string())
    } else if v.is_infinite() {
        Value::Text(if v > 0.0 { "inf" } else { "-inf" }.to_string())
    } else {
        Value::Double(v)
    }
}

fn text(v: &str) -> Value {
    Value::Text(v.to_string())
}

fn optional<T>(v: Option<T>, encode: impl FnOnce(T) -> Value) -> Value {
    v.map_or(Value::Null, encode)
}

fn list<T>(items: impl IntoIterator<Item = T>, encode: impl FnMut(T) -> Value) -> Value {
    Value::Array(items.into_iter().map(encode).collect())
}

fn scalars(s: &str) -> Value {
    list(s.chars(), |c| int(c as u32))
}

fn case(name: &str) -> Value {
    text(name)
}

fn case_with(name: &str, payload: Value) -> Value {
    object(vec![(name, payload)])
}

fn file_type(t: OcadFileType) -> Value {
    match t {
        OcadFileType::Map => case("map"),
        OcadFileType::CourseSetting => case("courseSetting"),
        OcadFileType::Server => case("server"),
        OcadFileType::Other(raw) => case_with("other", int(raw)),
    }
}

fn header(h: &OcadHeader) -> Value {
    object(vec![
        ("fileType", file_type(h.file_type)),
        ("version", int(h.version)),
        ("subversion", int(h.subversion)),
        ("subSubversion", int(h.sub_subversion)),
        ("firstSymbolBlock", int(h.first_symbol_block)),
        ("firstObjectIndexBlock", int(h.first_object_index_block)),
        ("firstStringIndexBlock", int(h.first_string_index_block)),
    ])
}

fn color(c: &OcadColor) -> Value {
    object(vec![
        ("number", int(c.number)),
        ("name", text(&c.name)),
        (
            "cmyk",
            object(vec![("c", double(c.cmyk.c)), ("m", double(c.cmyk.m)), ("y", double(c.cmyk.y)), ("k", double(c.cmyk.k))]),
        ),
        ("overprint", Value::Bool(c.overprint)),
        ("opacityPercent", double(c.opacity_percent)),
        ("blend", optional(c.blend.as_deref(), text)),
        ("tablePosition", int(c.table_position)),
    ])
}

fn coordinate(c: &OcadCoordinate) -> Value {
    object(vec![("rawX", int(c.raw_x)), ("rawY", int(c.raw_y))])
}

fn coordinates(cs: &[OcadCoordinate]) -> Value {
    list(cs, coordinate)
}

fn element_kind(k: OcadElementKind) -> Value {
    match k {
        OcadElementKind::Line => case("line"),
        OcadElementKind::Area => case("area"),
        OcadElementKind::Circle => case("circle"),
        OcadElementKind::Dot => case("dot"),
        OcadElementKind::Unknown(raw) => case_with("unknown", int(raw)),
    }
}

fn element(e: &OcadSymbolElement) -> Value {
    object(vec![
        ("kind", element_kind(e.kind)),
        ("flags", int(e.flags)),
        ("color", int(e.color)),
        ("lineWidth", int(e.line_width)),
        ("diameter", int(e.diameter)),
        ("coordinates", coordinates(&e.coordinates)),
    ])
}

fn elements(es: &[OcadSymbolElement]) -> Value {
    list(es, element)
}

fn line_symbol(l: &OcadLineSymbol) -> Value {
    object(vec![
        ("lineColor", int(l.line_color)),
        ("lineWidth", int(l.line_width)),
        ("lineEnds", int(l.line_ends)),
        ("distFromStart", int(l.dist_from_start)),
        ("distToEnd", int(l.dist_to_end)),
        ("mainLength", int(l.main_length)),
        ("endLength", int(l.end_length)),
        ("mainGap", int(l.main_gap)),
        ("secGap", int(l.sec_gap)),
        ("endGap", int(l.end_gap)),
        ("minSym", int(l.min_sym)),
        ("nPrimSym", int(l.n_prim_sym)),
        ("primSymDist", int(l.prim_sym_dist)),
        ("dblMode", int(l.dbl_mode)),
        ("dblFlags", int(l.dbl_flags)),
        ("dblFillColor", int(l.dbl_fill_color)),
        ("dblLeftColor", int(l.dbl_left_color)),
        ("dblRightColor", int(l.dbl_right_color)),
        ("dblWidth", int(l.dbl_width)),
        ("dblLeftWidth", int(l.dbl_left_width)),
        ("dblRightWidth", int(l.dbl_right_width)),
        ("dblLength", int(l.dbl_length)),
        ("dblGap", int(l.dbl_gap)),
        ("decMode", int(l.dec_mode)),
        ("decLast", int(l.dec_last)),
        ("frColor", int(l.fr_color)),
        ("frWidth", int(l.fr_width)),
        ("frStyle", int(l.fr_style)),
        ("useSymbolFlags", int(l.use_symbol_flags)),
        ("primaryElements", elements(&l.primary_elements)),
        ("secondaryElements", elements(&l.secondary_elements)),
        ("cornerElements", elements(&l.corner_elements)),
        ("startElements", elements(&l.start_elements)),
        ("endElements", elements(&l.end_elements)),
    ])
}

fn area_symbol(a: &OcadAreaSymbol) -> Value {
    object(vec![
        ("borderSymbol", int(a.border_symbol)),
        ("fillColor", int(a.fill_color)),
        ("hatchMode", int(a.hatch_mode)),
        ("hatchColor", int(a.hatch_color)),
        ("hatchLineWidth", int(a.hatch_line_width)),
        ("hatchDistance", int(a.hatch_distance)),
        ("hatchAngle1", int(a.hatch_angle1)),
        ("hatchAngle2", int(a.hatch_angle2)),
        ("fillOn", Value::Bool(a.fill_on)),
        ("borderOn", Value::Bool(a.border_on)),
        ("structureMode", int(a.structure_mode)),
        ("structureDraw", int(a.structure_draw)),
        ("structureWidth", int(a.structure_width)),
        ("structureHeight", int(a.structure_height)),
        ("structureAngle", int(a.structure_angle)),
        ("structureIrregularVarX", int(a.structure_irregular_var_x)),
        ("structureIrregularVarY", int(a.structure_irregular_var_y)),
        ("structureIrregularMinDist", int(a.structure_irregular_min_dist)),
        ("structureElements", elements(&a.structure_elements)),
    ])
}

fn text_symbol(t: &OcadTextSymbol) -> Value {
    object(vec![
        ("fontName", text(&t.font_name)),
        ("fontColor", int(t.font_color)),
        ("fontSizeTenthsPoint", int(t.font_size_tenths_point)),
        ("weight", int(t.weight)),
        ("italic", Value::Bool(t.italic)),
        ("charSet", int(t.char_set)),
        ("charSpacePercent", int(t.char_space_percent)),
        ("wordSpacePercent", int(t.word_space_percent)),
        ("alignment", int(t.alignment)),
        ("lineSpacePercent", int(t.line_space_percent)),
        ("framingMode", int(t.framing_mode)),
        ("framingColor", int(t.framing_color)),
        ("framingWidth", int(t.framing_width)),
        ("pointSymbolOn", Value::Bool(t.point_symbol_on)),
        ("pointSymbol", int(t.point_symbol)),
    ])
}

fn line_text_symbol(t: &OcadLineTextSymbol) -> Value {
    object(vec![
        ("fontName", text(&t.font_name)),
        ("fontColor", int(t.font_color)),
        ("fontSizeTenthsPoint", int(t.font_size_tenths_point)),
        ("weight", int(t.weight)),
        ("italic", Value::Bool(t.italic)),
        ("alignment", int(t.alignment)),
    ])
}

fn rectangle_symbol(r: &OcadRectangleSymbol) -> Value {
    object(vec![("lineColor", int(r.line_color)), ("lineWidth", int(r.line_width)), ("radius", int(r.radius))])
}

fn symbol_kind(k: &OcadSymbolKind) -> Value {
    let payload = match k {
        OcadSymbolKind::Point(es) => elements(es),
        OcadSymbolKind::Line(l) => line_symbol(l),
        OcadSymbolKind::Area(a) => area_symbol(a),
        OcadSymbolKind::Text(t) => text_symbol(t),
        OcadSymbolKind::LineText(t) => line_text_symbol(t),
        OcadSymbolKind::Rectangle(r) => rectangle_symbol(r),
    };
    case_with(k.name(), payload)
}

fn symbol(s: &OcadSymbol) -> Value {
    object(vec![
        ("number", int(s.number)),
        ("otp", int(s.otp)),
        ("flags", int(s.flags)),
        ("status", int(s.status)),
        ("description", text(&s.description)),
        ("colorsUsed", list(&s.colors_used, |&c| int(c))),
        ("kind", symbol_kind(&s.kind)),
        ("declaredSize", int(s.declared_size)),
        ("parsedSize", int(s.parsed_size)),
    ])
}

fn status(s: OcadObjectStatus) -> Value {
    match s {
        OcadObjectStatus::Deleted => case("deleted"),
        OcadObjectStatus::Normal => case("normal"),
        OcadObjectStatus::Hidden => case("hidden"),
        OcadObjectStatus::DeletedForUndo => case("deletedForUndo"),
        OcadObjectStatus::Other(raw) => case_with("other", int(raw)),
    }
}

fn index_entry(e: &OcadIndexEntry) -> Value {
    object(vec![
        ("objectIndex", int(e.object_index)),
        ("lowerLeft", coordinate(&e.lower_left)),
        ("upperRight", coordinate(&e.upper_right)),
        ("position", int(e.position)),
        ("length", int(e.length)),
        ("symbol", int(e.symbol)),
        ("objectType", int(e.object_type)),
        ("status", status(e.status)),
        ("viewType", int(e.view_type)),
        ("color", int(e.color)),
    ])
}

fn map_object(o: &OcadObject) -> Value {
    object(vec![
        ("objectIndex", int(o.object_index)),
        ("symbol", int(o.symbol)),
        ("objectType", int(o.object_type)),
        ("angleTenthsDegree", int(o.angle_tenths_degree)),
        ("coordinates", coordinates(&o.coordinates)),
        ("text", text(&o.text)),
        ("objectString", text(&o.object_string)),
        ("status", status(o.status)),
        ("viewType", int(o.view_type)),
    ])
}

fn parameter_string(p: &OcadParameterString) -> Value {
    object(vec![
        ("type", int(p.string_type)),
        ("objectIndex", int(p.object_index)),
        ("firstField", text(&p.first_field)),
        ("fields", list(&p.fields, |(code, value)| object(vec![("code", scalars(code)), ("value", text(value))]))),
    ])
}

fn readings(p: &OcadParameterString) -> Value {
    let fields = list(&p.fields, |(_, value)| {
        let probe = OcadParameterString::new(0, "", vec![("a".to_string(), value.clone())]);
        object(vec![("double", optional(probe.double('a'), double)), ("int", optional(probe.int('a'), int))])
    });
    let lookups = QUERY_CODES
        .iter()
        .map(|&code| {
            let reading = object(vec![
                ("value", optional(p.value(code), text)),
                ("double", optional(p.double(code), double)),
                ("int", optional(p.int(code), int)),
            ]);
            (code.to_string(), reading)
        })
        .collect();
    object(vec![("fields", fields), ("lookups", Value::Object(lookups))])
}

fn diagnostic(d: &OcadDiagnostic) -> Value {
    object(vec![("category", text(&d.category)), ("detail", text(&d.detail))])
}

fn rect(r: OcadRect) -> Value {
    object(vec![("minX", double(r.min_x)), ("minY", double(r.min_y)), ("maxX", double(r.max_x)), ("maxY", double(r.max_y))])
}

fn scale_parameters(s: OcadScaleParameters) -> Value {
    object(vec![
        ("mapScale", double(s.map_scale)),
        ("realWorldCoordinates", Value::Bool(s.real_world_coordinates)),
        ("realWorldOffsetX", double(s.real_world_offset_x)),
        ("realWorldOffsetY", double(s.real_world_offset_y)),
        ("angleDegrees", double(s.angle_degrees)),
        ("realWorldGridDistance", optional(s.real_world_grid_distance, double)),
        ("paperGridDistance", optional(s.paper_grid_distance, double)),
        ("localEastingOffset", optional(s.local_easting_offset, double)),
        ("localNorthingOffset", optional(s.local_northing_offset, double)),
        ("gridAndZone", optional(s.grid_and_zone, int)),
        ("epsg", optional(s.epsg, int)),
    ])
}

fn derived(file: &OcadFile) -> Value {
    let symbols_by_number = file
        .symbols_by_number()
        .into_iter()
        .map(|(number, chosen)| {
            let position = file.symbols.iter().position(|s| s == chosen).expect("chosen symbol is in the list");
            (number.to_string(), count(position))
        })
        .collect();
    let visible = file.visible_objects();
    let visible_positions = list(&visible, |chosen| {
        count(file.objects.iter().position(|o| o.object_index == chosen.object_index).expect("visible object is in the list"))
    });
    object(vec![
        ("mapScale", optional(file.map_scale(), double)),
        ("printArea", optional(file.print_area(), rect)),
        ("scaleParameters", list(file.scale_parameters(), scale_parameters)),
        ("realWorldScaleParameters", optional(file.real_world_scale_parameters(), scale_parameters)),
        ("symbolsByNumber", Value::Object(symbols_by_number)),
        ("visibleObjects", visible_positions),
        ("extent", optional(OcadFile::extent(visible.iter().copied()), rect)),
    ])
}

fn map_json(bytes: &[u8]) -> Vec<(&'static str, Value)> {
    let file = OcadFile::parse(bytes).expect("golden input parses");
    vec![
        ("byteCount", count(bytes.len())),
        ("header", header(&file.header)),
        ("colors", list(&file.colors, color)),
        ("symbols", list(&file.symbols, symbol)),
        ("indexEntries", list(&file.index_entries, index_entry)),
        ("objects", list(&file.objects, map_object)),
        ("parameterStrings", list(&file.parameter_strings, parameter_string)),
        ("parameterStringReadings", list(&file.parameter_strings, readings)),
        ("diagnostics", list(&file.diagnostics, diagnostic)),
        ("derived", derived(&file)),
    ]
}

fn rewrite(bytes: &[u8]) -> Vec<u8> {
    let file = OcadFile::parse(bytes).expect("golden input parses");
    let mut writer = OcadMapWriter::new();
    writer.colors = file.colors.clone();
    writer.symbols = file.symbols.clone();
    for object in &file.objects {
        writer.add(object.clone(), None);
    }
    writer.parameter_strings =
        file.parameter_strings.iter().filter(|p| p.string_type != OcadParameterType::COLOR).cloned().collect();
    writer.bytes().expect("rewrite writes")
}

fn without_rewrite_record(golden: Json) -> Json {
    match golden {
        Json::Object(fields) => Json::Object(fields.into_iter().filter(|(k, _)| k != "rewrite").collect()),
        other => other,
    }
}

fn differences(path: &str, expected: &Json, actual: &Value, found: &mut Vec<String>) {
    match (expected, actual) {
        (Json::Object(e), Value::Object(a)) => {
            let expected_keys: BTreeSet<&str> = e.iter().map(|(k, _)| k.as_str()).collect();
            let actual_keys: BTreeSet<&str> = a.iter().map(|(k, _)| k.as_str()).collect();
            if expected_keys != actual_keys {
                found.push(format!("{path}: keys {expected_keys:?} != {actual_keys:?}"));
                return;
            }
            for (key, value) in e {
                differences(&format!("{path}.{key}"), value, field(a, key), found);
            }
        }
        (Json::Array(e), Value::Array(a)) => {
            if e.len() != a.len() {
                found.push(format!("{path}: {} items != {} items", e.len(), a.len()));
                return;
            }
            for (i, (ev, av)) in e.iter().zip(a).enumerate() {
                differences(&format!("{path}[{i}]"), ev, av, found);
            }
        }
        (Json::Number(e), Value::Integer(a))
            if a.unsigned_abs() < EXACT_INTEGER_LIMIT as u64 && exact_integer(*e) == Some(*a) => {}
        (Json::Number(e), Value::Double(a)) if e.to_bits() == a.to_bits() => {}
        (Json::Text(e), Value::Text(a)) if e == a => {}
        (Json::Bool(e), Value::Bool(a)) if e == a => {}
        (Json::Null, Value::Null) => {}
        _ => found.push(format!("{path}: Swift {expected:?} != Rust {actual:?}")),
    }
}

fn assert_matches(name: &str, expected: &Json, actual: &Value) {
    let mut found = Vec::new();
    differences(name, expected, actual, &mut found);
    assert!(found.is_empty(), "{} differences from the Swift golden:\n{}", found.len(), found.join("\n"));
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn golden(name: &str) -> Json {
    Json::parse(&String::from_utf8(read(&ocad_read().join(format!("{name}.json")))).expect("golden is UTF-8"))
}

fn map_inputs() -> Vec<(String, PathBuf)> {
    let synthetic = ["synthetic-with-text", "synthetic-without-text"]
        .into_iter()
        .map(|name| (name.to_string(), fixtures().join("ocad").join(format!("{name}.ocd"))));
    let mut written: Vec<(String, PathBuf)> = std::fs::read_dir(ocad_read())
        .expect("fixtures/ocad-read exists")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "ocd"))
        .map(|path| (path.file_stem().unwrap().to_string_lossy().into_owned(), path))
        .filter(|(name, _)| !name.starts_with("rewrite-"))
        .collect();
    written.sort();
    synthetic.chain(written).collect()
}

struct RichElement {
    kind: i16,
    flags: u16,
    color: i64,
    line_width: i64,
    diameter: i64,
    coords: Vec<OcadCoordinate>,
}

fn rich_element(kind: i16, flags: u16, color: i64, line_width: i64, diameter: i64, coords: &[(i32, i32)]) -> RichElement {
    let coords = coords.iter().map(|&(x, y)| fixture::coordinate(x, y)).collect();
    RichElement { kind, flags, color, line_width, diameter, coords }
}

fn rich_line_elements() -> Vec<RichElement> {
    vec![
        rich_element(1, 0x0001, 8, 31, 37, &[(0, 0), (150, 60), (300, 0)]),
        rich_element(2, 0x0002, 9, 32, 38, &[(-40, -30), (40, -30), (40, 30), (-40, 30)]),
        rich_element(3, 0x0004, 10, 33, 39, &[(10, 20)]),
        rich_element(4, 0x0008, 11, 34, 41, &[(-20, 5), (-60, 5)]),
        rich_element(1, 0x0101, 12, 36, 42, &[(0, -70), (90, 0), (0, 70), (-90, 0), (0, -70)]),
    ]
}

fn write_element(w: &mut ByteWriter, e: &RichElement) -> i64 {
    w.i16(e.kind as i64);
    w.u16(e.flags);
    w.i16(e.color);
    w.i16(e.line_width);
    w.i16(e.diameter);
    w.i16(e.coords.len() as i64);
    w.zeros(4);
    for &c in &e.coords {
        w.coordinate(c);
    }
    2 + e.coords.len() as i64
}

fn rich_colors() -> Vec<FixtureColor> {
    let names = [
        "Rich 3", "Rich 4", "Rich 5", "Rich 6", "Rich 7", "Rich 8", "Rich 9", "Rich 10", "Rich 11", "Rich 12", "Rich 13",
        "Rich 14", "Rich 15", "Rich 16", "Rich 17",
    ];
    let mut colors = OcadFixture::default().colors;
    colors.extend((3..=17).zip(names).map(|(n, name)| FixtureColor { name, number: n, cmyk: (n, 2 * n, 3 * n, 4 * n) }));
    colors
}

fn rich_line_symbol() -> FixtureSymbol {
    FixtureSymbol::new(801_000, 2, "Rich line", |w| {
        for v in [3, 35] {
            w.i16(v);
        }
        w.u16(2);
        for v in [120, 130, 600, 300, 80, 45, 55, 22, 23, 140] {
            w.i16(v);
        }
        w.u16(1);
        w.u16(19);
        for v in [4, 5, 6, 90, 24, 26, 700, 60] {
            w.i16(v);
        }
        w.zeros(6);
        w.u16(20);
        w.i16(27);
        w.zeros(2);
        for v in [7, 28, 29] {
            w.i16(v);
        }
        let mut elements = ByteWriter::default();
        let units: Vec<i64> = rich_line_elements().iter().map(|e| write_element(&mut elements, e)).collect();
        for u in units {
            w.i16(u);
        }
        w.u8(15);
        w.u8(0);
        w.bytes.extend_from_slice(&elements.bytes);
    })
}

fn rich_area_symbol() -> FixtureSymbol {
    FixtureSymbol::new(802_000, 3, "Rich area", |w| {
        w.i32(801_000);
        for v in [13, 2, 14, 43, 250, 450, -300] {
            w.i16(v);
        }
        for v in [1, 1, 3, 4] {
            w.u8(v);
        }
        for v in [400, 350, 150] {
            w.i16(v);
        }
        w.u8(44);
        w.u8(46);
        w.i16(47);
        w.zeros(2);
        let mut elements = ByteWriter::default();
        let units = write_element(&mut elements, &rich_element(4, 0x8002, 15, 48, 49, &[(30, -25)]));
        w.u16(units as u16);
        w.bytes.extend_from_slice(&elements.bytes);
    })
}

fn rich_text_symbol() -> FixtureSymbol {
    FixtureSymbol::new(803_000, 4, "Rich text", |w| {
        w.short_string_bytes(b"Rich Sans", 31);
        for v in [16, 115, 700] {
            w.i16(v);
        }
        w.u8(1);
        w.u8(238);
        for v in [51, 105, 2, 125] {
            w.i16(v);
        }
        w.zeros(2 * 4 + 4 * 32 + 2 * 5);
        w.u8(2);
        w.u8(0);
        w.u8(1);
        w.i32(109_000);
        w.short_string_bytes(b"", 18);
        w.zeros(2 * 4);
        w.i16(17);
        w.i16(52);
        w.zeros(2 * 4);
    })
}

fn fixture_line_text_symbol() -> FixtureSymbol {
    FixtureSymbol::new(950_000, 6, "Line text", |w| {
        w.short_string_bytes(&[0x43, 0x61, 0x66, 0xE9], 31);
        for v in [1, 120, 700] {
            w.i16(v);
        }
        w.u8(1);
        w.u8(0);
        w.zeros(4);
        w.i16(2);
        w.zeros(2);
        w.short_string_bytes(b"unused", 31);
        w.zeros(2 * 6);
    })
}

fn fixture_rectangle_symbol() -> FixtureSymbol {
    FixtureSymbol::new(960_000, 7, "Frame", |w| {
        for v in [50, 30, 100] {
            w.i16(v);
        }
        w.zeros(2 * 6);
        w.short_string_bytes(b"ab", 3);
        w.zeros(2);
        w.short_string_bytes(b"unused", 31);
        w.zeros(2 * 6);
        w.zeros(4);
    })
}

fn fixture_object(symbol: i64, object_type: OcadObjectType, coords: &[(i32, i32)], text: &str, status: u8) -> FixtureObject {
    let coordinates = coords.iter().map(|&(x, y)| fixture::coordinate(x, y)).collect();
    FixtureObject { text: text.to_string(), status, ..FixtureObject::new(symbol, object_type, coordinates) }
}

fn fixture_maps() -> Vec<(&'static str, Vec<u8>)> {
    let point = OcadObjectType::Point;
    vec![
        ("fixture-default", OcadFixture::build_default()),
        (
            "fixture-object-states",
            OcadFixture {
                objects: vec![
                    fixture_object(109_000, point, &[(500, 700)], "", 1),
                    fixture_object(109_000, point, &[(-300, 900)], "", 2),
                    fixture_object(109_000, point, &[(4000, 4000)], "", 0),
                    fixture_object(109_000, point, &[(5000, 5000)], "", 3),
                    fixture_object(109_000, point, &[(500, 700)], "Välimäki", 1),
                ],
                opacity: vec![(1, 66)],
                ..OcadFixture::default()
            }
            .build(),
        ),
        (
            "fixture-duplicate-symbol-numbers",
            OcadFixture {
                symbols: vec![
                    fixture::point_symbol(109_000, 1, 50),
                    fixture::line_symbol(505_000, 1, 25),
                    fixture::line_symbol(505_000, 2, 40),
                    fixture::area_symbol(403_000, 2),
                ],
                ..OcadFixture::default()
            }
            .build(),
        ),
        (
            "fixture-line-text-and-rectangle",
            OcadFixture {
                symbols: vec![fixture_line_text_symbol(), fixture_rectangle_symbol()],
                objects: vec![
                    fixture_object(950_000, OcadObjectType::LineText, &[(0, 0), (2000, 500)], "Path", 1),
                    fixture_object(
                        960_000,
                        OcadObjectType::Rectangle,
                        &[(0, 0), (3000, 0), (3000, 2000), (0, 2000)],
                        "",
                        1,
                    ),
                ],
                ..OcadFixture::default()
            }
            .build(),
        ),
        (
            "fixture-rich-symbols",
            OcadFixture {
                colors: rich_colors(),
                symbols: vec![fixture::point_symbol(109_000, 1, 50), rich_line_symbol(), rich_area_symbol(), rich_text_symbol()],
                objects: vec![
                    fixture_object(801_000, OcadObjectType::Line, &[(0, 0), (1500, 0), (1500, 1200)], "", 1),
                    fixture_object(
                        802_000,
                        OcadObjectType::Area,
                        &[(2000, 0), (4000, 0), (4000, 2000), (2000, 2000)],
                        "",
                        1,
                    ),
                    fixture_object(803_000, OcadObjectType::UnformattedText, &[(500, 3000)], "Rich", 1),
                ],
                ..OcadFixture::default()
            }
            .build(),
        ),
    ]
}

#[test]
fn every_golden_map_reads_the_same_as_swift() {
    let inputs = map_inputs();
    for (name, path) in &inputs {
        let bytes = read(path);
        assert_matches(name, &without_rewrite_record(golden(name)), &object(map_json(&bytes)));
    }

    let compared: BTreeSet<String> = inputs.into_iter().map(|(name, _)| name).collect();
    let goldens: BTreeSet<String> = std::fs::read_dir(ocad_read())
        .expect("fixtures/ocad-read exists")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|name| name != "single-byte")
        .collect();
    assert_eq!(compared, goldens);
}

#[test]
fn rewriting_writes_the_same_bytes_as_swift() {
    let originals = [
        ("synthetic-with-text", fixtures().join("ocad/synthetic-with-text.ocd")),
        ("synthetic-without-text", fixtures().join("ocad/synthetic-without-text.ocd")),
        ("fixture-rich-symbols", ocad_read().join("fixture-rich-symbols.ocd")),
    ];
    for (name, path) in originals {
        let original = read(&path);
        let swift = read(&ocad_read().join(format!("rewrite-{name}.ocd")));
        let rust = rewrite(&original);
        let first = rust.iter().zip(&swift).position(|(r, s)| r != s);
        assert!(
            rust == swift,
            "{name}: Rust wrote {} bytes, Swift {}, first difference at {first:?}",
            rust.len(),
            swift.len()
        );
        let kinds = |bytes: &[u8]| -> Vec<OcadSymbolKind> {
            OcadFile::parse(bytes).expect("parses").symbols.into_iter().map(|s| s.kind).collect()
        };
        assert_eq!(kinds(&rust), kinds(&original), "{name}: rewriting changed a symbol");
    }
}

#[test]
fn the_rust_fixture_builds_the_same_bytes_as_swift() {
    let maps = fixture_maps();
    for (name, bytes) in &maps {
        let swift = read(&ocad_read().join(format!("{name}.ocd")));
        let first = bytes.iter().zip(&swift).position(|(r, s)| r != s);
        assert!(*bytes == swift, "{name}: Rust built {} bytes, Swift {}, first difference at {first:?}", bytes.len(), swift.len());
    }

    let built: BTreeSet<String> = maps.iter().map(|(name, _)| name.to_string()).collect();
    let written: BTreeSet<String> = map_inputs().into_iter().map(|(name, _)| name).filter(|n| n.starts_with("fixture-")).collect();
    assert_eq!(built, written);
}

#[test]
fn single_byte_strings_decode_the_same_as_swift() {
    let expected = golden("single-byte");
    let entries = expected.get("entries").array();
    assert!(!entries.is_empty());
    for entry in entries {
        let bytes: Vec<u8> = entry.get("bytes").numbers().into_iter().map(|b| b as u8).collect();
        assert_matches(&format!("{bytes:02X?}"), entry.get("scalars"), &scalars(&decode_single_byte(&bytes)));
    }
}
