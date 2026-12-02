use omstr_ocad::{
    Cmyk, OcadAreaSymbol, OcadColor, OcadCoordinate, OcadElementKind, OcadFile, OcadFileType, OcadLineSymbol,
    OcadMapWriter, OcadObject, OcadObjectType, OcadParameterString, OcadParameterType, OcadRect, OcadSymbol,
    OcadSymbolElement, OcadSymbolKind, OcadTextSymbol,
};

fn purple() -> OcadColor {
    OcadColor {
        overprint: true,
        blend: Some("Darken".to_string()),
        ..OcadColor::new(50, "紫", Cmyk::new(35.0, 85.0, 0.0, 0.0))
    }
}

fn white() -> OcadColor {
    OcadColor {
        opacity_percent: 62.5,
        blend: Some("Normal".to_string()),
        ..OcadColor::new(51, "White", Cmyk::new(0.0, 0.0, 0.0, 0.0))
    }
}

fn coordinate(x: i32, y: i32) -> OcadCoordinate {
    OcadCoordinate::from_hundredths(x, y, 0, 0)
}

fn written(build: impl FnOnce(&mut OcadMapWriter)) -> OcadFile {
    let mut writer = OcadMapWriter::new();
    build(&mut writer);
    OcadFile::parse(&writer.bytes().expect("writes")).expect("written map parses")
}

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(c, v)| (c.to_string(), v.to_string())).collect()
}

fn control_number_text() -> OcadTextSymbol {
    OcadTextSymbol { weight: 700, alignment: 1, ..OcadTextSymbol::new("Arial", 50, 113) }
}

fn text_object(symbol: i64, at: OcadCoordinate, text: &str) -> OcadObject {
    OcadObject { text: text.to_string(), ..OcadObject::new(symbol, OcadObjectType::UnformattedText, vec![at]) }
}

#[test]
fn writes_an_ocad2018_map_that_reads_back_without_diagnostics() {
    let file = written(|w| w.colors = vec![purple()]);

    assert_eq!(file.header.version, 2018);
    assert_eq!(file.header.file_type, OcadFileType::Map);
    assert_eq!(file.header.subversion, 0);
    assert_eq!(file.header.sub_subversion, 0);
    assert!(file.diagnostics.is_empty());
}

#[test]
fn colors_keep_name_number_cmyk_overprint_opacity_blend_and_order() {
    let file = written(|w| w.colors = vec![purple(), white()]);

    assert_eq!(file.colors.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["紫", "White"]);
    assert_eq!(file.colors.iter().map(|c| c.number).collect::<Vec<_>>(), [50, 51]);
    assert_eq!(file.colors.iter().map(|c| c.table_position).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(file.colors[0].cmyk, Cmyk::new(35.0, 85.0, 0.0, 0.0));
    assert_eq!(file.colors.iter().map(|c| c.overprint).collect::<Vec<_>>(), [true, false]);
    assert_eq!(file.colors.iter().map(|c| c.opacity_percent).collect::<Vec<_>>(), [100.0, 62.5]);
    assert_eq!(file.colors.iter().map(|c| c.blend.as_deref()).collect::<Vec<_>>(), [Some("Darken"), Some("Normal")]);
}

#[test]
fn symbols_keep_number_kind_width_dash_and_description() {
    let circle = OcadSymbolElement {
        line_width: 35,
        diameter: 500,
        ..OcadSymbolElement::new(OcadElementKind::Circle, 50, vec![coordinate(0, 0)])
    };
    let file = written(|w| {
        w.colors = vec![purple()];
        w.symbols = vec![
            OcadSymbol::new(703_000, "コントロール", OcadSymbolKind::Point(vec![circle.clone()])),
            OcadSymbol::new(
                709_001,
                "Out-of-bounds hatch",
                OcadSymbolKind::Line(OcadLineSymbol { line_ends: 1, ..OcadLineSymbol::plain(50, 30) }),
            ),
            OcadSymbol::new(707_000, "Marked route", OcadSymbolKind::Line(OcadLineSymbol::dashed(50, 35, 200, 50))),
            OcadSymbol::new(714_000, "Temporary construction", OcadSymbolKind::Area(OcadAreaSymbol::filled(50))),
            OcadSymbol::new(704_000, "Control number", OcadSymbolKind::Text(control_number_text())),
        ];
    });
    let symbols = file.symbols_by_number();

    assert!(file.diagnostics.is_empty());
    assert_eq!(symbols.len(), 5);
    assert_eq!(symbols[&703_000].description, "コントロール");
    assert_eq!(symbols[&703_000].kind, OcadSymbolKind::Point(vec![circle]));
    assert_eq!(symbols[&709_001].code(), "709.1");
    let (OcadSymbolKind::Line(hatch), OcadSymbolKind::Line(route)) = (&symbols[&709_001].kind, &symbols[&707_000].kind)
    else {
        panic!("line symbols expected");
    };
    assert_eq!(hatch.line_width, 30);
    assert_eq!(hatch.line_ends, 1);
    assert_eq!(hatch.main_length, 0);
    assert_eq!(route.line_width, 35);
    assert_eq!(route.main_length, 200);
    assert_eq!(route.main_gap, 50);
    assert_eq!(symbols[&714_000].kind, OcadSymbolKind::Area(OcadAreaSymbol::filled(50)));
    assert_eq!(symbols[&704_000].kind, OcadSymbolKind::Text(control_number_text()));
    assert!(symbols.values().all(|s| s.colors_used == [50]));
}

#[test]
fn objects_keep_symbol_type_coordinates_with_flags_and_japanese_text() {
    let curve = vec![
        coordinate(0, 0),
        OcadCoordinate::from_hundredths(100, 200, 1, 0),
        OcadCoordinate::from_hundredths(300, 200, 2, 0),
        OcadCoordinate::from_hundredths(400, 0, 0, 1),
    ];
    let holed = vec![
        coordinate(0, 0),
        coordinate(1000, 0),
        coordinate(1000, 1000),
        coordinate(0, 1000),
        OcadCoordinate::from_hundredths(200, 200, 0, 2),
        coordinate(400, 200),
        coordinate(400, 400),
    ];
    let file = written(|w| {
        w.colors = vec![purple()];
        w.symbols = vec![
            OcadSymbol::new(705_000, "", OcadSymbolKind::Line(OcadLineSymbol::plain(50, 35))),
            OcadSymbol::new(714_000, "", OcadSymbolKind::Area(OcadAreaSymbol::filled(50))),
            OcadSymbol::new(721_000, "", OcadSymbolKind::Text(OcadTextSymbol::new("MS Gothic", 50, 200))),
        ];
        w.add(OcadObject::new(705_000, OcadObjectType::Line, curve.clone()), None);
        w.add(OcadObject::new(714_000, OcadObjectType::Area, holed.clone()), None);
        w.add(text_object(721_000, coordinate(-500, 700), "チーム 12・3 走"), Some(OcadRect::new(-5.0, 7.0, 20.0, 10.0)));
    });

    assert!(file.diagnostics.is_empty());
    assert_eq!(file.objects.iter().map(|o| o.symbol).collect::<Vec<_>>(), [705_000, 714_000, 721_000]);
    assert_eq!(file.objects.iter().map(|o| o.object_type).collect::<Vec<_>>(), [2, 3, 4]);
    assert_eq!(file.objects[0].coordinates, curve);
    assert!(file.objects[0].coordinates[1].is_first_bezier_control());
    assert_eq!(file.objects[1].coordinates, holed);
    assert!(file.objects[1].coordinates[4].starts_hole());
    assert_eq!(file.objects[2].text, "チーム 12・3 走");
    assert_eq!(file.index_entries.iter().map(|e| e.color).collect::<Vec<_>>(), [50, 50, 50]);
    assert_eq!(file.index_entries[2].lower_left.x_mm(), -5.0);
    assert_eq!(file.index_entries[2].upper_right.x_mm(), 20.0);
    assert_eq!(file.index_entries[2].upper_right.y_mm(), 10.0);
}

#[test]
fn text_of_every_length_ends_before_the_next_object() {
    let texts: Vec<String> = (0..=9).map(|n| "あ".repeat(n)).collect();
    let file = written(|w| {
        w.colors = vec![purple()];
        w.symbols = vec![OcadSymbol::new(721_000, "", OcadSymbolKind::Text(OcadTextSymbol::new("Arial", 50, 100)))];
        for text in &texts {
            w.add(text_object(721_000, coordinate(0, 0), text), None);
        }
    });

    assert!(file.diagnostics.is_empty());
    assert_eq!(file.objects.iter().map(|o| o.text.clone()).collect::<Vec<_>>(), texts);
}

#[test]
fn many_objects_span_several_index_blocks() {
    let file = written(|w| {
        w.colors = vec![purple()];
        w.symbols = vec![OcadSymbol::new(705_000, "", OcadSymbolKind::Line(OcadLineSymbol::plain(50, 35)))];
        for i in 0..600 {
            w.add(OcadObject::new(705_000, OcadObjectType::Line, vec![coordinate(i, 0), coordinate(i, 100)]), None);
        }
    });

    assert_eq!(file.objects.len(), 600);
    assert_eq!(file.objects.last().map(|o| o.coordinates[0].x_hundredths()), Some(599));
}

#[test]
fn parameter_strings_keep_japanese_template_path_as_utf8() {
    let template = OcadParameterString::new(
        OcadParameterType::TEMPLATE,
        "地図 ä.ocd",
        fields(&[("s", "1"), ("r", "1"), ("c", ".\\"), ("x", "0"), ("y", "0"), ("a", "0")]),
    );
    let scale =
        OcadParameterString::new(OcadParameterType::SCALE_PARAMETERS, "", fields(&[("m", "15000"), ("g", "50")]));
    let mut writer = OcadMapWriter::new();
    writer.parameter_strings = vec![template.clone(), scale];

    let bytes = writer.bytes().expect("writes");

    let file = OcadFile::parse(&bytes).expect("written map parses");
    assert_eq!(file.parameter_strings_of_type(OcadParameterType::TEMPLATE), [&template]);
    assert_eq!(file.map_scale(), Some(15000.0));
    let raw = OcadFile::raw_parameter_strings(&bytes)
        .expect("raw strings")
        .into_iter()
        .find(|s| s.string_type == OcadParameterType::TEMPLATE)
        .expect("template string");
    assert_eq!(raw.bytes, "地図 ä.ocd\ts1\tr1\tc.\\\tx0\ty0\ta0".as_bytes());
}

#[test]
#[ignore = "needs OMSTR_MAP or OMSTR_SUBJECT_COURSES with a real map"]
fn every_non_ascii_parameter_string_in_the_subject_files_is_utf8() {
    for variable in ["OMSTR_MAP", "OMSTR_SUBJECT_COURSES"] {
        let Ok(path) = std::env::var(variable) else {
            continue;
        };
        let bytes = std::fs::read(path).expect("readable map");
        let non_ascii: Vec<_> =
            OcadFile::raw_parameter_strings(&bytes).expect("raw strings").into_iter().filter(|s| !s.is_ascii()).collect();
        let mut types: Vec<i64> = non_ascii.iter().map(|s| s.string_type).collect();
        types.sort();
        types.dedup();
        let counts: Vec<String> = types
            .iter()
            .map(|&t| {
                let of_type: Vec<_> = non_ascii.iter().filter(|s| s.string_type == t).collect();
                format!("type {t}: {}/{}", of_type.iter().filter(|s| s.is_valid_utf8()).count(), of_type.len())
            })
            .collect();
        println!("{variable} non-ASCII parameter strings decoding as UTF-8: {}", counts.join(", "));
        assert!(!non_ascii.is_empty());
        assert!(non_ascii.iter().all(|s| s.is_valid_utf8()));
    }
}
