use crate::alignment::estimate_translation;
use crate::course::CourseDefinition;
use crate::geo::{LocalFrame, Xy};
use crate::json::Json;
use crate::legs::{leg_facts, Episode, LegFacts, LegSettings};
use crate::passage::{detect, CoursePoint, Passage, PassageSettings};
use crate::run::Run;
use crate::time::format_iso8601;

pub const SCHEMA: &str = "omstr-track/spike-1";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalysisSettings {
    pub passage: PassageSettings,
    pub legs: LegSettings,
    pub alignment_rounds: usize,
    pub max_offset_m: f64,
}

impl Default for AnalysisSettings {
    fn default() -> Self {
        AnalysisSettings {
            passage: PassageSettings::default(),
            legs: LegSettings::default(),
            alignment_rounds: 3,
            max_offset_m: 40.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunAnalysis {
    pub name: String,
    pub offset: Xy,
    pub passages: Vec<Option<Passage>>,
    pub legs: Vec<Option<LegFacts>>,
}

impl RunAnalysis {
    pub fn start_time(&self) -> Option<f64> {
        self.passages.first().copied().flatten().map(|p| p.time)
    }

    pub fn finish_time(&self) -> Option<f64> {
        self.passages.last().copied().flatten().map(|p| p.time)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Analysis {
    pub course: CourseDefinition,
    pub frame: LocalFrame,
    pub settings: AnalysisSettings,
    pub runs: Vec<RunAnalysis>,
}

pub fn analyze(course: &CourseDefinition, runs: &[Run], frame: LocalFrame, settings: AnalysisSettings) -> Analysis {
    let points: Vec<CoursePoint> = course
        .controls
        .iter()
        .map(|control| CoursePoint { role: control.role, position: frame.to_xy(control.position) })
        .collect();
    let runs = runs.iter().map(|run| analyze_run(&points, run, &settings)).collect();
    Analysis { course: course.clone(), frame, settings, runs }
}

fn analyze_run(points: &[CoursePoint], run: &Run, settings: &AnalysisSettings) -> RunAnalysis {
    let mut offset = Xy::default();
    for _ in 0..settings.alignment_rounds {
        let samples = run.shifted(offset);
        let passages = detect(points, &samples, &settings.passage);
        let Some(delta) = estimate_translation(points, &samples, &passages) else { break };
        let next = offset.add(delta);
        offset = if next.length() > settings.max_offset_m { next.scale(settings.max_offset_m / next.length()) } else { next };
        if delta.length() < 0.3 {
            break;
        }
    }
    let samples = run.shifted(offset);
    let passages = detect(points, &samples, &settings.passage);
    let legs = points
        .windows(2)
        .zip(passages.windows(2))
        .map(|(pair, passage_pair)| match (passage_pair[0], passage_pair[1]) {
            (Some(a), Some(b)) => Some(leg_facts(&samples, pair[0].position, pair[1].position, a.time, b.time, &settings.legs)),
            _ => None,
        })
        .collect();
    RunAnalysis { name: run.name.clone(), offset, passages, legs }
}

impl Analysis {
    fn leg_rankings(&self, leg: usize) -> Vec<(usize, f64)> {
        let mut times: Vec<(usize, f64)> = self
            .runs
            .iter()
            .enumerate()
            .filter_map(|(run, analysis)| analysis.legs[leg].as_ref().map(|facts| (run, facts.time_s)))
            .collect();
        times.sort_by(|a, b| a.1.total_cmp(&b.1));
        times
    }

    pub fn to_json(&self) -> Json {
        let leg_count = self.course.controls.len().saturating_sub(1);
        let rankings: Vec<Vec<(usize, f64)>> = (0..leg_count).map(|leg| self.leg_rankings(leg)).collect();
        let lat_lon = |xy: Xy| {
            let p = self.frame.to_lat_lon(xy);
            Json::object(vec![("lat", Json::rounded(p.lat, 6)), ("lon", Json::rounded(p.lon, 6))])
        };

        let controls = self
            .course
            .controls
            .iter()
            .map(|c| {
                Json::object(vec![
                    ("code", Json::Text(c.code.clone())),
                    ("role", Json::Text(c.role.name().to_string())),
                    ("lat", Json::rounded(c.position.lat, 6)),
                    ("lon", Json::rounded(c.position.lon, 6)),
                ])
            })
            .collect();

        let runs = self
            .runs
            .iter()
            .enumerate()
            .map(|(run_index, run)| {
                let origin = run.start_time();
                let elapsed = |time: f64| origin.map_or(Json::Null, |o| Json::rounded(time - o, 1));
                let passages = run
                    .passages
                    .iter()
                    .zip(&self.course.controls)
                    .map(|(passage, control)| {
                        Json::object(vec![
                            ("code", Json::Text(control.code.clone())),
                            ("elapsedS", passage.map_or(Json::Null, |p| elapsed(p.time))),
                            ("closestM", passage.map_or(Json::Null, |p| Json::rounded(p.distance_m, 1))),
                            (
                                "suspect",
                                Json::Bool(passage.is_none_or(|p| {
                                    control.role == crate::course::ControlRole::Control
                                        && p.distance_m > self.settings.passage.suspect_distance_m
                                })),
                            ),
                        ])
                    })
                    .collect();
                let legs = run
                    .legs
                    .iter()
                    .enumerate()
                    .map(|(leg, facts)| {
                        let from = &self.course.controls[leg].code;
                        let to = &self.course.controls[leg + 1].code;
                        let mut fields = vec![("from", Json::Text(from.clone())), ("to", Json::Text(to.clone()))];
                        let Some(facts) = facts else {
                            fields.push(("missing", Json::Bool(true)));
                            return Json::object(fields);
                        };
                        let rank = rankings[leg].iter().position(|(r, _)| *r == run_index);
                        let best = rankings[leg].first().map(|(_, t)| *t);
                        let episode = |e: &Episode, direction: bool| {
                            let mut fields = vec![
                                ("fromS", Json::rounded(e.from_s, 1)),
                                ("toS", Json::rounded(e.to_s, 1)),
                                ("estimatedLossS", Json::rounded(e.estimated_loss_s, 1)),
                                ("at", lat_lon(e.where_)),
                            ];
                            if direction {
                                fields.push(("meanOffDegrees", Json::rounded(e.mean_off_degrees, 0)));
                            } else {
                                fields.push(("minSpeedMps", Json::rounded(e.min_speed_mps, 2)));
                            }
                            Json::object(fields)
                        };
                        fields.extend([
                            ("timeS", Json::rounded(facts.time_s, 1)),
                            ("rank", rank.map_or(Json::Null, |r| Json::Number((r + 1) as f64))),
                            ("behindBestS", best.map_or(Json::Null, |b| Json::rounded(facts.time_s - b, 1))),
                            ("runDistanceM", Json::rounded(facts.run_distance_m, 0)),
                            ("straightDistanceM", Json::rounded(facts.straight_distance_m, 0)),
                            ("distanceRatio", Json::optional(facts.distance_ratio(), 2)),
                            ("speedMps", Json::rounded(facts.speed_mps, 2)),
                            ("cruiseSpeedMps", Json::rounded(facts.cruise_speed_mps, 2)),
                            ("maxLateralM", Json::rounded(facts.max_lateral_m, 0)),
                            ("ascentM", Json::optional(facts.ascent_m, 0)),
                            ("heartRateMean", Json::optional(facts.heart_rate_mean, 0)),
                            ("offDirection", Json::Array(facts.off_direction.iter().map(|e| episode(e, true)).collect())),
                            ("slowdowns", Json::Array(facts.slowdowns.iter().map(|e| episode(e, false)).collect())),
                        ]);
                        Json::object(fields)
                    })
                    .collect();
                Json::object(vec![
                    ("name", Json::Text(run.name.clone())),
                    ("startTime", run.start_time().map_or(Json::Null, |t| Json::Text(format_iso8601(t)))),
                    (
                        "totalS",
                        match (run.start_time(), run.finish_time()) {
                            (Some(s), Some(f)) => Json::rounded(f - s, 1),
                            _ => Json::Null,
                        },
                    ),
                    (
                        "alignment",
                        Json::object(vec![
                            ("kind", Json::Text("translation".to_string())),
                            ("eastM", Json::rounded(run.offset.x, 1)),
                            ("northM", Json::rounded(run.offset.y, 1)),
                        ]),
                    ),
                    ("passages", Json::Array(passages)),
                    ("legs", Json::Array(legs)),
                ])
            })
            .collect();

        let leg_summary = (0..leg_count)
            .map(|leg| {
                let best = rankings[leg].first();
                Json::object(vec![
                    ("from", Json::Text(self.course.controls[leg].code.clone())),
                    ("to", Json::Text(self.course.controls[leg + 1].code.clone())),
                    ("runs", Json::Number(rankings[leg].len() as f64)),
                    ("bestS", best.map_or(Json::Null, |(_, t)| Json::rounded(*t, 1))),
                    ("bestRun", best.map_or(Json::Null, |(r, _)| Json::Text(self.runs[*r].name.clone()))),
                ])
            })
            .collect();

        Json::object(vec![
            ("schema", Json::Text(SCHEMA.to_string())),
            (
                "course",
                Json::object(vec![
                    ("name", Json::Text(self.course.name.clone())),
                    ("radiusM", Json::rounded(self.settings.passage.radius_m, 1)),
                    ("controls", Json::Array(controls)),
                ]),
            ),
            ("runs", Json::Array(runs)),
            ("legSummary", Json::Array(leg_summary)),
        ])
    }
}
