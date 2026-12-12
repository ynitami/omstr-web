use serde::{Deserialize, Serialize};

use crate::analysis::{Analysis, LegRoute, MapAnalysis, OffsetSource, ReferenceSpeedSource, RunAnalysis};
use crate::causes::{Cause, CauseGroup, CauseThresholds, Diagnosis, Evidence, TerrainFacts, VOCABULARY};
use crate::course::ControlRole;
use crate::frame::MapFrame;
use crate::geo::Xy;
use crate::legs::{Episode, LegFacts};
use crate::map::Vegetation;
use crate::passage::PassageSource;
use crate::route::{CostModel, RouteProfile};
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
    pub problems: Vec<Problem>,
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteProfileReport {
    pub distance_m: f64,
    pub path_share: f64,
    pub rough_share: f64,
    pub open_share: f64,
    pub contour_crossings: usize,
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
    pub passages: Vec<PassageReport>,
    pub legs: Vec<RunLegReport>,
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
        Report { schema: SCHEMA.to_string(), course: course_report, runs, legs, map: self.map.as_ref().map(|map| self.map_report(map)), findings: self.findings(), problems }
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
                    let expected = reference_speed.map(|v| route.actual.equivalent_m / v);
                    let easiest_s = reference_speed.zip(easiest).map(|(v, e)| e.equivalent_m / v);
                    RunLegRouteReport {
                        actual: route_profile(&route.actual),
                        straight: course_leg.map(|l| route_profile(&l.straight)),
                        easiest: easiest.map(route_profile),
                        expected_s: expected.map(|s| round(s, 1)),
                        easiest_s: easiest_s.map(|s| round(s, 1)),
                        route_loss_s: expected.zip(easiest_s).map(|(a, e)| round(a - e, 1)),
                        execution_loss_s: expected.map(|a| round(facts.time_s - a, 1)),
                    }
                }),
                terrain: run.routes[leg].as_ref().map(|route: &LegRoute| terrain_report(&route.terrain)),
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

fn route_profile(profile: &RouteProfile) -> RouteProfileReport {
    RouteProfileReport {
        distance_m: round(profile.distance_m, 0),
        path_share: round(profile.path_share(), 2),
        rough_share: round(profile.rough_share(), 2),
        open_share: round(profile.open_m / profile.distance_m.max(1.0), 2),
        contour_crossings: profile.contour_crossings,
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
