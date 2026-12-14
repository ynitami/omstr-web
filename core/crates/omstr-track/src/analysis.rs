use omstr_model::primitives::MapPoint;
use serde::{Deserialize, Serialize};

use crate::alignment::estimate_translation;
use crate::candidates::{choose, found_line, straight_route, Candidate, CandidateKind, CandidateSettings};
use crate::causes::{diagnose, terrain_facts, track_between, CauseThresholds, Diagnosis, LegPlace, TerrainFacts};
use crate::comparison::{compare, median, ComparisonSettings, LegComparison, LegEntry};
use crate::course::{ControlRole, PublishedCourse};
use crate::frame::{MapFrame, DegenerateGeoreference};
use crate::geo::{path_length, Xy};
use crate::gpx::{parse_gpx, GpxError};
use crate::judge::{judge, JudgeSettings, LegInput, PendingReason, RunInputs, RunJudgment};
use crate::legs::{leg_facts, LegFacts, LegSettings, LegSpan};
use crate::map::{MapFeatures, UnusableContourInterval};
use crate::passage::{detect, CoursePoint, Detection, PassageSettings};
use crate::plan::{add_sequence, Plan, PLAN_END_LIMIT_M};
use crate::route::{profile, CostGrid, CostModel, RouteProfile, MAX_GRID_CELLS};
use crate::sequence::{known_controls, propose, KnownControl, KnownSource, ProposalSettings, ProposedControl};
use crate::terrain::Terrain;
use crate::time::parse_iso8601;
use crate::track::{looks_barometric, BarometricSettings, Track, TrackSettings};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalysisSettings {
    pub track: TrackSettings,
    pub passage: PassageSettings,
    pub legs: LegSettings,
    pub comparison: ComparisonSettings,
    pub map: MapSettings,
    pub judge: JudgeSettings,
    pub proposal: ProposalSettings,
    pub barometric: BarometricSettings,
    pub alignment_rounds: usize,
    pub first_round_radius_factor: f64,
    pub max_offset_m: f64,
}

impl Default for AnalysisSettings {
    fn default() -> Self {
        AnalysisSettings {
            track: TrackSettings::default(),
            passage: PassageSettings::default(),
            legs: LegSettings::default(),
            comparison: ComparisonSettings::default(),
            map: MapSettings::default(),
            judge: JudgeSettings::default(),
            proposal: ProposalSettings::default(),
            barometric: BarometricSettings::default(),
            alignment_rounds: 3,
            first_round_radius_factor: 2.0,
            max_offset_m: 40.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MapSettings {
    pub cost: CostModel,
    pub causes: CauseThresholds,
    pub candidates: CandidateSettings,
    pub grid_cell_m: f64,
    pub grid_margin_m: f64,
    pub reference_leg_min_m: f64,
}

impl Default for MapSettings {
    fn default() -> Self {
        MapSettings {
            cost: CostModel::default(),
            causes: CauseThresholds::default(),
            candidates: CandidateSettings::default(),
            grid_cell_m: 5.0,
            grid_margin_m: 300.0,
            reference_leg_min_m: 80.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapSettingsProblem {
    pub field: &'static str,
    pub value: f64,
}

impl std::fmt::Display for MapSettingsProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "地図の設定 {} に使えない値 {} があります", self.field, self.value)
    }
}

impl MapSettings {
    pub fn check(&self) -> Result<(), MapSettingsProblem> {
        let cost = &self.cost;
        let causes = &self.causes;
        let at_least_zero = [
            ("cost.open", cost.open),
            ("cost.forest", cost.forest),
            ("cost.slow", cost.slow),
            ("cost.walk", cost.walk),
            ("cost.fight", cost.fight),
            ("cost.path", cost.path),
            ("cost.climbPerM", cost.climb_per_m),
            ("cost.pathToleranceM", cost.path_tolerance_m),
            ("causes.nearEasiestM", causes.near_easiest_m),
            ("causes.pathShare", causes.path_share),
            ("causes.roughShareGap", causes.rough_share_gap),
            ("causes.stopSpeedMps", causes.stop_speed_mps),
            ("causes.climbGradient", causes.climb_gradient),
            ("causes.climbGapM", causes.climb_gap_m),
            ("causes.straightAheadMinM", causes.straight_ahead_min_m),
            ("causes.gradientWindowS", causes.gradient_window_s),
            ("causes.thinningM", causes.thinning_m),
            ("candidates.discardRatio", self.candidates.discard_ratio),
            ("candidates.sameMeanM", self.candidates.same_mean_m),
            ("candidates.sameMaxM", self.candidates.same_max_m),
            ("candidates.sameMaxShare", self.candidates.same_max_share),
            ("candidates.pathsPathFactor", self.candidates.paths_path_factor),
            ("candidates.pathsOffPathFactor", self.candidates.paths_off_path_factor),
            ("candidates.lowClimbFactor", self.candidates.low_climb_factor),
            ("candidates.straightGain", self.candidates.straight_gain),
            ("gridMarginM", self.grid_margin_m),
            ("referenceLegMinM", self.reference_leg_min_m),
        ];
        let above_zero = [
            ("gridCellM", self.grid_cell_m),
            ("candidates.straightReachM", self.candidates.straight_reach_m),
            ("candidates.sampleM", self.candidates.sample_m),
        ];
        let bad = at_least_zero
            .into_iter()
            .find(|(_, value)| !(value.is_finite() && *value >= 0.0))
            .or_else(|| above_zero.into_iter().find(|(_, value)| !(value.is_finite() && *value > 0.0)));
        match bad {
            Some((field, value)) => Err(MapSettingsProblem { field, value }),
            None => Ok(()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnalysisError {
    Georeference(DegenerateGeoreference),
    MapSettings(MapSettingsProblem),
    ContourInterval(UnusableContourInterval),
    ReferenceSpeed { run: usize, value: f64 },
    PaceFactor { run: usize, value: f64 },
    OtherCourseGeoreference { run: usize, course: usize },
}

impl std::fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnalysisError::Georeference(_) => write!(f, "地図の座標設定が縮退しています"),
            AnalysisError::MapSettings(problem) => problem.fmt(f),
            AnalysisError::ContourInterval(problem) => problem.fmt(f),
            AnalysisError::ReferenceSpeed { run, value } => {
                write!(f, "{} 本目の走りの基準の速さ {value} m/s は使えません（0 より大きい有限の数にします）", run + 1)
            }
            AnalysisError::PaceFactor { run, value } => {
                write!(f, "{} 本目の走りの速さの係数 {value} は使えません（0 より大きい有限の数にします）", run + 1)
            }
            AnalysisError::OtherCourseGeoreference { run, course } => {
                write!(f, "{} 本目の走りに足した {} 番目のコースの座標設定が縮退しています", run + 1, course + 1)
            }
        }
    }
}

/// 地図の右と上に向けた m
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OffsetInput {
    pub right_m: f64,
    pub up_m: f64,
}

/// 本人が直した通過。index は選んだ変化の並びの何番目か
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassageInput {
    pub index: usize,
    pub time: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunInput {
    pub name: String,
    pub gpx: String,
    #[serde(default)]
    pub offset: Option<OffsetInput>,
    #[serde(default)]
    pub variation: Option<String>,
    #[serde(default)]
    pub passages: Vec<PassageInput>,
    #[serde(default)]
    pub reference_speed_mps: Option<f64>,
    #[serde(default)]
    pub plan: Option<Plan>,
    #[serde(default)]
    pub pace_factor: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_courses: Vec<PublishedCourse>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barometric_elevation: Option<bool>,
}

impl RunInput {
    pub fn new(name: impl Into<String>, gpx: impl Into<String>) -> RunInput {
        RunInput {
            name: name.into(),
            gpx: gpx.into(),
            offset: None,
            variation: None,
            passages: Vec::new(),
            reference_speed_mps: None,
            plan: None,
            pace_factor: None,
            other_courses: Vec::new(),
            barometric_elevation: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarometricSource {
    Given,
    Judged,
}

/// 走りの GPX の標高を、等高線から高さを作る手がかりに使ったか。clue は気圧計らしく、地図があって標高が 2 点以上あったとき
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElevationUse {
    pub barometric: bool,
    pub source: BarometricSource,
    pub clue: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceSpeedSource {
    Given,
    Estimated,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegRoute {
    pub actual: RouteProfile,
    pub terrain: TerrainFacts,
    pub diagnoses: Vec<Diagnosis>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CourseLeg {
    pub from: usize,
    pub to: usize,
    pub straight: RouteProfile,
    pub straight_blocked: bool,
    pub easiest: Option<(Vec<Xy>, RouteProfile)>,
    pub candidates: Vec<Candidate>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapAnalysis {
    pub terrain: Terrain,
    pub legs: Vec<CourseLeg>,
}

impl MapAnalysis {
    pub fn leg(&self, from: usize, to: usize) -> Option<&CourseLeg> {
        self.legs.iter().find(|leg| leg.from == from && leg.to == to)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetSource {
    Estimated,
    Manual,
    None,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunAnalysis {
    pub name: String,
    pub track: Track,
    pub variation: usize,
    pub offset: Xy,
    pub offset_source: OffsetSource,
    pub detection: Detection,
    pub legs: Vec<Option<LegFacts>>,
    pub routes: Vec<Option<LegRoute>>,
    pub reference_speed: Option<(f64, ReferenceSpeedSource)>,
    pub recording_interval_s: Option<f64>,
    pub proposal: Vec<ProposedControl>,
    pub elevation: Option<ElevationUse>,
    pub plan: Option<RunPlan>,
    pub judgment: Option<RunJudgment>,
}

/// usable は schema が読めたか、sequence_confirmed は並びを確かめた変化で区間を作ったか
#[derive(Clone, Debug, PartialEq)]
pub struct RunPlan {
    pub plan: Plan,
    pub usable: bool,
    pub sequence_confirmed: bool,
    pub warnings: Vec<String>,
}

impl RunAnalysis {
    pub fn start_time(&self) -> Option<f64> {
        self.detection.passages.first().copied().flatten().map(|p| p.time)
    }

    pub fn finish_time(&self) -> Option<f64> {
        self.detection.passages.last().copied().flatten().map(|p| p.time)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RunProblem {
    Gpx(GpxError),
    UnknownVariation(String),
    BadPassageTime(String),
}

impl std::fmt::Display for RunProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunProblem::Gpx(error) => error.fmt(f),
            RunProblem::UnknownVariation(code) => write!(f, "変化 {code} はこのコースにありません"),
            RunProblem::BadPassageTime(time) => write!(f, "通過の時刻 {time} が読めません"),
        }
    }
}

pub type RunLeg = (usize, usize);

pub type ComparedLeg = (String, Vec<RunLeg>, LegComparison);

#[derive(Clone, Debug, PartialEq)]
pub struct Analysis {
    pub course: PublishedCourse,
    pub frame: MapFrame,
    pub settings: AnalysisSettings,
    pub runs: Vec<Result<RunAnalysis, (String, RunProblem)>>,
    pub comparisons: Vec<ComparedLeg>,
    pub speed_factors: Vec<Option<f64>>,
    pub map: Option<MapAnalysis>,
}

pub fn analyze(course: &PublishedCourse, runs: &[RunInput], settings: &AnalysisSettings) -> Result<Analysis, AnalysisError> {
    analyze_on_map(course, None, runs, settings)
}

pub fn analyze_on_map(
    course: &PublishedCourse,
    map: Option<&MapFeatures>,
    runs: &[RunInput],
    settings: &AnalysisSettings,
) -> Result<Analysis, AnalysisError> {
    analyze_with(course, map, runs, settings, MapUse::RoutesAndKnownControls)
}

pub fn analyze_sequence(
    course: &PublishedCourse,
    map: Option<&MapFeatures>,
    runs: &[RunInput],
    settings: &AnalysisSettings,
) -> Result<Analysis, AnalysisError> {
    analyze_with(course, map, runs, settings, MapUse::KnownControlsOnly)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MapUse {
    RoutesAndKnownControls,
    KnownControlsOnly,
}

fn analyze_with(
    course: &PublishedCourse,
    map: Option<&MapFeatures>,
    runs: &[RunInput],
    settings: &AnalysisSettings,
    map_use: MapUse,
) -> Result<Analysis, AnalysisError> {
    if let Some(map) = map {
        settings.map.check().map_err(AnalysisError::MapSettings)?;
        map.check().map_err(AnalysisError::ContourInterval)?;
    }
    if let Some((run, value)) = runs
        .iter()
        .enumerate()
        .find_map(|(run, input)| input.reference_speed_mps.filter(|speed| !(speed.is_finite() && *speed > 0.0)).map(|value| (run, value)))
    {
        return Err(AnalysisError::ReferenceSpeed { run, value });
    }
    if let Some((run, value)) = runs
        .iter()
        .enumerate()
        .find_map(|(run, input)| input.pace_factor.filter(|pace| !(pace.is_finite() && *pace > 0.0)).map(|value| (run, value)))
    {
        return Err(AnalysisError::PaceFactor { run, value });
    }
    let original_variations = course.variations.len();
    let frame = MapFrame::new(&course.georeference).map_err(AnalysisError::Georeference)?;
    let extras: Vec<Vec<KnownControl>> =
        runs.iter().enumerate().map(|(run, input)| extra_known(input, map, &frame).map_err(|course| AnalysisError::OtherCourseGeoreference { run, course })).collect::<Result<_, _>>()?;
    let (course, plans) = with_plans(course, runs, &extras, &frame);
    let course = &course;
    let positions: Vec<CoursePoint> = course
        .controls
        .iter()
        .map(|control| CoursePoint { role: control.role, position: frame.from_paper(control.map.point()) })
        .collect();
    let mut analyzed: Vec<Result<RunAnalysis, (String, RunProblem)>> = runs
        .iter()
        .zip(plans)
        .zip(&extras)
        .map(|((input, (plan, forced)), extra)| {
            let mut run =
                analyze_run(course, &positions, &frame, input, (forced, original_variations), extra, settings).map_err(|problem| (input.name.clone(), problem))?;
            run.plan = plan;
            Ok(run)
        })
        .collect();
    let map = map
        .filter(|_| map_use == MapUse::RoutesAndKnownControls)
        .map(|features| map_analysis(course, &positions, &Terrain::with_height_traces(features, &frame, &height_traces(&mut analyzed)), &settings.map))
        .transpose()?;
    let runs: Vec<_> = analyzed
        .into_iter()
        .zip(runs)
        .map(|(analyzed, input)| {
            let mut run = analyzed?;
            if let Some(map) = &map {
                read_routes(&mut run, course, &positions, map, input.reference_speed_mps, settings);
            }
            judge_run(&mut run, course, &positions, &frame, map.as_ref(), input.pace_factor, settings);
            Ok(run)
        })
        .collect();
    let mut analysis =
        Analysis { course: course.clone(), frame, settings: *settings, runs, comparisons: Vec::new(), speed_factors: Vec::new(), map };
    analysis.compare_runs();
    Ok(analysis)
}

/// 走りのプランの具合と、走りを決め打ちするプランの variation
type PlanForRun = (Option<RunPlan>, Option<usize>);

/// 確かめた並びのあるプランごとに、コースに無いコントロールと並びの変化を足したコースを作る
fn with_plans(course: &PublishedCourse, runs: &[RunInput], extras: &[Vec<KnownControl>], frame: &MapFrame) -> (PublishedCourse, Vec<PlanForRun>) {
    let mut course = course.clone();
    let first_added = course.variations.len();
    let plans = runs
        .iter()
        .zip(extras)
        .map(|(input, extra)| {
            let Some(plan) = &input.plan else { return (None, None) };
            let mut state = RunPlan { plan: plan.clone(), usable: true, sequence_confirmed: false, warnings: Vec::new() };
            if let Err(problem) = plan.check_schema() {
                state.usable = false;
                state.warnings.push(problem);
                return (Some(state), None);
            }
            if plan.sequence.is_empty() {
                state.warnings.push("プランに確かめた並び（sequence）が無いので、区間はプラン待ちにします".into());
                return (Some(state), None);
            }
            let mut trial = course.clone();
            let placed: Vec<(String, MapPoint)> = extra.iter().map(|k| (k.code.clone(), paper_point(frame, k.position))).collect();
            match plan.resolve_sequence_with(&mut trial, &placed) {
                Ok(sequence) => {
                    course = trial;
                    state.sequence_confirmed = true;
                    let variation = add_sequence(&mut course, sequence, first_added);
                    (Some(state), Some(variation))
                }
                Err(problem) => {
                    state.warnings.push(problem);
                    (Some(state), None)
                }
            }
        })
        .collect();
    (course, plans)
}

fn paper_point(frame: &MapFrame, xy: Xy) -> MapPoint {
    let paper = frame.to_paper(xy);
    MapPoint::new(paper.x, paper.y)
}

/// 地図に刷られたコントロールの記号（記号は m1、m2 …）と、走りに足したほかのコースのコントロール。座標設定の縮退したコースはその番号を返す
fn extra_known(input: &RunInput, map: Option<&MapFeatures>, frame: &MapFrame) -> Result<Vec<KnownControl>, usize> {
    let mut extra: Vec<KnownControl> = map
        .into_iter()
        .flat_map(|features| &features.controls)
        .enumerate()
        .map(|(index, at)| KnownControl { code: format!("m{}", index + 1), position: frame.from_paper(at.point()), source: KnownSource::Map })
        .collect();
    for (index, other) in input.other_courses.iter().enumerate() {
        let other_frame = MapFrame::new(&other.georeference).map_err(|_| index)?;
        extra.extend(other.controls.iter().filter(|control| control.role == ControlRole::Control).map(|control| KnownControl {
            code: control.code.clone(),
            position: frame.from_geographic(other_frame.to_geographic(other_frame.from_paper(control.map.point()))),
            source: KnownSource::OtherCourse,
        }));
    }
    Ok(extra)
}

/// 標高を手がかりに使う走りの (位置, 標高)。使ったかどうかを走りに書き込む
fn height_traces(runs: &mut [Result<RunAnalysis, (String, RunProblem)>]) -> Vec<Vec<(Xy, f64)>> {
    let mut traces = Vec::new();
    for run in runs.iter_mut().flatten() {
        let Some(elevation) = &mut run.elevation else { continue };
        let trace: Vec<(Xy, f64)> =
            run.track.smoothed.iter().zip(&run.track.samples).filter_map(|(at, sample)| sample.elevation.map(|elevation| (*at, elevation))).collect();
        if elevation.barometric && trace.len() >= 2 {
            elevation.clue = true;
            traces.push(trace);
        }
    }
    traces
}

fn map_analysis(course: &PublishedCourse, positions: &[CoursePoint], terrain: &Terrain, settings: &MapSettings) -> Result<MapAnalysis, AnalysisError> {
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for variation in &course.variations {
        for pair in variation.sequence.windows(2) {
            if !pairs.contains(&(pair[0], pair[1])) {
                pairs.push((pair[0], pair[1]));
            }
        }
    }
    let used = || pairs.iter().flat_map(|(a, b)| [positions[*a].position, positions[*b].position]);
    let margin = Xy::new(settings.grid_margin_m, settings.grid_margin_m);
    let min = used().fold(Xy::new(f64::INFINITY, f64::INFINITY), |m, p| Xy::new(m.x.min(p.x), m.y.min(p.y))) - margin;
    let max = used().fold(Xy::new(f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| Xy::new(m.x.max(p.x), m.y.max(p.y))) + margin;
    if CostGrid::cell_count(min, max, settings.grid_cell_m) > MAX_GRID_CELLS {
        let (field, value) = if CostGrid::cell_count(min + margin, max - margin, settings.grid_cell_m) > MAX_GRID_CELLS {
            ("gridCellM", settings.grid_cell_m)
        } else {
            ("gridMarginM", settings.grid_margin_m)
        };
        return Err(AnalysisError::MapSettings(MapSettingsProblem { field, value }));
    }
    let grid = CostGrid::build(terrain, &settings.cost, min, max, settings.grid_cell_m);
    let candidate = &settings.candidates;
    let paths_model = candidate.paths_model(&settings.cost);
    let low_climb_model = candidate.low_climb_model(&settings.cost);
    let paths_grid = CostGrid::build(terrain, &paths_model, min, max, settings.grid_cell_m);
    let low_climb_grid = CostGrid::build(terrain, &low_climb_model, min, max, settings.grid_cell_m);
    let legs = pairs
        .into_iter()
        .map(|(from, to)| {
            let line = [positions[from].position, positions[to].position].map(|p| terrain.open_point_near(p, PLAN_END_LIMIT_M).unwrap_or(p));
            let straight = profile(terrain, &settings.cost, &line);
            let straight_blocked = terrain.crosses_impassable(&line);
            let found = grid
                .easiest_route(line[0], line[1])
                .filter(|route| !terrain.crosses_impassable(route))
                .map(|route| {
                    let found = profile(terrain, &settings.cost, &route);
                    (route, found)
                });
            let easiest = match found {
                Some((route, found)) if straight_blocked || found.equivalent_m < straight.equivalent_m => Some((route, found)),
                _ if straight_blocked => None,
                _ => Some((line.to_vec(), straight)),
            };
            let candidates = match &easiest {
                Some((easiest_line, _)) => {
                    let (a, b) = (line[0], line[1]);
                    let mut found = vec![(CandidateKind::Easiest, easiest_line.clone())];
                    found.extend(found_line(terrain, &paths_model, paths_grid.easiest_route(a, b), a, b).map(|l| (CandidateKind::Paths, l)));
                    found.extend(found_line(terrain, &low_climb_model, low_climb_grid.easiest_route(a, b), a, b).map(|l| (CandidateKind::LowClimb, l)));
                    let straight_grid = straight_route(terrain, &settings.cost, candidate, a, b, settings.grid_cell_m, settings.grid_margin_m);
                    found.extend(found_line(terrain, &settings.cost, straight_grid, a, b).map(|l| (CandidateKind::Straight, l)));
                    choose(found, terrain, &settings.cost, candidate, a.distance(b))
                }
                None => Vec::new(),
            };
            CourseLeg { from, to, straight, straight_blocked, easiest, candidates }
        })
        .collect();
    Ok(MapAnalysis { terrain: terrain.clone(), legs })
}

fn read_routes(
    run: &mut RunAnalysis,
    course: &PublishedCourse,
    positions: &[CoursePoint],
    map: &MapAnalysis,
    reference_speed_mps: Option<f64>,
    settings: &AnalysisSettings,
) {
    let sequence = &course.variations[run.variation].sequence;
    let map_settings = &settings.map;
    run.routes = run
        .legs
        .iter()
        .enumerate()
        .map(|(leg, facts)| {
            let facts = facts.as_ref()?;
            let (start_time, end_time) = (run.detection.passages[leg]?.time, run.detection.passages[leg + 1]?.time);
            let (from, to) = (positions[sequence[leg]].position, positions[sequence[leg + 1]].position);
            let course_leg = map.leg(sequence[leg], sequence[leg + 1]);
            let place = LegPlace {
                terrain: &map.terrain,
                model: &map_settings.cost,
                thresholds: &map_settings.causes,
                from,
                to,
                start_time,
                end_time,
                easiest: course_leg.and_then(|l| l.easiest.as_ref()).map(|(line, _)| line.as_slice()),
            };
            let mut line = vec![from];
            line.extend(track_between(&run.track, start_time, end_time, map_settings.causes.thinning_m));
            line.push(to);
            Some(LegRoute {
                actual: profile(&map.terrain, &map_settings.cost, &line),
                terrain: terrain_facts(&map.terrain, &run.track, start_time, end_time),
                diagnoses: facts.episodes.iter().map(|episode| diagnose(&place, &run.track, episode, settings.legs.window_s)).collect(),
            })
        })
        .collect();
    run.reference_speed = match reference_speed_mps {
        Some(speed) => Some((speed, ReferenceSpeedSource::Given)),
        None => estimated_reference_speed(run, map_settings.reference_leg_min_m).map(|speed| (speed, ReferenceSpeedSource::Estimated)),
    };
}

fn estimated_reference_speed(run: &RunAnalysis, min_leg_m: f64) -> Option<f64> {
    let mut speeds: Vec<f64> = run
        .legs
        .iter()
        .zip(&run.routes)
        .filter_map(|(facts, route)| Some((facts.as_ref()?, route.as_ref()?)))
        .filter(|(facts, _)| facts.straight_distance_m >= min_leg_m)
        .map(|(facts, route)| route.actual.equivalent_m / facts.time_s.max(1.0))
        .collect();
    speeds.sort_by(f64::total_cmp);
    speeds.get(speeds.len() * 3 / 4).copied()
}

fn analyze_run(
    course: &PublishedCourse,
    positions: &[CoursePoint],
    frame: &MapFrame,
    input: &RunInput,
    (forced, original_variations): (Option<usize>, usize),
    extra: &[KnownControl],
    settings: &AnalysisSettings,
) -> Result<RunAnalysis, RunProblem> {
    let gpx = parse_gpx(&input.gpx).map_err(RunProblem::Gpx)?;
    let mut timed_elevations: Vec<(f64, f64)> = gpx.points.iter().filter_map(|p| Some((p.time?, p.elevation?))).collect();
    timed_elevations.sort_by(|a, b| a.0.total_cmp(&b.0));
    let elevations: Vec<f64> = timed_elevations.iter().map(|(_, e)| *e).collect();
    let elevation = (!elevations.is_empty()).then(|| match input.barometric_elevation {
        Some(barometric) => ElevationUse { barometric, source: BarometricSource::Given, clue: false },
        None => ElevationUse { barometric: looks_barometric(&elevations, &settings.barometric), source: BarometricSource::Judged, clue: false },
    });
    let mut raw_times: Vec<f64> = gpx.points.iter().filter_map(|p| p.time).collect();
    raw_times.sort_by(f64::total_cmp);
    raw_times.dedup();
    let gaps: Vec<f64> = raw_times.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let recording_interval_s = (!gaps.is_empty()).then(|| median(&gaps));
    let track = Track::prepare(&gpx, frame, &settings.track).map_err(RunProblem::Gpx)?;
    let fixed: Vec<(usize, f64)> = input
        .passages
        .iter()
        .map(|p| parse_iso8601(&p.time).map(|time| (p.index, time)).ok_or_else(|| RunProblem::BadPassageTime(p.time.clone())))
        .collect::<Result<_, _>>()?;
    let candidates: Vec<usize> = match (forced, &input.variation) {
        (Some(variation), _) => vec![variation],
        (None, Some(code)) => vec![course
            .variations
            .iter()
            .take(original_variations)
            .position(|v| &v.code == code)
            .ok_or_else(|| RunProblem::UnknownVariation(code.clone()))?],
        (None, None) => (0..original_variations).collect(),
    };
    let manual_offset = input.offset.map(|o| Xy::new(o.right_m, o.up_m));

    let mut best: Option<(usize, Xy, OffsetSource, Detection)> = None;
    for variation in candidates {
        let points: Vec<CoursePoint> = course.variations[variation].sequence.iter().map(|i| positions[*i]).collect();
        let fixed: Vec<(usize, f64)> = fixed.iter().copied().filter(|(index, _)| *index < points.len()).collect();
        let (offset, source) = match manual_offset {
            Some(offset) => (offset, OffsetSource::Manual),
            None => align(&points, &track, settings, &fixed),
        };
        let detection = detect(&points, &track.shifted(offset), &settings.passage, &fixed);
        if best.as_ref().is_none_or(|(_, _, _, b)| detection.cost < b.cost) {
            best = Some((variation, offset, source, detection));
        }
    }
    let (variation, offset, offset_source, detection) = best.expect("a course has at least one variation");
    let track = track.shifted(offset);
    let sequence = &course.variations[variation].sequence;
    let legs = sequence
        .windows(2)
        .zip(detection.passages.windows(2))
        .map(|(pair, passages)| {
            let (a, b) = (passages[0]?, passages[1]?);
            let span = LegSpan { from: positions[pair[0]].position, to: positions[pair[1]].position, start_time: a.time, end_time: b.time };
            Some(leg_facts(&track, &span, &settings.legs))
        })
        .collect();
    let routes = vec![None; sequence.len() - 1];
    let course_known: Vec<(String, Xy)> = course.controls.iter().zip(positions).map(|(control, point)| (control.code.clone(), point.position)).collect();
    let known = known_controls(&course_known, extra.iter().cloned(), settings.proposal.same_control_m);
    let proposal = propose(&track, &known, &settings.proposal);
    Ok(RunAnalysis {
        name: input.name.clone(),
        track,
        variation,
        offset,
        offset_source,
        detection,
        legs,
        routes,
        reference_speed: None,
        recording_interval_s,
        proposal,
        elevation,
        plan: None,
        judgment: None,
    })
}

/// 各区間をプランと比べる。プランの無い区間は最も走りやすいルート（地図が無ければ直線）を遅れと速さの係数のためだけに使う
fn judge_run(
    run: &mut RunAnalysis,
    course: &PublishedCourse,
    positions: &[CoursePoint],
    frame: &MapFrame,
    map: Option<&MapAnalysis>,
    given_pace: Option<f64>,
    settings: &AnalysisSettings,
) {
    let sequence = course.variations[run.variation].sequence.clone();
    let code = |index: usize| course.controls[index].code.as_str();
    let mut seen: Vec<(usize, usize)> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let references: Vec<Result<(Vec<Xy>, crate::plan::PlanMeta), PendingReason>> = sequence
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let occurrence = seen.iter().filter(|p| **p == (a, b)).count();
            seen.push((a, b));
            let Some(state) = &run.plan else { return Err(PendingReason::NoPlan) };
            if !(state.usable && state.sequence_confirmed) {
                return Err(PendingReason::SequenceUnconfirmed);
            }
            let matching: Vec<_> = state.plan.legs.iter().filter(|leg| leg.from == code(a) && leg.to == code(b)).collect();
            let leg = matching.get(occurrence).or(matching.last()).ok_or(PendingReason::NoPlan)?;
            leg.line(frame, positions[a].position, positions[b].position, PLAN_END_LIMIT_M)
                .map(|line| (line, leg.meta()))
                .map_err(|problem| {
                    if !warnings.contains(&problem) {
                        warnings.push(problem);
                    }
                    PendingReason::PlanRejected
                })
        })
        .collect();
    if let Some(state) = &mut run.plan {
        state.warnings.extend(warnings);
    }
    let cost = |line: &[Xy]| match map {
        Some(map) => profile(&map.terrain, &settings.map.cost, line).equivalent_m,
        None => path_length(line),
    };
    let base_speed = run.reference_speed.map(|(speed, _)| speed).or_else(|| distance_speed(run, settings.map.reference_leg_min_m));
    let legs: Vec<Option<LegInput>> = run
        .legs
        .iter()
        .zip(references)
        .enumerate()
        .map(|(leg, (facts, reference))| {
            let facts = facts.as_ref()?;
            let (a, b) = (sequence[leg], sequence[leg + 1]);
            let (from, to) = (positions[a].position, positions[b].position);
            let easiest = map.and_then(|m| m.leg(a, b)).and_then(|l| l.easiest.as_ref()).map_or_else(|| vec![from, to], |(line, _)| line.clone());
            Some(LegInput {
                from,
                to,
                to_is_control: course.controls[b].role == ControlRole::Control,
                start_time: run.detection.passages[leg]?.time,
                end_time: run.detection.passages[leg + 1]?.time,
                facts,
                reference,
                easiest,
            })
        })
        .collect();
    let inputs = RunInputs {
        track: &run.track,
        legs,
        cost: &cost,
        base_speed_mps: base_speed,
        given_pace,
        recording_interval_s: run.recording_interval_s,
        settings: &settings.judge,
    };
    let judgment = judge(&inputs);
    run.judgment = Some(judgment);
}

/// 地図が無いときの基準の速さ。道のりを手間とみなす
fn distance_speed(run: &RunAnalysis, min_leg_m: f64) -> Option<f64> {
    let mut speeds: Vec<f64> =
        run.legs.iter().flatten().filter(|facts| facts.straight_distance_m >= min_leg_m).map(|facts| facts.run_distance_m / facts.time_s.max(1.0)).collect();
    speeds.sort_by(f64::total_cmp);
    speeds.get(speeds.len() * 3 / 4).copied()
}

/// 最初は広い半径で通過をざっくり拾ってずれを求め、直してから元の半径で拾い直す
fn align(points: &[CoursePoint], track: &Track, settings: &AnalysisSettings, fixed: &[(usize, f64)]) -> (Xy, OffsetSource) {
    let mut offset = Xy::default();
    let mut source = OffsetSource::None;
    for round in 0..settings.alignment_rounds {
        let mut passage = settings.passage;
        if round == 0 {
            passage.radius_m *= settings.first_round_radius_factor;
        }
        let shifted = track.shifted(offset);
        let detection = detect(points, &shifted, &passage, fixed);
        let Some(delta) = estimate_translation(points, &shifted, &detection.passages) else { break };
        let next = offset + delta;
        offset = if next.length() > settings.max_offset_m { next.scale(settings.max_offset_m / next.length()) } else { next };
        source = OffsetSource::Estimated;
        if delta.length() < 0.3 {
            break;
        }
    }
    (offset, source)
}

impl Analysis {
    pub fn leg_key(&self, run: &RunAnalysis, leg: usize) -> String {
        let sequence = &self.course.variations[run.variation].sequence;
        self.course.leg_key(sequence[leg], sequence[leg + 1])
    }

    /// 同じ走りで同じ区間を 2 度走ったら 2 度目に #2 を付ける
    pub fn leg_keys(&self, run: &RunAnalysis) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        (0..run.legs.len())
            .map(|leg| {
                let key = self.leg_key(run, leg);
                let count = seen.iter().filter(|k| **k == key).count();
                seen.push(key.clone());
                if count == 0 {
                    key
                } else {
                    format!("{key}#{}", count + 1)
                }
            })
            .collect()
    }

    fn compare_runs(&mut self) {
        let mut keys: Vec<String> = Vec::new();
        let mut entries: Vec<Vec<LegEntry>> = Vec::new();
        for (index, run) in self.runs.iter().enumerate() {
            let Ok(run) = run else { continue };
            for (leg, key) in self.leg_keys(run).into_iter().enumerate() {
                let Some(facts) = &run.legs[leg] else { continue };
                let passages = &run.detection.passages;
                let (start, end) = (passages[leg].unwrap().sample, passages[leg + 1].unwrap().sample);
                let entry = LegEntry { run: index, leg, time_s: facts.time_s, path: run.track.smoothed[start..=end.max(start)].to_vec() };
                match keys.iter().position(|k| *k == key) {
                    Some(position) => entries[position].push(entry),
                    None => {
                        keys.push(key);
                        entries.push(vec![entry]);
                    }
                }
            }
        }
        self.comparisons = keys
            .into_iter()
            .zip(entries)
            .filter(|(_, entries)| entries.len() >= 2)
            .filter_map(|(key, entries)| {
                let comparison = compare(&entries, &self.settings.comparison)?;
                Some((key, entries.iter().map(|e| (e.run, e.leg)).collect(), comparison))
            })
            .collect();
        self.speed_factors = (0..self.runs.len())
            .map(|run| {
                let ratios: Vec<f64> = self
                    .comparisons
                    .iter()
                    .filter_map(|(_, members, comparison)| {
                        let position = members.iter().position(|(r, _)| *r == run)?;
                        let (r, leg) = members[position];
                        let time = self.runs[r].as_ref().ok()?.legs[leg].as_ref()?.time_s;
                        Some(time / comparison.reference_s.max(1.0))
                    })
                    .collect();
                (!ratios.is_empty()).then(|| median(&ratios))
            })
            .collect();
    }

    /// その走りのその区間が、比べる相手の中でどうだったか
    pub fn leg_comparison(&self, run: usize, leg: usize) -> Option<(&[RunLeg], &LegComparison, usize)> {
        self.comparisons.iter().find_map(|(_, members, comparison)| {
            let position = members.iter().position(|m| *m == (run, leg))?;
            Some((members.as_slice(), comparison, position))
        })
    }

    pub fn run_name(&self, run: usize) -> &str {
        match &self.runs[run] {
            Ok(run) => &run.name,
            Err((name, _)) => name,
        }
    }
}
