mod support;

use omstr_ocad::{OcadFile, OcadParameterString, OcadParameterType, OcadScaleParameters};
use support::fixture::OcadFixture;

fn strings(texts: &[&str]) -> Vec<OcadParameterString> {
    texts.iter().map(|t| OcadParameterString::parse(OcadParameterType::SCALE_PARAMETERS, 0, t)).collect()
}

#[test]
fn reads_the_real_world_origin_angle_and_coordinate_system() {
    let parsed = OcadScaleParameters::from_parameter_string(
        &strings(&["\tm10000.000000\tg75.0000\tr1\tx530000\ty6972000\ta10.00000000\td250.00\tb0.00\tc0.00\ti6005\te3067"])[0],
    )
    .expect("scale parameters");

    assert_eq!(parsed.map_scale, 10000.0);
    assert!(parsed.real_world_coordinates);
    assert_eq!(parsed.real_world_offset_x, 530000.0);
    assert_eq!(parsed.real_world_offset_y, 6972000.0);
    assert_eq!(parsed.angle_degrees, 10.0);
    assert_eq!(parsed.grid_and_zone, Some(6005));
    assert_eq!(parsed.epsg, Some(3067));
    assert_eq!(parsed.real_world_grid_distance, Some(250.0));
    assert_eq!(parsed.paper_grid_distance, Some(75.0));
    assert_eq!(parsed.local_easting_offset, Some(0.0));
    assert_eq!(parsed.local_northing_offset, Some(0.0));
}

#[test]
fn treats_a_missing_or_zero_epsg_code_as_unknown() {
    let parsed: Vec<OcadScaleParameters> = strings(&[
        "\tm15000.000000\tg50.0000\tr1\tx538000\ty6966000\ta10.00000000\td250.00\tb0.00\tc0.00\ti6005",
        "\tm10000.000000\tg50.0000\tr0\tx0\ty0\ta0.00000000\td250.00\tb0.00\tc0.00\te0\ti1000",
    ])
    .iter()
    .filter_map(OcadScaleParameters::from_parameter_string)
    .collect();

    assert_eq!(parsed.iter().map(|p| p.epsg).collect::<Vec<_>>(), [None, None]);
    assert_eq!(parsed.iter().map(|p| p.real_world_coordinates).collect::<Vec<_>>(), [true, false]);
}

#[test]
fn picks_the_first_string_that_turns_real_world_coordinates_on() {
    let mut file = OcadFile::parse(&OcadFixture::build_default()).expect("fixture parses");
    file.parameter_strings = strings(&[
        "\tm10000.000000\tg50.0000\tr0\tx0\ty0\ta0.00000000\td250.00\tb0.00\tc0.00\te0\ti1000",
        "\tm10000.000000\tg50.0000\tr1\tx530000\ty6972000\ta10.00000000\td250.00\tb0.00\tc0.00\te3067\ti6005",
    ]);

    assert_eq!(file.scale_parameters().len(), 2);
    assert_eq!(file.real_world_scale_parameters().map(|p| p.real_world_offset_x), Some(530000.0));
}
