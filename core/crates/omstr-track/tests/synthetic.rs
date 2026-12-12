use omstr_track::course::CourseDefinition;
use omstr_track::geo::LocalFrame;
use omstr_track::gpx::parse_gpx;
use omstr_track::run::Run;
use omstr_track::terrain::Vegetation;
use omstr_track::{analyze, synth, AnalysisSettings};

fn analysis() -> omstr_track::Analysis {
    let frame = LocalFrame::new(synth::ORIGIN);
    let course = CourseDefinition::parse_csv("sample", &synth::course_csv(&frame)).unwrap();
    let runs: Vec<Run> = synth::runners()
        .iter()
        .map(|runner| Run::from_gpx(runner.name, &parse_gpx(&synth::gpx(runner, &frame)).unwrap(), &frame).unwrap())
        .collect();
    analyze(&course, &runs, frame, Some(synth::terrain()), AnalysisSettings::default())
}

#[test]
fn every_control_is_found_for_every_runner() {
    for run in analysis().runs {
        assert!(run.passages.iter().all(Option::is_some), "{} missed a control", run.name);
        for (passage, leg) in run.passages.iter().zip(&run.legs) {
            assert!(passage.unwrap().distance_m < 30.0);
            assert!(leg.is_some());
        }
    }
}

#[test]
fn gps_offset_is_recovered_within_a_few_metres() {
    let expected = synth::runners();
    for (run, runner) in analysis().runs.iter().zip(&expected) {
        let error = run.offset.add(runner.gps_offset).length();
        assert!(error < 4.0, "{}: offset {:?} vs gps {:?}", run.name, run.offset, runner.gps_offset);
    }
}

#[test]
fn the_planted_wobble_and_stop_are_reported_on_the_right_legs() {
    let analysis = analysis();
    let mine = &analysis.runs[0];
    let legs: Vec<_> = mine.legs.iter().map(|leg| leg.as_ref().unwrap()).collect();
    assert_eq!(legs[2].off_direction.len(), 1, "leg 32→33");
    assert!(legs[2].off_direction[0].estimated_loss_s > 20.0);
    assert_eq!(legs[4].slowdowns.len(), 1, "leg 34→35");
    assert!(legs[4].slowdowns[0].estimated_loss_s > 15.0);
    for (index, leg) in legs.iter().enumerate() {
        if index != 2 {
            assert!(leg.off_direction.is_empty(), "unexpected wobble on leg {index}");
        }
        if index != 4 {
            assert!(leg.slowdowns.is_empty(), "unexpected slowdown on leg {index}");
        }
    }
}

/// 直線の方位だけを基準にすると、ルートの違いもブレとして出てしまう。
/// 設計に戻す点としてテストに残す
#[test]
fn a_longer_route_choice_is_not_yet_told_apart_from_a_wobble() {
    let analysis = analysis();
    let other = analysis.runs[2].legs[1].as_ref().unwrap();
    assert!(other.distance_ratio().unwrap() > 1.1);
    assert!(!other.off_direction.is_empty());
}

#[test]
fn json_has_the_schema_and_one_entry_per_run() {
    let json = analysis().to_json().pretty();
    assert!(json.contains("\"schema\": \"omstr-track/spike-2\""));
    assert_eq!(json.matches("\"alignment\"").count(), 3);
}

fn walk_share(analysis: &omstr_track::Analysis, run: usize, leg: usize) -> f64 {
    let terrain = analysis.runs[run].legs[leg].as_ref().unwrap().terrain.as_ref().unwrap();
    terrain.vegetation.iter().filter(|(class, _)| *class == Vegetation::Walk).map(|(_, share)| share.time_s).sum()
}

#[test]
fn time_in_the_thicket_is_attributed_to_vegetation_not_to_a_stop() {
    let analysis = analysis();
    for run in [0, 1] {
        assert!(walk_share(&analysis, run, 1) > 30.0, "{}", analysis.runs[run].name);
        assert!(analysis.runs[run].legs[1].as_ref().unwrap().slowdowns.is_empty());
    }
    assert_eq!(walk_share(&analysis, 2, 1), 0.0, "Bさん goes round the thicket");
}

#[test]
fn climb_over_the_hill_comes_from_the_contours() {
    for run in analysis().runs {
        let terrain = run.legs[3].as_ref().unwrap().terrain.clone().unwrap();
        assert_eq!(terrain.contour_crossings, 4, "{}", run.name);
        assert_eq!(terrain.climb_m, Some(10.0), "{}", run.name);
        assert_eq!(terrain.descent_m, Some(10.0), "{}", run.name);
    }
}

#[test]
fn fumbling_at_the_control_shows_in_the_attack() {
    let analysis = analysis();
    let attack = |run: usize| analysis.runs[run].legs[3].as_ref().unwrap().attack.unwrap();
    assert!(attack(0).time_s > attack(1).time_s + 15.0);
    assert!(attack(0).turning_degrees > attack(1).turning_degrees + 180.0);
}

#[test]
fn only_the_planted_wrong_exit_is_suspect() {
    let analysis = analysis();
    for (run_index, run) in analysis.runs.iter().enumerate() {
        for (leg, facts) in run.legs.iter().enumerate() {
            let suspect = facts.as_ref().unwrap().exit.is_some_and(|exit| exit.suspect());
            assert_eq!(suspect, run_index == 1 && leg == 3, "{} leg {leg}", run.name);
        }
    }
}

#[test]
fn a_zigzag_turns_far_more_than_a_straight_run() {
    let analysis = analysis();
    let turning = |run: usize| analysis.runs[run].legs[4].as_ref().unwrap().turning.unwrap().per_100m_degrees;
    assert!(turning(1) > 2.0 * turning(0).max(10.0), "zigzag {} vs {}", turning(1), turning(0));
}
