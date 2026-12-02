mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use omstr_ocad::{
    decode_single_byte, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadDiagnostic, OcadElementKind, OcadFile,
    OcadFileType, OcadHeader, OcadIndexEntry, OcadLineSymbol, OcadLineTextSymbol, OcadMapWriter, OcadObject,
    OcadObjectStatus, OcadParameterString, OcadParameterType, OcadRect, OcadRectangleSymbol, OcadScaleParameters,
    OcadSymbol, OcadSymbolElement, OcadSymbolKind, OcadTextSymbol,
};
use support::json::Json;

const QUERY_CODES: [char; 5] = ['m', 'x', 'K', ';', '`'];

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures")
}

fn ocad_read() -> PathBuf {
    fixtures().join("ocad-read")
}

fn object(fields: Vec<(&str, Json)>) -> Json {
    Json::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn int(v: impl Into<i64>) -> Json {
    Json::Number(v.into() as f64)
}

fn count(v: usize) -> Json {
    Json::Number(v as f64)
}

fn double(v: f64) -> Json {
    if v.is_nan() {
        Json::Text("nan".to_string())
    } else if v.is_infinite() {
        Json::Text(if v > 0.0 { "inf" } else { "-inf" }.to_string())
    } else {
        Json::Number(v)
    }
}

fn text(v: &str) -> Json {
    Json::Text(v.to_string())
}

fn optional<T>(v: Option<T>, encode: impl FnOnce(T) -> Json) -> Json {
    v.map_or(Json::Null, encode)
}

fn list<T>(items: impl IntoIterator<Item = T>, encode: impl FnMut(T) -> Json) -> Json {
    Json::Array(items.into_iter().map(encode).collect())
}

fn scalars(s: &str) -> Json {
    list(s.chars(), |c| int(c as u32))
}

fn case(name: &str) -> Json {
    text(name)
}

fn case_with(name: &str, payload: Json) -> Json {
    object(vec![(name, payload)])
}

fn file_type(t: OcadFileType) -> Json {
    match t {
        OcadFileType::Map => case("map"),
        OcadFileType::CourseSetting => case("courseSetting"),
        OcadFileType::Server => case("server"),
        OcadFileType::Other(raw) => case_with("other", int(raw)),
    }
}

fn header(h: &OcadHeader) -> Json {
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

fn color(c: &OcadColor) -> Json {
    object(vec![
        ("number", int(c.number)),
        ("name", text(&c.name)),
        (
            "cmyk",
            object(vec![("c", double(c.cmyk.c)), ("m", double(c.cmyk.m)), ("y", double(c.cmyk.y)), ("k", double(c.cmyk.k))]),
        ),
        ("overprint", Json::Bool(c.overprint)),
        ("opacityPercent", double(c.opacity_percent)),
        ("blend", optional(c.blend.as_deref(), text)),
        ("tablePosition", int(c.table_position)),
    ])
}

fn coordinate(c: &OcadCoordinate) -> Json {
    object(vec![("rawX", int(c.raw_x)), ("rawY", int(c.raw_y))])
}

fn coordinates(cs: &[OcadCoordinate]) -> Json {
    list(cs, coordinate)
}

fn element_kind(k: OcadElementKind) -> Json {
    match k {
        OcadElementKind::Line => case("line"),
        OcadElementKind::Area => case("area"),
        OcadElementKind::Circle => case("circle"),
        OcadElementKind::Dot => case("dot"),
        OcadElementKind::Unknown(raw) => case_with("unknown", int(raw)),
    }
}

fn element(e: &OcadSymbolElement) -> Json {
    object(vec![
        ("kind", element_kind(e.kind)),
        ("flags", int(e.flags)),
        ("color", int(e.color)),
        ("lineWidth", int(e.line_width)),
        ("diameter", int(e.diameter)),
        ("coordinates", coordinates(&e.coordinates)),
    ])
}

fn elements(es: &[OcadSymbolElement]) -> Json {
    list(es, element)
}

fn line_symbol(l: &OcadLineSymbol) -> Json {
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

fn area_symbol(a: &OcadAreaSymbol) -> Json {
    object(vec![
        ("borderSymbol", int(a.border_symbol)),
        ("fillColor", int(a.fill_color)),
        ("hatchMode", int(a.hatch_mode)),
        ("hatchColor", int(a.hatch_color)),
        ("hatchLineWidth", int(a.hatch_line_width)),
        ("hatchDistance", int(a.hatch_distance)),
        ("hatchAngle1", int(a.hatch_angle1)),
        ("hatchAngle2", int(a.hatch_angle2)),
        ("fillOn", Json::Bool(a.fill_on)),
        ("borderOn", Json::Bool(a.border_on)),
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

fn text_symbol(t: &OcadTextSymbol) -> Json {
    object(vec![
        ("fontName", text(&t.font_name)),
        ("fontColor", int(t.font_color)),
        ("fontSizeTenthsPoint", int(t.font_size_tenths_point)),
        ("weight", int(t.weight)),
        ("italic", Json::Bool(t.italic)),
        ("charSet", int(t.char_set)),
        ("charSpacePercent", int(t.char_space_percent)),
        ("wordSpacePercent", int(t.word_space_percent)),
        ("alignment", int(t.alignment)),
        ("lineSpacePercent", int(t.line_space_percent)),
        ("framingMode", int(t.framing_mode)),
        ("framingColor", int(t.framing_color)),
        ("framingWidth", int(t.framing_width)),
        ("pointSymbolOn", Json::Bool(t.point_symbol_on)),
        ("pointSymbol", int(t.point_symbol)),
    ])
}

fn line_text_symbol(t: &OcadLineTextSymbol) -> Json {
    object(vec![
        ("fontName", text(&t.font_name)),
        ("fontColor", int(t.font_color)),
        ("fontSizeTenthsPoint", int(t.font_size_tenths_point)),
        ("weight", int(t.weight)),
        ("italic", Json::Bool(t.italic)),
        ("alignment", int(t.alignment)),
    ])
}

fn rectangle_symbol(r: &OcadRectangleSymbol) -> Json {
    object(vec![("lineColor", int(r.line_color)), ("lineWidth", int(r.line_width)), ("radius", int(r.radius))])
}

fn symbol_kind(k: &OcadSymbolKind) -> Json {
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

fn symbol(s: &OcadSymbol) -> Json {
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

fn status(s: OcadObjectStatus) -> Json {
    match s {
        OcadObjectStatus::Deleted => case("deleted"),
        OcadObjectStatus::Normal => case("normal"),
        OcadObjectStatus::Hidden => case("hidden"),
        OcadObjectStatus::DeletedForUndo => case("deletedForUndo"),
        OcadObjectStatus::Other(raw) => case_with("other", int(raw)),
    }
}

fn index_entry(e: &OcadIndexEntry) -> Json {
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

fn map_object(o: &OcadObject) -> Json {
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

fn parameter_string(p: &OcadParameterString) -> Json {
    object(vec![
        ("type", int(p.string_type)),
        ("objectIndex", int(p.object_index)),
        ("firstField", text(&p.first_field)),
        ("fields", list(&p.fields, |(code, value)| object(vec![("code", scalars(code)), ("value", text(value))]))),
    ])
}

fn readings(p: &OcadParameterString) -> Json {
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
    object(vec![("fields", fields), ("lookups", Json::Object(lookups))])
}

fn diagnostic(d: &OcadDiagnostic) -> Json {
    object(vec![("category", text(&d.category)), ("detail", text(&d.detail))])
}

fn rect(r: OcadRect) -> Json {
    object(vec![("minX", double(r.min_x)), ("minY", double(r.min_y)), ("maxX", double(r.max_x)), ("maxY", double(r.max_y))])
}

fn scale_parameters(s: OcadScaleParameters) -> Json {
    object(vec![
        ("mapScale", double(s.map_scale)),
        ("realWorldCoordinates", Json::Bool(s.real_world_coordinates)),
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

fn derived(file: &OcadFile) -> Json {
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
        ("symbolsByNumber", Json::Object(symbols_by_number)),
        ("visibleObjects", visible_positions),
        ("extent", optional(OcadFile::extent(visible.iter().copied()), rect)),
    ])
}

fn map_json(bytes: &[u8]) -> Vec<(&'static str, Json)> {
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

fn differences(path: &str, expected: &Json, actual: &Json, found: &mut Vec<String>) {
    match (expected, actual) {
        (Json::Object(e), Json::Object(a)) => {
            let expected_keys: BTreeSet<&str> = e.iter().map(|(k, _)| k.as_str()).collect();
            let actual_keys: BTreeSet<&str> = a.iter().map(|(k, _)| k.as_str()).collect();
            if expected_keys != actual_keys {
                found.push(format!("{path}: keys {expected_keys:?} != {actual_keys:?}"));
                return;
            }
            for (key, value) in e {
                differences(&format!("{path}.{key}"), value, actual.get(key), found);
            }
        }
        (Json::Array(e), Json::Array(a)) => {
            if e.len() != a.len() {
                found.push(format!("{path}: {} items != {} items", e.len(), a.len()));
                return;
            }
            for (i, (ev, av)) in e.iter().zip(a).enumerate() {
                differences(&format!("{path}[{i}]"), ev, av, found);
            }
        }
        _ if expected == actual => {}
        _ => found.push(format!("{path}: Swift {expected:?} != Rust {actual:?}")),
    }
}

fn assert_matches(name: &str, expected: &Json, actual: &Json) {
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
fn rewriting_the_synthetic_maps_writes_the_same_bytes_as_swift() {
    for name in ["synthetic-with-text", "synthetic-without-text"] {
        let original = read(&fixtures().join("ocad").join(format!("{name}.ocd")));
        let swift = read(&ocad_read().join(format!("rewrite-{name}.ocd")));
        let rust = rewrite(&original);
        let first = rust.iter().zip(&swift).position(|(r, s)| r != s);
        assert!(
            rust == swift,
            "{name}: Rust wrote {} bytes, Swift {}, first difference at {first:?}",
            rust.len(),
            swift.len()
        );
    }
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
