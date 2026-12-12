use crate::alignment::estimate_translation;
use crate::causes::{diagnose_direction, diagnose_slowdown, track_between, Cause, Diagnosis, Evidence, THRESHOLDS, VOCABULARY};
use crate::course::CourseDefinition;
use crate::geo::{LocalFrame, Xy};
use crate::json::Json;
use crate::legs::{leg_facts, Episode, LegFacts, LegInput, LegSettings};
use crate::passage::{detect, CoursePoint, Passage, PassageSettings};
use crate::route::{profile, CostGrid, CostModel, RouteProfile};
use crate::run::Run;
use crate::terrain::{Terrain, Vegetation};
use crate::time::format_iso8601;

pub const SCHEMA: &str = "omstr-track/spike-3";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalysisSettings {
    pub passage: PassageSettings,
    pub legs: LegSettings,
    pub alignment_rounds: usize,
    pub max_offset_m: f64,
    pub cost: CostModel,
    pub grid_cell_m: f64,
    pub grid_margin_m: f64,
}

impl Default for AnalysisSettings {
    fn default() -> Self {
        AnalysisSettings {
            passage: PassageSettings::default(),
            legs: LegSettings::default(),
            alignment_rounds: 3,
            max_offset_m: 40.0,
            cost: CostModel::default(),
            grid_cell_m: 5.0,
            grid_margin_m: 300.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunAnalysis {
    pub name: String,
    pub offset: Xy,
    pub passages: Vec<Option<Passage>>,
    pub legs: Vec<Option<LegFacts>>,
    pub routes: Vec<Option<LegRoute>>,
}

/// 地図と比べた区間の読み。地図が無いときは作らない
#[derive(Clone, Debug, PartialEq)]
pub struct LegRoute {
    pub actual: RouteProfile,
    pub off_direction: Vec<Diagnosis>,
    pub slowdowns: Vec<Diagnosis>,
}

/// 区間そのものの比べる相手（走った人によらない）
#[derive(Clone, Debug, PartialEq)]
pub struct LegBaseline {
    pub straight: RouteProfile,
    pub easiest: Option<(Vec<Xy>, RouteProfile)>,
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

    /// 森の平地に直した速さの、区間ごとの値の上から 4 分の 1。ミスの少ない区間の走りを基準にする
    pub fn reference_speed_mps(&self) -> Option<f64> {
        let mut speeds: Vec<f64> = self
            .legs
            .iter()
            .zip(&self.routes)
            .filter_map(|(facts, route)| Some((facts.as_ref()?, route.as_ref()?)))
            .filter(|(facts, _)| facts.straight_distance_m >= 80.0)
            .map(|(facts, route)| route.actual.equivalent_m / facts.time_s.max(1.0))
            .collect();
        speeds.sort_by(f64::total_cmp);
        speeds.get(speeds.len() * 3 / 4).or(speeds.last()).copied()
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
    pub baselines: Vec<Option<LegBaseline>>,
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
    let baselines = baselines(&points, terrain.as_ref(), &settings);
    let runs = runs.iter().map(|run| analyze_run(&points, run, terrain.as_ref(), &baselines, &settings)).collect();
    Analysis { course: course.clone(), frame, settings, runs, terrain, baselines }
}

fn baselines(points: &[CoursePoint], terrain: Option<&Terrain>, settings: &AnalysisSettings) -> Vec<Option<LegBaseline>> {
    let Some(terrain) = terrain else { return vec![None; points.len().saturating_sub(1)] };
    let margin = Xy::new(settings.grid_margin_m, settings.grid_margin_m);
    let min = points.iter().fold(Xy::new(f64::INFINITY, f64::INFINITY), |m, p| Xy::new(m.x.min(p.position.x), m.y.min(p.position.y)));
    let max = points.iter().fold(Xy::new(f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| Xy::new(m.x.max(p.position.x), m.y.max(p.position.y)));
    let grid = CostGrid::build(terrain, &settings.cost, min.sub(margin), max.add(margin), settings.grid_cell_m);
    points
        .windows(2)
        .map(|pair| {
            let (from, to) = (pair[0].position, pair[1].position);
            let straight = profile(terrain, &settings.cost, &[from, to]);
            let easiest = grid.easiest_route(from, to).map(|line| {
                let easiest = profile(terrain, &settings.cost, &line);
                (line, easiest)
            });
            Some(LegBaseline { straight, easiest })
        })
        .collect()
}

fn analyze_run(
    points: &[CoursePoint],
    run: &Run,
    terrain: Option<&Terrain>,
    baselines: &[Option<LegBaseline>],
    settings: &AnalysisSettings,
) -> RunAnalysis {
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
    let legs: Vec<Option<LegFacts>> = points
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
    let routes = legs
        .iter()
        .enumerate()
        .map(|(leg, facts)| {
            let (terrain, facts) = (terrain?, facts.as_ref()?);
            let (start, end) = (passages[leg]?.time, passages[leg + 1]?.time);
            let easiest = baselines[leg].as_ref().and_then(|b| b.easiest.as_ref()).map(|(line, _)| line.as_slice());
            let target = points[leg + 1].position;
            let cost = &settings.cost;
            Some(LegRoute {
                actual: profile(terrain, cost, &with_ends(points[leg].position, track_between(&samples, start, end), target)),
                off_direction: facts
                    .off_direction
                    .iter()
                    .map(|e| diagnose_direction(terrain, cost, &samples, start, e, target, easiest))
                    .collect(),
                slowdowns: facts.slowdowns.iter().map(|e| diagnose_slowdown(terrain, cost, &samples, start, e)).collect(),
            })
        })
        .collect();
    RunAnalysis { name: run.name.clone(), offset, passages, legs, routes }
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
                let reference_speed = run.reference_speed_mps();
                let legs = run
                    .legs
                    .iter()
                    .enumerate()
                    .map(|(leg, facts)| {
                        let from = &self.course.controls[leg].code;
                        let to = &self.course.controls[leg + 1].code;
                        let mut fields = vec![
                            ("legKey", Json::Text(leg_key(from, to))),
                            ("from", Json::Text(from.clone())),
                            ("to", Json::Text(to.clone())),
                        ];
                        let Some(facts) = facts else {
                            fields.push(("missing", Json::Bool(true)));
                            return Json::object(fields);
                        };
                        let rank = rankings[leg].iter().position(|(r, _)| *r == run_index);
                        let best = rankings[leg].first().map(|(_, t)| *t);
                        let route = run.routes[leg].as_ref();
                        let episode = |e: &Episode, direction: bool, diagnosis: Option<&Diagnosis>| {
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
                            if let Some(diagnosis) = diagnosis {
                                fields.push(("causes", Json::Array(diagnosis.causes.iter().map(|c| Json::Text(c.name().to_string())).collect())));
                                fields.push(("evidence", evidence_json(&diagnosis.evidence)));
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
                            (
                                "offDirection",
                                Json::Array(
                                    facts
                                        .off_direction
                                        .iter()
                                        .enumerate()
                                        .map(|(i, e)| episode(e, true, route.and_then(|r| r.off_direction.get(i))))
                                        .collect(),
                                ),
                            ),
                            (
                                "slowdowns",
                                Json::Array(
                                    facts
                                        .slowdowns
                                        .iter()
                                        .enumerate()
                                        .map(|(i, e)| episode(e, false, route.and_then(|r| r.slowdowns.get(i))))
                                        .collect(),
                                ),
                            ),
                            ("route", route_json(route, self.baselines[leg].as_ref(), facts.time_s, reference_speed)),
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
                    ("referenceSpeedMps", Json::optional(reference_speed, 2)),
                    ("passages", Json::Array(passages)),
                    ("legs", Json::Array(legs)),
                ])
            })
            .collect();

        let leg_summary = (0..leg_count)
            .map(|leg| {
                let best = rankings[leg].first();
                Json::object(vec![
                    ("legKey", Json::Text(leg_key(&self.course.controls[leg].code, &self.course.controls[leg + 1].code))),
                    ("from", Json::Text(self.course.controls[leg].code.clone())),
                    ("to", Json::Text(self.course.controls[leg + 1].code.clone())),
                    ("runs", Json::Number(rankings[leg].len() as f64)),
                    ("bestS", best.map_or(Json::Null, |(_, t)| Json::rounded(*t, 1))),
                    ("bestRun", best.map_or(Json::Null, |(r, _)| Json::Text(self.runs[*r].name.clone()))),
                    (
                        "easiestRoute",
                        self.baselines[leg]
                            .as_ref()
                            .and_then(|b| b.easiest.as_ref())
                            .map_or(Json::Null, |(line, _)| Json::Array(line.iter().map(|p| lat_lon(*p)).collect())),
                    ),
                ])
            })
            .collect();

        Json::object(vec![
            ("schema", Json::Text(SCHEMA.to_string())),
            ("vocabulary", self.vocabulary_json()),
            ("findings", Json::Array(self.findings())),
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
                                ("paths", Json::Number(t.path_count() as f64)),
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

fn leg_key(from: &str, to: &str) -> String {
    format!("{from}-{to}")
}

impl Analysis {
    fn vocabulary_json(&self) -> Json {
        let t = &THRESHOLDS;
        let c = &self.settings.cost;
        Json::object(vec![
            ("version", Json::Text(VOCABULARY.to_string())),
            (
                "causes",
                Json::Array(
                    Cause::ALL
                        .iter()
                        .map(|cause| {
                            Json::object(vec![
                                ("name", Json::Text(cause.name().to_string())),
                                ("appliesTo", Json::Text(cause.applies_to().to_string())),
                                ("unexplainedByMap", Json::Bool(cause.unexplained())),
                                ("meaning", Json::Text(cause.meaning().to_string())),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "thresholds",
                Json::object(vec![
                    ("nearEasiestM", Json::rounded(t.near_easiest_m, 1)),
                    ("pathShare", Json::rounded(t.path_share, 2)),
                    ("roughShareGap", Json::rounded(t.rough_share_gap, 2)),
                    ("crossingGap", Json::Number(t.crossing_gap as f64)),
                    ("stopSpeedMps", Json::rounded(t.stop_speed_mps, 2)),
                    ("climbGradient", Json::rounded(t.climb_gradient, 2)),
                ]),
            ),
            (
                "cost",
                Json::object(vec![
                    ("open", Json::rounded(c.open, 2)),
                    ("forest", Json::rounded(c.forest, 2)),
                    ("slow", Json::rounded(c.slow, 2)),
                    ("walk", Json::rounded(c.walk, 2)),
                    ("fight", Json::rounded(c.fight, 2)),
                    ("path", Json::rounded(c.path, 2)),
                    ("climbPerM", Json::rounded(c.climb_per_m, 1)),
                ]),
            ),
        ])
    }

    /// 走り・区間・出来事ごとに一行。蓄積して他の走りと横並びで比べる用
    fn findings(&self) -> Vec<Json> {
        let mut rows = Vec::new();
        for run in &self.runs {
            for (leg, (facts, route)) in run.legs.iter().zip(&run.routes).enumerate() {
                let Some(facts) = facts else { continue };
                let key = leg_key(&self.course.controls[leg].code, &self.course.controls[leg + 1].code);
                let groups = [
                    ("off_direction", &facts.off_direction, route.as_ref().map(|r| &r.off_direction)),
                    ("slowdown", &facts.slowdowns, route.as_ref().map(|r| &r.slowdowns)),
                ];
                for (kind, episodes, diagnoses) in groups {
                    for (i, e) in episodes.iter().enumerate() {
                        let causes = diagnoses.and_then(|d| d.get(i)).map(|d| d.causes.clone()).unwrap_or_default();
                        rows.push(Json::object(vec![
                            ("run", Json::Text(run.name.clone())),
                            ("legKey", Json::Text(key.clone())),
                            ("kind", Json::Text(kind.to_string())),
                            ("index", Json::Number(i as f64)),
                            ("fromS", Json::rounded(e.from_s, 1)),
                            ("toS", Json::rounded(e.to_s, 1)),
                            ("estimatedLossS", Json::rounded(e.estimated_loss_s, 1)),
                            ("causes", Json::Array(causes.iter().map(|c| Json::Text(c.name().to_string())).collect())),
                            ("unexplainedByMap", Json::Bool(!causes.is_empty() && causes.iter().all(|c| c.unexplained()))),
                        ]));
                    }
                }
            }
        }
        rows
    }
}

fn profile_json(p: &RouteProfile) -> Json {
    Json::object(vec![
        ("distanceM", Json::rounded(p.distance_m, 0)),
        ("pathShare", Json::rounded(p.path_share(), 2)),
        ("roughShare", Json::rounded(p.rough_share(), 2)),
        ("openShare", Json::rounded(p.open_m / p.distance_m.max(1.0), 2)),
        ("contourCrossings", Json::Number(p.contour_crossings as f64)),
        ("equivalentM", Json::rounded(p.equivalent_m, 0)),
    ])
}

/// 遅れを、ルート選びの損（地図の上で遠回り・走りにくい所を選んだ）と、走り方の損（同じルートを基準の速さで走れなかった）に分ける
fn route_json(route: Option<&LegRoute>, baseline: Option<&LegBaseline>, time_s: f64, reference_speed: Option<f64>) -> Json {
    let Some(route) = route else { return Json::Null };
    let easiest = baseline.and_then(|b| b.easiest.as_ref()).map(|(_, p)| p);
    let expected = reference_speed.map(|v| route.actual.equivalent_m / v);
    let easiest_s = reference_speed.zip(easiest).map(|(v, e)| e.equivalent_m / v);
    Json::object(vec![
        ("actual", profile_json(&route.actual)),
        ("straight", baseline.map_or(Json::Null, |b| profile_json(&b.straight))),
        ("easiest", easiest.map_or(Json::Null, profile_json)),
        ("expectedS", Json::optional(expected, 0)),
        ("easiestS", Json::optional(easiest_s, 0)),
        ("routeLossS", Json::optional(expected.zip(easiest_s).map(|(a, e)| a - e), 0)),
        ("executionLossS", Json::optional(expected.map(|a| time_s - a), 0)),
    ])
}

fn evidence_json(evidence: &Evidence) -> Json {
    match evidence {
        Evidence::Direction { near_easiest_m, path_share, actual, straight_ahead } => Json::object(vec![
            ("nearEasiestRouteM", Json::optional(*near_easiest_m, 0)),
            ("pathShare", Json::rounded(*path_share, 2)),
            ("actual", profile_json(actual)),
            ("straightAhead", profile_json(straight_ahead)),
        ]),
        Evidence::Slow { mean_speed_mps, on_path, vegetation, gradient, contour_crossings } => Json::object(vec![
            ("meanSpeedMps", Json::rounded(*mean_speed_mps, 2)),
            ("onPath", Json::Bool(*on_path)),
            ("vegetation", Json::Text(vegetation.name().to_string())),
            ("gradient", Json::optional(*gradient, 2)),
            ("contourCrossings", Json::Number(*contour_crossings as f64)),
        ]),
    }
}

/// 通過の判定は円の縁で起きるので、比べる前にコントロールの位置まで延ばす
fn with_ends(from: Xy, mut line: Vec<Xy>, to: Xy) -> Vec<Xy> {
    line.insert(0, from);
    line.push(to);
    line
}
