mod views;

pub use views::*;

use omstr_model::event::{CourseID, Event, UnderlayKind};
use omstr_model::project_format::ProjectFormat;
use omstr_track::candidates::CandidateKind;
use omstr_track::judge::{MistakeDetail, MistakeKind};
use omstr_track::plan::{with_sequence, PlacedHow, Plan, PlanControl, PlanHow, PlanLeg, PlanWhen, PLAN_SCHEMA};
use omstr_track::report::{MapMillimetres, PendingReasonReport, ProposedHowReport, Report};
use omstr_track::{analyze_on_map, analyze_sequence, Analysis, AnalysisSettings, MapFeatures, PublishedCourse, RunInput};
use wasm_bindgen::prelude::*;

use crate::canvas::editor::to_json;

pub const CONTOUR_INTERVAL_M: f64 = 5.0;

enum TrackMap {
    NoOcad,
    NotLoaded,
    Missing { file_name: String },
    Unreadable { reason: String },
    Ready(Box<MapFeatures>),
}

#[wasm_bindgen]
pub struct TrackSession {
    event: Event,
    map: TrackMap,
}

struct Problem(TrackProblemKind, String);

impl Problem {
    fn view(self) -> TrackProblemView {
        TrackProblemView { kind: self.0, text: self.1 }
    }
}

fn file_name_of(relative_path: &str) -> String {
    relative_path.rsplit(['/', '\\']).next().unwrap_or(relative_path).to_string()
}

fn sentence(text: &str) -> String {
    if text.ends_with('。') {
        text.to_string()
    } else {
        format!("{text}。")
    }
}

fn point(map: MapMillimetres) -> MapPointView {
    MapPointView { x: map.x, y: map.y }
}

fn round_tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn candidate_name(kind: CandidateKind) -> CandidateKindName {
    match kind {
        CandidateKind::Easiest => CandidateKindName::Easiest,
        CandidateKind::Paths => CandidateKindName::Paths,
        CandidateKind::LowClimb => CandidateKindName::LowClimb,
        CandidateKind::Straight => CandidateKindName::Straight,
    }
}

fn candidate_kind(name: CandidateKindName) -> CandidateKind {
    match name {
        CandidateKindName::Easiest => CandidateKind::Easiest,
        CandidateKindName::Paths => CandidateKind::Paths,
        CandidateKindName::LowClimb => CandidateKind::LowClimb,
        CandidateKindName::Straight => CandidateKind::Straight,
    }
}

pub fn candidate_label(kind: CandidateKindName) -> &'static str {
    match kind {
        CandidateKindName::Easiest => "最も走りやすい",
        CandidateKindName::Paths => "道を優先",
        CandidateKindName::LowClimb => "登りを避ける",
        CandidateKindName::Straight => "まっすぐ寄り",
    }
}

fn mistake_kind(kind: MistakeKind) -> (MistakeKindName, &'static str) {
    match kind {
        MistakeKind::Exit => (MistakeKindName::Exit, "脱出"),
        MistakeKind::EnRoute => (MistakeKindName::EnRoute, "途中"),
        MistakeKind::Attack => (MistakeKindName::Attack, "アタック"),
        MistakeKind::AtControl => (MistakeKindName::AtControl, "コントロールでの時間"),
    }
}

fn mistake_detail(detail: MistakeDetail) -> (MistakeDetailName, &'static str) {
    match detail {
        MistakeDetail::WrongDirection => (MistakeDetailName::WrongDirection, "向きの誤り"),
        MistakeDetail::HesitantStart => (MistakeDetailName::HesitantStart, "出だしの迷い"),
        MistakeDetail::Drift => (MistakeDetailName::Drift, "ずれ"),
        MistakeDetail::Meander => (MistakeDetailName::Meander, "蛇行"),
        MistakeDetail::Lost => (MistakeDetailName::Lost, "現在地を失った"),
        MistakeDetail::Overshoot => (MistakeDetailName::Overshoot, "通り過ぎ"),
        MistakeDetail::Veered => (MistakeDetailName::Veered, "向きが外れた"),
        MistakeDetail::Searching => (MistakeDetailName::Searching, "探し回り"),
        MistakeDetail::Overcautious => (MistakeDetailName::Overcautious, "慎重すぎ"),
    }
}

fn pending_reason(reason: PendingReasonReport) -> (PendingReasonName, &'static str) {
    match reason {
        PendingReasonReport::NoPlan => (PendingReasonName::NoPlan, "プランがありません"),
        PendingReasonReport::SequenceUnconfirmed => (PendingReasonName::SequenceUnconfirmed, "並びが決まっていません"),
        PendingReasonReport::PlanRejected => (PendingReasonName::PlanRejected, "プランの線の端がコントロールから外れています"),
    }
}

fn proposed_how(how: ProposedHowReport) -> (ProposedHowName, &'static str, Option<PlacedHowName>) {
    match how {
        ProposedHowReport::Known => (ProposedHowName::Course, "企画のコントロール", None),
        ProposedHowReport::MapSymbol => (ProposedHowName::MapSymbol, "地図の円", Some(PlacedHowName::Placed)),
        ProposedHowReport::OtherCourse => (ProposedHowName::OtherCourse, "ほかのコースのコントロール", Some(PlacedHowName::Placed)),
        ProposedHowReport::Stop => (ProposedHowName::Stop, "止まった所", Some(PlacedHowName::Stop)),
        ProposedHowReport::Turn => (ProposedHowName::Turn, "向きを変えた所", Some(PlacedHowName::Placed)),
    }
}

pub fn plan_control(view: &PlanControlView) -> PlanControl {
    PlanControl {
        code: view.code.clone(),
        map: view.map.map(|at| MapMillimetres { x: at.x, y: at.y }),
        how: view.how.map(|how| match how {
            PlacedHowName::Stop => PlacedHow::Stop,
            PlacedHowName::Placed => PlacedHow::Placed,
        }),
    }
}

pub fn gpx_problem(reason: &str) -> TrackProblemView {
    TrackProblemView { kind: TrackProblemKind::UnreadableGpx, text: format!("この GPX を読めませんでした（{reason}）。") }
}

pub fn too_few_controls() -> TrackProblemView {
    TrackProblemView {
        kind: TrackProblemKind::TooFewControls,
        text: "この GPX は、選んだコースのコントロールの近くを 2 つ以上通っていません。別のコースか別の大会の走りかもしれません。".to_string(),
    }
}

fn parse_request<T: serde::de::DeserializeOwned>(request: &str) -> Result<T, Problem> {
    serde_json::from_str(request).map_err(|error| Problem(TrackProblemKind::BadRequest, format!("頼みの形が違います（{error}）")))
}

pub fn read_plan(plan_json: &str) -> Result<Plan, TrackProblemView> {
    let unreadable = |reason: String| TrackProblemView { kind: TrackProblemKind::UnreadablePlan, text: format!("プラン（plan.json）を読めませんでした（{reason}）。") };
    let plan: Plan = serde_json::from_str(plan_json).map_err(|error| unreadable(error.to_string()))?;
    plan.check_schema().map_err(unreadable)?;
    Ok(plan)
}

fn plan_text(plan: &Plan) -> String {
    let mut text = serde_json::to_string_pretty(plan).expect("プランは JSON に書ける");
    text.push('\n');
    text
}

pub fn choose_candidate(plan_json: Option<&str>, request: &TrackChoiceRequest) -> Result<String, TrackProblemView> {
    let mut plan = match plan_json {
        Some(text) => read_plan(text)?,
        None => Plan { schema: PLAN_SCHEMA.to_string(), sequence: Vec::new(), legs: Vec::new() },
    };
    if request.points.len() < 2 {
        return Err(TrackProblemView { kind: TrackProblemKind::UnknownCandidate, text: "候補の線に点が 2 つ以上ありません。".to_string() });
    }
    let earlier = plan.legs.iter().position(|leg| leg.from == request.from && leg.to == request.to);
    let seen_before = earlier.is_some_and(|index| plan.legs[index].track_hidden == Some(false));
    let leg = PlanLeg {
        from: request.from.clone(),
        to: request.to.clone(),
        how: PlanHow::Chosen,
        candidate: Some(candidate_kind(request.candidate)),
        when: PlanWhen::After,
        track_hidden: Some(!(request.track_seen || seen_before)),
        points: request.points.iter().map(|at| MapMillimetres { x: at.x, y: at.y }).collect(),
    };
    match earlier {
        Some(index) => plan.legs[index] = leg,
        None => plan.legs.push(leg),
    }
    Ok(plan_text(&plan))
}

impl TrackSession {
    pub fn open(project_json: &[u8]) -> Result<TrackSession, String> {
        let event = ProjectFormat::decode(project_json).map_err(|error| format!("文書を読めない: {error:?}"))?;
        let map = if TrackSession::ocad_underlay_of(&event).is_some() { TrackMap::NotLoaded } else { TrackMap::NoOcad };
        Ok(TrackSession { event, map })
    }

    fn ocad_underlay_of(event: &Event) -> Option<&omstr_model::event::Underlay> {
        let is_ocad = |underlay: &&omstr_model::event::Underlay| underlay.kind == UnderlayKind::Ocad;
        event.reference_underlay().filter(is_ocad).or_else(|| event.underlays.iter().find(is_ocad))
    }

    pub fn event(&self) -> &Event {
        &self.event
    }

    pub fn map_features(&self) -> Option<&MapFeatures> {
        match &self.map {
            TrackMap::Ready(features) => Some(features),
            _ => None,
        }
    }

    pub fn use_map_bytes(&mut self, bytes: &[u8]) {
        let Some(underlay) = TrackSession::ocad_underlay_of(&self.event) else { return };
        self.map = match MapFeatures::from_ocad(bytes, &underlay.to_reference, CONTOUR_INTERVAL_M) {
            Ok(features) => TrackMap::Ready(Box::new(features)),
            Err(reason) => TrackMap::Unreadable { reason },
        };
    }

    pub fn mark_map_missing(&mut self) {
        let Some(underlay) = TrackSession::ocad_underlay_of(&self.event) else { return };
        self.map = TrackMap::Missing { file_name: file_name_of(&underlay.relative_path) };
    }

    fn missing_notice(file_name: &str) -> String {
        format!("下絵の地図ファイル（{file_name}）がこの端末に無いので、候補のルートを出せません。編集のページで地図のファイルを付け直すと出せます。")
    }

    fn no_ocad_notice() -> String {
        "候補のルートは下絵の OCAD の地図（.ocd）から作ります。この企画の下絵には .ocd が無いので、並びの確認と区間のタイム、プラン待ちの並びだけを出します。".to_string()
    }

    pub fn map_view(&self) -> TrackMapView {
        match &self.map {
            TrackMap::Ready(_) => TrackMapView { state: TrackMapStateName::Ready, notice: None },
            TrackMap::NotLoaded => TrackMapView { state: TrackMapStateName::NotLoaded, notice: None },
            TrackMap::NoOcad => TrackMapView { state: TrackMapStateName::NoOcad, notice: Some(TrackSession::no_ocad_notice()) },
            TrackMap::Missing { file_name } => TrackMapView { state: TrackMapStateName::Missing, notice: Some(TrackSession::missing_notice(file_name)) },
            TrackMap::Unreadable { reason } => TrackMapView {
                state: TrackMapStateName::Unreadable,
                notice: Some(format!("下絵の .ocd から地図の地物を作れませんでした（{reason}）。")),
            },
        }
    }

    pub fn overview_view(&self) -> TrackOverviewView {
        let georeference_notice = self.event.georeferencer().err().map(|problem| {
            format!("この企画には地図の緯度経度が無いので、GPX を地図に重ねられません。{}", sentence(&problem.explanation()))
        });
        let courses: Vec<TrackCourseView> =
            self.event.courses.iter().map(|course| TrackCourseView { id: course.id.raw_value().to_string(), name: course.name.clone() }).collect();
        let course_notice = courses.is_empty().then(|| "この企画にはコースが無いので、走りを足せません。編集のページでコースを作ると足せます。".to_string());
        let map_underlay = TrackSession::ocad_underlay_of(&self.event).map(|underlay| {
            let file_name = file_name_of(&underlay.relative_path);
            TrackUnderlayView { id: underlay.id.raw_value().to_string(), missing_notice: TrackSession::missing_notice(&file_name), file_name }
        });
        TrackOverviewView {
            can_add_runs: georeference_notice.is_none() && course_notice.is_none(),
            map_notice: map_underlay.is_none().then(TrackSession::no_ocad_notice),
            courses,
            georeference_notice,
            course_notice,
            map_underlay,
            contour_notice: format!("等高線の間隔 {CONTOUR_INTERVAL_M} m で計算しています"),
        }
    }

    fn course(&self, course_id: &str) -> Result<PublishedCourse, Problem> {
        if let Err(problem) = self.event.georeferencer() {
            return Err(Problem(
                TrackProblemKind::NoGeoreference,
                format!("この企画には地図の緯度経度が無いので、GPX を地図に重ねられません。{}", sentence(&problem.explanation())),
            ));
        }
        let id = CourseID::new(course_id);
        if self.event.course(&id).is_none() {
            return Err(Problem(TrackProblemKind::UnknownCourse, "選んだコースがこの企画にありません。".to_string()));
        }
        PublishedCourse::from_event(&self.event, &id).map_err(|error| Problem(TrackProblemKind::UnusableCourse, sentence(&error.to_string())))
    }

    pub fn proposal_report(&self, request: &TrackProposalRequest, gpx: &str) -> Result<Report, TrackProblemView> {
        let course = self.course(&request.course_id).map_err(Problem::view)?;
        let run = RunInput::new(request.run_name.clone(), gpx);
        let analysis = analyze_sequence(&course, self.map_features(), &[run], &AnalysisSettings::default())
            .map_err(|error| Problem(TrackProblemKind::Failed, sentence(&error.to_string())).view())?;
        let report = analysis.report();
        if let Some(problem) = report.problems.first() {
            return Err(gpx_problem(&problem.message));
        }
        Ok(report)
    }

    pub fn proposal(&self, request: &TrackProposalRequest, gpx: &str) -> TrackProposalAnswer {
        let report = match self.proposal_report(request, gpx) {
            Ok(report) => report,
            Err(problem) => return TrackProposalAnswer::Problem { problem },
        };
        let proposal = &report.runs[0].sequence_proposal;
        if proposal.iter().filter(|control| control.how == ProposedHowReport::Known).count() < 2 {
            return TrackProposalAnswer::Problem { problem: too_few_controls() };
        }
        let controls = proposal
            .iter()
            .map(|control| {
                let (how, label, placed) = proposed_how(control.how);
                let at = point(control.at.map);
                ProposedControlView {
                    code: control.code.clone(),
                    how,
                    how_label: label.to_string(),
                    maybe: matches!(how, ProposedHowName::Stop | ProposedHowName::Turn),
                    at,
                    elapsed_s: control.elapsed_s,
                    plan_control: PlanControlView { code: control.code.clone(), map: placed.map(|_| at), how: placed },
                }
            })
            .collect();
        TrackProposalAnswer::Proposed { map: self.map_view(), controls }
    }

    fn sequenced_course(&self, course_id: &str, sequence: &[PlanControlView]) -> Result<(PublishedCourse, usize, Vec<PlanControl>), Problem> {
        let course = self.course(course_id)?;
        let sequence: Vec<PlanControl> = sequence.iter().map(plan_control).collect();
        let (course, variation) = with_sequence(&course, &sequence).map_err(|problem| Problem(TrackProblemKind::BadSequence, sentence(&problem)))?;
        Ok((course, variation, sequence))
    }

    pub fn candidates(&self, request: &TrackCandidatesRequest) -> TrackCandidatesAnswer {
        match self.candidate_legs(request) {
            Ok(legs) => TrackCandidatesAnswer::Candidates { map: self.map_view(), legs },
            Err(problem) => TrackCandidatesAnswer::Problem { problem: problem.view() },
        }
    }

    fn candidate_legs(&self, request: &TrackCandidatesRequest) -> Result<Vec<CandidateLegView>, Problem> {
        let (course, variation, _) = self.sequenced_course(&request.course_id, &request.sequence)?;
        let Some(features) = self.map_features() else { return Ok(Vec::new()) };
        let analysis = analyze_on_map(&course, Some(features), &[], &AnalysisSettings::default())
            .map_err(|error| Problem(TrackProblemKind::Failed, sentence(&error.to_string())))?;
        let report = analysis.report();
        let map = report.map.as_ref().expect("地図を渡した分析は地図の区間を持つ");
        let at = |index: usize| {
            let paper = course.controls[index].map;
            MapPointView { x: paper.x, y: paper.y }
        };
        let legs = course.variations[variation]
            .sequence
            .windows(2)
            .map(|pair| {
                let key = course.leg_key(pair[0], pair[1]);
                let leg = map.legs.iter().find(|leg| leg.leg_key == key);
                CandidateLegView {
                    leg_key: key,
                    from: course.controls[pair[0]].code.clone(),
                    to: course.controls[pair[1]].code.clone(),
                    from_at: at(pair[0]),
                    to_at: at(pair[1]),
                    candidates: leg
                        .map(|leg| {
                            leg.candidates
                                .iter()
                                .map(|candidate| {
                                    let kind = candidate_name(candidate.kind);
                                    let same_as: Vec<CandidateKindName> = candidate.same_as.iter().copied().map(candidate_name).collect();
                                    CandidateView {
                                        kind,
                                        label: candidate_label(kind).to_string(),
                                        same_as_labels: same_as.iter().map(|k| candidate_label(*k).to_string()).collect(),
                                        same_as,
                                        distance_m: candidate.distance_m,
                                        equivalent_m: candidate.equivalent_m,
                                        points: candidate.route.iter().map(|location| point(location.map)).collect(),
                                    }
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                }
            })
            .collect();
        Ok(legs)
    }

    pub fn analysis(&self, request: &TrackJudgeRequest, gpx: &str, plan_json: Option<&str>) -> Result<Analysis, TrackProblemView> {
        let course = self.course(&request.course_id).map_err(Problem::view)?;
        let mut run = RunInput::new(request.run_name.clone(), gpx);
        if let Some(sequence) = &request.sequence {
            let (_, _, sequence) = self.sequenced_course(&request.course_id, sequence).map_err(Problem::view)?;
            let legs = match plan_json {
                Some(text) => read_plan(text)?.legs,
                None => Vec::new(),
            };
            run.plan = Some(Plan { schema: PLAN_SCHEMA.to_string(), sequence, legs });
        }
        let analysis = analyze_on_map(&course, self.map_features(), &[run], &AnalysisSettings::default())
            .map_err(|error| Problem(TrackProblemKind::Failed, sentence(&error.to_string())).view())?;
        if let Some(Err((_, problem))) = analysis.runs.first() {
            return Err(gpx_problem(&problem.to_string()));
        }
        Ok(analysis)
    }

    pub fn report(&self, request: &TrackJudgeRequest, gpx: &str, plan_json: Option<&str>) -> Result<Report, TrackProblemView> {
        self.analysis(request, gpx, plan_json).map(|analysis| analysis.report())
    }

    pub fn judgment(&self, request: &TrackJudgeRequest, gpx: &str, plan_json: Option<&str>) -> TrackJudgmentAnswer {
        match self.analysis(request, gpx, plan_json) {
            Ok(analysis) => self.judged(&analysis),
            Err(problem) => TrackJudgmentAnswer::Problem { problem },
        }
    }

    fn judged(&self, analysis: &Analysis) -> TrackJudgmentAnswer {
        let report = analysis.report();
        let Some(Ok(run)) = analysis.runs.first() else {
            return TrackJudgmentAnswer::Problem { problem: Problem(TrackProblemKind::Failed, "走りを分析できませんでした。".to_string()).view() };
        };
        let run_report = &report.runs[0];
        if run_report.legs.iter().all(|leg| leg.summary.is_none()) {
            return TrackJudgmentAnswer::Problem { problem: too_few_controls() };
        }
        let series = analysis.series(run);
        let plan_legs: &[PlanLeg] = run.plan.as_ref().map(|state| state.plan.legs.as_slice()).unwrap_or_default();
        let sequence = &analysis.course.variations[run.variation].sequence;
        let at = |position: usize| {
            let paper = analysis.course.controls[sequence[position]].map;
            MapPointView { x: paper.x, y: paper.y }
        };
        let legs: Vec<JudgedLegView> = run_report
            .legs
            .iter()
            .enumerate()
            .map(|(index, leg)| {
                let status = leg.phases.as_ref().map(|phases| &phases.plan);
                let planned = status.is_some_and(|status| status.planned);
                let time_s = leg.summary.as_ref().map(|summary| summary.time_s);
                let expected_s = leg.phases.as_ref().and_then(|phases| phases.reference_s);
                let candidate = status.and_then(|status| status.candidate).map(candidate_name);
                JudgedLegView {
                    leg_key: leg.leg_key.clone(),
                    from: leg.from.clone(),
                    to: leg.to.clone(),
                    from_at: at(index),
                    to_at: at(index + 1),
                    time_s,
                    planned,
                    candidate,
                    candidate_label: candidate.map(|kind| candidate_label(kind).to_string()),
                    track_hidden: status.and_then(|status| status.track_hidden),
                    expected_s,
                    delay_s: time_s.zip(expected_s).map(|(time, expected)| round_tenth(time - expected)),
                    plan_line: if planned {
                        plan_legs
                            .iter()
                            .find(|plan| plan.from == leg.from && plan.to == leg.to)
                            .map(|plan| plan.points.iter().map(|p| point(*p)).collect())
                            .unwrap_or_default()
                    } else {
                        Vec::new()
                    },
                    track: if planned { series.iter().filter(|row| row.leg == Some(index)).map(|row| point(row.at.map)).collect() } else { Vec::new() },
                }
            })
            .collect();
        let mistakes = report
            .mistakes
            .iter()
            .map(|row| {
                let (kind, kind_label) = mistake_kind(row.kind);
                let detail = row.detail.map(mistake_detail);
                MistakeView {
                    leg_key: row.leg_key.clone(),
                    kind,
                    kind_label: kind_label.to_string(),
                    detail: detail.map(|(name, _)| name),
                    detail_label: detail.map(|(_, label)| label.to_string()),
                    from_s: row.from_s,
                    to_s: row.to_s,
                    estimated_loss_s: row.estimated_loss_s,
                    at: point(row.at.map),
                }
            })
            .collect();
        let pending = report
            .pending
            .iter()
            .map(|row| {
                let (reason, reason_label) = pending_reason(row.reason);
                let leg = legs.iter().find(|leg| leg.leg_key == row.leg_key);
                PendingLegView {
                    leg_key: row.leg_key.clone(),
                    from: leg.map(|leg| leg.from.clone()).unwrap_or_default(),
                    to: leg.map(|leg| leg.to.clone()).unwrap_or_default(),
                    reason,
                    reason_label: reason_label.to_string(),
                    time_s: row.time_s,
                    expected_s: row.expected_s,
                    delay_s: row.delay_s,
                }
            })
            .collect();
        TrackJudgmentAnswer::Judged {
            map: self.map_view(),
            total_s: run_report.total_s,
            legs,
            mistakes,
            pending,
            warnings: run_report.plan.as_ref().map(|plan| plan.warnings.clone()).unwrap_or_default(),
        }
    }
}

#[wasm_bindgen]
impl TrackSession {
    #[wasm_bindgen(constructor)]
    pub fn new(project_json: &[u8]) -> Result<TrackSession, JsError> {
        TrackSession::open(project_json).map_err(|message| JsError::new(&message))
    }

    pub fn overview(&self) -> String {
        to_json(&self.overview_view())
    }

    pub fn use_map(&mut self, bytes: &[u8]) {
        self.use_map_bytes(bytes);
    }

    pub fn map_missing(&mut self) {
        self.mark_map_missing();
    }

    pub fn propose(&self, request: &str, gpx: &[u8]) -> String {
        let answer = match parse_request::<TrackProposalRequest>(request) {
            Ok(request) => self.proposal(&request, &String::from_utf8_lossy(gpx)),
            Err(problem) => TrackProposalAnswer::Problem { problem: problem.view() },
        };
        to_json(&answer)
    }

    pub fn candidates_of(&self, request: &str) -> String {
        let answer = match parse_request::<TrackCandidatesRequest>(request) {
            Ok(request) => self.candidates(&request),
            Err(problem) => TrackCandidatesAnswer::Problem { problem: problem.view() },
        };
        to_json(&answer)
    }

    pub fn judge(&self, request: &str, gpx: &[u8], plan_json: Option<String>) -> String {
        let answer = match parse_request::<TrackJudgeRequest>(request) {
            Ok(request) => self.judgment(&request, &String::from_utf8_lossy(gpx), plan_json.as_deref()),
            Err(problem) => TrackJudgmentAnswer::Problem { problem: problem.view() },
        };
        to_json(&answer)
    }

    pub fn report_json(&self, request: &str, gpx: &[u8], plan_json: Option<String>) -> Result<String, JsError> {
        let request: TrackJudgeRequest = parse_request(request).map_err(|problem| JsError::new(&problem.1))?;
        let report = self.report(&request, &String::from_utf8_lossy(gpx), plan_json.as_deref()).map_err(|problem| JsError::new(&problem.text))?;
        Ok(serde_json::to_string(&report).expect("レポートは JSON に書ける"))
    }
}

#[wasm_bindgen]
pub fn choose_plan_candidate(plan_json: Option<String>, request: &str) -> String {
    let answer = match parse_request::<TrackChoiceRequest>(request) {
        Ok(request) => match choose_candidate(plan_json.as_deref(), &request) {
            Ok(plan_json) => TrackPlanAnswer::Chosen { plan_json },
            Err(problem) => TrackPlanAnswer::Problem { problem },
        },
        Err(problem) => TrackPlanAnswer::Problem { problem: problem.view() },
    };
    to_json(&answer)
}
