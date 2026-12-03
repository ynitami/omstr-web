use omstr_model::geodesy::{CoordinateSystemCatalog, Ellipsoid, GeographicCoordinate, GridCoordinate, TransverseMercator};

fn catalog() -> &'static CoordinateSystemCatalog {
    CoordinateSystemCatalog::bundled()
}

fn projection(epsg: i64) -> TransverseMercator {
    catalog().projection(catalog().system(epsg).unwrap_or_else(|| panic!("EPSG:{epsg}")))
}

fn dms(degrees: f64, minutes: f64, seconds: f64) -> f64 {
    degrees + minutes / 60.0 + seconds / 3600.0
}

fn degrees_of(radians: f64) -> f64 {
    radians * 180.0 / std::f64::consts::PI
}

fn assert_close(actual: f64, expected: f64, accuracy: f64, label: &str) {
    assert!((actual - expected).abs() <= accuracy, "{label}: {actual} is not within {accuracy} of {expected}");
}

#[test]
fn tm35fin_inverse_matches_the_national_land_survey_worked_example() {
    let geographic = projection(3067).geographic(GridCoordinate::new(214_141.4227, 7_016_196.1450));
    assert_close(geographic.latitude, dms(63.0, 9.0, 39.93272), 1e-5 / 3600.0, "latitude");
    assert_close(geographic.longitude, dms(21.0, 19.0, 10.81444), 1e-5 / 3600.0, "longitude");
}

#[test]
fn tm35fin_forward_matches_the_national_land_survey_worked_examples() {
    let tm35 = projection(3067);
    let f1 = tm35.grid(GeographicCoordinate::new(degrees_of(1.102369021930), degrees_of(0.372098448769)));
    assert_close(f1.northing, 7_016_196.145, 0.001, "f1 northing");
    assert_close(f1.easting, 214_141.423, 0.001, "f1 easting");
    let f3 = tm35.grid(GeographicCoordinate::new(59.868887715, 24.302773384));
    assert_close(f3.northing, 6_639_884.717, 0.001, "f3 northing");
    assert_close(f3.easting, 348_987.727, 0.001, "f3 easting");
}

#[test]
fn tm21_inverse_matches_the_traficom_report_example() {
    let tm21 = TransverseMercator {
        ellipsoid: Ellipsoid::GRS80,
        latitude_of_origin: 0.0,
        central_meridian: 21.0,
        scale_factor: 0.9996,
        false_easting: 500_000.0,
        false_northing: 0.0,
    };
    let geographic = tm21.geographic(GridCoordinate::new(684_899.0, 6_641_421.0));
    assert_close(geographic.latitude, 59.868890487, 1e-9, "latitude");
    assert_close(geographic.longitude, 24.302779332, 1e-9, "longitude");
}

#[test]
fn japan_plane_rectangular_inverse_matches_the_gsi_calculator() {
    let cases = [
        (6677, 10_000.0, 10_000.0, 36.09008026, 139.94438023),
        (6680, 50_000.0, 50_000.0, 44.44829505, 142.87820471),
        (6669, 20_000.0, -100_000.0, 33.17573323, 128.42773338),
    ];
    for (epsg, x, y, latitude, longitude) in cases {
        let geographic = projection(epsg).geographic(GridCoordinate::new(y, x));
        assert_close(geographic.latitude, latitude, 1e-8, &format!("EPSG:{epsg}"));
        assert_close(geographic.longitude, longitude, 1e-8, &format!("EPSG:{epsg}"));
    }
}

#[test]
fn japan_plane_rectangular_forward_matches_the_gsi_calculator() {
    let cases = [
        (6674, 35.0, 135.0, -110_481.7503, -91_280.6398),
        (6680, 43.0, 141.0, -110_333.1095, -101_916.5961),
        (6683, 26.5, 127.8, 55_425.3129, 29_904.1200),
        (6677, dms(36.0, 6.0, 13.58925), dms(140.0, 5.0, 16.27815), 11_543.6883, 22_916.2436),
    ];
    for (epsg, latitude, longitude, x, y) in cases {
        let grid = projection(epsg).grid(GeographicCoordinate::new(latitude, longitude));
        assert_close(grid.northing, x, 1e-3, &format!("EPSG:{epsg}"));
        assert_close(grid.easting, y, 1e-3, &format!("EPSG:{epsg}"));
    }
}

#[test]
fn jgd2000_zones_share_the_jgd2011_projection() {
    for zone in 1..=19 {
        let jgd2011 = catalog().system(6668 + zone).unwrap();
        let jgd2000 = catalog().system(2442 + zone).unwrap();
        assert_eq!(catalog().projection(jgd2011), catalog().projection(jgd2000), "zone {zone}");
    }
}
