use omstr_track::analysis::{ReferenceSpeedSource, RunAnalysis};
use omstr_track::causes::Cause;
use omstr_track::report::Report;
use omstr_track::synth::{self, Synthetic};
use omstr_model::primitives::MapPoint;
use omstr_track::analysis::CourseLeg;
use omstr_track::map::{Vegetation, VegetationArea};
use omstr_track::{analyze_on_map, Analysis, AnalysisError, AnalysisSettings, MapFeatures, MapSettings, RunInput};

#[cfg(feature = "ocad")]
const SYNTHETIC_OCD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/track/mapped/synthetic.ocd");

fn analysis_on(map: &MapFeatures, settings: &AnalysisSettings, adjust: impl Fn(usize, &mut RunInput)) -> (Analysis, Vec<Synthetic>) {
    let frame = synth::frame();
    let runners = synth::mapped_runners();
    let synthetic: Vec<Synthetic> = runners.iter().map(|runner| synth::synthesize(runner, &frame)).collect();
    let inputs: Vec<RunInput> = runners
        .iter()
        .zip(&synthetic)
        .enumerate()
        .map(|(index, (runner, s))| {
            let mut input = RunInput::new(runner.name, s.gpx.clone());
            adjust(index, &mut input);
            input
        })
        .collect();
    (analyze_on_map(&synth::course(synth::MAPPED), Some(map), &inputs, settings).unwrap(), synthetic)
}

fn mapped() -> (Analysis, Vec<Synthetic>) {
    analysis_on(&synth::map_features(), &AnalysisSettings::default(), |_, _| {})
}

fn run(analysis: &Analysis, index: usize) -> &RunAnalysis {
    analysis.runs[index].as_ref().unwrap()
}

const PLANTED: [(&str, &str, Cause); 10] = [
    ("Hさん", "61-62", Cause::AvoidsRough),
    ("Hさん", "63-64", Cause::Climb),
    ("Hさん", "64-65", Cause::Hesitation),
    ("Iさん", "61-62", Cause::Rough),
    ("Iさん", "62-63", Cause::Path),
    ("Iさん", "65-F2", Cause::Direction),
    ("Jさん", "63-64", Cause::AvoidsClimb),
    ("Jさん", "64-65", Cause::Direction),
    ("Kさん", "S2-61", Cause::Direction),
    ("Kさん", "64-65", Cause::Stop),
];

fn has_cause(report: &Report, run: &str, leg_key: &str, cause: Cause) -> bool {
    report.findings.iter().any(|f| f.run == run && f.leg_key == leg_key && f.causes.contains(&cause))
}

#[test]
fn every_control_on_the_mapped_course_is_found_within_a_second() {
    let (analysis, synthetic) = mapped();
    for (index, truth) in synthetic.iter().enumerate() {
        let run = run(&analysis, index);
        assert_eq!(truth.punches.len(), run.detection.passages.len());
        for ((code, time), passage) in truth.punches.iter().zip(&run.detection.passages) {
            let passage = passage.unwrap_or_else(|| panic!("{} missed {code}", run.name));
            assert!((passage.time - time).abs() <= 1.0, "{} {code}: {} against {}", run.name, passage.time, time);
        }
    }
}

/// 植え込んだミスはその区間に植え込んだ理由の名前で出て、植え込んでいない区間には何も出ない
#[test]
fn each_planted_mistake_comes_out_under_its_cause_and_nothing_else_is_found() {
    let report = mapped().0.report();
    for (run, leg_key, cause) in PLANTED {
        assert!(has_cause(&report, run, leg_key, cause), "{run} {leg_key} should show {cause:?}");
    }
    for finding in &report.findings {
        assert!(
            PLANTED.iter().any(|(run, leg_key, _)| finding.run == *run && finding.leg_key == *leg_key),
            "{} {} {} {:?} was not planted",
            finding.run,
            finding.leg_key,
            finding.kind,
            finding.causes
        );
    }
}

/// 植えた区間ごとに出る候補の種類と理由の組を、出る順にすべて固める。K さん 64-65 の引き返しは立ち止まったまま向きが変わっただけなので stop
#[test]
fn each_planted_leg_gives_exactly_these_kinds_and_causes() {
    use Cause::*;
    let report = mapped().0.report();
    let found: Vec<(&str, &str, &str, Vec<Cause>)> =
        report.findings.iter().map(|f| (f.run.as_str(), f.leg_key.as_str(), f.kind.as_str(), f.causes.clone())).collect();
    let expected: Vec<(&str, &str, &str, Vec<Cause>)> = vec![
        ("Hさん", "61-62", "off_direction", vec![AvoidsRough]),
        ("Hさん", "63-64", "slowdown", vec![Climb]),
        ("Hさん", "64-65", "slowdown", vec![Hesitation]),
        ("Iさん", "61-62", "slowdown", vec![Rough]),
        ("Iさん", "62-63", "off_direction", vec![Path]),
        ("Iさん", "62-63", "off_direction", vec![Path]),
        ("Iさん", "65-F2", "reversal", vec![Direction]),
        ("Iさん", "65-F2", "off_direction", vec![Direction]),
        ("Iさん", "65-F2", "reversal", vec![Direction]),
        ("Jさん", "63-64", "off_direction", vec![AvoidsClimb]),
        ("Jさん", "64-65", "off_direction", vec![Direction]),
        ("Kさん", "S2-61", "off_direction", vec![Direction]),
        ("Kさん", "64-65", "slowdown", vec![Stop]),
        ("Kさん", "64-65", "stop", vec![Stop]),
        ("Kさん", "64-65", "reversal", vec![Stop]),
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_causes_1_vocabulary_is_fixed() {
    let report = mapped().0.report();
    let vocabulary = &report.map.as_ref().unwrap().vocabulary;
    let words: Vec<(String, Vec<String>, bool)> = vocabulary
        .causes
        .iter()
        .map(|cause| {
            let json = serde_json::to_value(cause).unwrap();
            let name = json["name"].as_str().unwrap().to_string();
            let applies_to = json["appliesTo"].as_array().unwrap().iter().map(|group| group.as_str().unwrap().to_string()).collect();
            (name, applies_to, json["unexplainedByMap"].as_bool().unwrap())
        })
        .collect();
    let expected = [
        ("easier_route", vec!["off_direction"], false),
        ("path", vec!["off_direction"], false),
        ("avoids_rough", vec!["off_direction"], false),
        ("avoids_climb", vec!["off_direction"], false),
        ("direction", vec!["off_direction"], true),
        ("stop", vec!["off_direction", "slowdown"], true),
        ("rough", vec!["slowdown"], false),
        ("climb", vec!["slowdown"], false),
        ("hesitation", vec!["slowdown"], true),
    ]
    .map(|(name, applies_to, unexplained)| (name.to_string(), applies_to.into_iter().map(String::from).collect::<Vec<_>>(), unexplained));
    assert_eq!(vocabulary.version, "causes-1");
    assert_eq!(words, expected);
}

#[test]
fn findings_carry_the_vocabulary_and_whether_the_map_explains_them() {
    let report = mapped().0.report();
    let map = report.map.as_ref().unwrap();
    assert_eq!(map.vocabulary.version, "causes-1");
    assert_eq!(map.vocabulary.causes.len(), Cause::ALL.len());
    for finding in &report.findings {
        let unexplained = finding.causes.iter().all(|cause| cause.unexplained_by_map());
        assert_eq!(finding.unexplained_by_map, Some(unexplained), "{} {}", finding.run, finding.leg_key);
    }
}

/// 通れない所を横切らない区間では、最も走りやすいルートの手間が直線を超えず、通れない所も通らない
#[test]
fn the_easiest_route_never_costs_more_than_the_straight_line() {
    let (analysis, _) = mapped();
    let map = analysis.map.as_ref().unwrap();
    assert_eq!(map.legs.len(), 6);
    for leg in &map.legs {
        assert!(!leg.straight_blocked);
        let (line, easiest) = leg.easiest.as_ref().unwrap();
        assert!(easiest.equivalent_m <= leg.straight.equivalent_m + 1e-6, "{}-{}", leg.from, leg.to);
        assert!(!map.terrain.crosses_impassable(line));
    }
    let report = analysis.report();
    let around_thicket = report.map.as_ref().unwrap().legs.iter().find(|leg| leg.leg_key == "61-62").unwrap();
    let easiest = around_thicket.easiest.as_ref().unwrap();
    assert!(easiest.rough_share < 0.01 && easiest.equivalent_m < around_thicket.straight.equivalent_m * 0.9);
}

/// 遠回りした区間の遅れはルート選びの損に、立ち止まった区間の遅れは走り方の損に入る
#[test]
fn the_delay_splits_into_route_choice_and_execution() {
    let report = mapped().0.report();
    let leg = |run: &str, leg_key: &str| {
        let run = report.runs.iter().find(|r| r.name == run).unwrap();
        let route = run.legs.iter().find(|l| l.leg_key == leg_key).unwrap().route.clone().unwrap();
        (route.route_loss_s.unwrap(), route.execution_loss_s.unwrap())
    };
    let (route, execution) = leg("Jさん", "64-65");
    assert!(route > 20.0 && execution.abs() < 10.0, "wrong exit: {route} {execution}");
    let (route, execution) = leg("Kさん", "64-65");
    assert!(execution > 20.0 && route.abs() < 5.0, "stop: {route} {execution}");
}

#[test]
fn an_unusable_reference_speed_is_refused() {
    let frame = synth::frame();
    let runners = synth::mapped_runners();
    let inputs: Vec<RunInput> = runners.iter().map(|r| RunInput::new(r.name, synth::synthesize(r, &frame).gpx)).collect();
    let course = synth::course(synth::MAPPED);
    let map = synth::map_features();
    for speed in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut inputs = inputs.clone();
        inputs[1].reference_speed_mps = Some(speed);
        match analyze_on_map(&course, Some(&map), &inputs, &AnalysisSettings::default()) {
            Err(AnalysisError::ReferenceSpeed { run, value }) => {
                assert_eq!(run, 1);
                assert!(value.to_bits() == speed.to_bits(), "{value} against {speed}");
            }
            other => panic!("{speed}: {:?}", other.map(|_| ())),
        }
    }
}

#[test]
fn an_unusable_contour_interval_is_refused() {
    let course = synth::course(synth::MAPPED);
    for interval in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        let mut map = synth::map_features();
        map.contour_interval_m = interval;
        match analyze_on_map(&course, Some(&map), &[], &AnalysisSettings::default()) {
            Err(AnalysisError::ContourInterval(problem)) => assert!(problem.0.to_bits() == interval.to_bits()),
            other => panic!("{interval}: {:?}", other.map(|_| ())),
        }
        assert!(omstr_track::map::check_contour_interval(interval).is_err());
    }
    assert!(omstr_track::map::check_contour_interval(2.5).is_ok());
}

#[cfg(feature = "ocad")]
#[test]
fn the_ocad_reader_refuses_an_unusable_contour_interval() {
    let bytes = std::fs::read(SYNTHETIC_OCD).unwrap();
    let course = synth::course(synth::MAPPED);
    let identity = omstr_model::primitives::AffineTransform2D::IDENTITY;
    for interval in [0.0, -5.0, f64::NAN] {
        assert!(MapFeatures::from_ocad_for_course(&bytes, &course.georeference, interval).is_err(), "{interval}");
        assert!(MapFeatures::from_ocad(&bytes, &identity, interval).is_err(), "{interval}");
    }
    assert!(MapFeatures::from_ocad(&bytes, &identity, synth::CONTOUR_INTERVAL_M).is_ok());
}

#[test]
fn a_grid_too_large_to_hold_is_refused() {
    let course = synth::course(synth::MAPPED);
    let map = synth::map_features();
    let refused = |settings: MapSettings| {
        let settings = AnalysisSettings { map: settings, ..AnalysisSettings::default() };
        match analyze_on_map(&course, Some(&map), &[], &settings) {
            Err(AnalysisError::MapSettings(problem)) => problem.field,
            other => panic!("{:?}", other.map(|_| ())),
        }
    };
    assert_eq!(refused(MapSettings { grid_cell_m: 0.01, ..MapSettings::default() }), "gridCellM");
    assert_eq!(refused(MapSettings { grid_margin_m: 1.0e7, ..MapSettings::default() }), "gridMarginM");
    assert_eq!(refused(MapSettings { grid_margin_m: 1.0e300, ..MapSettings::default() }), "gridMarginM");
    let wide = AnalysisSettings { map: MapSettings { grid_margin_m: 5000.0, ..MapSettings::default() }, ..AnalysisSettings::default() };
    assert!(analyze_on_map(&course, Some(&map), &[], &wide).is_ok());
}

#[test]
fn a_given_reference_speed_is_used_as_is() {
    let (analysis, _) = analysis_on(&synth::map_features(), &AnalysisSettings::default(), |index, input| {
        if index == 0 {
            input.reference_speed_mps = Some(3.0);
        }
    });
    assert_eq!(run(&analysis, 0).reference_speed, Some((3.0, ReferenceSpeedSource::Given)));
    assert!(matches!(run(&analysis, 1).reference_speed, Some((_, ReferenceSpeedSource::Estimated))));
}

/// しきい値と手間の係数は外から渡した値で判定が変わる
#[test]
fn thresholds_and_costs_come_from_the_settings() {
    let mut settings = AnalysisSettings::default();
    settings.map.causes.rough_share_gap = 2.0;
    let report = analysis_on(&synth::map_features(), &settings, |_, _| {}).0.report();
    assert!(!has_cause(&report, "Hさん", "61-62", Cause::AvoidsRough));

    let mut settings = AnalysisSettings::default();
    settings.map.cost.fight = settings.map.cost.forest;
    let report = analysis_on(&synth::map_features(), &settings, |_, _| {}).0.report();
    let through_thicket = report.map.as_ref().unwrap().legs.iter().find(|leg| leg.leg_key == "61-62").unwrap();
    assert!((through_thicket.easiest.as_ref().unwrap().distance_m - through_thicket.straight.distance_m).abs() < 1.0);
}

#[test]
fn settings_and_features_read_back_from_json() {
    let settings: MapSettings = serde_json::from_str(r#"{"causes":{"roughShareGap":0.5},"cost":{"fight":6}}"#).unwrap();
    assert_eq!(settings.causes.rough_share_gap, 0.5);
    assert_eq!(settings.cost.fight, 6.0);
    assert_eq!(settings.cost.forest, MapSettings::default().cost.forest);
    assert_eq!(settings.grid_cell_m, MapSettings::default().grid_cell_m);

    let features = synth::map_features();
    let back: MapFeatures = serde_json::from_str(&serde_json::to_string(&features).unwrap()).unwrap();
    assert_eq!(back, features);
}

#[cfg(feature = "ocad")]
#[test]
fn features_read_from_the_ocad_file_give_the_same_findings() {
    let read = features_from_the_fixture_ocd();
    let written = synth::map_features();
    assert_eq!(read.contours.len(), written.contours.len());
    assert_eq!(read.vegetation.len(), written.vegetation.len());
    assert_eq!(read.paths.len(), written.paths.len());
    assert_eq!(read.barriers.len(), written.barriers.len());
    assert_eq!(read.impassable.len(), written.impassable.len());
    for (a, b) in read.paths[0].iter().zip(&written.paths[0]) {
        assert!((a.x - b.x).abs() < 0.02 && (a.y - b.y).abs() < 0.02, "{a:?} against {b:?}");
    }
    let causes = |report: Report| report.findings.into_iter().map(|f| (f.run, f.leg_key, f.causes)).collect::<Vec<_>>();
    let from_ocad = causes(analysis_on(&read, &AnalysisSettings::default(), |_, _| {}).0.report());
    assert_eq!(from_ocad, causes(mapped().0.report()));
}

#[cfg(feature = "ocad")]
fn features_from_the_fixture_ocd() -> MapFeatures {
    let course = synth::course(synth::MAPPED);
    MapFeatures::from_ocad_for_course(&std::fs::read(SYNTHETIC_OCD).unwrap(), &course.georeference, synth::CONTOUR_INTERVAL_M).unwrap()
}

#[cfg(feature = "ocad")]
#[test]
fn the_fixture_ocd_is_the_synthetic_map_byte_for_byte() {
    let written = synth::map_ocd();
    if std::env::var_os("OMSTR_TRACK_BLESS").is_some() {
        std::fs::write(SYNTHETIC_OCD, &written).unwrap();
    }
    let fixed = std::fs::read(SYNTHETIC_OCD).unwrap();
    assert!(fixed == written, "fixtures/track/mapped/synthetic.ocd differs from synth::map_ocd()");
}

#[cfg(feature = "ocad")]
#[test]
fn a_wall_and_a_forbidden_area_read_from_the_ocad_file_cannot_be_crossed() {
    use omstr_track::geo::Xy;
    use omstr_track::route::{CostGrid, CostModel};
    use omstr_track::terrain::Terrain;

    let read = features_from_the_fixture_ocd();
    let terrain = Terrain::new(&read, &synth::frame());
    let grid = CostGrid::build(&terrain, &CostModel::default(), Xy::new(1050.0, -450.0), Xy::new(1900.0, 50.0), 5.0);
    let [wall_from, wall_to] = synth::WALL;
    let [low, high] = synth::FORBIDDEN_AREA;
    let across_wall = [Xy::new((wall_from.x + wall_to.x) / 2.0, wall_from.y + 50.0), Xy::new((wall_from.x + wall_to.x) / 2.0, wall_from.y - 50.0)];
    let across_area = [Xy::new((low.x + high.x) / 2.0, high.y + 50.0), Xy::new((low.x + high.x) / 2.0, low.y - 50.0)];
    for line in [across_wall, across_area] {
        assert!(terrain.crosses_impassable(&line), "{line:?}");
        let route = grid.easiest_route(line[0], line[1]).unwrap();
        assert!(!terrain.crosses_impassable(&route), "{route:?}");
    }
}

#[cfg(feature = "ocad")]
#[test]
fn impassable_vegetation_read_from_the_ocad_file_cannot_be_crossed() {
    use omstr_track::geo::Xy;
    use omstr_track::terrain::Terrain;

    let read = features_from_the_fixture_ocd();
    let terrain = Terrain::new(&read, &synth::frame());
    let [low, high] = synth::IMPASSABLE_VEGETATION;
    let middle = Xy::new((low.x + high.x) / 2.0, (low.y + high.y) / 2.0);
    assert!(terrain.is_impassable(middle));
    assert!(terrain.crosses_impassable(&[Xy::new(low.x - 20.0, middle.y), Xy::new(high.x + 20.0, middle.y)]));
}

fn leg<'a>(analysis: &'a Analysis, leg_key: &str) -> &'a CourseLeg {
    analysis.map.as_ref().unwrap().legs.iter().find(|leg| analysis.course.leg_key(leg.from, leg.to) == leg_key).unwrap()
}

fn paper(x: f64, y: f64) -> MapPoint {
    MapPoint::new(x / 10.0, y / 10.0)
}

#[test]
fn a_pond_on_the_straight_line_blocks_it_and_the_easiest_route_goes_round() {
    let mut features = synth::map_features();
    let pond: Vec<MapPoint> = (0..8)
        .map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / 8.0;
            paper(1150.0 + 20.0 * angle.cos(), 2.0 + 20.0 * angle.sin())
        })
        .collect();
    features.impassable.push(vec![pond]);
    let analysis = analyze_on_map(&synth::course(synth::MAPPED), Some(&features), &[], &AnalysisSettings::default()).unwrap();
    let leg = leg(&analysis, "S2-61");
    assert!(leg.straight_blocked);
    let (line, easiest) = leg.easiest.as_ref().unwrap();
    assert!(line.len() > 2 && easiest.distance_m > leg.straight.distance_m, "{line:?}");
    assert!(!analysis.map.as_ref().unwrap().terrain.crosses_impassable(line), "{line:?}");
}

#[test]
fn a_control_just_inside_a_pond_still_gets_routes_that_stop_at_the_bank() {
    let mut features = synth::map_features();
    features.impassable.push(vec![vec![paper(1299.5, -6.0), paper(1311.5, -6.0), paper(1311.5, 6.0), paper(1299.5, 6.0)]]);
    let analysis = analyze_on_map(&synth::course(synth::MAPPED), Some(&features), &[], &AnalysisSettings::default()).unwrap();
    let terrain = &analysis.map.as_ref().unwrap().terrain;
    let control = omstr_track::geo::Xy::new(1300.0, 0.0);
    assert!(terrain.is_impassable(control));
    let leg = leg(&analysis, "S2-61");
    let (line, _) = leg.easiest.as_ref().unwrap();
    assert!(!terrain.crosses_impassable(line), "{line:?}");
    assert!(line.last().unwrap().distance(control) < 2.0, "{line:?}");
    assert!(!leg.candidates.is_empty());
    for candidate in &leg.candidates {
        assert!(!terrain.crosses_impassable(&candidate.line), "{:?}", candidate.line);
    }
}

#[test]
fn the_straight_line_is_kept_when_the_grid_route_costs_more() {
    let mut features = MapFeatures::new(synth::CONTOUR_INTERVAL_M);
    features.vegetation.push(VegetationArea { class: Vegetation::Fight, rings: vec![vec![paper(1120.0, 20.0), paper(1130.0, 20.0), paper(1130.0, 30.0), paper(1120.0, 30.0)]] });
    let mut settings = AnalysisSettings::default();
    settings.map.grid_cell_m = 50.0;
    let analysis = analyze_on_map(&synth::course(synth::MAPPED), Some(&features), &[], &settings).unwrap();
    let leg = leg(&analysis, "S2-61");
    assert!(!leg.straight_blocked);
    assert_eq!(leg.straight.rough_m, 0.0);
    let (line, easiest) = leg.easiest.as_ref().unwrap();
    assert_eq!(line.len(), 2, "{line:?}");
    assert_eq!(easiest, &leg.straight);
}

#[test]
fn the_straight_line_stands_in_when_the_grid_finds_no_way_through_a_gap() {
    let mut features = MapFeatures::new(synth::CONTOUR_INTERVAL_M);
    features.barriers.push(vec![paper(1050.0, 1.0), paper(1050.0, 50.0), paper(950.0, 50.0), paper(950.0, -50.0), paper(1050.0, -50.0), paper(1050.0, -1.0)]);
    let analysis = analyze_on_map(&synth::course(synth::MAPPED), Some(&features), &[], &AnalysisSettings::default()).unwrap();
    let leg = leg(&analysis, "S2-61");
    assert!(!leg.straight_blocked);
    let (line, easiest) = leg.easiest.as_ref().unwrap();
    assert_eq!(line.len(), 2, "{line:?}");
    assert_eq!(easiest, &leg.straight);
}

#[test]
fn unusable_map_settings_are_refused() {
    let course = synth::course(synth::MAPPED);
    let map = synth::map_features();
    let refused = |settings: MapSettings| {
        let settings = AnalysisSettings { map: settings, ..AnalysisSettings::default() };
        match analyze_on_map(&course, Some(&map), &[], &settings) {
            Err(AnalysisError::MapSettings(problem)) => problem.field,
            other => panic!("{:?}", other.map(|_| ())),
        }
    };
    let read = |json: &str| serde_json::from_str::<MapSettings>(json).unwrap();
    assert_eq!(refused(read(r#"{"gridCellM":0}"#)), "gridCellM");
    assert_eq!(refused(read(r#"{"gridCellM":-5}"#)), "gridCellM");
    assert_eq!(refused(read(r#"{"cost":{"fight":-1}}"#)), "cost.fight");
    assert_eq!(refused(read(r#"{"cost":{"climbPerM":-0.5}}"#)), "cost.climbPerM");
    assert_eq!(refused(read(r#"{"causes":{"stopSpeedMps":-0.1}}"#)), "causes.stopSpeedMps");
    let mut settings = MapSettings::default();
    settings.cost.path = f64::NAN;
    assert_eq!(refused(settings), "cost.path");
    settings = MapSettings::default();
    settings.grid_cell_m = f64::INFINITY;
    assert_eq!(refused(settings), "gridCellM");
    assert!(analyze_on_map(&course, Some(&map), &[], &AnalysisSettings::default()).is_ok());
}


#[cfg(feature = "ocad")]
#[test]
fn control_circles_printed_on_the_map_survive_the_ocad_file() {
    let mut written = synth::map_features();
    written.controls = vec![MapPoint::new(40.0, -12.5), MapPoint::new(-8.0, 30.0)];
    let bytes = written.to_ocad(&synth::grid_reference()).unwrap();
    let course = synth::course(synth::MAPPED);
    let read = MapFeatures::from_ocad_for_course(&bytes, &course.georeference, synth::CONTOUR_INTERVAL_M).unwrap();
    assert_eq!(read.controls.len(), written.controls.len());
    for (a, b) in read.controls.iter().zip(&written.controls) {
        assert!((a.x - b.x).abs() < 0.02 && (a.y - b.y).abs() < 0.02, "{a:?} against {b:?}");
    }
    let without = synth::map_features().to_ocad(&synth::grid_reference()).unwrap();
    assert!(MapFeatures::from_ocad_for_course(&without, &course.georeference, synth::CONTOUR_INTERVAL_M).unwrap().controls.is_empty());
}
