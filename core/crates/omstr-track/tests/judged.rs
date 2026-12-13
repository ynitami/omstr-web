use omstr_model::primitives::MapPoint;
use omstr_track::candidates::CandidateKind;
use omstr_track::course::{ControlRole, PublishedControl, PublishedVariation};
use omstr_track::geo::Xy;
use omstr_track::judge::{MistakeDetail, MistakeKind};
use omstr_track::map::{Vegetation, VegetationArea};
use omstr_track::plan::{plan_from_candidates, PlacedHow, Plan, PlanControl, PlanWhen};
use omstr_track::report::{PaceSourceReport, PendingReasonReport, ProposedHowReport, Report, RunLegReport};
use omstr_track::synth::{self, judged_control as c, Move, Runner};
use omstr_track::{analyze, analyze_on_map, Analysis, AnalysisSettings, MapFeatures, PublishedCourse, RunInput};

type Row = (&'static str, MistakeKind, Option<MistakeDetail>);

fn input(runner: &Runner, plan: Option<Plan>) -> RunInput {
    let synthetic = synth::synthesize(runner, &synth::frame());
    let mut input = RunInput::new(runner.name, synthetic.gpx);
    input.plan = plan;
    input
}

fn analysed(runner: &Runner, plan: Option<Plan>) -> Analysis {
    analyze(&synth::judged_course(), &[input(runner, plan)], &AnalysisSettings::default()).unwrap()
}

fn planned(runner: &Runner) -> Report {
    analysed(runner, Some(synth::judged_plan())).report()
}

fn rows(report: &Report) -> Vec<(String, MistakeKind, Option<MistakeDetail>)> {
    report.mistakes.iter().map(|m| (m.leg_key.clone(), m.kind, m.detail)).collect()
}

/// 植えたミスの行だけが出て、植えていない区間には何も出ない
fn assert_rows(report: &Report, expected: &[Row]) {
    let expected: Vec<(String, MistakeKind, Option<MistakeDetail>)> = expected.iter().map(|(leg, kind, detail)| (leg.to_string(), *kind, *detail)).collect();
    assert_eq!(rows(report), expected, "{:#?}", report.mistakes);
}

fn leg<'a>(report: &'a Report, leg_key: &str) -> &'a RunLegReport {
    report.runs[0].legs.iter().find(|l| l.leg_key == leg_key).unwrap()
}

fn with_leg(leg: usize, moves: Vec<Move>) -> Vec<Vec<Move>> {
    let mut legs = synth::judged_legs(3.4);
    legs[leg] = moves;
    legs
}

fn by(points: &[Xy], speed: f64) -> Vec<Move> {
    points.iter().map(|p| Move::To(*p, speed)).collect()
}

fn ending(code: &'static str, speed: f64) -> Vec<Move> {
    vec![Move::To(c(code), speed), Move::Punch(code)]
}

fn runner(name: &'static str, leg: usize, moves: Vec<Move>) -> Runner {
    synth::judged_runner(name, 2.0, with_leg(leg, moves))
}

fn degrees(angle: f64) -> Xy {
    let radians = angle.to_radians();
    Xy::new(radians.sin(), radians.cos())
}

#[test]
fn a_clean_run_on_the_plan_has_no_rows_and_its_own_sequence() {
    let report = planned(&synth::judged_runner("clean", 2.0, synth::judged_legs(3.4)));
    assert_rows(&report, &[]);
    let run = &report.runs[0];
    let proposal: Vec<(&str, ProposedHowReport)> = run.sequence_proposal.iter().map(|p| (p.code.as_str(), p.how)).collect();
    let codes: Vec<(&str, ProposedHowReport)> = synth::JUDGED_CONTROLS.iter().map(|(code, _, _)| (*code, ProposedHowReport::Known)).collect();
    assert_eq!(proposal, codes);
    assert!((run.pace_factor.unwrap() - 1.0).abs() < 0.1, "{:?}", run.pace_factor);
    assert!(report.pending.is_empty());
    assert_eq!(report.mistake_vocabulary.version, "causes-2");
}

#[test]
fn a_wrong_exit_is_a_row_even_when_it_costs_little() {
    let from = c("71");
    let moves = [by(&[from + degrees(30.0).scale(60.0), from + Xy::new(0.0, 110.0)], 3.4), ending("72", 3.4)].concat();
    let report = planned(&runner("wrong exit", 1, moves));
    assert_rows(&report, &[("71-72", MistakeKind::Exit, Some(MistakeDetail::WrongDirection))]);
    let row = &report.mistakes[0];
    let off = row.exit_off_degrees.unwrap();
    assert!((25.0..35.0).contains(&off), "{off}");
    assert!(row.delay_s.unwrap() < 10.0, "{:?}", row.delay_s);
}

#[test]
fn a_slow_start_in_the_right_direction_is_a_hesitant_start() {
    let moves = [vec![Move::To(c("72") + Xy::new(30.0, 0.0), 3.4), Move::Wait(20.0)], ending("73", 3.4)].concat();
    let report = planned(&runner("hesitant", 2, moves));
    assert_rows(&report, &[("72-73", MistakeKind::Exit, Some(MistakeDetail::HesitantStart))]);
    assert!(report.mistakes[0].delay_s.unwrap() >= 15.0);
}

#[test]
fn twenty_seconds_at_a_control_is_time_at_the_control_not_the_exit() {
    let moves = [ending("73", 3.4), vec![Move::Wait(20.0)]].concat();
    let report = planned(&runner("at control", 2, moves));
    assert_rows(&report, &[("72-73", MistakeKind::AtControl, None)]);
    let stayed = leg(&report, "72-73").phases.as_ref().unwrap().at_control_s.unwrap();
    assert!((20.0..32.0).contains(&stayed), "{stayed}");
    let slow = leg(&report, "72-73").phases.as_ref().unwrap().at_control_slow_s.unwrap();
    assert!((16.0..24.0).contains(&slow), "{slow}");
    assert!(report.runs[0].usual_at_control_s.unwrap() < 3.0, "{:?}", report.runs[0].usual_at_control_s);
    assert!(leg(&report, "73-74").phases.as_ref().unwrap().exit.time_s < 15.0);
}

#[test]
fn walking_around_a_control_counts_as_time_at_the_control() {
    let at = c("73");
    let circle = by(&[at + Xy::new(6.0, 0.0), at + Xy::new(6.0, 6.0), at + Xy::new(-6.0, 6.0), at + Xy::new(-6.0, -6.0), at], 1.0);
    let moves = [vec![Move::To(at, 3.4)], circle, vec![Move::Punch("73")]].concat();
    let report = planned(&runner("walking at control", 2, moves));
    assert_rows(&report, &[("72-73", MistakeKind::AtControl, None)]);
    let slow = leg(&report, "72-73").phases.as_ref().unwrap().at_control_slow_s.unwrap();
    assert!(slow >= 25.0, "{slow}");
}

#[test]
fn a_stop_beside_a_control_the_gps_never_reached_is_still_time_at_the_control() {
    let at = c("73");
    let mut legs = synth::judged_legs(3.4);
    legs[2] = [by(&[at + Xy::new(-30.0, 22.0), at + Xy::new(0.0, 22.0)], 3.4), vec![Move::Wait(20.0), Move::Punch("73")]].concat();
    legs[3] = [by(&[at + Xy::new(30.0, 22.0), at + Xy::new(60.0, -30.0)], 3.4), ending("74", 3.4)].concat();
    let report = planned(&synth::judged_runner("gps beside control", 2.0, legs));
    let rows = rows(&report);
    assert!(rows.contains(&("72-73".to_string(), MistakeKind::AtControl, None)), "{rows:?}");
    let slow = leg(&report, "72-73").phases.as_ref().unwrap().at_control_slow_s.unwrap();
    assert!(slow >= 16.0, "{slow}");
}

#[test]
fn the_same_short_stop_at_every_control_is_the_usual_time_and_no_row() {
    let legs: Vec<Vec<Move>> = synth::judged_legs(3.4).into_iter().map(|moves| [moves, vec![Move::Wait(18.0)]].concat()).collect();
    let report = planned(&synth::judged_runner("steady stops", 2.0, legs));
    assert_rows(&report, &[]);
    let usual = report.runs[0].usual_at_control_s.unwrap();
    assert!((15.0..22.0).contains(&usual), "{usual}");
}

const UNKNOWN: Xy = Xy::new(1100.0, -800.0);

fn via_unknown() -> Runner {
    runner("unknown control", 3, [vec![Move::To(UNKNOWN, 3.4), Move::Wait(20.0)], ending("74", 3.4)].concat())
}

#[test]
fn a_stop_at_a_control_missing_from_the_course_is_offered_in_the_sequence() {
    let report = analysed(&via_unknown(), None).report();
    let proposal = &report.runs[0].sequence_proposal;
    let codes: Vec<&str> = proposal.iter().map(|p| p.code.as_str()).collect();
    assert_eq!(codes, ["JS", "71", "72", "73", "u1", "74", "75", "JF"]);
    let unknown = &proposal[4];
    assert_eq!(unknown.how, ProposedHowReport::Stop);
    let at = Xy::new(unknown.at.map.x * 10.0, unknown.at.map.y * 10.0);
    assert!(at.distance(UNKNOWN) < 5.0, "{at:?}");
}

#[test]
fn a_confirmed_sequence_with_the_missing_control_makes_its_own_legs() {
    let mut plan = synth::judged_plan();
    plan.sequence.insert(4, PlanControl { code: "u1".into(), map: Some(synth::plan_point(UNKNOWN)), how: Some(PlacedHow::Stop) });
    let at = plan.legs.iter().position(|l| l.from == "73").unwrap();
    plan.legs.splice(
        at..=at,
        [synth::plan_leg("73", "u1", &[c("73"), UNKNOWN], CandidateKind::Easiest), synth::plan_leg("u1", "74", &[UNKNOWN, c("74")], CandidateKind::Easiest)],
    );
    let report = analysed(&via_unknown(), Some(plan)).report();
    let keys: Vec<&str> = report.runs[0].legs.iter().map(|l| l.leg_key.as_str()).collect();
    assert_eq!(keys, ["JS-71", "71-72", "72-73", "73-u1", "u1-74", "74-75", "75-JF"]);
    assert!(report.runs[0].plan.as_ref().unwrap().sequence_confirmed);
    assert_rows(&report, &[("73-u1", MistakeKind::AtControl, None)]);
}

fn drifting_15_degrees() -> Runner {
    let start = c("73") + Xy::new(0.0, -100.0);
    let out = start + degrees(165.0).scale(200.0);
    let back = Xy::new(1000.0, out.y - (out.x - 1000.0));
    runner("drift 15", 3, [by(&[start, out, back], 3.4), ending("74", 3.4)].concat())
}

#[test]
fn opening_15_degrees_for_200_metres_is_a_drift() {
    let report = planned(&drifting_15_degrees());
    assert_rows(&report, &[("73-74", MistakeKind::EnRoute, Some(MistakeDetail::Drift))]);
    let drift = report.mistakes[0].drift.as_ref().unwrap();
    assert!(drift.lateral_gain_m >= 40.0, "{drift:?}");
    assert!((10.0..20.0).contains(&drift.angle_degrees), "{drift:?}");
    assert!(report.mistakes[0].en_route.as_ref().unwrap().recovery_m > 0.0);
}

#[test]
fn opening_60_degrees_for_40_metres_is_a_drift() {
    let start = c("72") + Xy::new(150.0, 0.0);
    let out = start + degrees(30.0).scale(40.0);
    let along = out + Xy::new(100.0, 0.0);
    let back = Xy::new(along.x + (along.y - c("72").y), c("72").y);
    let report = planned(&runner("drift 60", 2, [by(&[start, out, along, back], 3.4), ending("73", 3.4)].concat()));
    assert_rows(&report, &[("72-73", MistakeKind::EnRoute, Some(MistakeDetail::Drift))]);
}

fn parallel(noise_m: f64) -> Runner {
    let points = [Xy::new(1400.0, -1058.0), Xy::new(1700.0, -1058.0), Xy::new(1742.0, -1100.0)];
    synth::judged_runner("parallel", noise_m, with_leg(4, [by(&points, 3.4), ending("75", 3.4)].concat()))
}

#[test]
fn running_40_metres_beside_the_plan_is_kept_and_coming_back_is_a_recovery() {
    let report = planned(&parallel(2.0));
    assert_rows(&report, &[]);
    let breakdown = leg(&report, "74-75").phases.as_ref().unwrap().en_route_breakdown.unwrap();
    assert!(breakdown.maintain_m >= 300.0 && breakdown.recovery_m > 0.0 && breakdown.drift_m == 0.0, "{breakdown:?}");
}

#[test]
fn gps_noise_does_not_turn_running_beside_the_plan_into_a_drift() {
    assert_rows(&planned(&parallel(5.0)), &[]);
}

fn meandering() -> Runner {
    let wave: Vec<Xy> = (0..=100).map(|i| Xy::new(1300.0 + i as f64, -1100.0 + 8.0 * (std::f64::consts::TAU * i as f64 / 30.0).sin())).collect();
    runner("meander", 4, [by(&wave, 3.4), ending("75", 3.4)].concat())
}

#[test]
fn weaving_on_the_plan_is_a_meander() {
    let report = planned(&meandering());
    assert_rows(&report, &[("74-75", MistakeKind::EnRoute, Some(MistakeDetail::Meander))]);
    let meander = report.mistakes[0].meander.as_ref().unwrap();
    assert!(meander.extra_m >= 8.0 && meander.ratio >= 1.15, "{meander:?}");
}

#[test]
fn gps_noise_on_a_straight_run_is_not_a_meander() {
    let report = planned(&synth::judged_runner("noisy", 3.0, synth::judged_legs(3.4)));
    assert_rows(&report, &[]);
    assert!(report.runs[0].meander.is_some());
}

#[test]
fn a_right_angled_path_is_not_a_meander() {
    let corners = [Xy::new(1300.0, -1100.0), Xy::new(1300.0, -1250.0), Xy::new(1600.0, -1250.0), Xy::new(1600.0, -1100.0)];
    let mut plan = synth::judged_plan();
    let at = plan.legs.iter().position(|l| l.from == "74").unwrap();
    plan.legs[at] = synth::plan_leg("74", "75", &[&[c("74")][..], &corners, &[c("75")]].concat(), CandidateKind::Paths);
    let report = analysed(&runner("corners", 4, [by(&corners, 3.4), ending("75", 3.4)].concat()), Some(plan)).report();
    assert_rows(&report, &[]);
}

#[test]
fn stopping_and_turning_back_while_drifting_is_lost() {
    let start = c("73") + Xy::new(0.0, -100.0);
    let out = start + degrees(150.0).scale(100.0);
    let back = start + degrees(150.0).scale(50.0);
    let moves = [by(&[start, out], 3.4), vec![Move::Wait(15.0)], by(&[back, Xy::new(1000.0, -720.0)], 3.4), ending("74", 3.4)].concat();
    let report = planned(&runner("lost", 3, moves));
    assert_rows(&report, &[("73-74", MistakeKind::EnRoute, Some(MistakeDetail::Lost))]);
    let kinds: Vec<&str> = report.mistakes[0].evidence.iter().map(|e| e.kind.as_str()).collect();
    assert!(kinds.contains(&"stop"), "{kinds:?}");
}

#[test]
fn passing_30_metres_beside_the_control_and_coming_back_is_an_overshoot() {
    let moves = [by(&[Xy::new(530.0, -560.0), Xy::new(530.0, -460.0)], 3.4), ending("72", 3.4)].concat();
    let report = planned(&runner("overshoot", 1, moves));
    assert_rows(&report, &[("71-72", MistakeKind::Attack, Some(MistakeDetail::Overshoot))]);
    let closest = report.mistakes[0].attack.as_ref().unwrap().closest_m.unwrap();
    assert!((20.0..40.0).contains(&closest), "{closest}");
}

#[test]
fn circling_30_metres_round_short_of_the_control_is_veering() {
    let to = c("73");
    let arc: Vec<Xy> = (0..=8).map(|i| to + degrees(270.0 + 38.0 * i as f64 / 8.0).scale(45.0)).collect();
    let report = planned(&runner("veered", 2, [by(&arc, 3.4), ending("73", 3.4)].concat()));
    assert_rows(&report, &[("72-73", MistakeKind::Attack, Some(MistakeDetail::Veered))]);
}

fn attack_of_75_jf(moves: Vec<Move>) -> Runner {
    runner("attack", 5, [vec![Move::To(Xy::new(1900.0, -760.0), 3.4)], moves, ending("JF", 1.0)].concat())
}

#[test]
fn zigzagging_towards_the_control_is_searching() {
    let zigzag: Vec<Xy> = (1..=9).map(|i| Xy::new(1900.0 + if i % 2 == 1 { 8.0 } else { -8.0 }, -760.0 + 6.0 * i as f64)).collect();
    let report = planned(&attack_of_75_jf(by(&zigzag, 1.0)));
    assert_rows(&report, &[("75-JF", MistakeKind::Attack, Some(MistakeDetail::Searching))]);
}

#[test]
fn gps_jitter_on_a_slow_straight_attack_is_not_searching() {
    let mut legs = synth::judged_legs(3.4);
    legs[5] = [vec![Move::To(Xy::new(1900.0, -760.0), 3.4)], ending("JF", 0.5)].concat();
    let report = planned(&synth::judged_runner("jittery attack", 5.0, legs));
    assert_rows(&report, &[("75-JF", MistakeKind::Attack, Some(MistakeDetail::Overcautious))]);
}

#[test]
fn walking_straight_in_is_overcautious() {
    let report = planned(&attack_of_75_jf(Vec::new()));
    assert_rows(&report, &[("75-JF", MistakeKind::Attack, Some(MistakeDetail::Overcautious))]);
}

#[test]
fn coming_in_40_degrees_off_the_plan_and_heading_straight_for_the_control_is_no_mistake() {
    let to = c("75");
    let entry = to + degrees(270.0 + 40.0).scale(60.0);
    let report = planned(&runner("entry", 4, [by(&[entry], 3.4), ending("75", 3.4)].concat()));
    assert_rows(&report, &[]);
    let off = leg(&report, "74-75").phases.as_ref().unwrap().entry_off_degrees.unwrap();
    assert!((35.0..45.0).contains(&off), "{off}");
}

#[test]
fn a_slower_runner_is_measured_against_their_own_pace() {
    let slow = synth::judged_runner("slow", 2.0, synth::judged_legs(2.5));
    let report = on_the_map_with(&slow, CandidateKind::Easiest, |input| input.reference_speed_mps = Some(3.4));
    assert_rows(&report, &[]);
    let run = &report.runs[0];
    let pace = run.pace_factor.unwrap();
    assert!((1.25..1.5).contains(&pace), "{pace}");
    assert_eq!(run.pace_factor_source, Some(PaceSourceReport::Estimated));

    let report = on_the_map_with(&slow, CandidateKind::Easiest, |input| {
        input.reference_speed_mps = Some(3.4);
        input.pace_factor = Some(1.0);
    });
    assert_eq!((report.runs[0].pace_factor, report.runs[0].pace_factor_source), (Some(1.0), Some(PaceSourceReport::Given)));
}

#[test]
fn legs_without_a_plan_have_no_rows_and_wait_for_one_by_delay() {
    let mut plan = synth::judged_plan();
    plan.legs.clear();
    let report = analysed(&drifting_15_degrees(), Some(plan)).report();
    assert_rows(&report, &[]);
    assert_eq!(report.pending.len(), 6);
    assert_eq!(report.pending[0].leg_key, "73-74");
    assert!(report.pending.iter().all(|p| p.reason == PendingReasonReport::NoPlan));
    let delays: Vec<f64> = report.pending.iter().map(|p| p.delay_s.unwrap()).collect();
    assert!(delays.windows(2).all(|pair| pair[0] >= pair[1]), "{delays:?}");

    let report = analysed(&drifting_15_degrees(), None).report();
    assert_rows(&report, &[]);
    assert!(report.pending.iter().all(|p| p.reason == PendingReasonReport::NoPlan));

    let mut plan = synth::judged_plan();
    plan.sequence.clear();
    let report = analysed(&drifting_15_degrees(), Some(plan)).report();
    assert_rows(&report, &[]);
    assert!(report.pending.iter().all(|p| p.reason == PendingReasonReport::SequenceUnconfirmed));
}

#[test]
fn a_plan_leg_whose_ends_miss_the_controls_is_refused_with_a_warning() {
    let mut plan = synth::judged_plan();
    let at = plan.legs.iter().position(|l| l.from == "73").unwrap();
    plan.legs[at] = synth::plan_leg("73", "74", &[c("73") + Xy::new(40.0, 0.0), c("74") + Xy::new(40.0, 0.0)], CandidateKind::Easiest);
    let report = analysed(&drifting_15_degrees(), Some(plan)).report();
    assert_rows(&report, &[]);
    assert_eq!(report.pending.len(), 1);
    assert_eq!((report.pending[0].leg_key.as_str(), report.pending[0].reason), ("73-74", PendingReasonReport::PlanRejected));
    assert_eq!(report.runs[0].plan.as_ref().unwrap().warnings.len(), 1);
}

#[test]
fn a_plan_file_reads_back_as_written() {
    let plan = synth::judged_plan();
    let json = serde_json::to_value(&plan).unwrap();
    assert_eq!(json["schema"], "omstr-plan/1");
    assert_eq!(json["legs"][0]["how"], "chosen");
    assert_eq!(json["legs"][0]["candidate"], "easiest");
    assert_eq!(json["legs"][0]["when"], "after");
    assert_eq!(json["legs"][0]["trackHidden"], true);
    let back: Plan = serde_json::from_value(json).unwrap();
    assert_eq!(back, plan);
    let mut other = synth::judged_plan();
    other.schema = "omstr-plan/9".into();
    let report = analysed(&synth::judged_runner("clean", 2.0, synth::judged_legs(3.4)), Some(other)).report();
    assert_rows(&report, &[]);
    assert!(report.pending.iter().all(|p| p.reason == PendingReasonReport::SequenceUnconfirmed));
}

const PASSED_BY: Xy = Xy::new(1400.0, -1080.0);

fn on_paper(p: Xy) -> MapPoint {
    MapPoint::new(p.x / 10.0, p.y / 10.0)
}

fn proposal_of(report: &Report) -> Vec<(String, ProposedHowReport)> {
    report.runs[0].sequence_proposal.iter().map(|p| (p.code.clone(), p.how)).collect()
}

fn expected_proposal(items: &[(&str, ProposedHowReport)]) -> Vec<(String, ProposedHowReport)> {
    items.iter().map(|(code, how)| (code.to_string(), *how)).collect()
}

#[test]
fn control_circles_printed_on_the_map_are_known_controls_in_the_sequence() {
    let mut map = MapFeatures::new(synth::CONTOUR_INTERVAL_M);
    map.controls = vec![on_paper(UNKNOWN), on_paper(PASSED_BY), on_paper(c("72"))];
    let report = analyze_on_map(&synth::judged_course(), Some(&map), &[input(&via_unknown(), None)], &AnalysisSettings::default()).unwrap().report();
    use ProposedHowReport::{Known, MapSymbol};
    assert_eq!(
        proposal_of(&report),
        expected_proposal(&[("JS", Known), ("71", Known), ("72", Known), ("73", Known), ("m1", MapSymbol), ("74", Known), ("m2", MapSymbol), ("75", Known), ("JF", Known)])
    );
}

fn other_course() -> PublishedCourse {
    let mut other = synth::judged_course();
    other.name = "other".into();
    other.controls = vec![
        PublishedControl { code: "S9".into(), role: ControlRole::Start, map: on_paper(PASSED_BY) },
        PublishedControl { code: "201".into(), role: ControlRole::Control, map: on_paper(UNKNOWN) },
        PublishedControl { code: "72".into(), role: ControlRole::Control, map: on_paper(c("72") + Xy::new(0.0, 25.0)) },
    ];
    other.variations = vec![PublishedVariation { code: "other".into(), name: "other".into(), sequence: vec![0, 1, 2] }];
    other
}

#[test]
fn controls_of_another_course_file_the_person_adds_are_known_and_can_be_confirmed_without_a_position() {
    let mut run = input(&via_unknown(), None);
    run.other_courses = vec![other_course()];
    let report = analyze(&synth::judged_course(), &[run.clone()], &AnalysisSettings::default()).unwrap().report();
    use ProposedHowReport::{Known, OtherCourse};
    assert_eq!(
        proposal_of(&report),
        expected_proposal(&[("JS", Known), ("71", Known), ("72", Known), ("73", Known), ("201", OtherCourse), ("74", Known), ("75", Known), ("JF", Known)])
    );

    let mut plan = synth::judged_plan();
    plan.sequence.insert(4, PlanControl { code: "201".into(), map: None, how: None });
    run.plan = Some(plan);
    let report = analyze(&synth::judged_course(), &[run], &AnalysisSettings::default()).unwrap().report();
    assert!(report.runs[0].plan.as_ref().unwrap().sequence_confirmed, "{:?}", report.runs[0].plan);
    let keys: Vec<&str> = report.runs[0].legs.iter().map(|l| l.leg_key.as_str()).collect();
    assert_eq!(keys, ["JS-71", "71-72", "72-73", "73-201", "201-74", "74-75", "75-JF"]);
}

const PATH_APEX: Xy = Xy::new(750.0, -255.0);

fn path_and_thicket_map() -> MapFeatures {
    let paper = |p: Xy| MapPoint::new(p.x / 10.0, p.y / 10.0);
    let mut features = MapFeatures::new(synth::CONTOUR_INTERVAL_M);
    features.paths.push([c("72"), PATH_APEX, c("73")].iter().map(|p| paper(*p)).collect());
    let ring = [Xy::new(-3000.0, -3000.0), Xy::new(5000.0, -3000.0), Xy::new(5000.0, 3000.0), Xy::new(-3000.0, 3000.0)];
    features.vegetation.push(VegetationArea { class: Vegetation::Forest, rings: vec![ring.iter().map(|p| paper(*p)).collect()] });
    features
}

fn on_the_map(runner: &Runner, kind_for_72_73: CandidateKind) -> Report {
    on_the_map_with(runner, kind_for_72_73, |_| {})
}

fn on_the_map_with(runner: &Runner, kind_for_72_73: CandidateKind, adjust: impl Fn(&mut RunInput)) -> Report {
    let map = path_and_thicket_map();
    let course = synth::judged_course();
    let plain = analyze_on_map(&course, Some(&map), &[], &AnalysisSettings::default()).unwrap();
    let sequence = synth::judged_plan().sequence;
    let plan = plan_from_candidates(&plain, 0, sequence, |from, _| Some(if from == "72" { kind_for_72_73 } else { CandidateKind::Easiest }), PlanWhen::Before).unwrap();
    let mut input = input(runner, Some(plan));
    adjust(&mut input);
    analyze_on_map(&course, Some(&map), &[input], &AnalysisSettings::default()).unwrap().report()
}

#[test]
fn a_leg_with_a_path_detour_offers_two_candidates_and_a_plain_leg_one() {
    let map = path_and_thicket_map();
    let report = analyze_on_map(&synth::judged_course(), Some(&map), &[], &AnalysisSettings::default()).unwrap().report();
    for leg in &report.map.as_ref().unwrap().legs {
        let kinds: Vec<CandidateKind> = leg.candidates.iter().map(|c| c.kind).collect();
        if leg.leg_key == "72-73" {
            assert_eq!(kinds.len(), 2, "{kinds:?}");
            assert!(leg.candidates.iter().any(|c| c.kind == CandidateKind::Easiest || c.same_as.contains(&CandidateKind::Easiest)));
            assert!(leg.candidates.iter().any(|c| c.kind == CandidateKind::Paths || c.same_as.contains(&CandidateKind::Paths)));
            let easiest = leg.candidates.iter().find(|c| c.kind == CandidateKind::Easiest || c.same_as.contains(&CandidateKind::Easiest)).unwrap();
            assert!(!easiest.same_as.contains(&CandidateKind::Paths) && easiest.kind != CandidateKind::Paths);
        } else {
            assert_eq!(kinds.len(), 1, "{} {:?}", leg.leg_key, leg.candidates);
            assert_eq!(leg.candidates[0].same_as.len(), 3, "{} {:?}", leg.leg_key, leg.candidates);
        }
    }
}

#[test]
fn running_the_path_is_no_drift_against_a_path_plan_but_a_drift_against_the_easiest() {
    let along_path = runner("path", 2, [by(&[PATH_APEX], 3.4), ending("73", 3.4)].concat());
    let report = on_the_map(&along_path, CandidateKind::Paths);
    assert_rows(&report, &[]);
    assert_eq!(leg(&report, "72-73").route.as_ref().unwrap().loss_basis, omstr_track::report::LossBasis::Plan);
    let report = on_the_map(&along_path, CandidateKind::Easiest);
    assert!(rows(&report).contains(&("72-73".to_string(), MistakeKind::EnRoute, Some(MistakeDetail::Drift))), "{:#?}", report.mistakes);
    assert!(report.mistakes.iter().all(|m| m.leg_key == "72-73"));
}

