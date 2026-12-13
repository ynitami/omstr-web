use serde::{Deserialize, Serialize};

use crate::analysis::{Analysis, BarometricSource, LegRoute, MapAnalysis, OffsetSource, ReferenceSpeedSource, RunAnalysis};
use crate::candidates::CandidateKind;
use crate::causes::{Cause, CauseGroup, CauseThresholds, Diagnosis, Evidence, TerrainFacts, VOCABULARY};
use crate::course::ControlRole;
use crate::frame::MapFrame;
use crate::geo::Xy;
use crate::judge::{Breakdown, JudgeSettings, LegJudgment, MistakeDetail, MistakeKind, PaceSource, PendingReason, PhaseTiming, MISTAKE_VOCABULARY};
use crate::legs::{Episode, LegFacts};
use crate::map::Vegetation;
use crate::passage::PassageSource;
use crate::plan::{PlanHow, PlanWhen};
use crate::route::{CostModel, RouteProfile};
use crate::sequence::{KnownSource, ProposedHow};
use crate::time::format_iso8601;

pub const SCHEMA: &str = "omstr-track/1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub schema: String,
    pub course: CourseReport,
    pub runs: Vec<RunReport>,
    pub legs: Vec<LegReport>,
    pub map: Option<MapReport>,
    pub findings: Vec<Finding>,
    pub mistake_vocabulary: MistakeVocabulary,
    pub mistakes: Vec<MistakeRow>,
    pub pending: Vec<PendingLeg>,
    pub problems: Vec<Problem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeVocabulary {
    pub version: String,
    pub kinds: Vec<MistakeKindReport>,
    pub settings: JudgeSettings,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeKindReport {
    pub name: MistakeKind,
    pub meaning: String,
    pub details: Vec<MistakeDetailReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeDetailReport {
    pub name: MistakeDetail,
    pub meaning: String,
}

/// 貯める 1 行（causes-2）。from_s と to_s は区間の始まりからの秒。プランの決まった区間にだけ出る
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeRow {
    pub vocabulary: String,
    pub run: String,
    pub leg_key: String,
    pub kind: MistakeKind,
    pub detail: Option<MistakeDetail>,
    pub index: usize,
    pub from_s: f64,
    pub to_s: f64,
    pub at: Location,
    pub estimated_loss_s: f64,
    pub delay_s: Option<f64>,
    pub exit_off_degrees: Option<f64>,
    pub entry_off_degrees: Option<f64>,
    pub plan_how: PlanHow,
    pub plan_candidate: Option<CandidateKind>,
    pub plan_when: PlanWhen,
    pub track_hidden: Option<bool>,
    pub drift: Option<DriftReport>,
    pub meander: Option<MeanderReport>,
    pub en_route: Option<BreakdownReport>,
    pub attack: Option<AttackOffReport>,
    pub evidence: Vec<EvidenceRef>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriftReport {
    pub lateral_gain_m: f64,
    pub distance_m: f64,
    pub angle_degrees: f64,
    pub max_lateral_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeanderReport {
    pub distance_m: f64,
    pub extra_m: f64,
    pub ratio: f64,
    pub end: Location,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttackOffReport {
    pub off_m: f64,
    pub closest_m: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakdownReport {
    pub on_plan_m: f64,
    pub maintain_m: f64,
    pub drift_m: f64,
    pub recovery_m: f64,
}

/// 根拠にした区間の episodes（off_direction・slowdown・stop・reversal・hesitation）の何番目か
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRef {
    pub kind: String,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PendingReasonReport {
    NoPlan,
    SequenceUnconfirmed,
    PlanRejected,
}

/// プラン待ちの区間。delay_s は実際と最も走りやすいルートの見込みの差で、大きい順に並ぶ
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingLeg {
    pub run: String,
    pub leg_key: String,
    pub reason: PendingReasonReport,
    pub time_s: f64,
    pub expected_s: Option<f64>,
    pub delay_s: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapReport {
    pub vocabulary: Vocabulary,
    pub features: FeatureCountsReport,
    pub legs: Vec<CourseLegReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vocabulary {
    pub version: String,
    pub causes: Vec<CauseReport>,
    pub thresholds: CauseThresholds,
    pub cost: CostModel,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CauseReport {
    pub name: Cause,
    pub applies_to: Vec<CauseGroup>,
    pub unexplained_by_map: bool,
    pub meaning: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureCountsReport {
    pub contour_interval_m: f64,
    pub contours: usize,
    pub vegetation: usize,
    pub paths: usize,
    pub barriers: usize,
    pub impassable: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseLegReport {
    pub leg_key: String,
    pub from: String,
    pub to: String,
    pub straight: RouteProfileReport,
    pub straight_blocked: bool,
    pub easiest: Option<RouteProfileReport>,
    pub easiest_route: Vec<Location>,
    pub candidates: Vec<CandidateReport>,
}

/// 地図だけから出したルートの候補。equivalent_m は既定の係数での手間、same_as は同じ線に畳んだほかの探し方
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateReport {
    pub kind: CandidateKind,
    pub same_as: Vec<CandidateKind>,
    pub route: Vec<Location>,
    pub distance_m: f64,
    pub equivalent_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteProfileReport {
    pub distance_m: f64,
    pub path_share: f64,
    pub rough_share: f64,
    pub open_share: f64,
    pub contour_crossings: usize,
    pub climb_m: f64,
    pub descent_m: f64,
    pub equivalent_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub vocabulary: String,
    pub run: String,
    pub leg_key: String,
    pub kind: String,
    pub group: CauseGroup,
    pub index: usize,
    pub from_s: f64,
    pub to_s: f64,
    pub estimated_loss_s: f64,
    pub causes: Vec<Cause>,
    pub unexplained_by_map: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseReport {
    pub name: String,
    pub radius_m: f64,
    pub controls: Vec<ControlReport>,
    pub variations: Vec<VariationReport>,
    pub variations_truncated: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlReport {
    pub code: String,
    pub role: ControlRole,
    pub at: Location,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariationReport {
    pub code: String,
    pub name: String,
    pub controls: Vec<String>,
    pub leg_keys: Vec<String>,
}

/// map は地図の mm（y は上向き）
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub map: MapMillimetres,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapMillimetres {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunReport {
    pub name: String,
    pub variation: String,
    pub start_time: Option<String>,
    pub total_s: Option<f64>,
    pub speed_factor: Option<f64>,
    pub reference_speed_mps: Option<f64>,
    pub reference_speed_source: Option<ReferenceSpeedSourceReport>,
    pub alignment: AlignmentReport,
    pub dropped_points: usize,
    pub recording_interval_s: Option<f64>,
    pub pace_factor: Option<f64>,
    pub pace_factor_source: Option<PaceSourceReport>,
    pub meander: Option<MeanderBasisReport>,
    pub usual_at_control_s: Option<f64>,
    pub sequence_proposal: Vec<ProposedControlReport>,
    pub elevation: Option<ElevationReport>,
    pub plan: Option<RunPlanReport>,
    pub passages: Vec<PassageReport>,
    pub legs: Vec<RunLegReport>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaceSourceReport {
    Given,
    Estimated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeanderBasisReport {
    pub smoothing_s: f64,
    pub typical: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProposedHowReport {
    Known,
    MapSymbol,
    OtherCourse,
    Stop,
    Turn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BarometricSourceReport {
    Given,
    Judged,
}

/// 走りの GPX の標高。barometric は気圧計の標高とみたか（barometricSource は与えられたか軌跡から決めたか）、heightClue は等高線から高さを作る手がかりに使ったか
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElevationReport {
    pub barometric: bool,
    pub barometric_source: BarometricSourceReport,
    pub height_clue: bool,
}

/// コントロールの並びの案。how の known はこのコースのファイル、mapSymbol は地図に刷られた記号（code は m1、m2 …）、otherCourse は足したほかのコースのファイルのコントロール。知らない所の code は u1、u2 … で、at は止まりの真ん中か向きを変えた所
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedControlReport {
    pub code: String,
    pub how: ProposedHowReport,
    pub at: Location,
    pub time: String,
    pub elapsed_s: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunPlanReport {
    pub sequence_confirmed: bool,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReferenceSpeedSourceReport {
    Given,
    Estimated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlignmentSource {
    Estimated,
    Manual,
    None,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlignmentReport {
    pub source: AlignmentSource,
    pub right_m: f64,
    pub up_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PassageSourceReport {
    Detected,
    Manual,
    Missing,
}

/// index は変化の並びの何番目か。手で直すときはこの index と時刻を渡す
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassageReport {
    pub index: usize,
    pub code: String,
    pub time: Option<String>,
    pub elapsed_s: Option<f64>,
    pub closest_m: Option<f64>,
    pub source: PassageSourceReport,
    pub suspect: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunLegReport {
    pub leg_key: String,
    pub from: String,
    pub to: String,
    pub summary: Option<LegSummary>,
    pub episodes: Vec<EpisodeReport>,
    pub comparison: Option<LegStanding>,
    pub route: Option<RunLegRouteReport>,
    pub terrain: Option<TerrainReport>,
    pub phases: Option<PhasesReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhasesReport {
    pub plan: PlanStatusReport,
    pub exit_radius_m: f64,
    pub attack_radius_m: f64,
    pub exit: PhaseReport,
    pub en_route: PhaseReport,
    pub attack: PhaseReport,
    pub at_control_s: Option<f64>,
    pub at_control_slow_s: Option<f64>,
    pub exit_off_degrees: Option<f64>,
    pub entry_off_degrees: Option<f64>,
    pub reference_s: Option<f64>,
    pub en_route_breakdown: Option<BreakdownReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStatusReport {
    pub planned: bool,
    pub pending_reason: Option<PendingReasonReport>,
    pub how: Option<PlanHow>,
    pub candidate: Option<CandidateKind>,
    pub when: Option<PlanWhen>,
    pub track_hidden: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseReport {
    pub from_s: f64,
    pub to_s: f64,
    pub time_s: f64,
    pub expected_s: Option<f64>,
    pub delay_s: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunLegRouteReport {
    pub actual: RouteProfileReport,
    pub straight: Option<RouteProfileReport>,
    pub easiest: Option<RouteProfileReport>,
    pub expected_s: Option<f64>,
    pub easiest_s: Option<f64>,
    pub route_loss_s: Option<f64>,
    pub execution_loss_s: Option<f64>,
    pub loss_basis: LossBasis,
}

/// actual は走った線の見込みで分ける今までの分け方、plan はプランと最も走りやすいルートで分ける分け方
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LossBasis {
    Actual,
    Plan,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerrainReport {
    pub contour_crossings: usize,
    pub climb_m: Option<f64>,
    pub descent_m: Option<f64>,
    pub vegetation: Vec<VegetationShareReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VegetationShareReport {
    pub class: Vegetation,
    pub time_s: f64,
    pub distance_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegSummary {
    pub time_s: f64,
    pub run_distance_m: f64,
    pub straight_distance_m: f64,
    pub distance_ratio: Option<f64>,
    pub speed_mps: f64,
    pub cruise_speed_mps: f64,
    pub speed_variation: Option<f64>,
    pub stopped_s: f64,
    pub max_lateral_m: f64,
    pub mean_lateral_m: f64,
    pub mean_off_degrees: Option<f64>,
    pub wide_off_s: f64,
    pub ascent_m: Option<f64>,
    pub descent_m: Option<f64>,
    pub heart_rate: Option<HeartRateReport>,
    pub turning: Option<TurningReport>,
    pub exit: Option<ExitReport>,
    pub approach: Option<ApproachReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeartRateReport {
    pub mean: f64,
    pub max: f64,
    pub change: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurningReport {
    pub per_100m_degrees: f64,
    pub turns: usize,
    pub reversals: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExitReport {
    pub off_straight_degrees: f64,
    pub off_route_degrees: f64,
    pub suspect: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApproachReport {
    pub time_s: f64,
    pub expected_s: f64,
    pub entry_off_degrees: f64,
    pub turning_degrees: f64,
    pub path_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpisodeReport {
    pub kind: String,
    pub from_s: f64,
    pub to_s: f64,
    pub at: Location,
    pub mean_off_degrees: Option<f64>,
    pub min_speed_mps: f64,
    pub estimated_loss_s: f64,
    pub causes: Vec<Cause>,
    pub evidence: Option<EvidenceReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceReport {
    pub direction: Option<DirectionEvidenceReport>,
    pub slowdown: Option<SlowdownEvidenceReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectionEvidenceReport {
    pub near_easiest_route_m: Option<f64>,
    pub off_straight_m: f64,
    pub path_share: f64,
    pub actual: RouteProfileReport,
    pub straight_ahead: RouteProfileReport,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlowdownEvidenceReport {
    pub mean_speed_mps: f64,
    pub on_path: bool,
    pub vegetation: Vegetation,
    pub gradient: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegStanding {
    pub rank: usize,
    pub of: usize,
    pub behind_best_s: f64,
    pub ratio: f64,
    pub estimated_loss_s: Option<f64>,
    pub route_group: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegReport {
    pub leg_key: String,
    pub from: String,
    pub to: String,
    pub runs: Vec<String>,
    pub best_s: f64,
    pub best_run: String,
    pub reference_s: f64,
    pub route_groups: Vec<RouteGroupReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteGroupReport {
    pub runs: Vec<String>,
    pub best_s: f64,
    pub mean_s: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub run: String,
    pub message: String,
}

pub(crate) fn round(value: f64, digits: i32) -> f64 {
    let factor = 10f64.powi(digits);
    (value * factor).round() / factor
}

pub(crate) fn location(frame: &MapFrame, xy: Xy) -> Location {
    let paper = frame.to_paper(xy);
    let geographic = frame.to_geographic(xy);
    Location {
        map: MapMillimetres { x: round(paper.x, 2), y: round(paper.y, 2) },
        lat: round(geographic.latitude, 7),
        lon: round(geographic.longitude, 7),
    }
}

impl Analysis {
    pub fn report(&self) -> Report {
        let course = &self.course;
        let codes = |sequence: &[usize]| sequence.iter().map(|i| course.controls[*i].code.clone()).collect::<Vec<_>>();
        let course_report = CourseReport {
            name: course.name.clone(),
            radius_m: self.settings.passage.radius_m,
            controls: course
                .controls
                .iter()
                .map(|control| ControlReport {
                    code: control.code.clone(),
                    role: control.role,
                    at: location(&self.frame, self.frame.from_paper(control.map.point())),
                })
                .collect(),
            variations: course
                .variations
                .iter()
                .map(|variation| VariationReport {
                    code: variation.code.clone(),
                    name: variation.name.clone(),
                    controls: codes(&variation.sequence),
                    leg_keys: variation.sequence.windows(2).map(|pair| course.leg_key(pair[0], pair[1])).collect(),
                })
                .collect(),
            variations_truncated: course.variations_truncated,
        };
        let mut problems = Vec::new();
        let mut runs = Vec::new();
        for (index, run) in self.runs.iter().enumerate() {
            match run {
                Ok(run) => runs.push(self.run_report(index, run)),
                Err((name, problem)) => problems.push(Problem { run: name.clone(), message: problem.to_string() }),
            }
        }
        let legs = self
            .comparisons
            .iter()
            .map(|(key, members, comparison)| {
                let names = |indices: &[usize]| indices.iter().map(|i| self.run_name(members[*i].0).to_string()).collect::<Vec<_>>();
                let (run, leg) = members[comparison.best];
                let sequence = &course.variations[self.runs[run].as_ref().unwrap().variation].sequence;
                let all: Vec<usize> = (0..members.len()).collect();
                LegReport {
                    leg_key: key.clone(),
                    from: course.controls[sequence[leg]].code.clone(),
                    to: course.controls[sequence[leg + 1]].code.clone(),
                    runs: names(&all),
                    best_s: round(self.leg_time(run, leg), 1),
                    best_run: self.run_name(run).to_string(),
                    reference_s: round(comparison.reference_s, 1),
                    route_groups: comparison
                        .groups
                        .iter()
                        .map(|group| RouteGroupReport { runs: names(&group.members), best_s: round(group.best_s, 1), mean_s: round(group.mean_s, 1) })
                        .collect(),
                }
            })
            .collect();
        Report {
            schema: SCHEMA.to_string(),
            course: course_report,
            runs,
            legs,
            map: self.map.as_ref().map(|map| self.map_report(map)),
            findings: self.findings(),
            mistake_vocabulary: self.mistake_vocabulary(),
            mistakes: self.mistakes(),
            pending: self.pending(),
            problems,
        }
    }

    fn mistake_vocabulary(&self) -> MistakeVocabulary {
        MistakeVocabulary {
            version: MISTAKE_VOCABULARY.to_string(),
            kinds: MistakeKind::ALL
                .iter()
                .map(|kind| MistakeKindReport {
                    name: *kind,
                    meaning: kind.meaning().to_string(),
                    details: kind.details().iter().map(|detail| MistakeDetailReport { name: *detail, meaning: detail.meaning().to_string() }).collect(),
                })
                .collect(),
            settings: self.settings.judge,
        }
    }

    /// プランの決まった区間のミスの 1 行（causes-2）
    pub fn mistakes(&self) -> Vec<MistakeRow> {
        let mut rows = Vec::new();
        for run in self.runs.iter().flatten() {
            let Some(judgment) = &run.judgment else { continue };
            for (leg, key) in self.leg_keys(run).into_iter().enumerate() {
                let (Some(judged), Some(facts)) = (&judgment.legs[leg], &run.legs[leg]) else { continue };
                let Ok(plan) = judged.plan else { continue };
                let start = run.detection.passages[leg].map(|p| p.time).unwrap_or(judged.exit.start);
                for (index, mistake) in judged.mistakes.iter().enumerate() {
                    let delay = match mistake.kind {
                        MistakeKind::Exit => judged.exit.delay_s(),
                        MistakeKind::EnRoute => judged.en_route.delay_s(),
                        MistakeKind::Attack => judged.attack.delay_s(),
                        MistakeKind::AtControl => None,
                    };
                    rows.push(MistakeRow {
                        vocabulary: MISTAKE_VOCABULARY.to_string(),
                        run: run.name.clone(),
                        leg_key: key.clone(),
                        kind: mistake.kind,
                        detail: mistake.detail,
                        index,
                        from_s: round(mistake.from_time - start, 1),
                        to_s: round(mistake.to_time - start, 1),
                        at: location(&self.frame, mistake.at),
                        estimated_loss_s: round(mistake.estimated_loss_s, 1),
                        delay_s: delay.map(|d| round(d, 1)),
                        exit_off_degrees: judged.exit_off_degrees.map(|d| round(d, 1)),
                        entry_off_degrees: judged.entry_off_degrees.map(|d| round(d, 1)),
                        plan_how: plan.how,
                        plan_candidate: plan.candidate,
                        plan_when: plan.when,
                        track_hidden: plan.track_hidden,
                        drift: mistake.drift.map(|d| DriftReport {
                            lateral_gain_m: round(d.lateral_gain_m, 1),
                            distance_m: round(d.distance_m, 1),
                            angle_degrees: round(d.angle_degrees, 1),
                            max_lateral_m: round(d.max_lateral_m, 1),
                        }),
                        meander: mistake.meander.map(|m| MeanderReport {
                            distance_m: round(m.distance_m, 1),
                            extra_m: round(m.extra_m, 1),
                            ratio: round(m.ratio, 3),
                            end: location(&self.frame, m.end),
                        }),
                        en_route: (mistake.kind == MistakeKind::EnRoute).then_some(judged.breakdown).flatten().map(breakdown_report),
                        attack: mistake.attack.map(|a| AttackOffReport { off_m: round(a.off_m, 1), closest_m: a.closest_m.map(|c| round(c, 1)) }),
                        evidence: mistake.evidence.iter().map(|i| EvidenceRef { kind: facts.episodes[*i].kind.name().to_string(), index: *i }).collect(),
                    });
                }
            }
        }
        rows
    }

    /// プラン待ちの区間を、最も走りやすいルートの見込みより遅れた順に
    pub fn pending(&self) -> Vec<PendingLeg> {
        let mut pending = Vec::new();
        for run in self.runs.iter().flatten() {
            let Some(judgment) = &run.judgment else { continue };
            for (leg, key) in self.leg_keys(run).into_iter().enumerate() {
                let (Some(judged), Some(facts)) = (&judgment.legs[leg], &run.legs[leg]) else { continue };
                let Err(reason) = judged.plan else { continue };
                pending.push(PendingLeg {
                    run: run.name.clone(),
                    leg_key: key,
                    reason: pending_reason(reason),
                    time_s: round(facts.time_s, 1),
                    expected_s: judged.reference_s.map(|s| round(s, 1)),
                    delay_s: judged.reference_s.map(|s| round(facts.time_s - s, 1)),
                });
            }
        }
        pending.sort_by(|a, b| b.delay_s.unwrap_or(f64::NEG_INFINITY).total_cmp(&a.delay_s.unwrap_or(f64::NEG_INFINITY)));
        pending
    }

    fn leg_time(&self, run: usize, leg: usize) -> f64 {
        self.runs[run].as_ref().ok().and_then(|r| r.legs[leg].as_ref()).map(|f| f.time_s).unwrap_or(f64::NAN)
    }

    fn run_report(&self, index: usize, run: &RunAnalysis) -> RunReport {
        let course = &self.course;
        let sequence = &course.variations[run.variation].sequence;
        let origin = run.start_time().unwrap_or(run.track.samples[0].time);
        let passages = sequence
            .iter()
            .zip(&run.detection.passages)
            .enumerate()
            .map(|(position, (control, passage))| PassageReport {
                index: position,
                code: course.controls[*control].code.clone(),
                time: passage.map(|p| format_iso8601(p.time)),
                elapsed_s: passage.map(|p| round(p.time - origin, 1)),
                closest_m: passage.map(|p| round(p.distance_m, 1)),
                source: match passage.map(|p| p.source) {
                    Some(PassageSource::Detected) => PassageSourceReport::Detected,
                    Some(PassageSource::Manual) => PassageSourceReport::Manual,
                    None => PassageSourceReport::Missing,
                },
                suspect: passage.is_some_and(|p| p.source == PassageSource::Detected && p.distance_m > self.settings.passage.suspect_distance_m),
            })
            .collect();
        let keys = self.leg_keys(run);
        let factor = self.speed_factors[index];
        let reference_speed = run.reference_speed.map(|(speed, _)| speed);
        let judged = |leg: usize| run.judgment.as_ref().and_then(|j| j.legs[leg].as_ref());
        let pace = run.judgment.as_ref().and_then(|j| j.pace);
        let origin_time = origin;
        let legs = run
            .legs
            .iter()
            .enumerate()
            .map(|(leg, facts)| RunLegReport {
                leg_key: keys[leg].clone(),
                from: course.controls[sequence[leg]].code.clone(),
                to: course.controls[sequence[leg + 1]].code.clone(),
                summary: facts.as_ref().map(summary),
                episodes: facts
                    .iter()
                    .flat_map(|f| &f.episodes)
                    .enumerate()
                    .map(|(i, e)| self.episode(e, run.routes[leg].as_ref().and_then(|r| r.diagnoses.get(i))))
                    .collect(),
                comparison: self.leg_comparison(index, leg).map(|(members, comparison, position)| {
                    let time = facts.as_ref().map(|f| f.time_s).unwrap_or(f64::NAN);
                    let (best_run, best_leg) = members[comparison.best];
                    let best = self.leg_time(best_run, best_leg);
                    LegStanding {
                        rank: comparison.ranks[position],
                        of: comparison.ranks.len(),
                        behind_best_s: round(time - best, 1),
                        ratio: round(time / comparison.reference_s.max(1.0), 3),
                        estimated_loss_s: factor.map(|f| round((time - f * comparison.reference_s).max(0.0), 1)),
                        route_group: comparison.group_of[position],
                    }
                }),
                route: run.routes[leg].as_ref().zip(facts.as_ref()).map(|(route, facts)| {
                    let course_leg = self.map.as_ref().and_then(|map| map.leg(sequence[leg], sequence[leg + 1]));
                    let easiest = course_leg.and_then(|l| l.easiest.as_ref()).map(|(_, p)| p);
                    let planned = judged(leg).filter(|j| j.plan.is_ok()).and_then(|j| j.reference_s).zip(pace);
                    let scale = planned.map_or(1.0, |(_, (pace, _))| pace);
                    let expected = reference_speed.map(|v| route.actual.equivalent_m / v * scale);
                    let easiest_s = reference_speed.zip(easiest).map(|(v, e)| e.equivalent_m / v * scale);
                    let (route_loss, execution_loss, loss_basis) = match planned {
                        Some((plan_s, _)) => (easiest_s.map(|e| plan_s - e), Some(facts.time_s - plan_s), LossBasis::Plan),
                        None => (expected.zip(easiest_s).map(|(a, e)| a - e), expected.map(|a| facts.time_s - a), LossBasis::Actual),
                    };
                    RunLegRouteReport {
                        actual: route_profile(&route.actual),
                        straight: course_leg.map(|l| route_profile(&l.straight)),
                        easiest: easiest.map(route_profile),
                        expected_s: expected.map(|s| round(s, 1)),
                        easiest_s: easiest_s.map(|s| round(s, 1)),
                        route_loss_s: route_loss.map(|s| round(s, 1)),
                        execution_loss_s: execution_loss.map(|s| round(s, 1)),
                        loss_basis,
                    }
                }),
                terrain: run.routes[leg].as_ref().map(|route: &LegRoute| terrain_report(&route.terrain)),
                phases: judged(leg).zip(run.detection.passages[leg]).map(|(j, start)| phases_report(j, start.time)),
            })
            .collect();
        RunReport {
            name: run.name.clone(),
            variation: course.variations[run.variation].code.clone(),
            start_time: run.start_time().map(format_iso8601),
            total_s: run.start_time().zip(run.finish_time()).map(|(s, f)| round(f - s, 1)),
            speed_factor: factor.map(|f| round(f, 3)),
            reference_speed_mps: reference_speed.map(|v| round(v, 2)),
            reference_speed_source: run.reference_speed.map(|(_, source)| match source {
                ReferenceSpeedSource::Given => ReferenceSpeedSourceReport::Given,
                ReferenceSpeedSource::Estimated => ReferenceSpeedSourceReport::Estimated,
            }),
            alignment: AlignmentReport {
                source: match run.offset_source {
                    OffsetSource::Estimated => AlignmentSource::Estimated,
                    OffsetSource::Manual => AlignmentSource::Manual,
                    OffsetSource::None => AlignmentSource::None,
                },
                right_m: round(run.offset.x, 1),
                up_m: round(run.offset.y, 1),
            },
            dropped_points: run.track.dropped_points,
            recording_interval_s: run.recording_interval_s.map(|s| round(s, 2)),
            pace_factor: pace.map(|(p, _)| round(p, 3)),
            pace_factor_source: pace.map(|(_, source)| match source {
                PaceSource::Given => PaceSourceReport::Given,
                PaceSource::Estimated => PaceSourceReport::Estimated,
            }),
            meander: run.judgment.as_ref().and_then(|j| j.meander).map(|m| MeanderBasisReport { smoothing_s: m.smoothing_s, typical: round(m.typical, 3) }),
            usual_at_control_s: run.judgment.as_ref().and_then(|j| j.usual_at_control_s).map(|s| round(s, 1)),
            sequence_proposal: run
                .proposal
                .iter()
                .map(|p| ProposedControlReport {
                    code: p.code.clone(),
                    how: match p.how {
                        ProposedHow::Known(KnownSource::Course) => ProposedHowReport::Known,
                        ProposedHow::Known(KnownSource::Map) => ProposedHowReport::MapSymbol,
                        ProposedHow::Known(KnownSource::OtherCourse) => ProposedHowReport::OtherCourse,
                        ProposedHow::Stop => ProposedHowReport::Stop,
                        ProposedHow::Turn => ProposedHowReport::Turn,
                    },
                    at: location(&self.frame, p.position),
                    time: format_iso8601(p.time),
                    elapsed_s: round(p.time - origin_time, 1),
                })
                .collect(),
            elevation: run.elevation.map(|elevation| ElevationReport {
                barometric: elevation.barometric,
                barometric_source: match elevation.source {
                    BarometricSource::Given => BarometricSourceReport::Given,
                    BarometricSource::Judged => BarometricSourceReport::Judged,
                },
                height_clue: elevation.clue,
            }),
            plan: run.plan.as_ref().map(|state| RunPlanReport { sequence_confirmed: state.sequence_confirmed, warnings: state.warnings.clone() }),
            passages,
            legs,
        }
    }

    fn episode(&self, episode: &Episode, diagnosis: Option<&Diagnosis>) -> EpisodeReport {
        EpisodeReport {
            kind: episode.kind.name().to_string(),
            from_s: round(episode.from_s, 1),
            to_s: round(episode.to_s, 1),
            at: location(&self.frame, episode.at),
            mean_off_degrees: episode.mean_off_degrees.map(|d| round(d, 1)),
            min_speed_mps: round(episode.min_speed_mps, 2),
            estimated_loss_s: round(episode.estimated_loss_s, 1),
            causes: diagnosis.map(|d| d.causes.clone()).unwrap_or_default(),
            evidence: diagnosis.map(|d| evidence_report(&d.evidence)),
        }
    }

    fn map_report(&self, map: &MapAnalysis) -> MapReport {
        let counts = map.terrain.counts();
        let course = &self.course;
        MapReport {
            vocabulary: Vocabulary {
                version: VOCABULARY.to_string(),
                causes: Cause::ALL
                    .iter()
                    .map(|cause| CauseReport {
                        name: *cause,
                        applies_to: cause.applies_to().to_vec(),
                        unexplained_by_map: cause.unexplained_by_map(),
                        meaning: cause.meaning().to_string(),
                    })
                    .collect(),
                thresholds: self.settings.map.causes,
                cost: self.settings.map.cost,
            },
            features: FeatureCountsReport {
                contour_interval_m: map.terrain.contour_interval_m,
                contours: counts.contours,
                vegetation: counts.vegetation,
                paths: counts.paths,
                barriers: counts.barriers,
                impassable: counts.impassable,
            },
            legs: map
                .legs
                .iter()
                .map(|leg| CourseLegReport {
                    leg_key: course.leg_key(leg.from, leg.to),
                    from: course.controls[leg.from].code.clone(),
                    to: course.controls[leg.to].code.clone(),
                    straight: route_profile(&leg.straight),
                    straight_blocked: leg.straight_blocked,
                    easiest: leg.easiest.as_ref().map(|(_, p)| route_profile(p)),
                    easiest_route: leg.easiest.iter().flat_map(|(line, _)| line).map(|p| location(&self.frame, *p)).collect(),
                    candidates: leg
                        .candidates
                        .iter()
                        .map(|c| CandidateReport {
                            kind: c.kind,
                            same_as: c.same_as.clone(),
                            route: c.line.iter().map(|p| location(&self.frame, *p)).collect(),
                            distance_m: round(c.profile.distance_m, 0),
                            equivalent_m: round(c.profile.equivalent_m, 0),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    pub fn findings(&self) -> Vec<Finding> {
        let mut rows = Vec::new();
        for run in self.runs.iter().flatten() {
            for (leg, key) in self.leg_keys(run).into_iter().enumerate() {
                let Some(facts) = &run.legs[leg] else { continue };
                let diagnoses = run.routes[leg].as_ref().map(|route| &route.diagnoses);
                for (index, episode) in facts.episodes.iter().enumerate() {
                    let diagnosis = diagnoses.and_then(|d| d.get(index));
                    rows.push(Finding {
                        vocabulary: VOCABULARY.to_string(),
                        run: run.name.clone(),
                        leg_key: key.clone(),
                        kind: episode.kind.name().to_string(),
                        group: CauseGroup::of(episode.kind),
                        index,
                        from_s: round(episode.from_s, 1),
                        to_s: round(episode.to_s, 1),
                        estimated_loss_s: round(episode.estimated_loss_s, 1),
                        causes: diagnosis.map(|d| d.causes.clone()).unwrap_or_default(),
                        unexplained_by_map: diagnosis.map(Diagnosis::unexplained_by_map),
                    });
                }
            }
        }
        rows
    }
}

fn pending_reason(reason: PendingReason) -> PendingReasonReport {
    match reason {
        PendingReason::NoPlan => PendingReasonReport::NoPlan,
        PendingReason::SequenceUnconfirmed => PendingReasonReport::SequenceUnconfirmed,
        PendingReason::PlanRejected => PendingReasonReport::PlanRejected,
    }
}

fn breakdown_report(b: Breakdown) -> BreakdownReport {
    BreakdownReport { on_plan_m: round(b.on_plan_m, 0), maintain_m: round(b.maintain_m, 0), drift_m: round(b.drift_m, 0), recovery_m: round(b.recovery_m, 0) }
}

fn phase_report(timing: &PhaseTiming, start: f64) -> PhaseReport {
    PhaseReport {
        from_s: round(timing.start - start, 1),
        to_s: round(timing.end - start, 1),
        time_s: round(timing.actual_s(), 1),
        expected_s: timing.expected_s.map(|s| round(s, 1)),
        delay_s: timing.delay_s().map(|s| round(s, 1)),
    }
}

fn phases_report(judged: &LegJudgment, start: f64) -> PhasesReport {
    let meta = judged.plan.ok();
    PhasesReport {
        plan: PlanStatusReport {
            planned: meta.is_some(),
            pending_reason: judged.plan.err().map(pending_reason),
            how: meta.map(|m| m.how),
            candidate: meta.and_then(|m| m.candidate),
            when: meta.map(|m| m.when),
            track_hidden: meta.and_then(|m| m.track_hidden),
        },
        exit_radius_m: round(judged.radii.exit_m, 1),
        attack_radius_m: round(judged.radii.attack_m, 1),
        exit: phase_report(&judged.exit, start),
        en_route: phase_report(&judged.en_route, start),
        attack: phase_report(&judged.attack, start),
        at_control_s: judged.at_control_s().map(|s| round(s, 1)),
        at_control_slow_s: judged.at_control_slow_s().map(|s| round(s, 1)),
        exit_off_degrees: judged.exit_off_degrees.map(|d| round(d, 1)),
        entry_off_degrees: judged.entry_off_degrees.map(|d| round(d, 1)),
        reference_s: judged.reference_s.map(|s| round(s, 1)),
        en_route_breakdown: judged.breakdown.map(breakdown_report),
    }
}

fn route_profile(profile: &RouteProfile) -> RouteProfileReport {
    RouteProfileReport {
        distance_m: round(profile.distance_m, 0),
        path_share: round(profile.path_share(), 2),
        rough_share: round(profile.rough_share(), 2),
        open_share: round(profile.open_m / profile.distance_m.max(1.0), 2),
        contour_crossings: profile.contour_crossings,
        climb_m: round(profile.climb.expected_up_m(), 1),
        descent_m: round(profile.climb.expected_down_m(), 1),
        equivalent_m: round(profile.equivalent_m, 0),
    }
}

fn terrain_report(terrain: &TerrainFacts) -> TerrainReport {
    TerrainReport {
        contour_crossings: terrain.contour_crossings,
        climb_m: terrain.climb_m.map(|m| round(m, 1)),
        descent_m: terrain.descent_m.map(|m| round(m, 1)),
        vegetation: terrain
            .vegetation
            .iter()
            .map(|(class, share)| VegetationShareReport { class: *class, time_s: round(share.time_s, 1), distance_m: round(share.distance_m, 1) })
            .collect(),
    }
}

fn evidence_report(evidence: &Evidence) -> EvidenceReport {
    match evidence {
        Evidence::Direction(e) => EvidenceReport {
            direction: Some(DirectionEvidenceReport {
                near_easiest_route_m: e.near_easiest_m.map(|m| round(m, 1)),
                off_straight_m: round(e.off_straight_m, 1),
                path_share: round(e.path_share, 2),
                actual: route_profile(&e.actual),
                straight_ahead: route_profile(&e.straight_ahead),
            }),
            slowdown: None,
        },
        Evidence::Slowdown(e) => EvidenceReport {
            direction: None,
            slowdown: Some(SlowdownEvidenceReport {
                mean_speed_mps: round(e.mean_speed_mps, 2),
                on_path: e.on_path,
                vegetation: e.vegetation,
                gradient: e.gradient.map(|g| round(g, 3)),
            }),
        },
    }
}

fn summary(facts: &LegFacts) -> LegSummary {
    LegSummary {
        time_s: round(facts.time_s, 1),
        run_distance_m: round(facts.run_distance_m, 1),
        straight_distance_m: round(facts.straight_distance_m, 1),
        distance_ratio: facts.distance_ratio().map(|r| round(r, 3)),
        speed_mps: round(facts.speed_mps, 2),
        cruise_speed_mps: round(facts.cruise_speed_mps, 2),
        speed_variation: facts.speed_variation.map(|v| round(v, 3)),
        stopped_s: facts.stopped_s,
        max_lateral_m: round(facts.max_lateral_m, 1),
        mean_lateral_m: round(facts.mean_lateral_m, 1),
        mean_off_degrees: facts.mean_off_degrees.map(|d| round(d, 1)),
        wide_off_s: facts.wide_off_s,
        ascent_m: facts.ascent_m.map(|m| round(m, 1)),
        descent_m: facts.descent_m.map(|m| round(m, 1)),
        heart_rate: facts.heart_rate.map(|h| HeartRateReport { mean: round(h.mean, 1), max: h.max, change: h.change }),
        turning: facts.turning.map(|t| TurningReport { per_100m_degrees: round(t.per_100m_degrees, 1), turns: t.turns, reversals: t.reversals }),
        exit: facts.exit.map(|e| ExitReport {
            off_straight_degrees: round(e.off_straight_degrees, 1),
            off_route_degrees: round(e.off_route_degrees, 1),
            suspect: e.suspect(),
        }),
        approach: facts.approach.map(|a| ApproachReport {
            time_s: round(a.attack.time_s, 1),
            expected_s: round(a.expected_s, 1),
            entry_off_degrees: round(a.attack.entry_off_degrees, 1),
            turning_degrees: round(a.attack.turning_degrees, 1),
            path_m: round(a.attack.path_m, 1),
        }),
    }
}
