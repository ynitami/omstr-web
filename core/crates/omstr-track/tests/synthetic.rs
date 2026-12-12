use omstr_track::analysis::RunAnalysis;
use omstr_track::legs::EpisodeKind;
use omstr_track::passage::PassageSource;
use omstr_track::synth::{self, Runner, Synthetic};
use omstr_track::causes::{Cause, CauseGroup};
use omstr_track::{analyze, analyze_on_map, Analysis, AnalysisSettings, MapFeatures, PassageInput, RunInput};

#[cfg(feature = "ocad")]
fn synthetic_map() -> MapFeatures {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/track/mapped/synthetic.ocd");
    let course = synth::course(synth::STRAIGHT);
    MapFeatures::from_ocad_for_course(&std::fs::read(path).unwrap(), &course.georeference, synth::CONTOUR_INTERVAL_M).unwrap()
}

#[cfg(not(feature = "ocad"))]
fn synthetic_map() -> MapFeatures {
    synth::map_features()
}

fn analysis_of(course: &str, runners: &[Runner], adjust: impl Fn(usize, &mut RunInput)) -> (Analysis, Vec<Synthetic>) {
    let frame = synth::frame();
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
    (analyze(&synth::course(course), &inputs, &AnalysisSettings::default()).unwrap(), synthetic)
}

fn analysis_on_the_synthetic_map(course: &str, runners: &[Runner]) -> (Analysis, Vec<Synthetic>) {
    let frame = synth::frame();
    let synthetic: Vec<Synthetic> = runners.iter().map(|runner| synth::synthesize(runner, &frame)).collect();
    let inputs: Vec<RunInput> = runners.iter().zip(&synthetic).map(|(runner, s)| RunInput::new(runner.name, s.gpx.clone())).collect();
    let map = synthetic_map();
    (analyze_on_map(&synth::course(course), Some(&map), &inputs, &AnalysisSettings::default()).unwrap(), synthetic)
}

fn straight() -> (Analysis, Vec<Synthetic>) {
    analysis_of(synth::STRAIGHT, &synth::straight_runners(), |_, _| {})
}

fn run(analysis: &Analysis, index: usize) -> &RunAnalysis {
    analysis.runs[index].as_ref().unwrap()
}

fn codes(analysis: &Analysis, run: &RunAnalysis) -> Vec<String> {
    analysis.course.variations[run.variation].sequence.iter().map(|i| analysis.course.controls[*i].code.clone()).collect()
}

/// 本当に通った所はすべて 1 秒以内に見つかり、通っていない所は欠けとして残る。
/// スタートとフィニッシュは円の片側の軌跡からしか測れないので、GPS の揺れが大きい走り（4 m）だけ 2 秒まで見る
fn assert_passages_match(analysis: &Analysis, synthetic: &[Synthetic], runners: &[Runner]) {
    for (index, truth) in synthetic.iter().enumerate() {
        let run = run(analysis, index);
        let noisy = runners[index].noise_m > 2.0;
        let codes = codes(analysis, run);
        let mut punches = truth.punches.iter().peekable();
        for (position, (code, passage)) in codes.iter().zip(&run.detection.passages).enumerate() {
            match punches.next_if(|(c, _)| c == code) {
                Some((_, time)) => {
                    let passage = passage.unwrap_or_else(|| panic!("{} missed {code} (#{position})", run.name));
                    let end = position == 0 || position + 1 == codes.len();
                    let tolerance = if end && noisy { 2.0 } else { 1.0 };
                    assert!((passage.time - time).abs() <= tolerance, "{} {code}: {} against {}", run.name, passage.time, time);
                }
                None => assert!(passage.is_none(), "{} {code} was never visited but was found", run.name),
            }
        }
        assert!(punches.next().is_none(), "{} has punches the course does not use", run.name);
    }
}

#[test]
fn every_visited_control_is_found_within_a_second() {
    let (analysis, synthetic) = straight();
    assert_passages_match(&analysis, &synthetic, &synth::straight_runners());
}

#[test]
fn a_skipped_control_is_left_missing_and_its_legs_have_no_summary() {
    let (analysis, _) = straight();
    let c = run(&analysis, 3);
    assert_eq!(codes(&analysis, c)[3], "33");
    assert!(c.detection.passages[3].is_none());
    assert!(c.legs[2].is_none() && c.legs[3].is_none());
    assert!(c.legs[1].is_some() && c.legs[4].is_some());
}

#[test]
fn a_hand_set_passage_fills_the_gap() {
    let frame = synth::frame();
    let truth = synth::synthesize(&synth::straight_runners()[3], &frame);
    let at_34 = truth.punches.iter().find(|(code, _)| *code == "34").unwrap().1;
    let guessed = omstr_track::time::format_iso8601(at_34 - 120.0);
    let (analysis, _) = analysis_of(synth::STRAIGHT, &synth::straight_runners(), |index, input| {
        if index == 3 {
            input.passages.push(PassageInput { index: 3, time: guessed.clone() });
        }
    });
    let c = run(&analysis, 3);
    let passage = c.detection.passages[3].unwrap();
    assert_eq!(passage.source, PassageSource::Manual);
    assert_eq!(Some(passage.time), omstr_track::time::parse_iso8601(&guessed));
    assert!(c.legs[2].is_some() && c.legs[3].is_some());
}

#[test]
fn the_gps_offset_is_recovered_within_two_metres() {
    for (course, runners) in [
        (synth::STRAIGHT, synth::straight_runners()),
        (synth::FORKED, synth::forked_runners()),
        (synth::BUTTERFLY, synth::butterfly_runners()),
    ] {
        let (analysis, _) = analysis_of(course, &runners, |_, _| {});
        for (index, runner) in runners.iter().enumerate() {
            let run = run(&analysis, index);
            let error = (run.offset + runner.gps_offset).length();
            assert!(error < 2.0, "{course} {}: offset {:?} against GPS {:?}", run.name, run.offset, runner.gps_offset);
        }
    }
}

#[test]
fn a_given_offset_is_used_as_it_is() {
    let (analysis, _) = analysis_of(synth::STRAIGHT, &synth::straight_runners()[..1], |_, input| {
        input.offset = Some(omstr_track::OffsetInput { right_m: -6.0, up_m: 4.0 });
    });
    let run = run(&analysis, 0);
    assert_eq!(run.offset_source, omstr_track::analysis::OffsetSource::Manual);
    assert_eq!((run.offset.x, run.offset.y), (-6.0, 4.0));
}

#[test]
fn each_runner_on_the_forked_course_gets_the_branch_they_ran() {
    let (analysis, synthetic) = analysis_of(synth::FORKED, &synth::forked_runners(), |_, _| {});
    assert_eq!(analysis.course.variations.len(), 2);
    assert_eq!(codes(&analysis, run(&analysis, 0)), ["S", "31", "41", "32", "F"]);
    assert_eq!(codes(&analysis, run(&analysis, 1)), ["S", "31", "42", "32", "F"]);
    assert_passages_match(&analysis, &synthetic, &synth::forked_runners());
}

#[test]
fn a_named_variation_is_kept_even_when_another_fits_better() {
    let (analysis, _) = analysis_of(synth::FORKED, &synth::forked_runners()[..1], |_, input| {
        input.variation = Some(synth::course(synth::FORKED).variations[1].code.clone());
    });
    let run = run(&analysis, 0);
    assert_eq!(run.variation, 1);
    assert!(run.detection.passages[2].is_none());
}

#[test]
fn the_butterfly_centre_is_passed_three_times_in_the_order_run() {
    let (analysis, synthetic) = analysis_of(synth::BUTTERFLY, &synth::butterfly_runners(), |_, _| {});
    assert_eq!(analysis.course.variations.len(), 2);
    assert_eq!(codes(&analysis, run(&analysis, 0)), ["S", "31", "36", "38", "36", "37", "36", "F"]);
    assert_passages_match(&analysis, &synthetic, &synth::butterfly_runners());
    let keys = analysis.leg_keys(run(&analysis, 0));
    assert_eq!(keys, ["S-31", "31-36", "36-38", "38-36", "36-37", "37-36", "36-F"]);
}

fn kinds(analysis: &Analysis, runner: usize, leg: usize) -> Vec<EpisodeKind> {
    let mut kinds: Vec<EpisodeKind> = run(analysis, runner).legs[leg].as_ref().unwrap().episodes.iter().map(|e| e.kind).collect();
    kinds.dedup();
    kinds
}

#[test]
fn the_planted_habits_show_on_the_legs_they_were_planted_on() {
    let (analysis, _) = straight();
    assert!(kinds(&analysis, 0, 2).contains(&EpisodeKind::OffDirection), "自分 32-33: {:?}", kinds(&analysis, 0, 2));
    assert!(kinds(&analysis, 0, 4).contains(&EpisodeKind::Stop), "自分 34-35: {:?}", kinds(&analysis, 0, 4));
    assert!(kinds(&analysis, 2, 4).contains(&EpisodeKind::Reversal), "Bさん 34-35: {:?}", kinds(&analysis, 2, 4));
    let zigzag = run(&analysis, 1).legs[4].as_ref().unwrap();
    assert!(zigzag.turning.unwrap().turns >= 3, "Aさん 34-35: {:?}", zigzag.turning);
    for (runner, leg) in [(0, 0), (0, 1), (0, 3), (1, 0), (1, 1), (1, 2), (3, 0), (3, 1)] {
        assert!(kinds(&analysis, runner, leg).is_empty(), "{} leg {leg}: {:?}", run(&analysis, runner).name, kinds(&analysis, runner, leg));
    }
}

/// 平滑で止まりの両端が数秒ずつ削れるので、25 秒の止まりは 20 秒前後に見える
#[test]
fn the_stop_is_about_as_long_as_planted() {
    let (analysis, _) = straight();
    let leg = run(&analysis, 0).legs[4].as_ref().unwrap();
    let stop = leg.episodes_of(EpisodeKind::Stop).next().unwrap();
    let length = stop.to_s - stop.from_s;
    assert!((18.0..=27.0).contains(&length), "{stop:?}");
    assert!((18.0..=27.0).contains(&leg.stopped_s), "{}", leg.stopped_s);
}

#[test]
fn the_detour_round_the_corner_makes_the_leg_longer_than_the_straight_line() {
    let (analysis, _) = straight();
    let wobble = run(&analysis, 0).legs[2].as_ref().unwrap();
    let direct = run(&analysis, 1).legs[2].as_ref().unwrap();
    assert!(wobble.distance_ratio().unwrap() > 1.3);
    assert!(direct.distance_ratio().unwrap() < 1.05);
    assert!(wobble.max_lateral_m > 150.0);
}

#[test]
fn legs_are_compared_across_runners() {
    let (analysis, _) = straight();
    let (members, comparison, _) = analysis.leg_comparison(0, 2).unwrap();
    assert_eq!(members.len(), 3, "C さんは 32-33 を走っていない");
    let mine = members.iter().position(|m| *m == (0, 2)).unwrap();
    assert_eq!(comparison.ranks[mine], 3);
    let (members, comparison, _) = analysis.leg_comparison(0, 1).unwrap();
    let b = members.iter().position(|m| m.0 == 2).unwrap();
    let a = members.iter().position(|m| m.0 == 1).unwrap();
    assert_ne!(comparison.group_of[b], comparison.group_of[a], "B さんは 31-32 を回り込んだ");
    assert!(analysis.speed_factors.iter().all(Option::is_some));
}

#[test]
fn the_series_runs_one_row_a_second_from_start_to_finish() {
    let (analysis, _) = straight();
    let mine = run(&analysis, 0);
    let series = analysis.series(mine);
    let total = mine.finish_time().unwrap() - mine.start_time().unwrap();
    assert!((series.len() as f64 - total).abs() <= 2.0, "{} rows for {total} s", series.len());
    assert!(series.windows(2).all(|pair| pair[1].elapsed_s > pair[0].elapsed_s));
    assert_eq!(series.first().unwrap().leg, Some(0));
    assert_eq!(series.last().unwrap().leg, Some(5));
    assert!(series.iter().any(|row| row.stopped));
}

#[test]
fn a_broken_gpx_is_reported_and_the_others_still_run() {
    let frame = synth::frame();
    let good = synth::synthesize(&synth::straight_runners()[0], &frame);
    let runs = [RunInput::new("壊れた", "<gpx></gpx>"), RunInput::new("自分", good.gpx)];
    let analysis = analyze(&synth::course(synth::STRAIGHT), &runs, &AnalysisSettings::default()).unwrap();
    assert!(analysis.runs[0].is_err());
    assert!(analysis.runs[1].is_ok());
    let report = analysis.report();
    assert_eq!(report.problems.len(), 1);
    assert_eq!(report.runs.len(), 1);
}

#[test]
fn passages_on_every_course_are_the_same_with_the_map_given() {
    for (course, runners) in [
        (synth::STRAIGHT, synth::straight_runners()),
        (synth::FORKED, synth::forked_runners()),
        (synth::BUTTERFLY, synth::butterfly_runners()),
    ] {
        let (analysis, synthetic) = analysis_on_the_synthetic_map(course, &runners);
        assert!(analysis.map.is_some(), "{course}");
        assert_passages_match(&analysis, &synthetic, &runners);
    }
    let (analysis, _) = analysis_on_the_synthetic_map(synth::FORKED, &synth::forked_runners());
    assert_eq!(codes(&analysis, run(&analysis, 0)), ["S", "31", "41", "32", "F"]);
    assert_eq!(codes(&analysis, run(&analysis, 1)), ["S", "31", "42", "32", "F"]);
    let (analysis, _) = analysis_on_the_synthetic_map(synth::BUTTERFLY, &synth::butterfly_runners());
    assert_eq!(analysis.leg_keys(run(&analysis, 0)), ["S-31", "31-36", "36-38", "38-36", "36-37", "37-36", "36-F"]);
}

#[test]
fn the_map_reaches_the_legs_of_every_course() {
    for (course, runners) in [
        (synth::STRAIGHT, synth::straight_runners()),
        (synth::FORKED, synth::forked_runners()),
        (synth::BUTTERFLY, synth::butterfly_runners()),
    ] {
        let (analysis, _) = analysis_on_the_synthetic_map(course, &runners);
        let routes: Vec<_> = analysis
            .runs
            .iter()
            .flatten()
            .flat_map(|run| run.legs.iter().zip(&run.routes))
            .filter(|(facts, _)| facts.is_some())
            .map(|(_, route)| route.as_ref().unwrap_or_else(|| panic!("{course}: a leg with a summary has no route")))
            .collect();
        assert!(!routes.is_empty(), "{course}");
        assert!(routes.iter().all(|route| !route.terrain.vegetation.is_empty()), "{course}");
        assert!(routes.iter().any(|route| route.terrain.contour_crossings > 0 && route.actual.contour_crossings > 0), "{course}");
        let map = analysis.map.as_ref().unwrap();
        assert!(map.legs.iter().any(|leg| leg.straight.contour_crossings > 0), "{course}");
        let found = match course {
            synth::STRAIGHT => routes.iter().any(|route| route.actual.path_m > 50.0),
            _ => routes.iter().any(|route| route.actual.rough_m > 20.0),
        };
        assert!(found, "{course}: {:?}", routes.iter().map(|route| route.actual).collect::<Vec<_>>());
    }
}

#[test]
fn a_skipped_control_stays_missing_with_the_map_given() {
    let (analysis, _) = analysis_on_the_synthetic_map(synth::STRAIGHT, &synth::straight_runners());
    let c = run(&analysis, 3);
    assert!(c.detection.passages[3].is_none());
    assert!(c.legs[2].is_none() && c.legs[3].is_none());
    assert!(c.routes[2].is_none() && c.routes[3].is_none());
    assert!(c.routes[1].is_some() && c.routes[4].is_some());
    let report = analysis.report();
    assert!(report.findings.iter().all(|f| f.run != "Cさん" || !["32-33", "33-34"].contains(&f.leg_key.as_str())));
}

#[test]
fn the_planted_habits_come_out_with_causes_with_the_map_given() {
    let (analysis, _) = analysis_on_the_synthetic_map(synth::STRAIGHT, &synth::straight_runners());
    let report = analysis.report();
    let planted = [
        ("自分", "32-33", "off_direction", Cause::Direction),
        ("自分", "34-35", "stop", Cause::Stop),
        ("Bさん", "31-32", "off_direction", Cause::Direction),
        ("Bさん", "34-35", "reversal", Cause::Direction),
    ];
    for (name, leg_key, kind, cause) in planted {
        assert!(
            report.findings.iter().any(|f| f.run == name && f.leg_key == leg_key && f.kind == kind && f.causes.contains(&cause)),
            "{name} {leg_key} should show {kind} with {cause:?}"
        );
    }
    let planted_legs = [("自分", "32-33"), ("自分", "34-35"), ("Aさん", "34-35"), ("Bさん", "31-32"), ("Bさん", "34-35")];
    for finding in &report.findings {
        assert!(planted_legs.contains(&(finding.run.as_str(), finding.leg_key.as_str())), "{} {} {} was not planted", finding.run, finding.leg_key, finding.kind);
        assert!(!finding.causes.is_empty() && finding.unexplained_by_map.is_some(), "{} {} {}", finding.run, finding.leg_key, finding.kind);
        assert!(finding.causes.iter().all(|cause| cause.applies_to().contains(&finding.group)), "{finding:?}");
    }
    assert!(report.findings.iter().any(|f| f.group == CauseGroup::Slowdown));
    for (course, runners) in [(synth::FORKED, synth::forked_runners()), (synth::BUTTERFLY, synth::butterfly_runners())] {
        let report = analysis_on_the_synthetic_map(course, &runners).0.report();
        assert!(report.findings.is_empty(), "{course}: {:?}", report.findings);
    }
}
