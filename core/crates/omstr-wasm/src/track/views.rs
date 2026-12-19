use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MapPointJson"))]
pub struct MapPointView {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackCourseJson"))]
pub struct TrackCourseView {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackUnderlayJson"))]
#[serde(rename_all = "camelCase")]
pub struct TrackUnderlayView {
    pub id: String,
    pub file_name: String,
    pub missing_notice: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackOverviewJson"))]
#[serde(rename_all = "camelCase")]
pub struct TrackOverviewView {
    pub courses: Vec<TrackCourseView>,
    pub can_add_runs: bool,
    pub georeference_notice: Option<String>,
    pub course_notice: Option<String>,
    pub map_underlay: Option<TrackUnderlayView>,
    pub map_notice: Option<String>,
    pub contour_notice: String,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackMapStateName"))]
#[serde(rename_all = "camelCase")]
pub enum TrackMapStateName {
    Ready,
    NoOcad,
    NotLoaded,
    Missing,
    Unreadable,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackMapJson"))]
pub struct TrackMapView {
    pub state: TrackMapStateName,
    pub notice: Option<String>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackProblemKind"))]
#[serde(rename_all = "camelCase")]
pub enum TrackProblemKind {
    BadRequest,
    NoGeoreference,
    UnknownCourse,
    UnusableCourse,
    UnreadableGpx,
    TooFewControls,
    BadSequence,
    UnreadablePlan,
    UnknownCandidate,
    BadShape,
    NoSuchBend,
    NoPlanLeg,
    Failed,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackProblemJson"))]
pub struct TrackProblemView {
    pub kind: TrackProblemKind,
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlacedHowName"))]
#[serde(rename_all = "camelCase")]
pub enum PlacedHowName {
    Stop,
    Placed,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanControlJson"))]
pub struct PlanControlView {
    pub code: String,
    pub map: Option<MapPointView>,
    pub how: Option<PlacedHowName>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ProposedHowName"))]
#[serde(rename_all = "camelCase")]
pub enum ProposedHowName {
    Course,
    MapSymbol,
    OtherCourse,
    Stop,
    Turn,
    Missed,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ProposedControlJson"))]
#[serde(rename_all = "camelCase")]
pub struct ProposedControlView {
    pub code: String,
    pub how: ProposedHowName,
    pub how_label: String,
    pub maybe: bool,
    pub at: MapPointView,
    pub elapsed_s: Option<f64>,
    pub plan_control: PlanControlView,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackProposalAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrackProposalAnswer {
    Proposed { map: TrackMapView, controls: Vec<ProposedControlView> },
    Problem { problem: TrackProblemView },
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CandidateKindName"))]
#[serde(rename_all = "camelCase")]
pub enum CandidateKindName {
    Easiest,
    Paths,
    LowClimb,
    Straight,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CandidateJson"))]
#[serde(rename_all = "camelCase")]
pub struct CandidateView {
    pub kind: CandidateKindName,
    pub label: String,
    pub same_as: Vec<CandidateKindName>,
    pub same_as_labels: Vec<String>,
    pub distance_m: f64,
    pub equivalent_m: f64,
    pub points: Vec<MapPointView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CandidateLegJson"))]
#[serde(rename_all = "camelCase")]
pub struct CandidateLegView {
    pub leg_key: String,
    pub from: String,
    pub to: String,
    pub from_at: MapPointView,
    pub to_at: MapPointView,
    pub candidates: Vec<CandidateView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackCandidatesAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrackCandidatesAnswer {
    Candidates { map: TrackMapView, legs: Vec<CandidateLegView> },
    Problem { problem: TrackProblemView },
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MistakeKindName"))]
#[serde(rename_all = "snake_case")]
pub enum MistakeKindName {
    Exit,
    EnRoute,
    Attack,
    AtControl,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MistakeDetailName"))]
#[serde(rename_all = "snake_case")]
pub enum MistakeDetailName {
    WrongDirection,
    HesitantStart,
    Drift,
    Meander,
    Lost,
    Overshoot,
    Veered,
    Searching,
    Overcautious,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PendingReasonName"))]
#[serde(rename_all = "camelCase")]
pub enum PendingReasonName {
    NoPlan,
    SequenceUnconfirmed,
    PlanRejected,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "JudgedLegJson"))]
#[serde(rename_all = "camelCase")]
pub struct JudgedLegView {
    pub leg_key: String,
    pub from: String,
    pub to: String,
    pub from_at: MapPointView,
    pub to_at: MapPointView,
    pub time_s: Option<f64>,
    pub planned: bool,
    pub candidate: Option<CandidateKindName>,
    pub candidate_label: Option<String>,
    pub track_hidden: Option<bool>,
    pub how: Option<PlanHowName>,
    pub how_label: Option<String>,
    pub when: Option<PlanWhenName>,
    pub when_label: Option<String>,
    pub line_label: Option<String>,
    pub expected_s: Option<f64>,
    pub delay_s: Option<f64>,
    pub plan_line: Vec<MapPointView>,
    pub track: Vec<MapPointView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "MistakeJson"))]
#[serde(rename_all = "camelCase")]
pub struct MistakeView {
    pub leg_key: String,
    pub kind: MistakeKindName,
    pub kind_label: String,
    pub detail: Option<MistakeDetailName>,
    pub detail_label: Option<String>,
    pub from_s: f64,
    pub to_s: f64,
    pub estimated_loss_s: f64,
    pub at: MapPointView,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PendingLegJson"))]
#[serde(rename_all = "camelCase")]
pub struct PendingLegView {
    pub leg_key: String,
    pub from: String,
    pub to: String,
    pub reason: PendingReasonName,
    pub reason_label: String,
    pub time_s: f64,
    pub expected_s: Option<f64>,
    pub delay_s: Option<f64>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AlignmentSourceName"))]
#[serde(rename_all = "camelCase")]
pub enum AlignmentSourceName {
    Estimated,
    Manual,
    None,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AlignmentJson"))]
#[serde(rename_all = "camelCase")]
pub struct AlignmentView {
    pub source: AlignmentSourceName,
    pub right_m: f64,
    pub up_m: f64,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PassageSourceName"))]
#[serde(rename_all = "camelCase")]
pub enum PassageSourceName {
    Detected,
    Manual,
    Missing,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PassageJson"))]
#[serde(rename_all = "camelCase")]
pub struct PassageView {
    pub index: usize,
    pub code: String,
    pub at: MapPointView,
    pub time: Option<String>,
    pub source: PassageSourceName,
    pub suspect: bool,
    pub window_leg_keys: Vec<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TimedPointJson"))]
pub struct TimedPointView {
    pub at: MapPointView,
    pub time: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PassageWindowJson"))]
#[serde(rename_all = "camelCase")]
pub struct PassageWindowView {
    pub index: usize,
    pub leg_keys: Vec<String>,
    pub points: Vec<TimedPointView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OffsetTrackJson"))]
#[serde(rename_all = "camelCase")]
pub struct OffsetTrackView {
    pub leg_key: String,
    pub from: String,
    pub to: String,
    pub track: Vec<MapPointView>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackOffsetAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrackOffsetAnswer {
    #[serde(rename_all = "camelCase")]
    Tracks {
        alignment: AlignmentView,
        metres_per_mm: f64,
        legs: Vec<OffsetTrackView>,
    },
    Problem {
        problem: TrackProblemView,
    },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackJudgmentAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrackJudgmentAnswer {
    #[serde(rename_all = "camelCase")]
    Judged {
        map: TrackMapView,
        total_s: Option<f64>,
        legs: Vec<JudgedLegView>,
        mistakes: Vec<MistakeView>,
        pending: Vec<PendingLegView>,
        warnings: Vec<String>,
        alignment: AlignmentView,
        metres_per_mm: f64,
        passages: Vec<PassageView>,
        passage_window: Option<Box<PassageWindowView>>,
    },
    Problem {
        problem: TrackProblemView,
    },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackPlanAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrackPlanAnswer {
    #[serde(rename_all = "camelCase")]
    Chosen { plan_json: String },
    Problem { problem: TrackProblemView },
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackProposalRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct TrackProposalRequest {
    pub course_id: String,
    pub run_name: String,
    #[serde(default)]
    pub offset: Option<OffsetView>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackCandidatesRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct TrackCandidatesRequest {
    pub course_id: String,
    pub sequence: Option<Vec<PlanControlView>>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackJudgeRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct TrackJudgeRequest {
    pub course_id: String,
    pub run_name: String,
    pub sequence: Option<Vec<PlanControlView>>,
    #[serde(default)]
    pub offset: Option<OffsetView>,
    #[serde(default)]
    pub passages: Vec<PassageFixView>,
    #[serde(default)]
    pub passage_window: Option<usize>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OffsetJson"))]
#[serde(rename_all = "camelCase")]
pub struct OffsetView {
    pub right_m: f64,
    pub up_m: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PassageFixJson"))]
pub struct PassageFixView {
    pub index: usize,
    pub time: String,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackChoiceRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct TrackChoiceRequest {
    pub from: String,
    pub to: String,
    pub candidate: CandidateKindName,
    pub points: Vec<MapPointView>,
    pub track_seen: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanHowName"))]
#[serde(rename_all = "camelCase")]
pub enum PlanHowName {
    Chosen,
    Edited,
    Drawn,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanWhenName"))]
#[serde(rename_all = "camelCase")]
pub enum PlanWhenName {
    Before,
    After,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanSegmentJson"))]
pub struct PlanSegmentView {
    pub control1: Option<MapPointView>,
    pub control2: Option<MapPointView>,
    pub end: MapPointView,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeJson"))]
pub struct PlanShapeView {
    pub start: MapPointView,
    pub segments: Vec<PlanSegmentView>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanHandleEndName"))]
#[serde(rename_all = "camelCase")]
pub enum PlanHandleEndName {
    Start,
    End,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanHandleJson"))]
pub struct PlanHandleView {
    pub segment: usize,
    pub end: PlanHandleEndName,
    pub position: MapPointView,
    pub anchor: MapPointView,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanBendJson"))]
pub struct PlanBendView {
    pub index: usize,
    pub at: MapPointView,
    pub smooth: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlanShapeAnswer {
    Shaped { shape: PlanShapeView, points: Vec<MapPointView>, bends: Vec<PlanBendView>, handles: Vec<PlanHandleView> },
    Problem { problem: TrackProblemView },
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeFitRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct PlanShapeFitRequest {
    pub from_at: MapPointView,
    pub to_at: MapPointView,
    pub points: Vec<MapPointView>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeDrawRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct PlanShapeDrawRequest {
    pub from_at: MapPointView,
    pub to_at: MapPointView,
    pub placed: Vec<MapPointView>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanLegShapeRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct PlanLegShapeRequest {
    pub from: String,
    pub to: String,
    pub from_at: MapPointView,
    pub to_at: MapPointView,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeEditJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlanShapeEdit {
    BendLine { grabbed: MapPointView, current: MapPointView },
    AddBend { near: MapPointView },
    MoveBend { index: usize, to: MapPointView },
    RemoveBend { index: usize },
    ToggleSmooth { index: usize },
    #[serde(rename_all = "camelCase")]
    MoveHandle { segment: usize, end: PlanHandleEndName, to: MapPointView, keeping_smooth: bool },
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeEditRequestJson"))]
pub struct PlanShapeEditRequest {
    pub shape: PlanShapeView,
    pub edit: PlanShapeEdit,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeHitRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct PlanShapeHitRequest {
    pub shape: PlanShapeView,
    pub at: MapPointView,
    pub tolerance_mm: f64,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanShapeHitJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlanShapeHit {
    Handle { segment: usize, end: PlanHandleEndName },
    Bend { index: usize },
    End,
    Line,
    Nothing,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanStartJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlanStartView {
    Candidate { candidate: CandidateKindName, points: Vec<MapPointView> },
    Drawn,
    Plan,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackDecideRequestJson"))]
#[serde(rename_all = "camelCase")]
pub struct TrackDecideRequest {
    pub from: String,
    pub to: String,
    pub start: PlanStartView,
    pub changed: bool,
    pub shape: Option<PlanShapeView>,
    pub track_seen: bool,
    pub before_run: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackPlanImportAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrackPlanImportAnswer {
    #[serde(rename_all = "camelCase")]
    Imported { plan_json: String, replaced: usize, added: usize },
    Problem { problem: TrackProblemView },
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlanLegJson"))]
#[serde(rename_all = "camelCase")]
pub struct PlanLegView {
    pub from: String,
    pub to: String,
    pub how: PlanHowName,
    pub how_label: String,
    pub candidate: Option<CandidateKindName>,
    pub candidate_label: Option<String>,
    pub when: PlanWhenName,
    pub when_label: String,
    pub track_hidden: Option<bool>,
    pub line_label: String,
    pub points: Vec<MapPointView>,
    pub shaped: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackPlanLegsAnswerJson"))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrackPlanLegsAnswer {
    Legs { legs: Vec<PlanLegView> },
    Problem { problem: TrackProblemView },
}

#[cfg(test)]
mod generated_typescript {
    use super::*;
    use ts_rs::{Config, TS};

    const TYPESCRIPT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../web/src/analysis/trackTypes.ts");

    fn declarations() -> String {
        let config = Config::default();
        [
            MapPointView::decl(&config),
            TrackCourseView::decl(&config),
            TrackUnderlayView::decl(&config),
            TrackOverviewView::decl(&config),
            TrackMapStateName::decl(&config),
            TrackMapView::decl(&config),
            TrackProblemKind::decl(&config),
            TrackProblemView::decl(&config),
            PlacedHowName::decl(&config),
            PlanControlView::decl(&config),
            ProposedHowName::decl(&config),
            ProposedControlView::decl(&config),
            TrackProposalAnswer::decl(&config),
            CandidateKindName::decl(&config),
            CandidateView::decl(&config),
            CandidateLegView::decl(&config),
            TrackCandidatesAnswer::decl(&config),
            MistakeKindName::decl(&config),
            MistakeDetailName::decl(&config),
            PendingReasonName::decl(&config),
            JudgedLegView::decl(&config),
            MistakeView::decl(&config),
            PendingLegView::decl(&config),
            AlignmentSourceName::decl(&config),
            AlignmentView::decl(&config),
            PassageSourceName::decl(&config),
            PassageView::decl(&config),
            TimedPointView::decl(&config),
            PassageWindowView::decl(&config),
            OffsetTrackView::decl(&config),
            TrackOffsetAnswer::decl(&config),
            TrackJudgmentAnswer::decl(&config),
            TrackPlanAnswer::decl(&config),
            TrackProposalRequest::decl(&config),
            TrackCandidatesRequest::decl(&config),
            TrackJudgeRequest::decl(&config),
            OffsetView::decl(&config),
            PassageFixView::decl(&config),
            TrackChoiceRequest::decl(&config),
            PlanHowName::decl(&config),
            PlanWhenName::decl(&config),
            PlanSegmentView::decl(&config),
            PlanShapeView::decl(&config),
            PlanHandleEndName::decl(&config),
            PlanHandleView::decl(&config),
            PlanBendView::decl(&config),
            PlanShapeAnswer::decl(&config),
            PlanShapeFitRequest::decl(&config),
            PlanShapeDrawRequest::decl(&config),
            PlanLegShapeRequest::decl(&config),
            PlanShapeEdit::decl(&config),
            PlanShapeEditRequest::decl(&config),
            PlanShapeHitRequest::decl(&config),
            PlanShapeHit::decl(&config),
            PlanStartView::decl(&config),
            TrackDecideRequest::decl(&config),
            TrackPlanImportAnswer::decl(&config),
            PlanLegView::decl(&config),
            TrackPlanLegsAnswer::decl(&config),
        ]
        .iter()
        .map(|declaration| format!("export {declaration}\n"))
        .collect::<Vec<_>>()
        .join("\n")
    }

    #[test]
    fn the_analysis_page_sees_the_same_types_as_rust_writes() {
        let expected = declarations();
        if std::env::var_os("OMSTR_WRITE_WASM_TYPES").is_some() {
            std::fs::write(TYPESCRIPT_PATH, &expected).expect("trackTypes.ts を書く");
        }
        let actual = std::fs::read_to_string(TYPESCRIPT_PATH).expect("trackTypes.ts を読む");
        assert!(actual == expected, "web/src/analysis/trackTypes.ts が Rust の型と違う。OMSTR_WRITE_WASM_TYPES=1 cargo test -p omstr-wasm --lib で作り直す");
    }
}
