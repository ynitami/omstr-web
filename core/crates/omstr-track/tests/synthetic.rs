use omstr_track::course::CourseDefinition;
use omstr_track::geo::LocalFrame;
use omstr_track::gpx::parse_gpx;
use omstr_track::run::Run;
use omstr_track::{analyze, synth, AnalysisSettings};

fn analysis() -> omstr_track::Analysis {
    let frame = LocalFrame::new(synth::ORIGIN);
    let course = CourseDefinition::parse_csv("sample", &synth::course_csv(&frame)).unwrap();
    let runs: Vec<Run> = synth::runners()
        .iter()
        .map(|runner| Run::from_gpx(runner.name, &parse_gpx(&synth::gpx(runner, &frame)).unwrap(), &frame).unwrap())
        .collect();
    analyze(&course, &runs, frame, AnalysisSettings::default())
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
    assert!(json.contains("\"schema\": \"omstr-track/spike-1\""));
    assert_eq!(json.matches("\"alignment\"").count(), 3);
}
