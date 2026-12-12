use crate::alignment::estimate_translation;
use crate::course::CourseDefinition;
use crate::geo::{LocalFrame, Xy};
use crate::json::Json;
use crate::legs::{leg_facts, Episode, LegFacts, LegInput, LegSettings};
use crate::passage::{detect, CoursePoint, Passage, PassageSettings};
use crate::run::Run;
use crate::terrain::{Terrain, Vegetation};
use crate::time::format_iso8601;

pub const SCHEMA: &str = "omstr-track/spike-2";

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
    /// 植生ごとの速さを比べる基準。走りやすい森（地図の白）での、この人の平均の速さ
    pub fn forest_speed_mps(&self) -> Option<f64> {
        let (time, distance) = self
            .legs
            .iter()
            .flatten()
            .filter_map(|leg| leg.terrain.as_ref())
            .flat_map(|terrain| terrain.vegetation.iter())
            .filter(|(class, _)| *class == Vegetation::Forest)
            .fold((0.0, 0.0), |(t, d), (_, share)| (t + share.time_s, d + share.distance_m));
        (time > 30.0).then(|| distance / time)
    }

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
    pub terrain: Option<Terrain>,
}

pub fn analyze(
    course: &CourseDefinition,
    runs: &[Run],
    frame: LocalFrame,
    terrain: Option<Terrain>,
    settings: AnalysisSettings,
) -> Analysis {
    let points: Vec<CoursePoint> = course
        .controls
        .iter()
        .map(|control| CoursePoint { role: control.role, position: frame.to_xy(control.position) })
        .collect();
    let runs = runs.iter().map(|run| analyze_run(&points, run, terrain.as_ref(), &settings)).collect();
    Analysis { course: course.clone(), frame, settings, runs, terrain }
}

fn analyze_run(points: &[CoursePoint], run: &Run, terrain: Option<&Terrain>, settings: &AnalysisSettings) -> RunAnalysis {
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
            (Some(a), Some(b)) => Some(leg_facts(
                &LegInput {
                    samples: &samples,
                    from: pair[0].position,
                    to: pair[1].position,
                    start_time: a.time,
                    end_time: b.time,
                    terrain,
                },
                &settings.legs,
            )),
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

    fn best_attack(&self, leg: usize) -> Option<f64> {
        self.runs
            .iter()
            .filter_map(|run| run.legs[leg].as_ref()?.attack.map(|a| a.time_s))
            .min_by(f64::total_cmp)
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
                let forest_speed = run.forest_speed_mps();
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
                            if let Some(class) = e.vegetation {
                                fields.push(("vegetation", Json::Text(class.name().to_string())));
                            }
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
                            (
                                "turning",
                                facts.turning.map_or(Json::Null, |t| {
                                    Json::object(vec![
                                        ("per100mDegrees", Json::rounded(t.per_100m_degrees, 0)),
                                        ("reversals", Json::Number(t.reversals as f64)),
                                    ])
                                }),
                            ),
                            (
                                "exit",
                                facts.exit.map_or(Json::Null, |x| {
                                    Json::object(vec![
                                        ("offStraightDegrees", Json::rounded(x.off_straight_degrees, 0)),
                                        ("offRouteDegrees", Json::rounded(x.off_route_degrees, 0)),
                                        ("suspect", Json::Bool(x.suspect())),
                                    ])
                                }),
                            ),
                            (
                                "attack",
                                facts.attack.map_or(Json::Null, |a| {
                                    Json::object(vec![
                                        ("timeS", Json::rounded(a.time_s, 1)),
                                        ("behindBestS", self.best_attack(leg).map_or(Json::Null, |b| Json::rounded(a.time_s - b, 1))),
                                        ("entryOffDegrees", Json::rounded(a.entry_off_degrees, 0)),
                                        ("turningDegrees", Json::rounded(a.turning_degrees, 0)),
                                        ("pathM", Json::rounded(a.path_m, 0)),
                                    ])
                                }),
                            ),
                            (
                                "terrain",
                                facts.terrain.as_ref().map_or(Json::Null, |t| {
                                    let vegetation = t
                                        .vegetation
                                        .iter()
                                        .map(|(class, share)| {
                                            let speed = share.distance_m / share.time_s.max(1.0);
                                            Json::object(vec![
                                                ("class", Json::Text(class.name().to_string())),
                                                ("timeS", Json::rounded(share.time_s, 0)),
                                                ("distanceM", Json::rounded(share.distance_m, 0)),
                                                ("speedMps", Json::rounded(speed, 2)),
                                                ("speedVsForest", forest_speed.map_or(Json::Null, |f| Json::rounded(speed / f, 2))),
                                            ])
                                        })
                                        .collect();
                                    Json::object(vec![
                                        ("climbM", Json::optional(t.climb_m, 0)),
                                        ("descentM", Json::optional(t.descent_m, 0)),
                                        ("contourCrossings", Json::Number(t.contour_crossings as f64)),
                                        ("vegetation", Json::Array(vegetation)),
                                    ])
                                }),
                            ),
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
                    (
                        "map",
                        self.terrain.as_ref().map_or(Json::Null, |t| {
                            Json::object(vec![
                                ("contourIntervalM", Json::rounded(t.contour_interval_m, 1)),
                                ("contours", Json::Number(t.contour_count() as f64)),
                                ("vegetationAreas", Json::Number(t.area_count() as f64)),
                            ])
                        }),
                    ),
                    ("controls", Json::Array(controls)),
                ]),
            ),
            ("runs", Json::Array(runs)),
            ("legSummary", Json::Array(leg_summary)),
        ])
    }
}
