mod support;

use omstr_ocad::{
    Cmyk, OcadElementKind, OcadFile, OcadFileType, OcadObjectType, OcadReadError, OcadRect, OcadSymbolKind,
};
use support::fixture::{coordinate, coordinate_with_flags, FixtureObject, OcadFixture};

fn parse(fixture: OcadFixture) -> OcadFile {
    OcadFile::parse(&fixture.build()).expect("fixture parses")
}

#[test]
fn reads_version_and_file_type_from_header() {
    let file = parse(OcadFixture { file_type: 1, ..Default::default() });

    assert_eq!(file.header.version, 2018);
    assert_eq!(file.header.subversion, 7);
    assert_eq!(file.header.sub_subversion, 11);
    assert_eq!(file.header.file_type, OcadFileType::CourseSetting);
    assert!(file.diagnostics.is_empty());
}

#[test]
fn keeps_color_table_order_with_first_entry_on_top() {
    let file = parse(OcadFixture::default());

    assert_eq!(file.colors.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Purple", "Black", "Yellow"]);
    assert_eq!(file.colors.iter().map(|c| c.table_position).collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(file.colors[0].cmyk, Cmyk::new(35.0, 85.0, 0.0, 0.0));
    assert_eq!(file.colors[1].number, 1);
}

#[test]
fn reads_color_opacity_and_treats_missing_value_as_opaque() {
    let file = parse(OcadFixture { opacity: vec![(1, 66)], ..Default::default() });

    assert_eq!(file.colors.iter().map(|c| c.opacity_percent).collect::<Vec<_>>(), [100.0, 66.0, 100.0]);
}

#[test]
fn reads_scale_and_print_area_from_parameter_strings() {
    let file = parse(OcadFixture { scale: 10000, ..Default::default() });

    assert_eq!(file.map_scale(), Some(10000.0));
    assert_eq!(file.print_area(), Some(OcadRect::new(-10.0, -20.0, 30.0, 40.0)));
}

#[test]
fn reads_each_symbol_kind_with_its_elements() {
    let file = parse(OcadFixture::default());
    let symbols = file.symbols_by_number();

    assert_eq!(symbols.len(), 3);
    assert_eq!(symbols[&109_000].code(), "109.0");
    let OcadSymbolKind::Point(elements) = &symbols[&109_000].kind else {
        panic!("point symbol expected");
    };
    assert_eq!(elements.len(), 1);
    assert_eq!(elements[0].kind, OcadElementKind::Dot);
    assert_eq!(elements[0].diameter, 50);
    let OcadSymbolKind::Line(line) = &symbols[&505_000].kind else {
        panic!("line symbol expected");
    };
    assert_eq!(line.line_width, 25);
    assert!(symbols.values().all(|s| s.parsed_size == s.declared_size));
}

#[test]
fn extent_takes_only_the_placed_coordinate_of_a_point_object() {
    let file = parse(OcadFixture {
        objects: vec![
            FixtureObject::new(109_000, OcadObjectType::Point, vec![coordinate(1000, 2000), coordinate(-30000, 15000)]),
            FixtureObject::new(505_000, OcadObjectType::Line, vec![coordinate(0, 0), coordinate(3000, 500)]),
        ],
        ..Default::default()
    });

    assert_eq!(OcadFile::extent(file.visible_objects()), Some(OcadRect::new(0.0, 0.0, 30.0, 20.0)));
}

#[test]
fn reads_object_coordinates_in_millimetres_keeping_sign() {
    let file = parse(OcadFixture::default());

    assert_eq!(file.objects.len(), 3);
    let point = &file.objects[0];
    assert_eq!(point.coordinates[0].x_mm(), -10.0);
    assert_eq!(point.coordinates[0].y_mm(), 20.0);
    let line = &file.objects[1];
    assert_eq!(line.coordinates.iter().map(|c| c.is_bezier_control()).collect::<Vec<_>>(), [false, true, true, false]);
    assert!(line.coordinates[1].is_first_bezier_control());
    assert!(line.coordinates[2].is_second_bezier_control());
    let area = &file.objects[2];
    assert_eq!(area.coordinates.iter().filter(|c| c.starts_hole()).count(), 1);
}

#[test]
fn reads_text_of_text_objects() {
    let file = parse(OcadFixture {
        objects: vec![FixtureObject {
            text: "Välimäki".to_string(),
            ..FixtureObject::new(109_000, OcadObjectType::Point, vec![coordinate(0, 0)])
        }],
        ..Default::default()
    });

    assert_eq!(file.objects[0].text, "Välimäki");
}

#[test]
fn separates_hidden_and_deleted_objects_from_visible_ones() {
    let object = |status| FixtureObject { status, ..FixtureObject::new(109_000, OcadObjectType::Point, vec![coordinate(0, 0)]) };
    let file = parse(OcadFixture { objects: vec![object(1), object(2), object(0)], ..Default::default() });

    assert_eq!(file.index_entries.len(), 3);
    assert_eq!(file.objects.len(), 2);
    assert_eq!(file.visible_objects().len(), 1);
}

#[test]
fn rejects_files_without_the_ocad_mark() {
    let mut bytes = vec![0x50, 0x4B, 0x03, 0x04];
    bytes.extend([0u8; 100]);

    assert_eq!(OcadFile::parse(&bytes).err(), Some(OcadReadError::NotOcadFile));
}

#[test]
fn rejects_versions_older_than_twelve() {
    let bytes = OcadFixture { version: 11, ..Default::default() }.build();

    assert_eq!(OcadFile::parse(&bytes).err(), Some(OcadReadError::UnsupportedVersion(11)));
}

#[test]
fn flags_versions_newer_than_the_verified_layout() {
    let file = parse(OcadFixture { version: 2019, ..Default::default() });

    assert_eq!(file.diagnostics.iter().map(|d| d.category.as_str()).collect::<Vec<_>>(), ["version"]);
}

#[test]
fn stops_on_block_chain_that_loops_back() {
    let mut bytes = OcadFixture::build_default();
    let block = OcadFile::parse(&bytes).expect("fixture parses").header.first_symbol_block;
    let at = block as usize;
    bytes[at..at + 4].copy_from_slice(&(block as u32).to_le_bytes());

    assert_eq!(OcadFile::parse(&bytes).err(), Some(OcadReadError::BlockChainCycle { offset: block }));
}

#[test]
fn coordinate_flags_survive_negative_values() {
    let c = coordinate_with_flags(-12345, -1, 8, 1);

    assert_eq!(c.x_mm(), -123.45);
    assert_eq!(c.y_mm(), -0.01);
    assert!(c.is_gap());
    assert!(c.is_corner());
    assert!(!c.is_bezier_control());
}
