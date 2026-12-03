use omstr_model::geodesy::{
    CoordinateSystemCatalog, DecimalCoordinateParser, GeographicCoordinate, GeoreferencePair, GeoreferenceProblem, Georeferencer,
    GridReference, ManualGeoreference, TransverseMercator,
};
use omstr_path::Point;

fn jynkanvuori_like() -> GridReference {
    GridReference { epsg: Some(3067), ocad_grid: Some(6005), ..GridReference::new(530_000.0, 6_972_000.0, 10.0, 10_000.0) }
}

fn georeferencer(reference: &GridReference) -> Result<Georeferencer, GeoreferenceProblem> {
    Georeferencer::from_reference(reference, CoordinateSystemCatalog::bundled())
}

fn close(actual: f64, expected: f64, accuracy: f64) -> bool {
    (actual - expected).abs() <= accuracy
}

#[test]
fn the_paper_origin_lands_on_the_real_world_offset() {
    let origin = georeferencer(&jynkanvuori_like()).unwrap().grid(Point::ZERO);
    assert!(close(origin.easting, 530_000.0, 1e-6));
    assert!(close(origin.northing, 6_972_000.0, 1e-6));
}

#[test]
fn paper_north_points_clockwise_from_grid_north_by_the_positive_angle() {
    let up = georeferencer(&jynkanvuori_like()).unwrap().grid(Point::new(0.0, 100.0));
    let bearing = (up.easting - 530_000.0).atan2(up.northing - 6_972_000.0) * 180.0 / std::f64::consts::PI;
    assert!(close(bearing, 10.0, 1e-9));
    assert!(close((up.easting - 530_000.0).hypot(up.northing - 6_972_000.0), 1000.0, 1e-6));
}

#[test]
fn an_unknown_coordinate_system_is_reported_instead_of_guessed() {
    let unknown = GridReference { ocad_grid: Some(999_999), ..GridReference::new(0.0, 0.0, 0.0, 10_000.0) };
    assert_eq!(georeferencer(&unknown), Err(GeoreferenceProblem::UnknownCoordinateSystem { epsg: None, ocad_grid: Some(999_999) }));
}

#[test]
fn a_non_zero_local_offset_is_refused_because_its_meaning_is_unverified() {
    let shifted = GridReference { local_offset_easting: 12.0, ..jynkanvuori_like() };
    assert_eq!(georeferencer(&shifted), Err(GeoreferenceProblem::UnverifiedLocalOffset));
}

#[test]
fn geographic_and_paper_are_inverse() {
    let georeferencer = georeferencer(&jynkanvuori_like()).unwrap();
    let paper = Point::new(412.3, -287.9);
    let back = georeferencer.paper(georeferencer.geographic(paper)).unwrap();
    assert!(close(back.x, paper.x, 1e-6));
    assert!(close(back.y, paper.y, 1e-6));
}

fn pairs(truth: &Georeferencer, papers: &[Point]) -> Vec<GeoreferencePair> {
    papers.iter().map(|paper| GeoreferencePair::new(*paper, truth.geographic(*paper))).collect()
}

#[test]
fn manual_fit_reproduces_an_exact_georeference_from_two_points() {
    let truth = georeferencer(&jynkanvuori_like()).unwrap();
    let manual = ManualGeoreference::fit(&pairs(&truth, &[Point::new(350.0, -200.0), Point::new(580.0, -340.0)])).unwrap();
    for probe in [Point::new(400.0, -250.0), Point::new(600.0, -180.0), Point::new(330.0, -360.0)] {
        let a = truth.geographic(probe);
        let b = manual.georeferencer.geographic(probe);
        let metres = TransverseMercator::local(a).grid(b);
        assert!(metres.easting.hypot(metres.northing) < 0.05, "{probe:?}");
    }
    assert!(close(manual.root_mean_square_metres(), 0.0, 1e-6));
}

#[test]
fn manual_fit_reports_each_residual_in_metres() {
    let truth = georeferencer(&jynkanvuori_like()).unwrap();
    let mut pairs = pairs(&truth, &[Point::new(350.0, -200.0), Point::new(580.0, -340.0), Point::new(600.0, -180.0)]);
    pairs[2].geographic = truth.geographic(Point::new(601.5, -180.0));
    let manual = ManualGeoreference::fit(&pairs).unwrap();
    assert_eq!(manual.residuals_metres.len(), 3);
    let largest = manual.residuals_metres.iter().copied().fold(0.0, f64::max);
    assert!(largest > 5.0 && largest < 15.0, "{largest}");
}

#[test]
fn manual_fit_needs_two_distinct_points() {
    let one = GeoreferencePair::new(Point::ZERO, GeographicCoordinate::new(62.8, 27.6));
    assert_eq!(ManualGeoreference::fit(&[one]), Err(GeoreferenceProblem::TooFewPoints(1)));
    assert_eq!(ManualGeoreference::fit(&[one, one]), Err(GeoreferenceProblem::DegeneratePoints));
}

#[test]
fn parses_decimal_latitude_longitude_copied_from_a_map_service() {
    assert_eq!(DecimalCoordinateParser::parse("62.85123, 27.61234"), Some(GeographicCoordinate::new(62.85123, 27.61234)));
    assert_eq!(DecimalCoordinateParser::parse(" 35.6812362,139.7671248 "), Some(GeographicCoordinate::new(35.6812362, 139.7671248)));
    assert_eq!(DecimalCoordinateParser::parse("35.68 139.76"), Some(GeographicCoordinate::new(35.68, 139.76)));
    assert_eq!(DecimalCoordinateParser::parse("139.76, 35.68, 1"), None);
    assert_eq!(DecimalCoordinateParser::parse("95.0, 10.0"), None);
    assert_eq!(DecimalCoordinateParser::parse("N 35°40′"), None);
}
