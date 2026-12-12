use omstr_model::primitives::MapPoint;
use omstr_track::analysis::CourseLeg;
use omstr_track::candidates::CandidateKind;
use omstr_track::causes::{Cause, Evidence};
use omstr_track::geo::Xy;
use omstr_track::route::CostModel;
use omstr_track::synth::{self, judged_control as c, Move};
use omstr_track::{analyze_on_map, Analysis, AnalysisSettings, MapFeatures, RunInput};

const HILL: Xy = Xy::new(1450.0, -1100.0);
const HILL_RADIUS_M: f64 = 400.0;
const RING_SPACING_M: f64 = 50.0;
const HILL_LEG: (usize, usize) = (4, 5);

fn paper(p: Xy) -> MapPoint {
    MapPoint::new(p.x / 10.0, p.y / 10.0)
}

fn hill_map() -> MapFeatures {
    let mut features = MapFeatures::new(synth::CONTOUR_INTERVAL_M);
    let mut radius = HILL_RADIUS_M;
    while radius > 0.0 {
        features.contours.push(
            (0..=72)
                .map(|i| {
                    let angle = std::f64::consts::TAU * (i % 72) as f64 / 72.0;
                    paper(HILL + Xy::new(angle.cos(), angle.sin()).scale(radius))
                })
                .collect(),
        );
        radius -= RING_SPACING_M;
    }
    features.knolls.push(paper(HILL));
    features
}

fn without_elevation(gpx: &str) -> String {
    let mut out = String::with_capacity(gpx.len());
    let mut rest = gpx;
    while let Some(start) = rest.find("<ele>") {
        out.push_str(&rest[..start]);
        let end = rest[start..].find("</ele>").expect("a closed ele") + start + "</ele>".len();
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn over_the_hill_on_foot() -> RunInput {
    let mut legs = synth::judged_legs(3.4);
    legs[4] = vec![
        Move::To(HILL - Xy::new(250.0, 0.0), 3.4),
        Move::To(HILL - Xy::new(170.0, 0.0), 1.0),
        Move::To(c("75"), 3.4),
        Move::Punch("75"),
    ];
    let runner = synth::judged_runner("hill", 1.0, legs);
    let gpx = without_elevation(&synth::synthesize(&runner, &synth::frame()).gpx);
    assert!(!gpx.contains("<ele>"));
    RunInput::new(runner.name, gpx)
}

fn hill_leg(analysis: &Analysis) -> &CourseLeg {
    analysis.map.as_ref().unwrap().leg(HILL_LEG.0, HILL_LEG.1).unwrap()
}

fn closest_to_the_top(line: &[Xy]) -> f64 {
    let mut closest = f64::INFINITY;
    for pair in line.windows(2) {
        let steps = (pair[0].distance(pair[1]) / 5.0).ceil().max(1.0) as usize;
        for step in 0..=steps {
            closest = closest.min((pair[0] + (pair[1] - pair[0]).scale(step as f64 / steps as f64)).distance(HILL));
        }
    }
    closest
}

#[test]
fn a_hill_on_the_leg_makes_the_low_climb_candidate_go_round_where_the_easiest_goes_over() {
    let analysis = analyze_on_map(&synth::judged_course(), Some(&hill_map()), &[], &AnalysisSettings::default()).unwrap();
    let leg = hill_leg(&analysis);
    let easiest = leg.candidates.iter().find(|candidate| candidate.covers(CandidateKind::Easiest)).expect("an easiest candidate");
    let low_climb = leg.candidates.iter().find(|candidate| candidate.covers(CandidateKind::LowClimb)).expect("a low-climb candidate");
    assert_ne!(easiest.kind, low_climb.kind, "{:?}", leg.candidates);
    assert!(closest_to_the_top(&easiest.line) < 100.0, "{}", closest_to_the_top(&easiest.line));
    assert!(closest_to_the_top(&low_climb.line) > 200.0, "{}", closest_to_the_top(&low_climb.line));
    assert!(low_climb.profile.climb.up_m + 10.0 < easiest.profile.climb.up_m, "{:?} {:?}", low_climb.profile.climb, easiest.profile.climb);
    assert!(easiest.profile.climb.up_m > 30.0 && easiest.profile.climb.unsure_m < 1.0, "{:?}", easiest.profile.climb);
}

#[test]
fn the_low_climb_search_doubles_the_climb_part_of_the_slope_cost() {
    let settings = AnalysisSettings::default();
    let model = settings.map.cost;
    let low_climb = settings.map.candidates.low_climb_model(&model);
    for gradient in [0.05, 0.1, 0.3] {
        assert!(((low_climb.along_slope(gradient) - 1.0) - 2.0 * (model.along_slope(gradient) - 1.0)).abs() < 1e-9);
    }
    for gradient in [-0.1, -0.3] {
        assert!((low_climb.along_slope(gradient) - model.along_slope(gradient)).abs() < 1e-9);
    }
    assert!((low_climb.climb_per_m - 2.0 * CostModel::default().climb_per_m).abs() < 1e-9);
}

#[test]
fn walking_up_the_hill_is_a_climb_by_the_map_heights_without_any_gps_elevation() {
    let analysis = analyze_on_map(&synth::judged_course(), Some(&hill_map()), &[over_the_hill_on_foot()], &AnalysisSettings::default()).unwrap();
    let run = analysis.runs[0].as_ref().unwrap();
    let route = run.routes[4].as_ref().expect("the hill leg is read on the map");
    let climb = route
        .diagnoses
        .iter()
        .find(|diagnosis| diagnosis.causes.contains(&Cause::Climb))
        .unwrap_or_else(|| panic!("{:#?}", route.diagnoses));
    let Evidence::Slowdown(evidence) = &climb.evidence else { panic!("{climb:?}") };
    assert!(evidence.gradient.is_some_and(|g| g >= 0.08), "{evidence:?}");
    for (index, other) in run.routes.iter().enumerate().filter(|(index, _)| *index != 4) {
        assert!(other.iter().flat_map(|r| &r.diagnoses).all(|d| !d.causes.contains(&Cause::Climb)), "leg {index}");
    }
}

#[test]
fn gps_elevation_of_the_runs_tells_which_way_is_up_on_a_hill_without_other_clues() {
    let frame = synth::frame();
    let course = synth::course(synth::MAPPED);
    let map = synth::map_features();
    let runs: Vec<RunInput> = synth::mapped_runners().iter().map(|runner| RunInput::new(runner.name, synth::synthesize(runner, &frame).gpx)).collect();
    let known_on_the_hill = |runs: &[RunInput]| {
        let analysis = analyze_on_map(&course, Some(&map), runs, &AnalysisSettings::default()).unwrap();
        analysis.map.as_ref().unwrap().terrain.heights().direction_known_at(synth::HILL + Xy::new(40.0, 0.0))
    };
    assert!(!known_on_the_hill(&[]));
    assert!(known_on_the_hill(&runs));
}
