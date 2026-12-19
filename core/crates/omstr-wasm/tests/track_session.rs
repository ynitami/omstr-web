use omstr_model::event::{CourseID, Event, UnderlayKind};
use omstr_model::primitives::{AffineTransform2D, MapPoint};
use omstr_model::project_format::ProjectFormat;
use omstr_track::candidates::CandidateKind;
use omstr_track::plan::{plan_from_candidates, with_sequence, PlacedHow, Plan, PlanControl, PlanHow, PlanWhen, PLAN_SCHEMA};
use omstr_track::report::{CourseLegReport, MapMillimetres, ProposedControlReport, ProposedHowReport, Report};
use omstr_track::synth;
use omstr_track::{analyze_on_map, AnalysisSettings, MapFeatures, PublishedCourse, RunInput};
use omstr_track::time::{format_iso8601, parse_iso8601};
use omstr_wasm::track::{
    choose_candidate, decide_leg, drawn_shape, fitted_shape, import_plan, plan_leg_shape, plan_leg_views, plan_points, shape_view, CandidateKindName, CandidateLegView,
    MapPointView, PlanControlView, PlanHowName, PlanLegShapeRequest, PlanShapeDrawRequest, PlanShapeFitRequest, PlanShapeView, PlanStartView, PlanWhenName, ProposedControlView,
    TrackCandidatesAnswer, TrackCandidatesRequest, TrackChoiceRequest, TrackDecideRequest, TrackJudgeRequest, TrackJudgmentAnswer, TrackMapStateName, TrackProblemKind,
    TrackProposalAnswer, TrackProposalRequest, AlignmentSourceName, ProposedHowName, ProposalEntry, with_missed_controls, OffsetView, PassageFixView, PassageSourceName, PassageWindowView, TrackOffsetAnswer,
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

const SHIFT_M: (f64, f64) = (70.0, 0.0);
const MISSED: &str = "63";
const MISSED_INDEX: usize = 3;
const MISSED_DETOUR: (f64, f64) = (1700.0, 260.0);
const PASSAGE_TOLERANCE_S: f64 = 1.0;
const PICK_NEIGHBOURS: usize = 3;

fn stopping_runner() -> synth::Runner {
    synth::mapped_runners().into_iter().nth(STOPPING_RUNNER).expect("止まる走りがある")
}

fn gpx() -> String {
    synth::synthesize(&stopping_runner(), &synth::frame()).gpx
}

fn shifted_runner() -> synth::Runner {
    let mut runner = stopping_runner();
    runner.gps_offset = runner.gps_offset + synth_xy(SHIFT_M.0, SHIFT_M.1);
    runner
}

const FAR_SHIFT_M: (f64, f64) = (0.0, -120.0);

fn far_runner() -> synth::Runner {
    let mut runner = stopping_runner();
    runner.gps_offset = runner.gps_offset + synth_xy(FAR_SHIFT_M.0, FAR_SHIFT_M.1);
    runner
}

fn missed_runner() -> synth::Runner {
    let mut runner = stopping_runner();
    let mut moves: Vec<synth::Move> = Vec::new();
    for step in runner.moves {
        match (moves.last(), &step) {
            (Some(synth::Move::To(_, speed)), synth::Move::Punch(code)) if *code == MISSED => {
                let speed = *speed;
                moves.pop();
                moves.push(synth::Move::To(synth_xy(MISSED_DETOUR.0, MISSED_DETOUR.1), speed));
            }
            _ => moves.push(step),
        }
    }
    runner.moves = moves;
    runner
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
        self.report_with(self.plan(only))
    }

    fn report_with(&self, plan: Plan) -> Report {
        let mut input = RunInput::new(RUN_NAME, gpx());
        input.plan = Some(plan);
        analyze_on_map(&self.course, Some(&self.map), &[input], &settings()).unwrap().report()
    }

    fn drawn_plan(&self) -> Plan {
        let mut plan = self.plan(Some(ONE_LEG));
        let (course, _) = with_sequence(&self.course, &self.sequence()).unwrap();
        let at = |code: &str| {
            let map = course.controls.iter().find(|control| control.code == code).unwrap().map;
            MapMillimetres { x: map.x, y: map.y }
        };
        let mut points = vec![at(ONE_LEG.0)];
        points.extend(DRAWN_PLACED.iter().map(|(x, y)| MapMillimetres { x: *x, y: *y }));
        points.push(at(ONE_LEG.1));
        let leg = &mut plan.legs[0];
        leg.points = points;
        leg.how = PlanHow::Drawn;
        leg.candidate = None;
        plan
    }
}

fn proposed(session: &TrackSession) -> Vec<ProposedControlView> {
    match session.proposal(&TrackProposalRequest { course_id: COURSE.into(), run_name: RUN_NAME.into(), offset: None }, &gpx()) {
        TrackProposalAnswer::Proposed { controls, .. } => controls,
        TrackProposalAnswer::Problem { problem } => panic!("並びの案が出ない: {problem:?}"),
    }
}

fn kept(session: &TrackSession) -> Vec<PlanControlView> {
    proposed(session).into_iter().filter(|control| control.code != REMOVED).map(|control| control.plan_control).collect()
}

fn candidate_legs(session: &TrackSession) -> Vec<CandidateLegView> {
    match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: Some(kept(session)) }) {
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
    TrackJudgeRequest { course_id: COURSE.into(), run_name: RUN_NAME.into(), sequence, offset: None, passages: Vec::new(), passage_window: None }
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
    let summary = |code: &str, how: &str, x: f64, y: f64, elapsed: Option<f64>| (code.to_string(), how.to_string(), x, y, elapsed);
    let expected: Vec<_> = cli
        .iter()
        .map(|c| summary(&c.code, &serde_json::to_value(c.how).unwrap().as_str().unwrap().replace("known", "course"), c.at.map.x, c.at.map.y, Some(c.elapsed_s)))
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
    match session.proposal(&TrackProposalRequest { course_id: COURSE.into(), run_name: RUN_NAME.into(), offset: None }, gpx) {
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
    match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: Some(kept(&session)) }) {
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
    let answer = session.proposal(&TrackProposalRequest { course_id: "nowhere".into(), run_name: RUN_NAME.into(), offset: None }, &gpx());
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
    let original = cli.report_with(Plan { schema: PLAN_SCHEMA.to_string(), sequence: cli.sequence(), legs: Vec::new() });
    let alignment = &original.runs[0].alignment;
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
        "drawnLeg": {
            "from": ONE_LEG.0,
            "to": ONE_LEG.1,
            "placed": DRAWN_PLACED.iter().map(|(x, y)| json!({"x": x, "y": y})).collect::<Vec<_>>(),
            "result": table(&cli.report_with(cli.drawn_plan())),
        },
        "runPassages": {
            "offsetM": {"rightM": alignment.right_m, "upM": alignment.up_m},
            "passages": original.runs[0].passages.iter().map(|p| json!({"index": p.index, "code": p.code, "time": p.time})).collect::<Vec<_>>(),
        },
        "shifted": {
            "gpx": "shifted.gpx",
            "shiftM": {"rightM": SHIFT_M.0, "upM": SHIFT_M.1},
            "punches": punches_json(&shifted_runner(), &cli.sequence()),
        },
        "far": {
            "gpx": "far.gpx",
            "shiftM": {"rightM": FAR_SHIFT_M.0, "upM": FAR_SHIFT_M.1},
            "punches": punches_json(&far_runner(), &cli.sequence()),
        },
        "missed": {
            "gpx": "missed.gpx",
            "code": MISSED,
            "index": MISSED_INDEX,
            "punches": punches_json(&missed_runner(), &cli.sequence()),
        },
    })
}

fn punches_json(runner: &synth::Runner, sequence: &[PlanControl]) -> Vec<Value> {
    let punches = synth::synthesize(runner, &synth::frame()).punches;
    sequence
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            let (_, time) = punches.iter().find(|(code, _)| *code == control.code)?;
            Some(json!({"index": index, "code": control.code, "time": format_iso8601(*time)}))
        })
        .collect()
}

fn pretty(value: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap();
    bytes.push(b'\n');
    bytes
}

#[test]
fn the_analysis_fixtures_are_written_by_the_cli_path_byte_for_byte() {
    let directory = std::path::Path::new(ANALYSIS_FIXTURES);
    let synthesized = |runner: &synth::Runner| synth::synthesize(runner, &synth::frame()).gpx.into_bytes();
    let files: [(&str, Vec<u8>); 6] = [
        ("project.json", project_json(&synth::event())),
        ("run.gpx", gpx().into_bytes()),
        ("shifted.gpx", synthesized(&shifted_runner())),
        ("far.gpx", synthesized(&far_runner())),
        ("missed.gpx", synthesized(&missed_runner())),
        ("expected.json", pretty(&expected_json())),
    ];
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


const DRAWN_PLACED: [(f64, f64); 1] = [(112.5, -8.0)];
const FIT_DEVIATION_MM: f64 = 1.0;
const BEFORE_RUN_CHOICE_TOLERANCE_S: f64 = 1.0;

fn placed() -> Vec<MapPointView> {
    DRAWN_PLACED.iter().map(|(x, y)| MapPointView { x: *x, y: *y }).collect()
}

fn one_leg(session: &TrackSession) -> CandidateLegView {
    candidate_legs(session).into_iter().find(|leg| (leg.from.as_str(), leg.to.as_str()) == ONE_LEG).expect("区間 S2-61 がある")
}

fn drawn_request(leg: &CandidateLegView, track_seen: bool, before_run: bool) -> TrackDecideRequest {
    let shape = drawn_shape(&PlanShapeDrawRequest { from_at: leg.from_at, to_at: leg.to_at, placed: placed() });
    TrackDecideRequest { from: leg.from.clone(), to: leg.to.clone(), start: PlanStartView::Drawn, changed: true, shape: Some(shape_view(&shape)), track_seen, before_run }
}

fn written_plan(plan: &Plan) -> String {
    let mut text = serde_json::to_string_pretty(plan).unwrap();
    text.push('\n');
    text
}

#[test]
fn a_plan_chosen_on_the_analysis_page_reads_and_writes_back_to_the_same_text_without_a_shape() {
    let session = session();
    let plan = easiest_plan(&session, None);
    let read: Plan = serde_json::from_str(&plan).unwrap();
    assert!(read.legs.iter().all(|leg| leg.shape.is_none()));
    assert!(!plan.contains("shape"));
    assert_eq!(written_plan(&read), plan);
}

#[test]
fn the_report_of_a_plan_with_shapes_is_the_report_of_the_same_points_without_them() {
    let session = session();
    let leg = one_leg(&session);
    let decided = decide_leg(None, &drawn_request(&leg, false, false)).unwrap();
    let mut without: Plan = serde_json::from_str(&decided).unwrap();
    assert!(without.legs[0].shape.is_some());
    without.legs[0].shape = None;
    let request = judge_request(Some(kept(&session)));
    assert_eq!(session.report(&request, &gpx(), Some(&decided)).unwrap(), session.report(&request, &gpx(), Some(&written_plan(&without))).unwrap());
}

fn polyline_distance(from: &[MapPoint], to: &[MapPoint]) -> f64 {
    let along = |a: MapPoint, b: MapPoint| {
        let steps = (a.distance(&b) / 0.05).ceil().max(1.0);
        (0..=steps as u32).map(move |k| {
            let t = f64::from(k) / steps;
            MapPoint::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
        })
    };
    let nearest = |point: MapPoint| {
        to.windows(2)
            .map(|pair| {
                let (a, b) = (pair[0], pair[1]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let squared = dx * dx + dy * dy;
                let t = if squared > 0.0 { (((point.x - a.x) * dx + (point.y - a.y) * dy) / squared).clamp(0.0, 1.0) } else { 0.0 };
                point.distance(&MapPoint::new(a.x + dx * t, a.y + dy * t))
            })
            .fold(f64::INFINITY, f64::min)
    };
    from.windows(2).flat_map(|pair| along(pair[0], pair[1])).map(nearest).fold(0.0, f64::max)
}

fn assert_fitted(name: &str, from: MapPointView, to: MapPointView, points: &[MapPointView]) -> usize {
    let shape = fitted_shape(&PlanShapeFitRequest { from_at: from, to_at: to, points: points.to_vec() });
    let original: Vec<MapPoint> = points.iter().map(|at| MapPoint::new(at.x, at.y)).collect();
    let flattened: Vec<MapPoint> = plan_points(&shape).iter().map(|at| MapPoint::new(at.x, at.y)).collect();
    assert_eq!((shape.start(), shape.end()), (MapPoint::new(from.x, from.y), MapPoint::new(to.x, to.y)), "{name}: 端");
    assert!(shape.bends().len() < points.len(), "{name}: 曲げ点 {} と元の点 {}", shape.bends().len(), points.len());
    let distance = polyline_distance(&flattened, &original).max(polyline_distance(&original, &flattened));
    assert!(distance <= FIT_DEVIATION_MM, "{name}: 元の候補から {distance} mm");
    shape.bends().len()
}

fn arc(center: (f64, f64), radius: f64, from_degrees: f64, to_degrees: f64, count: u32) -> Vec<MapPointView> {
    (0..=count)
        .map(|k| {
            let angle = (from_degrees + (to_degrees - from_degrees) * f64::from(k) / f64::from(count)).to_radians();
            MapPointView { x: hundredths(center.0 + radius * angle.cos()), y: hundredths(center.1 + radius * angle.sin()) }
        })
        .collect()
}

fn hundredths(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[test]
fn the_candidates_of_the_fixture_fit_into_fewer_bends_within_a_millimetre_and_end_on_the_controls() {
    let session = session();
    let legs = candidate_legs(&session);
    assert!(!legs.is_empty());
    for leg in &legs {
        for candidate in &leg.candidates {
            assert_fitted(&format!("{} {:?}", leg.leg_key, candidate.kind), leg.from_at, leg.to_at, &candidate.points);
        }
    }
}

#[test]
fn a_curved_candidate_with_a_corner_fits_into_a_few_bends_within_a_millimetre() {
    let mut points = arc((20.0, 0.0), 20.0, 180.0, 90.0, 40);
    points.extend(arc((20.0, 40.0), 20.0, -90.0, 0.0, 40).into_iter().skip(1));
    points.push(MapPointView { x: 60.0, y: 40.0 });
    let (from, to) = (points[0], points[points.len() - 1]);
    let bends = assert_fitted("弧と角", from, to, &points);
    assert!((1..10).contains(&bends), "曲げ点 {bends}");
}

#[test]
fn a_candidate_too_short_to_fit_keeps_its_points_as_corners() {
    let from = MapPointView { x: 10.0, y: 10.0 };
    let to = MapPointView { x: 11.0, y: 10.0 };
    let middle = MapPointView { x: 10.5, y: 10.3 };
    for points in [vec![from, to], vec![from, middle, to]] {
        let shape = fitted_shape(&PlanShapeFitRequest { from_at: from, to_at: to, points: points.clone() });
        let expected: Vec<MapPoint> = points.iter().map(|at| MapPoint::new(at.x, at.y)).collect();
        assert_eq!(shape.anchors, expected);
        assert!(shape.segments.iter().all(|segment| segment.control1.is_none() && segment.control2.is_none()));
    }
}

fn candidate_start(candidate: CandidateKindName) -> PlanStartView {
    PlanStartView::Candidate { candidate, points: vec![MapPointView { x: 130.0, y: 0.0 }, MapPointView { x: 170.0, y: 0.0 }] }
}

fn simple_shape() -> PlanShapeView {
    shape_view(&drawn_shape(&PlanShapeDrawRequest {
        from_at: MapPointView { x: 130.0, y: 0.0 },
        to_at: MapPointView { x: 170.0, y: 0.0 },
        placed: vec![MapPointView { x: 150.0, y: 6.0 }],
    }))
}

fn decide(plan: Option<&str>, start: PlanStartView, changed: bool, track_seen: bool, before_run: bool) -> Value {
    let request = TrackDecideRequest { from: "61".into(), to: "62".into(), start, changed, shape: Some(simple_shape()), track_seen, before_run };
    let text = decide_leg(plan, &request).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["legs"][0].clone()
}

fn decided_text(plan: Option<&str>, start: PlanStartView, changed: bool) -> String {
    let request = TrackDecideRequest { from: "61".into(), to: "62".into(), start, changed, shape: Some(simple_shape()), track_seen: false, before_run: false };
    decide_leg(plan, &request).unwrap()
}

#[test]
fn a_candidate_decided_unchanged_is_chosen_and_changed_is_edited_keeping_its_candidate() {
    let chosen = decide(None, candidate_start(CandidateKindName::Paths), false, false, false);
    assert_eq!((chosen["how"].clone(), chosen["candidate"].clone(), chosen["when"].clone(), chosen["trackHidden"].clone()), (json!("chosen"), json!("paths"), json!("after"), json!(true)));
    let edited = decide(None, candidate_start(CandidateKindName::Paths), true, false, false);
    assert_eq!((edited["how"].clone(), edited["candidate"].clone()), (json!("edited"), json!("paths")));
    assert_eq!(edited["shape"], json!({"start": {"x": 130.0, "y": 0.0}, "segments": [{"end": {"x": 150.0, "y": 6.0}}, {"end": {"x": 170.0, "y": 0.0}}]}));
    assert_eq!(edited["points"], json!([{"x": 130.0, "y": 0.0}, {"x": 150.0, "y": 6.0}, {"x": 170.0, "y": 0.0}]));
}

#[test]
fn a_drawn_line_is_drawn_without_a_candidate() {
    let drawn = decide(None, PlanStartView::Drawn, true, false, false);
    assert_eq!(drawn["how"], json!("drawn"));
    assert!(drawn.get("candidate").is_none());
}

#[test]
fn editing_a_planned_leg_keeps_drawn_lines_drawn_and_makes_chosen_or_edited_lines_edited() {
    let chosen = decided_text(None, candidate_start(CandidateKindName::Straight), false);
    let edited = decide(Some(&chosen), PlanStartView::Plan, true, false, false);
    assert_eq!((edited["how"].clone(), edited["candidate"].clone()), (json!("edited"), json!("straight")));
    let edited_text = decided_text(Some(&chosen), PlanStartView::Plan, true);
    let again = decide(Some(&edited_text), PlanStartView::Plan, true, false, false);
    assert_eq!((again["how"].clone(), again["candidate"].clone()), (json!("edited"), json!("straight")));
    let drawn = decided_text(None, PlanStartView::Drawn, true);
    let redrawn = decide(Some(&drawn), PlanStartView::Plan, true, false, false);
    assert_eq!(redrawn["how"], json!("drawn"));
    assert!(redrawn.get("candidate").is_none());
    assert_eq!(decided_text(Some(&chosen), PlanStartView::Plan, false), chosen);
    let unplanned = TrackDecideRequest { from: "61".into(), to: "62".into(), start: PlanStartView::Plan, changed: true, shape: Some(simple_shape()), track_seen: false, before_run: false };
    assert_eq!(decide_leg(None, &unplanned).unwrap_err().kind, TrackProblemKind::NoPlanLeg);
}

#[test]
fn a_line_decided_before_the_run_is_before_with_the_track_hidden_and_after_the_run_follows_the_track_seen() {
    let before = decide(None, PlanStartView::Drawn, true, false, true);
    assert_eq!((before["when"].clone(), before["trackHidden"].clone()), (json!("before"), json!(true)));
    let seen = decide(None, PlanStartView::Drawn, true, true, false);
    assert_eq!((seen["when"].clone(), seen["trackHidden"].clone()), (json!("after"), json!(false)));
    let seen_text = {
        let request = TrackDecideRequest { from: "61".into(), to: "62".into(), start: PlanStartView::Drawn, changed: true, shape: Some(simple_shape()), track_seen: true, before_run: false };
        decide_leg(None, &request).unwrap()
    };
    let later = decide(Some(&seen_text), PlanStartView::Plan, true, false, false);
    assert_eq!(later["trackHidden"], json!(false));
}

#[test]
fn deciding_again_before_the_run_a_leg_whose_track_was_seen_stays_after_with_the_track_seen() {
    let seen_text = {
        let request = TrackDecideRequest { from: "61".into(), to: "62".into(), start: PlanStartView::Drawn, changed: true, shape: Some(simple_shape()), track_seen: true, before_run: false };
        decide_leg(None, &request).unwrap()
    };
    for start in [PlanStartView::Plan, PlanStartView::Drawn, candidate_start(CandidateKindName::Paths)] {
        let again = decide(Some(&seen_text), start.clone(), true, false, true);
        assert_eq!((again["when"].clone(), again["trackHidden"].clone()), (json!("after"), json!(false)), "{start:?}");
    }
    let before_text = {
        let request = TrackDecideRequest { from: "61".into(), to: "62".into(), start: PlanStartView::Drawn, changed: true, shape: Some(simple_shape()), track_seen: false, before_run: true };
        decide_leg(None, &request).unwrap()
    };
    let drawn_on_screen = decide(Some(&before_text), PlanStartView::Plan, true, true, true);
    assert_eq!((drawn_on_screen["when"].clone(), drawn_on_screen["trackHidden"].clone()), (json!("after"), json!(false)));
    let unseen = decide(Some(&before_text), PlanStartView::Plan, true, false, true);
    assert_eq!((unseen["when"].clone(), unseen["trackHidden"].clone()), (json!("before"), json!(true)));
}

#[test]
fn deciding_again_before_the_run_a_leg_decided_after_the_run_with_the_track_hidden_stays_after_with_the_track_seen() {
    let hidden_text = decided_text(None, PlanStartView::Drawn, true);
    let hidden = serde_json::from_str::<Value>(&hidden_text).unwrap()["legs"][0].clone();
    assert_eq!((hidden["when"].clone(), hidden["trackHidden"].clone()), (json!("after"), json!(true)));
    for start in [PlanStartView::Plan, PlanStartView::Drawn, candidate_start(CandidateKindName::Paths)] {
        let again = decide(Some(&hidden_text), start.clone(), true, false, true);
        assert_eq!((again["when"].clone(), again["trackHidden"].clone()), (json!("after"), json!(false)), "{start:?}");
    }
    let after_run = decide(Some(&hidden_text), PlanStartView::Plan, true, false, false);
    assert_eq!((after_run["when"].clone(), after_run["trackHidden"].clone()), (json!("after"), json!(true)));
}

fn is_curved(points: &[MapPointView]) -> bool {
    let (first, last) = (points[0], points[points.len() - 1]);
    let (dx, dy) = (last.x - first.x, last.y - first.y);
    let length = dx.hypot(dy);
    points.iter().any(|at| ((at.x - first.x) * dy - (at.y - first.y) * dx).abs() / length > 1.0)
}

#[test]
fn a_candidate_chosen_unchanged_writes_its_own_points_without_a_shape_before_and_after_the_run() {
    let session = session();
    let before_legs = match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: None }) {
        TrackCandidatesAnswer::Candidates { legs, .. } => legs,
        TrackCandidatesAnswer::Problem { problem } => panic!("走る前の候補が出ない: {problem:?}"),
    };
    let (leg, candidate) = before_legs
        .iter()
        .flat_map(|leg| leg.candidates.iter().map(move |candidate| (leg, candidate)))
        .find(|(_, candidate)| is_curved(&candidate.points))
        .expect("曲がった候補がある");
    let expected: Vec<Value> = candidate.points.iter().map(|at| json!({"x": at.x, "y": at.y})).collect();
    let start = PlanStartView::Candidate { candidate: candidate.kind, points: candidate.points.clone() };
    let fitted = shape_view(&fitted_shape(&PlanShapeFitRequest { from_at: leg.from_at, to_at: leg.to_at, points: candidate.points.clone() }));
    let decided = |shape: Option<PlanShapeView>, before_run: bool| {
        let request = TrackDecideRequest { from: leg.from.clone(), to: leg.to.clone(), start: start.clone(), changed: false, shape, track_seen: false, before_run };
        serde_json::from_str::<Value>(&decide_leg(None, &request).unwrap()).unwrap()["legs"][0].clone()
    };
    let chosen_before = decided(None, true);
    let edited_unchanged_after = decided(Some(fitted), false);
    let chosen_after = {
        let request = TrackChoiceRequest { from: leg.from.clone(), to: leg.to.clone(), candidate: candidate.kind, points: candidate.points.clone(), track_seen: false };
        serde_json::from_str::<Value>(&choose_candidate(None, &request).unwrap()).unwrap()["legs"][0].clone()
    };
    for (name, chosen) in [("走る前に選んだ線", &chosen_before), ("直すから形を変えずに決めた線", &edited_unchanged_after), ("走った後に選んだ線", &chosen_after)] {
        assert_eq!(chosen["how"], json!("chosen"), "{name}");
        assert_eq!(chosen["points"], json!(expected), "{name}");
        assert!(chosen.get("shape").is_none(), "{name}");
    }
    assert_eq!(chosen_before["when"], json!("before"));
}

fn plan_with(legs: Value) -> String {
    let mut text = serde_json::to_string_pretty(&json!({"schema": "omstr-plan/1", "legs": legs})).unwrap();
    text.push('\n');
    text
}

#[test]
fn an_imported_plan_replaces_the_legs_with_the_same_ends_keeps_the_others_and_drops_its_sequence() {
    let current = plan_with(json!([
        {"from": "S2", "to": "61", "how": "chosen", "candidate": "easiest", "when": "after", "trackHidden": true, "points": [{"x": 100.0, "y": 0.0}, {"x": 130.0, "y": 0.0}]},
        {"from": "61", "to": "62", "how": "chosen", "candidate": "paths", "when": "after", "trackHidden": false, "points": [{"x": 130.0, "y": 0.0}, {"x": 170.0, "y": 0.0}]},
    ]));
    let replacing = json!({"from": "S2", "to": "61", "how": "drawn", "when": "before", "trackHidden": true, "points": [{"x": 100.0, "y": 0.0}, {"x": 112.5, "y": -8.0}, {"x": 130.0, "y": 0.0}], "shape": {"start": {"x": 100.0, "y": 0.0}, "segments": [{"end": {"x": 112.5, "y": -8.0}}, {"control1": {"x": 118.0, "y": -6.0}, "control2": {"x": 126.0, "y": -2.0}, "end": {"x": 130.0, "y": 0.0}}]}});
    let adding = json!({"from": "62", "to": "63", "how": "edited", "candidate": "lowClimb", "when": "before", "points": [{"x": 170.0, "y": 0.0}, {"x": 170.0, "y": 30.0}]});
    let file = serde_json::to_string(&json!({"schema": "omstr-plan/1", "sequence": [{"code": "S2"}, {"code": "61"}, {"code": "62"}, {"code": "63"}], "legs": [replacing, adding]})).unwrap();
    let (merged, replaced, added) = import_plan(Some(&current), &file).unwrap();
    assert_eq!((replaced, added), (1, 1));
    let merged: Value = serde_json::from_str(&merged).unwrap();
    assert!(merged.get("sequence").is_none());
    let current: Value = serde_json::from_str(&current).unwrap();
    assert_eq!(merged["legs"], json!([replacing, current["legs"][1], adding]));
    let (fresh, replaced, added) = import_plan(None, &file).unwrap();
    assert_eq!((replaced, added), (0, 2));
    assert!(serde_json::from_str::<Value>(&fresh).unwrap().get("sequence").is_none());
}

#[test]
fn a_file_that_is_not_an_omstr_plan_1_is_refused_in_japanese() {
    for file in [r#"{"schema": "omstr-plan/2", "legs": []}"#, "not json", r#"{"legs": []}"#] {
        let problem = import_plan(None, file).unwrap_err();
        assert_eq!(problem.kind, TrackProblemKind::UnreadablePlan, "{file}");
        assert!(problem.text.starts_with("このファイルをプラン（omstr-plan/1）として読めませんでした（"), "{}", problem.text);
    }
}

#[test]
fn the_candidates_without_a_sequence_are_the_ones_the_cli_plans_from_for_each_variation_of_the_course() {
    let cli = CliPath::of(&synth::event());
    let session = session();
    let legs = match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: None }) {
        TrackCandidatesAnswer::Candidates { legs, .. } => legs,
        TrackCandidatesAnswer::Problem { problem } => panic!("{problem:?}"),
    };
    let mut expected_keys: Vec<String> = Vec::new();
    for variation in &cli.course.variations {
        let sequence: Vec<PlanControl> = variation.sequence.iter().map(|i| PlanControl { code: cli.course.controls[*i].code.clone(), map: None, how: None }).collect();
        let (course, added) = with_sequence(&cli.course, &sequence).unwrap();
        let report = analyze_on_map(&course, Some(&cli.map), &[], &settings()).unwrap().report();
        for pair in course.variations[added].sequence.windows(2) {
            let key = course.leg_key(pair[0], pair[1]);
            let expected = report.map.as_ref().unwrap().legs.iter().find(|leg| leg.leg_key == key).unwrap();
            let actual = legs.iter().find(|leg| leg.leg_key == key).unwrap_or_else(|| panic!("{key} が無い"));
            let actual: Vec<Value> = actual.candidates.iter().map(|c| json!({"kind": c.kind, "sameAs": c.same_as, "distanceM": c.distance_m, "equivalentM": c.equivalent_m, "points": c.points.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>()})).collect();
            let expected: Vec<Value> = expected.candidates.iter().map(|c| json!({"kind": c.kind, "sameAs": c.same_as, "distanceM": c.distance_m, "equivalentM": c.equivalent_m, "points": c.route.iter().map(|l| [l.map.x, l.map.y]).collect::<Vec<_>>()})).collect();
            assert!(!expected.is_empty(), "{key}");
            assert_eq!(actual, expected, "{key}");
            if !expected_keys.contains(&key) {
                expected_keys.push(key);
            }
        }
    }
    assert_eq!(legs.iter().map(|leg| leg.leg_key.clone()).collect::<Vec<_>>(), expected_keys);
}

#[test]
fn the_legs_without_a_sequence_are_offered_for_drawing_even_without_a_map() {
    let mut event = synth::event();
    event.underlays[0].kind = UnderlayKind::Image;
    let session = session_of(&event);
    match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: None }) {
        TrackCandidatesAnswer::Candidates { map, legs } => {
            assert_eq!(map.state, TrackMapStateName::NoOcad);
            assert_eq!(legs.iter().map(|leg| leg.leg_key.as_str()).collect::<Vec<_>>(), ["S2-61", "61-62", "62-63", "63-64", "64-65", "65-F2"]);
            assert!(legs.iter().all(|leg| leg.candidates.is_empty()));
        }
        TrackCandidatesAnswer::Problem { problem } => panic!("{problem:?}"),
    }
}

#[test]
fn a_drawn_line_changes_the_judgment_as_the_cli_judges_the_same_drawn_points() {
    let cli = CliPath::of(&synth::event());
    let session = session();
    let leg = one_leg(&session);
    let plan = decide_leg(None, &drawn_request(&leg, false, false)).unwrap();
    let report = session.report(&judge_request(Some(kept(&session))), &gpx(), Some(&plan)).unwrap();
    let expected = cli.report_with(cli.drawn_plan());
    assert_eq!(without_track_hidden(report.clone()), without_track_hidden(expected));
    let easiest = cli.report(Some(ONE_LEG));
    let reference = |report: &Report| report.runs[0].legs[0].phases.as_ref().and_then(|phases| phases.reference_s).unwrap();
    assert!((reference(&report) - reference(&easiest)).abs() >= 5.0, "{} と {}", reference(&report), reference(&easiest));
    let (legs, _) = judged(&session, Some(kept(&session)), Some(&plan));
    let drawn = &legs[0];
    assert_eq!((drawn.how, drawn.when), (Some(PlanHowName::Drawn), Some(PlanWhenName::After)));
    assert_eq!((drawn.how_label.as_deref(), drawn.when_label.as_deref(), drawn.line_label.as_deref()), (Some("自分で描いた"), Some("走った後"), Some("自分で描いた線")));
    assert!(legs[1..].iter().all(|leg| leg.how.is_none() && leg.line_label.is_none()));
}

#[test]
fn the_judged_legs_name_how_and_when_each_plan_line_was_decided() {
    let session = session();
    let legs = candidate_legs(&session);
    let mut plan: Option<String> = None;
    let starts = [
        (false, false, "候補から選んだ", "最も走りやすい", PlanWhenName::After),
        (true, true, "候補を直した", "最も走りやすいを直した線", PlanWhenName::Before),
    ];
    for (leg, (changed, before_run, _, _, _)) in legs.iter().zip(&starts) {
        let candidate = &leg.candidates[0];
        let shape = fitted_shape(&PlanShapeFitRequest { from_at: leg.from_at, to_at: leg.to_at, points: candidate.points.clone() });
        let start = PlanStartView::Candidate { candidate: CandidateKindName::Easiest, points: candidate.points.clone() };
        let request = TrackDecideRequest { from: leg.from.clone(), to: leg.to.clone(), start, changed: *changed, shape: Some(shape_view(&shape)), track_seen: false, before_run: *before_run };
        plan = Some(decide_leg(plan.as_deref(), &request).unwrap());
    }
    let (judged_legs, _) = judged(&session, Some(kept(&session)), plan.as_deref());
    for (leg, (_, _, how, line, when)) in judged_legs.iter().zip(&starts) {
        assert_eq!((leg.how_label.as_deref(), leg.line_label.as_deref(), leg.when), (Some(*how), Some(*line), Some(*when)), "{}", leg.leg_key);
    }
    assert_eq!(judged_legs[1].when_label.as_deref(), Some("走る前"));
}

#[test]
fn the_plan_legs_list_how_when_and_the_line_of_each_leg() {
    let session = session();
    let leg = one_leg(&session);
    let drawn_before_run = decide_leg(None, &drawn_request(&leg, false, true)).unwrap();
    let (plan, _, _) = import_plan(Some(&easiest_plan(&session, None)), &drawn_before_run).unwrap();
    let legs = plan_leg_views(Some(&plan)).unwrap();
    assert_eq!(legs.len(), candidate_legs(&session).len());
    assert_eq!((legs[0].how, legs[0].when, legs[0].line_label.as_str(), legs[0].shaped), (PlanHowName::Drawn, PlanWhenName::Before, "自分で描いた線", true));
    assert_eq!((legs[1].how, legs[1].line_label.as_str(), legs[1].shaped), (PlanHowName::Chosen, "最も走りやすい", false));
    assert!(plan_leg_views(None).unwrap().is_empty());
}

#[test]
fn editing_a_planned_leg_starts_from_its_shape_or_from_its_points_fitted() {
    let session = session();
    let leg = one_leg(&session);
    let request = PlanLegShapeRequest { from: leg.from.clone(), to: leg.to.clone(), from_at: leg.from_at, to_at: leg.to_at };
    let drawn = decide_leg(None, &drawn_request(&leg, false, false)).unwrap();
    let stored = plan_leg_shape(Some(&drawn), &request).unwrap();
    assert_eq!(Some(shape_view(&stored)), drawn_request(&leg, false, false).shape);
    let chosen = easiest_plan(&session, Some(ONE_LEG));
    let fitted = plan_leg_shape(Some(&chosen), &request).unwrap();
    assert_eq!(fitted, fitted_shape(&PlanShapeFitRequest { from_at: leg.from_at, to_at: leg.to_at, points: leg.candidates[0].points.clone() }));
    assert_eq!(plan_leg_shape(None, &request).unwrap_err().kind, TrackProblemKind::NoPlanLeg);
}

#[test]
fn a_candidate_chosen_before_the_run_judges_the_run_within_a_second_of_the_same_candidate_chosen_after_it() {
    let session = session();
    let before_legs = match session.candidates(&TrackCandidatesRequest { course_id: COURSE.into(), sequence: None }) {
        TrackCandidatesAnswer::Candidates { legs, .. } => legs,
        TrackCandidatesAnswer::Problem { problem } => panic!("走る前の候補が出ない: {problem:?}"),
    };
    let leg = before_legs.iter().find(|leg| (leg.from.as_str(), leg.to.as_str()) == ONE_LEG).expect("走る前の区間に S2-61 がある");
    let easiest = leg.candidates.iter().find(|c| c.kind == CandidateKindName::Easiest).expect("最も走りやすい候補がある");
    let shape = fitted_shape(&PlanShapeFitRequest { from_at: leg.from_at, to_at: leg.to_at, points: easiest.points.clone() });
    let request = TrackDecideRequest {
        from: leg.from.clone(),
        to: leg.to.clone(),
        start: PlanStartView::Candidate { candidate: CandidateKindName::Easiest, points: easiest.points.clone() },
        changed: false,
        shape: Some(shape_view(&shape)),
        track_seen: false,
        before_run: true,
    };
    let before = decide_leg(None, &request).unwrap();
    let (before_judged, _) = judged(&session, Some(kept(&session)), Some(&before));
    let (after_judged, _) = judged(&session, Some(kept(&session)), Some(&easiest_plan(&session, Some(ONE_LEG))));
    let of = |legs: &[omstr_wasm::track::JudgedLegView]| legs.iter().find(|judged| judged.leg_key == "S2-61").cloned().expect("S2-61 の判定がある");
    let (before_leg, after_leg) = (of(&before_judged), of(&after_judged));
    assert!(before_leg.planned);
    assert_eq!((before_leg.how, before_leg.when, before_leg.track_hidden), (Some(PlanHowName::Chosen), Some(PlanWhenName::Before), Some(true)));
    let (before_s, after_s) = (before_leg.expected_s.unwrap(), after_leg.expected_s.unwrap());
    assert!((before_s - after_s).abs() <= BEFORE_RUN_CHOICE_TOLERANCE_S, "{before_s} と {after_s}");
}

fn judged_answer(session: &TrackSession, request: &TrackJudgeRequest, gpx: &str) -> Value {
    let answer = session.judgment(request, gpx, None);
    assert!(matches!(answer, TrackJudgmentAnswer::Judged { .. }), "判定できない: {answer:?}");
    serde_json::to_value(&answer).unwrap()
}

fn sequenced(session: &TrackSession) -> TrackJudgeRequest {
    judge_request(Some(kept(session)))
}

fn with_offset(mut request: TrackJudgeRequest, right_m: f64, up_m: f64) -> TrackJudgeRequest {
    request.offset = Some(OffsetView { right_m, up_m });
    request
}

fn with_passage(mut request: TrackJudgeRequest, index: usize, time: &str) -> TrackJudgeRequest {
    request.passages.push(PassageFixView { index, time: time.to_string() });
    request
}

fn with_window(mut request: TrackJudgeRequest, index: usize) -> TrackJudgeRequest {
    request.passage_window = Some(index);
    request
}

fn passage_seconds(json: &Value) -> Vec<Option<f64>> {
    json["passages"].as_array().unwrap().iter().map(|p| p["time"].as_str().map(|time| parse_iso8601(time).unwrap())).collect()
}

fn timed_legs(json: &Value) -> Vec<String> {
    json["legs"].as_array().unwrap().iter().filter(|leg| !leg["timeS"].is_null()).map(|leg| leg["legKey"].as_str().unwrap().to_string()).collect()
}

fn window_of(json: &Value) -> PassageWindowView {
    let window = &json["passageWindow"];
    PassageWindowView {
        index: window["index"].as_u64().unwrap() as usize,
        leg_keys: window["legKeys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap().to_string()).collect(),
        points: window["points"]
            .as_array()
            .unwrap()
            .iter()
            .map(|point| omstr_wasm::track::TimedPointView {
                at: MapPointView { x: point["at"]["x"].as_f64().unwrap(), y: point["at"]["y"].as_f64().unwrap() },
                time: point["time"].as_str().unwrap().to_string(),
            })
            .collect(),
    }
}

fn cli_run_report(gpx: &str, offset: Option<(f64, f64)>, passages: &[(usize, &str)]) -> Report {
    let cli = CliPath::of(&synth::event());
    let mut input = RunInput::new(RUN_NAME, gpx);
    input.plan = Some(Plan { schema: PLAN_SCHEMA.to_string(), sequence: cli.sequence(), legs: Vec::new() });
    input.offset = offset.map(|(right_m, up_m)| omstr_track::OffsetInput { right_m, up_m });
    input.passages = passages.iter().map(|(index, time)| omstr_track::PassageInput { index: *index, time: time.to_string() }).collect();
    analyze_on_map(&cli.course, Some(&cli.map), &[input], &settings()).unwrap().report()
}

#[test]
fn a_request_without_an_offset_or_passages_is_judged_with_the_estimated_offset_and_the_detected_passages() {
    let session = session();
    let request = json!({"courseId": COURSE, "runName": RUN_NAME, "sequence": kept(&session)}).to_string();
    let json: Value = serde_json::from_str(&session.judge(&request, gpx().as_bytes(), None)).unwrap();
    assert_eq!(json["kind"], json!("judged"));
    let cli = cli_run_report(&gpx(), None, &[]);
    let run = &cli.runs[0];
    assert_eq!(json["alignment"], json!({"source": "estimated", "rightM": run.alignment.right_m, "upM": run.alignment.up_m}));
    assert!(json["passageWindow"].is_null());
    let course = CliPath::of(&synth::event()).course;
    let passages = json["passages"].as_array().unwrap();
    assert_eq!(passages.len(), run.passages.len());
    assert!(passages.iter().all(|passage| passage["source"] == json!("detected") && passage["suspect"] == json!(false)));
    for (shown, reported) in passages.iter().zip(&run.passages) {
        let at = course.controls.iter().find(|control| control.code == reported.code).unwrap().map;
        let mut shown = shown.clone();
        assert!(shown.as_object_mut().unwrap().remove("windowLegKeys").is_some(), "窓の区間がある");
        assert_eq!(shown, json!({"index": reported.index, "code": reported.code, "at": {"x": at.x, "y": at.y}, "time": reported.time, "source": reported.source, "suspect": reported.suspect}));
    }
}

#[test]
fn the_saved_offset_goes_to_the_analysis_as_a_manual_offset() {
    let session = session();
    let json = judged_answer(&session, &with_offset(sequenced(&session), -12.5, 7.0), &gpx());
    assert_eq!(json["alignment"], json!({"source": "manual", "rightM": -12.5, "upM": 7.0}));
    let cli = cli_run_report(&gpx(), Some((-12.5, 7.0)), &[]);
    assert_eq!(json["passages"].as_array().unwrap().iter().map(|p| p["time"].clone()).collect::<Vec<_>>(), cli.runs[0].passages.iter().map(|p| json!(p.time)).collect::<Vec<_>>());
    let report = session.report(&with_offset(sequenced(&session), -12.5, 7.0), &gpx(), None).unwrap();
    assert_eq!(report.runs[0].alignment, cli.runs[0].alignment);
    let zero = judged_answer(&session, &with_offset(sequenced(&session), 0.0, 0.0), &gpx());
    assert_eq!(zero["alignment"], json!({"source": "manual", "rightM": 0.0, "upM": 0.0}));
}

#[test]
fn the_saved_passages_go_to_the_analysis_as_manual_passages() {
    let session = session();
    let missed = synth::synthesize(&missed_runner(), &synth::frame()).gpx;
    let before = judged_answer(&session, &sequenced(&session), &missed);
    assert_eq!(before["passages"][MISSED_INDEX]["source"], json!(PassageSourceName::Missing));
    let window = window_of(&judged_answer(&session, &with_window(sequenced(&session), MISSED_INDEX), &missed));
    let chosen = &window.points[window.points.len() / 2].time;
    let json = judged_answer(&session, &with_passage(sequenced(&session), MISSED_INDEX, chosen), &missed);
    let passage = &json["passages"][MISSED_INDEX];
    assert_eq!((passage["code"].clone(), passage["source"].clone(), passage["time"].clone()), (json!(MISSED), json!("manual"), json!(chosen)));
    let cli = cli_run_report(&missed, None, &[(MISSED_INDEX, chosen)]);
    let cli_timed: Vec<String> = cli.runs[0].legs.iter().filter(|leg| leg.summary.is_some()).map(|leg| leg.leg_key.clone()).collect();
    assert_eq!(timed_legs(&json), cli_timed);
    assert_eq!(timed_legs(&json).len(), json["legs"].as_array().unwrap().len());
}

#[test]
fn a_drag_of_the_track_in_map_millimetres_moves_the_offset_by_the_metres_per_millimetre_of_the_answer() {
    let session = session();
    let start = judged_answer(&session, &with_window(with_offset(sequenced(&session), 3.0, -2.0), 2), &gpx());
    let metres_per_mm = start["metresPerMm"].as_f64().unwrap();
    assert!((metres_per_mm - synth::MAP_SCALE as f64 / 1000.0).abs() < 1e-9, "{metres_per_mm}");
    let drag_mm = (1.7, -0.6);
    let dragged = with_offset(sequenced(&session), 3.0 + drag_mm.0 * metres_per_mm, -2.0 + drag_mm.1 * metres_per_mm);
    let moved = judged_answer(&session, &with_window(dragged, 2), &gpx());
    let (before, after) = (window_of(&start), window_of(&moved));
    let same_times: Vec<_> = before.points.iter().filter_map(|a| after.points.iter().find(|b| b.time == a.time).map(|b| (a, b))).collect();
    assert!(same_times.len() * 10 >= before.points.len() * 9, "{} 点のうち {} 点", before.points.len(), same_times.len());
    for (a, b) in same_times {
        assert!((b.at.x - a.at.x - drag_mm.0).abs() < 0.011 && (b.at.y - a.at.y - drag_mm.1).abs() < 0.011, "{a:?} から {b:?}");
    }
}

#[test]
fn the_passage_window_runs_from_the_passage_before_to_the_passage_after_on_the_offset_track() {
    let session = session();
    let json = judged_answer(&session, &with_window(sequenced(&session), 3), &gpx());
    let times = passage_seconds(&json);
    let window = window_of(&json);
    assert_eq!(window.index, 3);
    let seconds: Vec<f64> = window.points.iter().map(|point| parse_iso8601(&point.time).unwrap()).collect();
    assert!((seconds[0] - times[2].unwrap()).abs() <= 1.0, "{} と {:?}", seconds[0], times[2]);
    assert!((seconds.last().unwrap() - times[4].unwrap()).abs() <= 1.0, "{:?} と {:?}", seconds.last(), times[4]);
    assert!(seconds.windows(2).all(|pair| (pair[1] - pair[0] - 1.0).abs() < 1e-9), "1 秒ごとの点");
    let analysis = session.analysis(&sequenced(&session), &gpx(), None).unwrap();
    let run = analysis.runs[0].as_ref().unwrap();
    for (point, second) in window.points.iter().zip(&seconds) {
        let sample = run.track.samples.iter().find(|sample| (sample.time - second).abs() < 0.5).unwrap();
        let paper = analysis.frame.to_paper(sample.position);
        assert!((paper.x - point.at.x).abs() < 0.006 && (paper.y - point.at.y).abs() < 0.006, "{point:?}");
        assert_eq!(point.time, format_iso8601(sample.time));
    }
    let first = window_of(&judged_answer(&session, &with_window(sequenced(&session), 0), &gpx()));
    assert_eq!(parse_iso8601(&first.points[0].time).unwrap(), run.track.samples[0].time.round());
    let last_index = times.len() - 1;
    let last = window_of(&judged_answer(&session, &with_window(sequenced(&session), last_index), &gpx()));
    assert_eq!(parse_iso8601(&last.points.last().unwrap().time).unwrap(), run.track.samples.last().unwrap().time.round());
    assert!(judged_answer(&session, &with_window(sequenced(&session), last_index + 1), &gpx())["passageWindow"].is_null());
}

#[test]
fn the_passage_window_reaches_past_a_missing_passage_to_the_next_passage_found() {
    let session = session();
    let missed = synth::synthesize(&missed_runner(), &synth::frame()).gpx;
    let json = judged_answer(&session, &with_window(sequenced(&session), MISSED_INDEX - 1), &missed);
    let times = passage_seconds(&json);
    assert_eq!(times[MISSED_INDEX], None);
    let window = window_of(&json);
    let last = parse_iso8601(&window.points.last().unwrap().time).unwrap();
    assert!((last - times[MISSED_INDEX + 1].unwrap()).abs() <= 1.0, "{last} と {:?}", times[MISSED_INDEX + 1]);
}

#[test]
fn the_shifted_run_loses_its_passages_beyond_the_estimate_and_finds_them_again_with_the_offset_dragged_back() {
    let session = session();
    let shifted = synth::synthesize(&shifted_runner(), &synth::frame());
    let truth: Vec<f64> = kept(&session).iter().map(|control| shifted.punches.iter().find(|(code, _)| *code == control.code).unwrap().1).collect();
    let automatic = judged_answer(&session, &sequenced(&session), &shifted.gpx);
    assert_eq!(automatic["alignment"]["source"], json!(AlignmentSourceName::Estimated));
    let off = passage_seconds(&automatic).iter().zip(&truth).any(|(time, truth)| time.is_none_or(|time| (time - truth).abs() > PASSAGE_TOLERANCE_S));
    assert!(off, "自動のずれでは通過が取れないか時刻が外れる: {:?}", passage_seconds(&automatic));
    assert!(!timed_legs(&automatic).is_empty());
    let original = judged_answer(&session, &sequenced(&session), &gpx());
    let (right_m, up_m) = (original["alignment"]["rightM"].as_f64().unwrap() - SHIFT_M.0, original["alignment"]["upM"].as_f64().unwrap() - SHIFT_M.1);
    let dragged = judged_answer(&session, &with_offset(sequenced(&session), right_m, up_m), &shifted.gpx);
    for ((time, original), truth) in passage_seconds(&dragged).iter().zip(passage_seconds(&original)).zip(&truth) {
        let (time, original) = (time.unwrap(), original.unwrap());
        assert!((time - original).abs() <= PASSAGE_TOLERANCE_S, "{time} と元の {original}");
        assert!((time - truth).abs() <= PASSAGE_TOLERANCE_S, "{time} と本当の {truth}");
    }
}

#[test]
fn the_missed_run_misses_one_control_and_keeps_the_times_of_the_legs_away_from_it() {
    let session = session();
    let missed = synth::synthesize(&missed_runner(), &synth::frame());
    assert!(missed.punches.iter().all(|(code, _)| *code != MISSED));
    let json = judged_answer(&session, &sequenced(&session), &missed.gpx);
    let sources: Vec<Value> = json["passages"].as_array().unwrap().iter().map(|p| p["source"].clone()).collect();
    let expected_sources: Vec<Value> = (0..sources.len()).map(|index| json!(if index == MISSED_INDEX { "missing" } else { "detected" })).collect();
    assert_eq!(sources, expected_sources);
    assert!(json["passages"].as_array().unwrap().iter().all(|p| p["suspect"] == json!(false)));
    assert_eq!(json["passages"][MISSED_INDEX]["code"], json!(MISSED));
    let keys: Vec<String> = json["legs"].as_array().unwrap().iter().map(|leg| leg["legKey"].as_str().unwrap().to_string()).collect();
    let untimed = [keys[MISSED_INDEX - 1].clone(), keys[MISSED_INDEX].clone()];
    assert_eq!(timed_legs(&json), keys.iter().filter(|key| !untimed.contains(key)).cloned().collect::<Vec<_>>());
}

#[test]
fn a_passage_picked_at_the_closest_point_to_the_missed_control_leaves_the_other_passages_found_and_not_suspect() {
    let session = session();
    let missed = synth::synthesize(&missed_runner(), &synth::frame()).gpx;
    let before = judged_answer(&session, &sequenced(&session), &missed);
    let control = &before["passages"][MISSED_INDEX]["at"];
    let control = MapPointView { x: control["x"].as_f64().unwrap(), y: control["y"].as_f64().unwrap() };
    let window = window_of(&judged_answer(&session, &with_window(sequenced(&session), MISSED_INDEX), &missed));
    let closest = (0..window.points.len()).min_by(|a, b| distance_mm(window.points[*a].at, control).total_cmp(&distance_mm(window.points[*b].at, control))).unwrap();
    for point in &window.points[closest - PICK_NEIGHBOURS..=closest + PICK_NEIGHBOURS] {
        let json = judged_answer(&session, &with_passage(sequenced(&session), MISSED_INDEX, &point.time), &missed);
        let states: Vec<(Value, Value)> = json["passages"].as_array().unwrap().iter().map(|p| (p["source"].clone(), p["suspect"].clone())).collect();
        let expected_states: Vec<(Value, Value)> = (0..states.len()).map(|index| (json!(if index == MISSED_INDEX { "manual" } else { "detected" }), json!(false))).collect();
        assert_eq!(states, expected_states, "{} の通過を {} にしたとき", MISSED, point.time);
        assert_eq!(timed_legs(&json), leg_keys_of(&json));
    }
}

fn leg_keys_of(json: &Value) -> Vec<String> {
    json["legs"].as_array().unwrap().iter().map(|leg| leg["legKey"].as_str().unwrap().to_string()).collect()
}

fn window_leg_keys_of(json: &Value, index: usize) -> Vec<String> {
    json["passages"][index]["windowLegKeys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap().to_string()).collect()
}

#[test]
fn the_passage_window_names_the_legs_before_and_after_and_the_judgment_names_them_before_the_window_is_asked() {
    let session = session();
    let json = judged_answer(&session, &sequenced(&session), &gpx());
    let keys = leg_keys_of(&json);
    let last = keys.len();
    let expected = |index: usize| -> Vec<String> {
        match index {
            0 => vec![keys[0].clone()],
            index if index == last => vec![keys[last - 1].clone()],
            index => vec![keys[index - 1].clone(), keys[index].clone()],
        }
    };
    for index in 0..=last {
        assert_eq!(window_leg_keys_of(&json, index), expected(index), "{index} の通過");
        let window = window_of(&judged_answer(&session, &with_window(sequenced(&session), index), &gpx()));
        assert_eq!(window.leg_keys, expected(index), "{index} の窓");
    }
}

#[test]
fn the_passage_window_next_to_a_missing_passage_names_every_leg_it_reaches_across() {
    let session = session();
    let missed = synth::synthesize(&missed_runner(), &synth::frame()).gpx;
    let json = judged_answer(&session, &with_window(sequenced(&session), MISSED_INDEX - 1), &missed);
    let keys = leg_keys_of(&json);
    let reached: Vec<String> = keys[MISSED_INDEX - 2..=MISSED_INDEX].to_vec();
    assert_eq!(reached.len(), 3);
    assert_eq!(window_of(&json).leg_keys, reached);
    assert_eq!(window_leg_keys_of(&json, MISSED_INDEX - 1), reached);
    assert_eq!(window_leg_keys_of(&json, MISSED_INDEX + 1), keys[MISSED_INDEX - 1..=MISSED_INDEX + 1].to_vec());
    assert_eq!(window_leg_keys_of(&json, MISSED_INDEX), keys[MISSED_INDEX - 1..=MISSED_INDEX].to_vec());
}

fn offset_tracks_of(session: &TrackSession, request: &TrackJudgeRequest, gpx: &str, plan: Option<&str>) -> (omstr_wasm::track::AlignmentView, f64, Vec<omstr_wasm::track::OffsetTrackView>) {
    match session.offset_tracks(request, gpx, plan) {
        TrackOffsetAnswer::Tracks { alignment, metres_per_mm, legs } => (alignment, metres_per_mm, legs),
        TrackOffsetAnswer::Problem { problem } => panic!("ずれを直す軌跡が出ない: {problem:?}"),
    }
}

fn distance_mm(a: MapPointView, b: MapPointView) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

const CUT_END_TOLERANCE_MM: f64 = 1.0;

#[test]
fn the_offset_tracks_run_from_the_closest_approach_to_each_control_in_order_for_the_planned_legs_only() {
    let session = session();
    let every = easiest_plan(&session, None);
    let (judged_legs, _) = judged(&session, Some(kept(&session)), Some(&every));
    let request = with_offset(sequenced(&session), 30.0, -20.0);
    let (alignment, metres_per_mm, legs) = offset_tracks_of(&session, &request, &gpx(), Some(&every));
    let automatic = judged_answer(&session, &sequenced(&session), &gpx());
    assert_eq!(serde_json::to_value(alignment).unwrap(), automatic["alignment"]);
    assert_eq!(metres_per_mm, automatic["metresPerMm"].as_f64().unwrap());
    assert_eq!(legs.iter().map(|leg| leg.leg_key.clone()).collect::<Vec<_>>(), judged_legs.iter().map(|leg| leg.leg_key.clone()).collect::<Vec<_>>());
    for (cut, judged) in legs.iter().zip(&judged_legs) {
        assert_eq!((&cut.from, &cut.to), (&judged.from, &judged.to));
        let (first, last) = (cut.track[0], *cut.track.last().unwrap());
        assert!(distance_mm(first, judged.track[0]) <= CUT_END_TOLERANCE_MM, "{} の始まり {first:?} と {:?}", cut.leg_key, judged.track[0]);
        assert!(distance_mm(last, *judged.track.last().unwrap()) <= CUT_END_TOLERANCE_MM, "{} の終わり {last:?} と {:?}", cut.leg_key, judged.track.last());
    }
    for pair in legs.windows(2) {
        assert_eq!(pair[0].track.last(), pair[1].track.first(), "{} と {} は続く", pair[0].leg_key, pair[1].leg_key);
    }
    let one = easiest_plan(&session, Some(ONE_LEG));
    let (_, _, only) = offset_tracks_of(&session, &sequenced(&session), &gpx(), Some(&one));
    assert_eq!(only.iter().map(|leg| (leg.from.as_str(), leg.to.as_str())).collect::<Vec<_>>(), vec![ONE_LEG]);
    assert_eq!(only[0].track, legs[0].track);
    let (_, _, none) = offset_tracks_of(&session, &sequenced(&session), &gpx(), None);
    assert!(none.is_empty());
}

#[test]
fn the_far_shifted_run_loses_the_passages_of_the_planned_leg_but_still_gives_its_offset_track_and_dragging_it_back_finds_them() {
    let session = session();
    let far = synth::synthesize(&far_runner(), &synth::frame());
    let plan = easiest_plan(&session, Some(ONE_LEG));
    let judgment = serde_json::to_value(session.judgment(&sequenced(&session), &far.gpx, Some(&plan))).unwrap();
    assert_eq!(judgment["kind"], json!("judged"));
    assert!(timed_legs(&judgment).is_empty());
    assert!(matches!(session.proposal(&TrackProposalRequest { course_id: COURSE.into(), run_name: RUN_NAME.into(), offset: None }, &far.gpx), TrackProposalAnswer::Proposed { .. }));
    let (start, metres_per_mm, legs) = offset_tracks_of(&session, &sequenced(&session), &far.gpx, Some(&plan));
    assert_eq!(start.source, AlignmentSourceName::None);
    assert_eq!((start.right_m, start.up_m), (0.0, 0.0));
    assert_eq!(legs.len(), 1);
    assert!(legs[0].track.len() >= 2, "線を決めた区間の軌跡がある");
    let original = judged_answer(&session, &sequenced(&session), &gpx());
    let target = (original["alignment"]["rightM"].as_f64().unwrap() - FAR_SHIFT_M.0, original["alignment"]["upM"].as_f64().unwrap() - FAR_SHIFT_M.1);
    let drag_mm = ((target.0 - start.right_m) / metres_per_mm, (target.1 - start.up_m) / metres_per_mm);
    let dragged = with_offset(sequenced(&session), start.right_m + drag_mm.0 * metres_per_mm, start.up_m + drag_mm.1 * metres_per_mm);
    let found = judged_answer(&session, &dragged, &far.gpx);
    for (time, original) in passage_seconds(&found).iter().zip(passage_seconds(&original)) {
        let (time, original) = (time.unwrap(), original.unwrap());
        assert!((time - original).abs() <= PASSAGE_TOLERANCE_S, "{time} と元の {original}");
    }
}

#[test]
fn the_closest_approaches_keep_the_order_of_the_controls_even_when_a_later_control_is_passed_closer_earlier() {
    let at = |x: f64, y: f64| omstr_track::track::Sample { time: 0.0, position: synth_xy(x, y), elevation: None, heart_rate: None, cadence: None };
    let samples = [at(10.0, 0.0), at(5.0, 5.0), at(0.0, 0.0), at(10.0, 1.0)];
    let controls = [synth_xy(0.0, 0.0), synth_xy(10.0, 0.0)];
    assert_eq!(omstr_wasm::track::closest_in_order(&controls, &samples), vec![2, 3]);
    assert_eq!(omstr_wasm::track::closest_in_order(&controls, &[]), Vec::<usize>::new());
}


fn proposal_with(session: &TrackSession, gpx: &str, offset: Option<OffsetView>) -> Vec<ProposedControlView> {
    match session.proposal(&TrackProposalRequest { course_id: COURSE.into(), run_name: RUN_NAME.into(), offset }, gpx) {
        TrackProposalAnswer::Proposed { controls, .. } => controls,
        TrackProposalAnswer::Problem { problem } => panic!("並びの案が出ない: {problem:?}"),
    }
}

fn proposal_matches(proposal: &[ProposedControlView], wanted: &[ProposedControlView]) -> bool {
    proposal.len() == wanted.len()
        && proposal.iter().zip(wanted).all(|(a, b)| {
            a.code == b.code && a.how == b.how && a.elapsed_s.zip(b.elapsed_s).is_some_and(|(a, b)| (a - b).abs() <= PASSAGE_TOLERANCE_S)
        })
}

#[test]
fn the_proposal_of_the_shifted_run_with_the_offset_dragged_back_is_the_proposal_of_the_run_it_was_shifted_from() {
    let session = session();
    let shifted = synth::synthesize(&shifted_runner(), &synth::frame()).gpx;
    let original = proposal_with(&session, &gpx(), None);
    let automatic = proposal_with(&session, &shifted, None);
    assert!(!proposal_matches(&automatic, &original), "自動のずれでは案の時刻が外れる: {automatic:?}");
    let judged = judged_answer(&session, &sequenced(&session), &gpx());
    let back = OffsetView { right_m: judged["alignment"]["rightM"].as_f64().unwrap() - SHIFT_M.0, up_m: judged["alignment"]["upM"].as_f64().unwrap() - SHIFT_M.1 };
    let corrected = proposal_with(&session, &shifted, Some(back));
    assert!(proposal_matches(&corrected, &original), "{corrected:?} と {original:?}");
    for (a, b) in corrected.iter().zip(&original) {
        assert!(distance_mm(a.at, b.at) <= 0.1, "{} の位置 {:?} と {:?}", a.code, a.at, b.at);
    }
    let request = json!({"courseId": COURSE, "runName": RUN_NAME, "offset": {"rightM": back.right_m, "upM": back.up_m}}).to_string();
    let answer: Value = serde_json::from_str(&session.propose(&request, shifted.as_bytes())).unwrap();
    let elapsed: Vec<Value> = answer["controls"].as_array().unwrap().iter().map(|control| control["elapsedS"].clone()).collect();
    assert_eq!(elapsed, corrected.iter().map(|control| json!(control.elapsed_s)).collect::<Vec<_>>());
}

#[test]
fn a_sequenced_run_without_any_timed_leg_is_still_judged_with_its_passages_and_their_windows_to_correct() {
    let session = session();
    let far = synth::synthesize(&far_runner(), &synth::frame()).gpx;
    assert_eq!(judgment_problem(&session, &far), TrackProblemKind::TooFewControls);
    let json = judged_answer(&session, &sequenced(&session), &far);
    let keys = leg_keys_of(&json);
    assert_eq!(keys.len(), kept(&session).len() - 1);
    assert!(timed_legs(&json).is_empty());
    assert!(json["totalS"].is_null());
    let passages = json["passages"].as_array().unwrap();
    assert_eq!(passages.iter().map(|p| p["code"].as_str().unwrap().to_string()).collect::<Vec<_>>(), kept(&session).iter().map(|c| c.code.clone()).collect::<Vec<_>>());
    let analysis = session.analysis(&sequenced(&session), &far, None).unwrap();
    let found = &analysis.runs[0].as_ref().unwrap().detection.passages;
    for (index, passage) in passages.iter().enumerate() {
        assert_eq!(passage["source"] == json!("missing"), found[index].is_none(), "{index} の通過");
        assert_eq!(window_leg_keys_of(&json, index), keys[omstr_wasm::track::window_legs(found, index)].to_vec(), "{index} の窓の区間");
    }
    let middle = MISSED_INDEX;
    let window = window_of(&judged_answer(&session, &with_window(sequenced(&session), middle), &far));
    assert_eq!(window.leg_keys, window_leg_keys_of(&json, middle));
    assert!(window.points.len() >= 2, "通過を直す軌跡の点がある");
    let picked = &window.points[window.points.len() / 2].time;
    let fixed = judged_answer(&session, &with_passage(sequenced(&session), middle, picked), &far);
    assert_eq!((fixed["passages"][middle]["source"].clone(), fixed["passages"][middle]["time"].clone()), (json!("manual"), json!(picked)));
}

#[test]
fn the_offset_tracks_skip_a_planned_line_whose_from_or_to_differs_from_the_leg() {
    let session = session();
    let one: Value = serde_json::from_str(&easiest_plan(&session, Some(ONE_LEG))).unwrap();
    let (_, _, matching) = offset_tracks_of(&session, &sequenced(&session), &gpx(), Some(&one.to_string()));
    assert_eq!(matching.len(), 1);
    let codes: Vec<String> = kept(&session).iter().map(|control| control.code.clone()).collect();
    let other = &codes[codes.iter().position(|code| code == ONE_LEG.1).unwrap() + 1];
    for (from, to) in [(ONE_LEG.0, other.as_str()), (other.as_str(), ONE_LEG.1)] {
        let mut plan = one.clone();
        plan["legs"][0]["from"] = json!(from);
        plan["legs"][0]["to"] = json!(to);
        let (_, _, legs) = offset_tracks_of(&session, &sequenced(&session), &gpx(), Some(&plan.to_string()));
        assert!(legs.is_empty(), "{from}→{to} の線で {:?}", legs.iter().map(|leg| &leg.leg_key).collect::<Vec<_>>());
    }
}

fn course_control_at(code: &str) -> MapPointView {
    let cli = CliPath::of(&synth::event());
    let report = analyze_on_map(&cli.course, Some(&cli.map), &[RunInput::new(RUN_NAME, gpx())], &settings()).unwrap().report();
    let control = report.course.controls.iter().find(|control| control.code == code).expect("コースのコントロール");
    MapPointView { x: control.at.map.x, y: control.at.map.y }
}

#[test]
fn the_proposal_of_the_missed_run_puts_the_missed_control_in_course_order_marked_as_missed_at_the_control() {
    let session = session();
    let missed = synth::synthesize(&missed_runner(), &synth::frame()).gpx;
    let original = proposal_with(&session, &gpx(), None);
    let proposal = proposal_with(&session, &missed, None);
    let summary = |controls: &[ProposedControlView]| controls.iter().map(|control| (control.code.clone(), control.how)).collect::<Vec<_>>();
    let wanted: Vec<_> = original.iter().map(|control| (control.code.clone(), if control.code == MISSED { ProposedHowName::Missed } else { control.how })).collect();
    assert_eq!(summary(&proposal), wanted);
    let control = proposal.iter().find(|control| control.code == MISSED).unwrap();
    assert_eq!((control.how_label.as_str(), control.maybe, control.elapsed_s, control.at), ("取れなかった", false, None, course_control_at(MISSED)));
    assert_eq!(serde_json::to_value(&control.plan_control).unwrap(), json!({"code": MISSED, "map": null, "how": null}));
    let answer: Value = serde_json::from_str(&session.propose(&json!({"courseId": COURSE, "runName": RUN_NAME}).to_string(), missed.as_bytes())).unwrap();
    let missed_json = &answer["controls"][MISSED_INDEX];
    assert_eq!((missed_json["code"].clone(), missed_json["how"].clone(), missed_json["elapsedS"].clone()), (json!(MISSED), json!("missed"), Value::Null));
}

#[test]
fn the_proposal_of_the_missed_run_kept_as_it_is_judges_the_missed_control_as_a_missing_passage() {
    let session = session();
    let missed = synth::synthesize(&missed_runner(), &synth::frame()).gpx;
    let sequence: Vec<PlanControlView> = proposal_with(&session, &missed, None).into_iter().filter(|control| control.code != REMOVED).map(|control| control.plan_control).collect();
    assert_eq!(sequence, kept(&session));
    let json = judged_answer(&session, &judge_request(Some(sequence)), &missed);
    let passage = &json["passages"][MISSED_INDEX];
    assert_eq!((passage["code"].clone(), passage["source"].clone(), passage["time"].clone()), (json!(MISSED), json!("missing"), Value::Null));
    let untimed: Vec<String> = leg_keys_of(&json).into_iter().filter(|key| !timed_legs(&json).contains(key)).collect();
    let codes: Vec<String> = kept(&session).iter().map(|control| control.code.clone()).collect();
    assert_eq!(untimed, vec![format!("{}-{MISSED}", codes[MISSED_INDEX - 1]), format!("{MISSED}-{}", codes[MISSED_INDEX + 1])]);
}

#[test]
fn a_proposal_still_needs_two_course_controls_passed_before_the_missed_ones_are_added() {
    let session = session();
    let mut one = stopping_runner();
    let start = one.moves.iter().position(|step| matches!(step, synth::Move::Punch(_))).expect("スタートで出る");
    one.moves.truncate(start + 1);
    one.moves.push(synth::Move::To(synth_xy(-3000.0, -3000.0), 3.0));
    let gpx = synth::synthesize(&one, &synth::frame()).gpx;
    assert_eq!(proposal_problem(&session, &gpx), TrackProblemKind::TooFewControls);
}

fn entries(proposed: &[Option<&str>], course: &[&str]) -> Vec<ProposalEntry> {
    with_missed_controls(proposed, &course.iter().map(|code| code.to_string()).collect::<Vec<_>>())
}

#[test]
fn the_missed_course_controls_go_in_course_order_before_the_next_control_passed_and_keep_the_other_points_where_they_were() {
    use ProposalEntry::{Missed, Proposed};
    assert_eq!(
        entries(&[Some("S"), None, Some("2"), None, Some("F")], &["S", "1", "2", "3", "F"]),
        vec![Proposed(0), Proposed(1), Missed(1), Proposed(2), Proposed(3), Missed(3), Proposed(4)]
    );
    assert_eq!(entries(&[Some("1"), Some("2")], &["S", "1", "2", "F"]), vec![Missed(0), Proposed(0), Proposed(1), Missed(3)]);
    assert_eq!(
        entries(&[Some("S"), Some("3"), Some("1"), Some("2"), Some("F")], &["S", "1", "2", "3", "F"]),
        vec![Proposed(0), Proposed(1), Proposed(2), Proposed(3), Missed(3), Proposed(4)]
    );
    assert_eq!(entries(&[Some("S"), Some("1"), Some("F")], &["S", "1", "2", "1", "F"]), vec![Proposed(0), Proposed(1), Missed(2), Missed(3), Proposed(2)]);
    assert_eq!(entries(&[Some("S"), Some("1"), Some("F")], &["S", "1", "F"]), vec![Proposed(0), Proposed(1), Proposed(2)]);
}
