use omstr_model::primitives::MapPoint;
use omstr_track::report::ProposedHowReport;
use omstr_track::synth;
use omstr_track::{analyze_on_map, analyze_sequence, AnalysisSettings, RunInput};

fn inputs() -> Vec<RunInput> {
    let frame = synth::frame();
    synth::mapped_runners().iter().map(|runner| RunInput::new(runner.name, synth::synthesize(runner, &frame).gpx)).collect()
}

#[test]
fn the_sequence_analysis_proposes_and_times_what_the_map_analysis_does_without_routing_the_map() {
    let mut map = synth::map_features();
    map.controls.push(MapPoint::new(150.0, 30.0));
    let course = synth::course(synth::MAPPED);
    let routed = analyze_on_map(&course, Some(&map), &inputs(), &AnalysisSettings::default()).unwrap();
    let sequenced = analyze_sequence(&course, Some(&map), &inputs(), &AnalysisSettings::default()).unwrap();
    assert!(sequenced.map.is_none());
    let (routed, sequenced) = (routed.report(), sequenced.report());
    assert!(routed.runs.iter().flat_map(|run| &run.sequence_proposal).any(|control| control.how == ProposedHowReport::MapSymbol));
    for (a, b) in routed.runs.iter().zip(&sequenced.runs) {
        assert_eq!(a.sequence_proposal, b.sequence_proposal, "{}", a.name);
        assert_eq!(a.passages, b.passages, "{}", a.name);
        let times = |run: &omstr_track::report::RunReport| run.legs.iter().map(|leg| (leg.leg_key.clone(), leg.summary.as_ref().map(|s| s.time_s))).collect::<Vec<_>>();
        assert_eq!(times(a), times(b), "{}", a.name);
    }
}
