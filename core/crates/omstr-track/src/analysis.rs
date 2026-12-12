use serde::{Deserialize, Serialize};

use crate::alignment::estimate_translation;
use crate::comparison::{compare, median, ComparisonSettings, LegComparison, LegEntry};
use crate::course::PublishedCourse;
use crate::frame::{MapFrame, DegenerateGeoreference};
use crate::geo::Xy;
use crate::gpx::{parse_gpx, GpxError};
use crate::legs::{leg_facts, LegFacts, LegSettings, LegSpan};
use crate::passage::{detect, CoursePoint, Detection, PassageSettings};
use crate::time::parse_iso8601;
use crate::track::{Track, TrackSettings};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalysisSettings {
    pub track: TrackSettings,
    pub passage: PassageSettings,
    pub legs: LegSettings,
    pub comparison: ComparisonSettings,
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
            alignment_rounds: 3,
            first_round_radius_factor: 2.0,
            max_offset_m: 40.0,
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
}

impl RunInput {
    pub fn new(name: impl Into<String>, gpx: impl Into<String>) -> RunInput {
        RunInput { name: name.into(), gpx: gpx.into(), offset: None, variation: None, passages: Vec::new() }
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
}

pub fn analyze(course: &PublishedCourse, runs: &[RunInput], settings: &AnalysisSettings) -> Result<Analysis, DegenerateGeoreference> {
    let frame = MapFrame::new(&course.georeference)?;
    let positions: Vec<CoursePoint> = course
        .controls
        .iter()
        .map(|control| CoursePoint { role: control.role, position: frame.from_paper(control.map.point()) })
        .collect();
    let runs: Vec<_> = runs
        .iter()
        .map(|input| analyze_run(course, &positions, &frame, input, settings).map_err(|problem| (input.name.clone(), problem)))
        .collect();
    let mut analysis = Analysis { course: course.clone(), frame, settings: *settings, runs, comparisons: Vec::new(), speed_factors: Vec::new() };
    analysis.compare_runs();
    Ok(analysis)
}

fn analyze_run(
    course: &PublishedCourse,
    positions: &[CoursePoint],
    frame: &MapFrame,
    input: &RunInput,
    settings: &AnalysisSettings,
) -> Result<RunAnalysis, RunProblem> {
    let gpx = parse_gpx(&input.gpx).map_err(RunProblem::Gpx)?;
    let track = Track::prepare(&gpx, frame, &settings.track).map_err(RunProblem::Gpx)?;
    let fixed: Vec<(usize, f64)> = input
        .passages
        .iter()
        .map(|p| parse_iso8601(&p.time).map(|time| (p.index, time)).ok_or_else(|| RunProblem::BadPassageTime(p.time.clone())))
        .collect::<Result<_, _>>()?;
    let candidates: Vec<usize> = match &input.variation {
        Some(code) => vec![course
            .variations
            .iter()
            .position(|v| &v.code == code)
            .ok_or_else(|| RunProblem::UnknownVariation(code.clone()))?],
        None => (0..course.variations.len()).collect(),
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
    Ok(RunAnalysis { name: input.name.clone(), track, variation, offset, offset_source, detection, legs })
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
