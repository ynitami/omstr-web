use omstr_model::geodesy::{CoordinateSystemCatalog, GeographicCoordinate};

fn catalog() -> &'static CoordinateSystemCatalog {
    CoordinateSystemCatalog::bundled()
}

#[test]
fn the_catalog_holds_tm35fin_and_all_nineteen_japanese_zones() {
    assert!(catalog().system(3067).is_some());
    assert_eq!((6669..=6687).filter_map(|epsg| catalog().system(epsg)).count(), 19);
    assert_eq!((2443..=2461).filter_map(|epsg| catalog().system(epsg)).count(), 19);
}

#[test]
fn grid_and_geographic_are_inverse_across_every_zone() {
    for system in &catalog().systems {
        let tm = catalog().projection(system);
        let latitude = if system.latitude_of_origin == 0.0 { 63.0 } else { system.latitude_of_origin + 0.3 };
        let origin = GeographicCoordinate::new(latitude, system.central_meridian + 1.2);
        let back = tm.geographic(tm.grid(origin));
        assert!((back.latitude - origin.latitude).abs() <= 1e-10, "{}", system.name);
        assert!((back.longitude - origin.longitude).abs() <= 1e-10, "{}", system.name);
    }
}

#[test]
fn the_zone_origin_maps_to_the_false_origin() {
    for epsg in [6669, 6677, 6687] {
        let system = catalog().system(epsg).unwrap();
        let grid = catalog().projection(system).grid(GeographicCoordinate::new(system.latitude_of_origin, system.central_meridian));
        assert!(grid.easting.abs() <= 1e-6, "EPSG:{epsg}");
        assert!(grid.northing.abs() <= 1e-6, "EPSG:{epsg}");
    }
}
