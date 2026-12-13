use omstr_track::geo::Xy;
use omstr_track::map::MapFeatures;
use omstr_track::route::{profile, CostGrid, CostModel};
use omstr_track::synth::{self, CONTOUR_INTERVAL_M, CRAG, LONE_KNOLL, POND, RIDGE, SINK};
use omstr_track::terrain::Terrain;

const STORED_AS_F32_SLACK_M: f64 = 0.01;

fn terrain_of(features: &MapFeatures) -> Terrain {
    Terrain::new(features, &synth::frame())
}

fn largest_error(terrain: &Terrain) -> (f64, Xy) {
    let mut worst = (0.0, Xy::new(0.0, 0.0));
    for x in (-480..=480).step_by(10) {
        for y in (-160..=430).step_by(10) {
            let at = Xy::new(x as f64, y as f64);
            let Some(truth) = synth::elevation_truth(at) else { continue };
            let error = (terrain.heights().height_at(at) - truth).abs();
            if error > worst.0 {
                worst = (error, at);
            }
        }
    }
    worst
}

#[test]
fn heights_built_from_contours_match_a_known_map_within_half_an_interval() {
    let terrain = terrain_of(&synth::elevation_map_features());
    let (error, at) = largest_error(&terrain);
    assert!(error <= CONTOUR_INTERVAL_M / 2.0 + STORED_AS_F32_SLACK_M, "{error} m off at {at:?}");
}

#[test]
fn the_direction_is_known_where_a_clue_reaches_and_unknown_on_a_knoll_without_one() {
    let terrain = terrain_of(&synth::elevation_map_features());
    for place in [RIDGE, CRAG, SINK, POND, Xy::new(200.0, 200.0)] {
        assert!(terrain.heights().direction_known_at(place), "{place:?}");
    }
    assert!(!terrain.heights().direction_known_at(LONE_KNOLL));
    let rise = terrain.heights().height_at(LONE_KNOLL) - terrain.heights().height_at(LONE_KNOLL + Xy::new(50.0, 0.0));
    assert!((6.5..=8.5).contains(&rise.abs()), "{rise}");
}

#[test]
fn climb_and_descent_between_two_points_are_heights_in_metres() {
    let terrain = terrain_of(&synth::elevation_map_features());
    let climb = terrain.climb_between(SINK, RIDGE);
    assert!((climb.up_m - 40.0).abs() <= 2.0 && climb.down_m <= 1.0 && climb.unsure_m <= 1.0, "{climb:?}");
    let over = terrain.climb_along(&[POND + Xy::new(60.0, 0.0), RIDGE, SINK + Xy::new(-60.0, 0.0)]);
    assert!((over.up_m - 31.0).abs() <= 2.0 && (over.down_m - 31.0).abs() <= 2.0, "{over:?}");
}

#[test]
fn going_up_costs_more_than_coming_down_and_a_steep_descent_more_than_a_gentle_one() {
    let terrain = terrain_of(&synth::elevation_map_features());
    let model = CostModel::default();
    let per_metre = |from: Xy, to: Xy| {
        let found = profile(&terrain, &model, &[from, to]);
        found.equivalent_m / found.distance_m
    };
    let (high, low) = (RIDGE + Xy::new(0.0, -40.0), RIDGE + Xy::new(0.0, -120.0));
    let (up, gentle_down) = (per_metre(low, high), per_metre(high, low));
    assert!(up > 1.5 && gentle_down < 0.9 && up > gentle_down, "{up} {gentle_down}");
    let steep_down = per_metre(CRAG + Xy::new(-15.0, 0.0), CRAG + Xy::new(-60.0, 0.0));
    assert!(steep_down > 1.2 && steep_down > gentle_down, "{steep_down} {gentle_down}");
    let along = profile(&terrain, &model, &[low, high]);
    let rise = synth::elevation_truth(high).unwrap() - synth::elevation_truth(low).unwrap();
    assert!((along.climb.up_m - rise).abs() <= 1.0 && along.climb.down_m < 0.1, "{:?} vs {rise}", along.climb);
}

#[test]
fn the_easiest_route_goes_round_a_steep_knoll_rather_than_over_it() {
    let terrain = terrain_of(&synth::elevation_map_features());
    let model = CostModel::default();
    let grid = CostGrid::build(&terrain, &model, CRAG - Xy::new(200.0, 150.0), CRAG + Xy::new(200.0, 150.0), 5.0);
    let (from, to) = (CRAG - Xy::new(110.0, 0.0), CRAG + Xy::new(110.0, 0.0));
    let route = grid.easiest_route(from, to).unwrap();
    let highest = route.iter().map(|p| terrain.heights().height_at(*p)).fold(f64::NEG_INFINITY, f64::max);
    assert!(highest < 110.0, "{route:?}");
    let easiest = profile(&terrain, &model, &route);
    let straight = profile(&terrain, &model, &[from, to]);
    assert!(easiest.equivalent_m < straight.equivalent_m, "{easiest:?} vs {straight:?}");
}

#[test]
fn doubling_the_climb_parameter_makes_the_route_avoid_more_height() {
    let terrain = terrain_of(&synth::elevation_map_features());
    let (from, to) = (RIDGE - Xy::new(170.0, 40.0), RIDGE + Xy::new(170.0, 40.0));
    let climb_of = |model: CostModel| {
        let grid = CostGrid::build(&terrain, &model, RIDGE - Xy::new(250.0, 250.0), RIDGE + Xy::new(250.0, 250.0), 5.0);
        terrain.climb_along(&grid.easiest_route(from, to).unwrap()).up_m
    };
    let usual = climb_of(CostModel::default());
    let low_climb = climb_of(CostModel { climb_per_m: 2.0 * CostModel::default().climb_per_m, ..CostModel::default() });
    assert!(low_climb <= usual, "{low_climb} vs {usual}");
}

#[cfg(feature = "ocad")]
#[test]
fn height_lines_and_marks_survive_the_ocad_file() {
    let written = synth::elevation_map_features();
    let bytes = written.to_ocad(&synth::grid_reference()).unwrap();
    let course = synth::course(synth::MAPPED);
    let read = MapFeatures::from_ocad_for_course(&bytes, &course.georeference, CONTOUR_INTERVAL_M).unwrap();
    let counts = |f: &MapFeatures| {
        [
            f.contours.len(),
            f.index_contours.len(),
            f.relief_contours.len(),
            f.form_lines.len(),
            f.slope_lines.len(),
            f.knolls.len(),
            f.hollows.len(),
            f.water.len(),
            f.spot_heights.len(),
        ]
    };
    assert_eq!(counts(&read), counts(&written));
    assert_eq!(read.relief_contours[0].relief, written.relief_contours[0].relief);
    assert_eq!(read.spot_heights[0].height_m, synth::POND_LEVEL_M);
    let (error, at) = largest_error(&terrain_of(&read));
    assert!(error <= CONTOUR_INTERVAL_M / 2.0 + STORED_AS_F32_SLACK_M, "{error} m off at {at:?}");
}

