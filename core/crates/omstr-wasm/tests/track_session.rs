use omstr_model::event::{CourseID, Event, UnderlayKind};
use omstr_model::primitives::{AffineTransform2D, MapPoint};
use omstr_model::project_format::ProjectFormat;
use omstr_track::candidates::CandidateKind;
use omstr_track::plan::{plan_from_candidates, with_sequence, PlacedHow, Plan, PlanControl, PlanWhen};
use omstr_track::report::{CourseLegReport, ProposedControlReport, ProposedHowReport, Report};
use omstr_track::synth;
use omstr_track::{analyze_on_map, AnalysisSettings, MapFeatures, PublishedCourse, RunInput};
use omstr_wasm::track::{
    choose_candidate, CandidateKindName, CandidateLegView, PlanControlView, ProposedControlView, TrackCandidatesAnswer, TrackCandidatesRequest,
    TrackChoiceRequest, TrackJudgeRequest, TrackJudgmentAnswer, TrackMapStateName, TrackProblemKind, TrackProposalAnswer, TrackProposalRequest,
};
use omstr_wasm::TrackSession;
use serde_json::{json, Value};

const SYNTHETIC_OCD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/track/mapped/synthetic.ocd");
const ANALYSIS_FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../fixtures/track/analysis");
const COURSE: &str = "mapped";
const RUN_NAME: &str = "run";
const STOPPING_RUNNER: usize = 3;
const REMOVED: &str = "u1";
const ONE_LEG: (&str, &str) = ("S2", "61");

fn ocd() -> Vec<u8> {
    std::fs::read(SYNTHETIC_OCD).expect("fixtures/track/mapped/synthetic.ocd を読む")
}

fn gpx() -> String {
    let runner = synth::mapped_runners().into_iter().nth(STOPPING_RUNNER).expect("止まる走りがある");
    synth::synthesize(&runner, &synth::frame()).gpx
}

fn project_json(event: &Event) -> Vec<u8> {
    ProjectFormat::encode(event).expect("合成の企画は書ける")
}

fn session_of(event: &Event) -> TrackSession {
    let mut session = TrackSession::open(&project_json(event)).expect("合成の企画を開ける");
    session.use_map_bytes(&ocd());
    session
}

fn session() -> TrackSession {
    session_of(&synth::event())
}

fn settings() -> AnalysisSettings {
    AnalysisSettings::default()
}

struct CliPath {
    course: PublishedCourse,
    map: MapFeatures,
}

impl CliPath {
    fn of(event: &Event) -> CliPath {
        let course = PublishedCourse::from_event(event, &CourseID::new(COURSE)).expect("合成のコースを出せる");
        let map = MapFeatures::from_ocad_for_course(&ocd(), &course.georeference, 5.0).expect("合成の地図を読める");
        CliPath { course, map }
    }

    fn proposal(&self) -> Vec<ProposedControlReport> {
        let report = analyze_on_map(&self.course, Some(&self.map), &[RunInput::new(RUN_NAME, gpx())], &settings()).unwrap().report();
        report.runs[0].sequence_proposal.clone()
    }

    fn sequence(&self) -> Vec<PlanControl> {
        self.proposal()
            .into_iter()
            .filter(|control| control.code != REMOVED)
            .map(|control| match control.how {
                ProposedHowReport::Known => PlanControl { code: control.code, map: None, how: None },
                ProposedHowReport::Stop => PlanControl { code: control.code, map: Some(control.at.map), how: Some(PlacedHow::Stop) },
                _ => PlanControl { code: control.code, map: Some(control.at.map), how: Some(PlacedHow::Placed) },
            })
            .collect()
    }

    fn candidate_legs(&self) -> Vec<CourseLegReport> {
        let (course, variation) = with_sequence(&self.course, &self.sequence()).unwrap();
        let report = analyze_on_map(&course, Some(&self.map), &[], &settings()).unwrap().report();
        let keys: Vec<String> = course.variations[variation].sequence.windows(2).map(|pair| course.leg_key(pair[0], pair[1])).collect();
        keys.iter().map(|key| report.map.as_ref().unwrap().legs.iter().find(|leg| &leg.leg_key == key).unwrap().clone()).collect()
    }

    fn plan(&self, only: Option<(&str, &str)>) -> Plan {
        let sequence = self.sequence();
        let (course, variation) = with_sequence(&self.course, &sequence).unwrap();
        let analysis = analyze_on_map(&course, Some(&self.map), &[], &settings()).unwrap();
        let choice = |from: &str, to: &str| only.is_none_or(|(f, t)| f == from && t == to).then_some(CandidateKind::Easiest);
        plan_from_candidates(&analysis, variation, sequence, choice, PlanWhen::After).unwrap()
    }

    fn report(&self, only: Option<(&str, &str)>) -> Report {
        let mut input = RunInput::new(RUN_NAME, gpx());
        input.plan = Some(self.plan(only));
        analyze_on_map(&self.course, Some(&self.map), &[input], &settings()).unwrap().report()
    }
}

fn proposed(session: &TrackSession) -> Vec<ProposedControlView> {
    match session.proposal(&TrackProposalRequest { course_id: COURSE.into(), run_name: RUN_NAME.into() }, &gpx()) {
        TrackProposalAnswer::Proposed { controls, .. } => controls,
        TrackProposalAnswer::Problem { problem } => panic!("並びの案が出ない: {problem:?}"),
    }
}

fn kept(session: &TrackSession) -> Vec<PlanControlView> {
    proposed(session).into_iter().filter(|control| control.code != REMOVED).map(|control| control.plan_control).collect()
}

fn candidate_legs(session: &TrackSession) -> Vec<CandidateLegView> {
    match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: kept(session) }) {
        TrackCandidatesAnswer::Candidates { legs, .. } => legs,
        TrackCandidatesAnswer::Problem { problem } => panic!("候補が出ない: {problem:?}"),
    }
}

fn easiest_plan(session: &TrackSession, only: Option<(&str, &str)>) -> String {
    let mut plan: Option<String> = None;
    for leg in candidate_legs(session) {
        if only.is_some_and(|(from, to)| from != leg.from || to != leg.to) {
            continue;
        }
        let candidate = leg
            .candidates
            .iter()
            .find(|c| c.kind == CandidateKindName::Easiest || c.same_as.contains(&CandidateKindName::Easiest))
            .expect("どの区間にも最も走りやすい候補がある");
        let request = TrackChoiceRequest { from: leg.from, to: leg.to, candidate: CandidateKindName::Easiest, points: candidate.points.clone(), track_seen: false };
        plan = Some(choose_candidate(plan.as_deref(), &request).unwrap());
    }
    plan.expect("選んだ区間がある")
}

fn judge_request(sequence: Option<Vec<PlanControlView>>) -> TrackJudgeRequest {
    TrackJudgeRequest { course_id: COURSE.into(), run_name: RUN_NAME.into(), sequence }
}

fn without_track_hidden(mut report: Report) -> Report {
    for row in &mut report.mistakes {
        row.track_hidden = None;
    }
    for run in &mut report.runs {
        for leg in &mut run.legs {
            if let Some(phases) = &mut leg.phases {
                phases.plan.track_hidden = None;
            }
        }
    }
    report
}

fn assert_close(a: &Value, b: &Value, path: &str) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() < 1e-6, "{path}: {x} と {y}");
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{path} の長さ");
            for (index, (x, y)) in x.iter().zip(y).enumerate() {
                assert_close(x, y, &format!("{path}[{index}]"));
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{path} の欄");
            for (key, value) in x {
                assert_close(value, &y[key], &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(a, b, "{path}"),
    }
}

#[test]
fn the_features_placed_by_the_underlay_match_the_features_placed_by_the_course_georeference() {
    let cli = CliPath::of(&synth::event());
    let session = session();
    let placed = serde_json::to_value(session.map_features().expect("地図を読めた")).unwrap();
    assert_close(&placed, &serde_json::to_value(&cli.map).unwrap(), "features");
}

#[test]
fn the_proposal_is_the_one_the_cli_proposes() {
    let cli = CliPath::of(&synth::event()).proposal();
    let session = proposed(&session());
    let summary = |code: &str, how: &str, x: f64, y: f64, elapsed: f64| (code.to_string(), how.to_string(), x, y, elapsed);
    let expected: Vec<_> = cli
        .iter()
        .map(|c| summary(&c.code, &serde_json::to_value(c.how).unwrap().as_str().unwrap().replace("known", "course"), c.at.map.x, c.at.map.y, c.elapsed_s))
        .collect();
    let actual: Vec<_> = session.iter().map(|c| summary(&c.code, serde_json::to_value(c.how).unwrap().as_str().unwrap(), c.at.x, c.at.y, c.elapsed_s)).collect();
    assert_eq!(actual, expected);
    assert!(session.iter().any(|c| c.code == REMOVED && c.maybe), "外す点はかもしれない所");
}

#[test]
fn a_kept_stop_goes_into_the_sequence_as_a_stop_and_a_turn_as_a_placed_control() {
    let session = session();
    let stop = proposed(&session).into_iter().find(|c| c.code == REMOVED).unwrap();
    assert_eq!(serde_json::to_value(&stop.plan_control).unwrap(), json!({"code": REMOVED, "map": {"x": stop.at.x, "y": stop.at.y}, "how": "stop"}));
    let control = proposed(&session).into_iter().find(|c| c.code == "61").unwrap();
    assert_eq!(serde_json::to_value(&control.plan_control).unwrap(), json!({"code": "61", "map": null, "how": null}));
}

#[test]
fn the_candidates_are_the_ones_the_cli_plans_from() {
    let cli = CliPath::of(&synth::event()).candidate_legs();
    let session = candidate_legs(&session());
    assert_eq!(session.iter().map(|leg| leg.leg_key.clone()).collect::<Vec<_>>(), cli.iter().map(|leg| leg.leg_key.clone()).collect::<Vec<_>>());
    for (actual, expected) in session.iter().zip(&cli) {
        let actual: Vec<Value> = actual
            .candidates
            .iter()
            .map(|c| json!({"kind": c.kind, "sameAs": c.same_as, "distanceM": c.distance_m, "equivalentM": c.equivalent_m, "points": c.points.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>()}))
            .collect();
        let expected: Vec<Value> = expected
            .candidates
            .iter()
            .map(|c| json!({"kind": c.kind, "sameAs": c.same_as, "distanceM": c.distance_m, "equivalentM": c.equivalent_m, "points": c.route.iter().map(|l| [l.map.x, l.map.y]).collect::<Vec<_>>()}))
            .collect();
        assert_eq!(actual, expected, "{}", expected_key(&cli, &actual));
    }
}

fn expected_key(legs: &[CourseLegReport], _: &[Value]) -> String {
    legs.iter().map(|leg| leg.leg_key.clone()).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_report_with_every_leg_planned_is_the_one_the_cli_writes_apart_from_the_hidden_track_mark() {
    let cli = CliPath::of(&synth::event()).report(None);
    let session = session();
    let report = session.report(&judge_request(Some(kept(&session))), &gpx(), Some(&easiest_plan(&session, None))).unwrap();
    assert!(report.mistakes.iter().all(|row| row.track_hidden == Some(true)));
    assert!(cli.mistakes.iter().all(|row| row.track_hidden.is_none()));
    assert!(!cli.mistakes.is_empty());
    assert_eq!(without_track_hidden(report), without_track_hidden(cli));
}

#[test]
fn the_report_with_one_leg_planned_is_the_one_the_cli_writes_apart_from_the_hidden_track_mark() {
    let cli = CliPath::of(&synth::event()).report(Some(ONE_LEG));
    let session = session();
    let report = session.report(&judge_request(Some(kept(&session))), &gpx(), Some(&easiest_plan(&session, Some(ONE_LEG)))).unwrap();
    assert!(!cli.pending.is_empty());
    assert_eq!(without_track_hidden(report), without_track_hidden(cli));
}

fn judged(session: &TrackSession, sequence: Option<Vec<PlanControlView>>, plan: Option<&str>) -> (Vec<omstr_wasm::track::JudgedLegView>, Value) {
    let answer = session.judgment(&judge_request(sequence), &gpx(), plan);
    let json = serde_json::to_value(&answer).unwrap();
    match answer {
        TrackJudgmentAnswer::Judged { legs, .. } => (legs, json),
        TrackJudgmentAnswer::Problem { problem } => panic!("判定できない: {problem:?}"),
    }
}

fn track_points(json: &Value) -> usize {
    json["legs"].as_array().unwrap().iter().map(|leg| leg["track"].as_array().unwrap().len()).sum()
}

#[test]
fn the_judgment_carries_the_track_of_planned_legs_only() {
    let session = session();
    let (legs, json) = judged(&session, Some(kept(&session)), Some(&easiest_plan(&session, Some(ONE_LEG))));
    let planned: Vec<&str> = legs.iter().filter(|leg| leg.planned).map(|leg| leg.leg_key.as_str()).collect();
    assert_eq!(planned, ["S2-61"]);
    for leg in &legs {
        assert_eq!(leg.track.is_empty(), !leg.planned, "{}", leg.leg_key);
        assert_eq!(leg.plan_line.is_empty(), !leg.planned, "{}", leg.leg_key);
    }
    assert_eq!(track_points(&json), legs[0].track.len());
}

#[test]
fn the_judgment_before_any_plan_carries_no_track() {
    let session = session();
    for (sequence, plan) in [(None, None), (Some(kept(&session)), None)] {
        let (legs, json) = judged(&session, sequence, plan);
        assert!(legs.iter().all(|leg| !leg.planned));
        assert_eq!(track_points(&json), 0);
        assert!(json["mistakes"].as_array().unwrap().is_empty());
    }
}

#[test]
fn the_judgment_lists_the_pending_legs_in_the_order_of_the_report() {
    let session = session();
    let plan = easiest_plan(&session, Some(ONE_LEG));
    let report = session.report(&judge_request(Some(kept(&session))), &gpx(), Some(&plan)).unwrap();
    let (_, json) = judged(&session, Some(kept(&session)), Some(&plan));
    let order: Vec<&str> = json["pending"].as_array().unwrap().iter().map(|row| row["legKey"].as_str().unwrap()).collect();
    assert_eq!(order, report.pending.iter().map(|row| row.leg_key.as_str()).collect::<Vec<_>>());
    let delays: Vec<f64> = json["pending"].as_array().unwrap().iter().map(|row| row["delayS"].as_f64().unwrap()).collect();
    assert!(delays.windows(2).all(|pair| pair[0] >= pair[1]), "{delays:?}");
}

fn choice(candidate: CandidateKindName, track_seen: bool) -> TrackChoiceRequest {
    TrackChoiceRequest {
        from: "61".into(),
        to: "62".into(),
        candidate,
        points: vec![omstr_wasm::track::MapPointView { x: 130.0, y: 0.0 }, omstr_wasm::track::MapPointView { x: 170.0, y: 0.0 }],
        track_seen,
    }
}

fn plan_legs(plan: &str) -> Value {
    serde_json::from_str::<Value>(plan).unwrap()["legs"].clone()
}

#[test]
fn a_chosen_candidate_becomes_a_plan_leg_chosen_after_the_run_without_seeing_the_track() {
    let plan = choose_candidate(None, &choice(CandidateKindName::Paths, false)).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&plan).unwrap(),
        json!({"schema": "omstr-plan/1", "legs": [{"from": "61", "to": "62", "how": "chosen", "candidate": "paths", "when": "after", "trackHidden": true, "points": [{"x": 130.0, "y": 0.0}, {"x": 170.0, "y": 0.0}]}]})
    );
}

#[test]
fn choosing_again_after_the_track_was_shown_marks_the_leg_as_seen_for_good() {
    let first = choose_candidate(None, &choice(CandidateKindName::Easiest, false)).unwrap();
    let again = choose_candidate(Some(&first), &choice(CandidateKindName::Straight, true)).unwrap();
    assert_eq!(plan_legs(&again).as_array().unwrap().len(), 1);
    assert_eq!(plan_legs(&again)[0]["trackHidden"], json!(false));
    assert_eq!(plan_legs(&again)[0]["candidate"], json!("straight"));
    let third = choose_candidate(Some(&again), &choice(CandidateKindName::Paths, false)).unwrap();
    assert_eq!(plan_legs(&third)[0]["trackHidden"], json!(false));
}

#[test]
fn a_plan_of_another_schema_is_not_read() {
    let error = choose_candidate(Some(r#"{"schema": "omstr-plan/2", "legs": []}"#), &choice(CandidateKindName::Easiest, false)).unwrap_err();
    assert_eq!(error.kind, TrackProblemKind::UnreadablePlan);
}

fn proposal_problem(session: &TrackSession, gpx: &str) -> TrackProblemKind {
    match session.proposal(&TrackProposalRequest { course_id: COURSE.into(), run_name: RUN_NAME.into() }, gpx) {
        TrackProposalAnswer::Problem { problem } => problem.kind,
        TrackProposalAnswer::Proposed { controls, .. } => panic!("案が出てしまった: {controls:?}"),
    }
}

fn judgment_problem(session: &TrackSession, gpx: &str) -> TrackProblemKind {
    match session.judgment(&judge_request(None), gpx, None) {
        TrackJudgmentAnswer::Problem { problem } => problem.kind,
        TrackJudgmentAnswer::Judged { .. } => panic!("判定できてしまった"),
    }
}

#[test]
fn a_project_without_a_georeference_offers_no_runs_and_answers_why() {
    let mut event = synth::event();
    event.underlays[0].grid_reference = None;
    let session = session_of(&event);
    let overview = session.overview_view();
    assert!(!overview.can_add_runs);
    let notice = overview.georeference_notice.unwrap();
    assert!(notice.starts_with("この企画には地図の緯度経度が無いので、GPX を地図に重ねられません。"), "{notice}");
    assert_eq!(proposal_problem(&session, &gpx()), TrackProblemKind::NoGeoreference);
    assert_eq!(judgment_problem(&session, &gpx()), TrackProblemKind::NoGeoreference);
}

#[test]
fn a_project_without_an_ocad_underlay_proposes_and_times_but_offers_no_candidates() {
    let mut event = synth::event();
    event.underlays[0].kind = UnderlayKind::Image;
    let session = session_of(&event);
    let overview = session.overview_view();
    assert!(overview.can_add_runs);
    assert!(overview.map_underlay.is_none());
    assert!(overview.map_notice.unwrap().contains(".ocd が無い"));
    assert_eq!(kept(&session).iter().map(|c| c.code.as_str()).collect::<Vec<_>>(), ["S2", "61", "62", "63", "64", "65", "F2"]);
    match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: kept(&session) }) {
        TrackCandidatesAnswer::Candidates { map, legs } => {
            assert_eq!(map.state, TrackMapStateName::NoOcad);
            assert!(legs.is_empty());
        }
        TrackCandidatesAnswer::Problem { problem } => panic!("{problem:?}"),
    }
    let (legs, json) = judged(&session, Some(kept(&session)), None);
    assert!(legs.iter().all(|leg| leg.time_s.is_some() && !leg.planned));
    assert_eq!(json["pending"].as_array().unwrap().len(), legs.len());
}

#[test]
fn a_missing_or_unreadable_map_file_is_told_with_its_reason() {
    let mut missing = TrackSession::open(&project_json(&synth::event())).unwrap();
    missing.mark_map_missing();
    assert_eq!(missing.map_view().state, TrackMapStateName::Missing);
    assert_eq!(
        missing.map_view().notice.unwrap(),
        "下絵の地図ファイル（map.ocd）がこの端末に無いので、候補のルートを出せません。編集のページで地図のファイルを付け直すと出せます。"
    );
    let mut unreadable = TrackSession::open(&project_json(&synth::event())).unwrap();
    unreadable.use_map_bytes(b"not an ocad file");
    assert_eq!(unreadable.map_view().state, TrackMapStateName::Unreadable);
    assert!(unreadable.map_view().notice.unwrap().starts_with("下絵の .ocd から地図の地物を作れませんでした（"));
    assert_eq!(kept(&unreadable).len(), 7);
}

#[test]
fn an_unreadable_gpx_is_answered_as_unreadable() {
    let session = session();
    for broken in ["<gpx></gpx>", "not xml at all", "<gpx><trk><trkseg><trkpt lat=\"35\" lon=\"139\"></trkpt></trkseg></trk></gpx>"] {
        assert_eq!(proposal_problem(&session, broken), TrackProblemKind::UnreadableGpx, "{broken}");
        assert_eq!(judgment_problem(&session, broken), TrackProblemKind::UnreadableGpx, "{broken}");
    }
}

#[test]
fn a_gpx_that_passes_no_control_is_answered_as_too_few_controls() {
    let session = session();
    let far = synth::Runner {
        name: "far",
        start_delay_s: 0.0,
        gps_offset: synth_xy(0.0, 0.0),
        noise_m: 1.0,
        moves: vec![synth::Move::To(synth_xy(-3000.0, -3000.0), 3.0), synth::Move::To(synth_xy(-3500.0, -3000.0), 3.0)],
    };
    let gpx = synth::synthesize(&far, &synth::frame()).gpx;
    assert_eq!(proposal_problem(&session, &gpx), TrackProblemKind::TooFewControls);
    assert_eq!(judgment_problem(&session, &gpx), TrackProblemKind::TooFewControls);
}

fn synth_xy(x: f64, y: f64) -> omstr_track::geo::Xy {
    omstr_track::geo::Xy::new(x, y)
}

#[test]
fn an_unknown_course_or_a_malformed_request_is_answered_by_kind() {
    let session = session();
    let answer = session.proposal(&TrackProposalRequest { course_id: "nowhere".into(), run_name: RUN_NAME.into() }, &gpx());
    assert!(matches!(answer, TrackProposalAnswer::Problem { problem } if problem.kind == TrackProblemKind::UnknownCourse));
    let json: Value = serde_json::from_str(&session.propose("{}", gpx().as_bytes())).unwrap();
    assert_eq!(json["problem"]["kind"], json!("badRequest"));
}

fn moved(by: (f64, f64)) -> Event {
    let mut event = synth::event();
    event.underlays[0].to_reference = AffineTransform2D { tx: by.0, ty: by.1, ..AffineTransform2D::IDENTITY };
    for control in &mut event.controls {
        control.position = MapPoint::new(control.position.x + by.0, control.position.y + by.1);
    }
    event
}

#[test]
fn the_map_follows_the_underlay_placement_into_the_project_millimetres() {
    let by = (3.0, -2.0);
    let event = moved(by);
    let still = candidate_legs(&session());
    let shifted = candidate_legs(&session_of(&event));
    assert_eq!(still.len(), shifted.len());
    for (a, b) in still.iter().zip(&shifted) {
        assert_eq!(a.candidates.len(), b.candidates.len(), "{}", a.leg_key);
        for (p, q) in a.candidates.iter().zip(&b.candidates) {
            assert_eq!((p.kind, &p.same_as), (q.kind, &q.same_as), "{}", a.leg_key);
            assert_eq!(p.points.len(), q.points.len(), "{}", a.leg_key);
            for (s, t) in p.points.iter().zip(&q.points) {
                assert!((s.x + by.0 - t.x).abs() < 0.02 && (s.y + by.1 - t.y).abs() < 0.02, "{}: {s:?} と {t:?}", a.leg_key);
            }
        }
    }
    let cli = CliPath::of(&event);
    let placed = serde_json::to_value(session_of(&event).map_features().unwrap()).unwrap();
    assert_close(&placed, &serde_json::to_value(&cli.map).unwrap(), "features");
}

fn expected_json() -> Value {
    let cli = CliPath::of(&synth::event());
    let codes = |controls: &[PlanControl]| controls.iter().map(|c| c.code.clone()).collect::<Vec<_>>();
    let table = |report: &Report| {
        let legs: Vec<Value> = report.runs[0]
            .legs
            .iter()
            .map(|leg| {
                let time = leg.summary.as_ref().map(|s| s.time_s);
                let phases = leg.phases.as_ref();
                let expected = phases.and_then(|p| p.reference_s);
                json!({
                    "legKey": leg.leg_key,
                    "timeS": time,
                    "planned": phases.is_some_and(|p| p.plan.planned),
                    "candidate": phases.and_then(|p| p.plan.candidate),
                    "expectedS": expected,
                    "delayS": time.zip(expected).map(|(t, e)| ((t - e) * 10.0).round() / 10.0),
                })
            })
            .collect();
        let mistakes: Vec<Value> = report
            .mistakes
            .iter()
            .map(|row| json!({"legKey": row.leg_key, "kind": row.kind, "detail": row.detail, "fromS": row.from_s, "toS": row.to_s, "estimatedLossS": row.estimated_loss_s}))
            .collect();
        let pending: Vec<Value> =
            report.pending.iter().map(|row| json!({"legKey": row.leg_key, "timeS": row.time_s, "expectedS": row.expected_s, "delayS": row.delay_s})).collect();
        json!({"legs": legs, "mistakes": mistakes, "pending": pending})
    };
    let proposal = cli.proposal();
    json!({
        "project": "project.json",
        "map": {"underlay": "map", "fixture": "../mapped/synthetic.ocd"},
        "gpx": "run.gpx",
        "courseId": COURSE,
        "runName": RUN_NAME,
        "contourIntervalM": 5.0,
        "proposal": proposal.iter().map(|c| json!({"code": c.code, "how": c.how})).collect::<Vec<_>>(),
        "removed": REMOVED,
        "sequence": codes(&cli.sequence()),
        "candidates": cli.candidate_legs().iter().map(|leg| json!({
            "legKey": leg.leg_key,
            "kinds": leg.candidates.iter().map(|c| json!({"kind": c.kind, "sameAs": c.same_as})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "oneLeg": {"from": ONE_LEG.0, "to": ONE_LEG.1, "candidate": "easiest", "result": table(&cli.report(Some(ONE_LEG)))},
        "everyLeg": {"candidate": "easiest", "result": table(&cli.report(None))},
    })
}

fn pretty(value: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap();
    bytes.push(b'\n');
    bytes
}

#[test]
fn the_analysis_fixtures_are_written_by_the_cli_path_byte_for_byte() {
    let directory = std::path::Path::new(ANALYSIS_FIXTURES);
    let files: [(&str, Vec<u8>); 3] =
        [("project.json", project_json(&synth::event())), ("run.gpx", gpx().into_bytes()), ("expected.json", pretty(&expected_json()))];
    if std::env::var_os("OMSTR_TRACK_BLESS").is_some() {
        std::fs::create_dir_all(directory).unwrap();
        for (name, bytes) in &files {
            std::fs::write(directory.join(name), bytes).unwrap();
        }
    }
    for (name, bytes) in &files {
        let fixed = std::fs::read(directory.join(name)).unwrap_or_default();
        assert!(&fixed == bytes, "fixtures/track/analysis/{name} が書き直したものと違う。OMSTR_TRACK_BLESS=1 cargo test -p omstr-wasm --test track_session で書き直す");
    }
}
