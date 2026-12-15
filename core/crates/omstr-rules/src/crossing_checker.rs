use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::{Course, CourseControlID, CourseID, Event};
use omstr_model::forking::ForkID;
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::{CourseSymbolCatalog, CourseSymbolID};
use omstr_path::{Point, Rect, SegmentedPath};

use crate::map_feature::{FeatureOrigin, FeaturePolyline, FeatureShape, MapFeature};
use crate::rule_set::{ForbiddenCrossingRule, RuleSet, Severity};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FindingKind {
    Crosses,
    Enters,
    RunsAlong,
    CrossesObliquely,
}

impl FindingKind {
    pub fn name(self) -> &'static str {
        match self {
            FindingKind::Crosses => "crosses",
            FindingKind::Enters => "enters",
            FindingKind::RunsAlong => "runsAlong",
            FindingKind::CrossesObliquely => "crossesObliquely",
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum FindingSubject {
    Leg { from: CourseControlID, to: CourseControlID, feature: FeatureOrigin, kind: FindingKind },
    Control(CourseControlID),
    RelayClass(CompetitionClassID),
    Fork(ForkID),
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RuleFinding {
    pub rule_id: String,
    pub severity: Severity,
    pub course: CourseID,
    pub subject: FindingSubject,
    pub location: MapPoint,
    pub message: String,
}

impl RuleFinding {
    pub fn leg_kind(&self) -> Option<FindingKind> {
        match &self.subject {
            FindingSubject::Leg { kind, .. } => Some(*kind),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub kind: FindingKind,
    pub point: Point,
    pub angle_degrees: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrossingChecker {
    pub rule_set: RuleSet,
    pub underlay_features: Vec<MapFeature>,
}

pub const SAMPLE_STEP: f64 = 0.1;
pub const MAXIMUM_SAMPLES: usize = 1_000_000;

pub fn cg_intersects(a: &Rect, b: &Rect) -> bool {
    overlaps(a.min_x(), a.max_x(), b.min_x(), b.max_x()) && overlaps(a.min_y(), a.max_y(), b.min_y(), b.max_y())
}

fn overlaps(a_min: f64, a_max: f64, b_min: f64, b_max: f64) -> bool {
    match (a_min < a_max, b_min < b_max) {
        (true, true) => a_min < b_max && b_min < a_max,
        (false, true) => b_min <= a_min && a_min < b_max,
        (true, false) => a_min <= b_min && b_min < a_max,
        (false, false) => a_min == b_min,
    }
}

fn shape_intersects(route: &Rect, shape: Option<Rect>) -> bool {
    shape.is_some_and(|bounds| cg_intersects(route, &bounds))
}

impl CrossingChecker {
    pub fn new(rule_set: RuleSet, underlay_features: Vec<MapFeature>) -> Self {
        CrossingChecker { rule_set, underlay_features }
    }

    pub fn check(&self, event: &Event, course: &Course) -> Vec<RuleFinding> {
        let forbidden = &self.rule_set.forbidden_crossing;
        let impassable = &self.rule_set.impassable_crossing;
        let specials = Self::special_features(event, course);
        let underlay_in = |symbols: &[i64]| -> Vec<&MapFeature> {
            self.underlay_features.iter().filter(|feature| Self::isom(feature).is_some_and(|isom| symbols.contains(&isom))).collect()
        };
        let mut blocking = underlay_in(&forbidden.underlay_symbols);
        blocking.extend(specials.iter().filter(|feature| forbidden.course_symbols.contains(&feature.origin.code())));
        let right_angle: Vec<&MapFeature> =
            specials.iter().filter(|feature| forbidden.crossable_at_right_angle.contains(&feature.origin.code())).collect();
        let obstacles = underlay_in(&impassable.underlay_symbols);

        let mut findings = Vec::new();
        for (a, b) in event.legs_in_order(course) {
            let (Some(from), Some(to), Some(drawn)) =
                (event.control(&a.control_id), event.control(&b.control_id), event.leg_path(&a.control_id, &b.control_id, &course.id))
            else {
                continue;
            };
            let along_path = event.leg(&a.control_id, &b.control_id, &course.id).is_some_and(|leg| leg.measures_along_path());
            let measured = if along_path { drawn.clone() } else { SegmentedPath::straight(from.position.point(), to.position.point()) };
            let finding = |rule: &str, severity: Severity, feature: &MapFeature, hit: Hit, suffix: &str| RuleFinding {
                rule_id: rule.to_string(),
                severity,
                course: course.id.clone(),
                subject: FindingSubject::Leg { from: a.id.clone(), to: b.id.clone(), feature: feature.origin.clone(), kind: hit.kind },
                location: MapPoint { x: hit.point.x, y: hit.point.y },
                message: Self::describe(&feature.origin, &hit) + suffix,
            };
            if let Some(route) = Self::samples(&drawn, forbidden.endpoint_tolerance_millimetres) {
                for feature in &blocking {
                    if let Some(hit) = Self::first_contact(&route, feature) {
                        findings.push(finding(&forbidden.id, forbidden.severity, feature, hit, ""));
                    }
                }
                for feature in &right_angle {
                    if let Some(hit) = Self::right_angle_violation(&route, feature, forbidden) {
                        findings.push(finding(&forbidden.id, forbidden.severity, feature, hit, ""));
                    }
                }
            }
            if let Some(route) = Self::samples(&measured, impassable.endpoint_tolerance_millimetres) {
                let suffix = if along_path {
                    "。線に沿って測る経路が通れません"
                } else {
                    "。迂回して測るため、レッグを曲げて測り方を「線に沿う」にしてください"
                };
                for feature in &obstacles {
                    if let Some(hit) = Self::first_contact(&route, feature) {
                        findings.push(finding(&impassable.id, impassable.severity, feature, hit, suffix));
                    }
                }
            }
        }
        findings
    }

    pub fn isom(feature: &MapFeature) -> Option<i64> {
        match feature.origin {
            FeatureOrigin::Underlay { isom, .. } => Some(isom),
            FeatureOrigin::Special { .. } => None,
        }
    }

    pub fn special_features(event: &Event, course: &Course) -> Vec<MapFeature> {
        let catalog = CourseSymbolCatalog::isom2017_2();
        event
            .special_symbols_shown_on(&course.id)
            .into_iter()
            .filter_map(|special| {
                let points: Vec<Point> = special.points.iter().map(MapPoint::point).collect();
                if points.len() < 2 {
                    return None;
                }
                let origin = FeatureOrigin::Special { id: special.id.clone(), code: catalog.spec(special.symbol)?.code.clone() };
                let shape = match special.symbol {
                    CourseSymbolID::OutOfBoundsArea | CourseSymbolID::TemporaryConstruction => {
                        let mut ring = points.clone();
                        ring.push(points[0]);
                        FeatureShape::Area { rings: vec![FeaturePolyline::new(ring)] }
                    }
                    _ => FeatureShape::Line(FeaturePolyline::new(points)),
                };
                Some(MapFeature::new(origin, shape))
            })
            .collect()
    }

    pub fn samples(path: &SegmentedPath, tolerance: f64) -> Option<FeaturePolyline> {
        let length = path.length();
        if !(length > 2.0 * tolerance) {
            return None;
        }
        let trimmed = path.trimmed(tolerance, length - tolerance)?;
        let corners = trimmed.flattened(SAMPLE_STEP);
        let mut points = Vec::new();
        for (a, b) in corners.iter().copied().zip(corners.iter().copied().skip(1)) {
            let steps = (a.distance(b) / SAMPLE_STEP).ceil();
            if !(steps <= MAXIMUM_SAMPLES.saturating_sub(points.len()) as f64) {
                return None;
            }
            let n = (steps as usize).max(1);
            points.extend((0..n).map(|i| a.lerp(b, i as f64 / n as f64)));
        }
        points.extend(corners.last().copied());
        Some(FeaturePolyline::new(points))
    }

    pub fn first_contact(route: &FeaturePolyline, feature: &MapFeature) -> Option<Hit> {
        if !shape_intersects(&route.bounds, feature.shape.bounds()) {
            return None;
        }
        match &feature.shape {
            FeatureShape::Area { .. } => route
                .points
                .iter()
                .find(|p| feature.shape.contains(**p))
                .map(|p| Hit { kind: FindingKind::Enters, point: *p, angle_degrees: None }),
            FeatureShape::Line(line) => Self::crossings(route, line)
                .first()
                .map(|(point, angle)| Hit { kind: FindingKind::Crosses, point: *point, angle_degrees: Some(*angle) }),
        }
    }

    pub fn right_angle_violation(route: &FeaturePolyline, feature: &MapFeature, rule: &ForbiddenCrossingRule) -> Option<Hit> {
        let tolerance = rule.along_tolerance_millimetres;
        let line = match &feature.shape {
            FeatureShape::Line(line) if cg_intersects(&route.bounds.inset_by(-tolerance, -tolerance), &line.bounds) => line,
            _ => return Self::first_contact(route, feature),
        };
        if let Some(along) = Self::run_along(route, line, tolerance, rule.along_minimum_millimetres) {
            return Some(Hit { kind: FindingKind::RunsAlong, point: along, angle_degrees: None });
        }
        Self::crossings(route, line)
            .into_iter()
            .find(|(_, angle)| *angle < rule.minimum_crossing_angle_degrees)
            .map(|(point, angle)| Hit { kind: FindingKind::CrossesObliquely, point, angle_degrees: Some(angle) })
    }

    pub fn run_along(route: &FeaturePolyline, line: &FeaturePolyline, tolerance: f64, minimum: f64) -> Option<Point> {
        let mut run_start: Option<usize> = None;
        for (i, p) in route.points.iter().enumerate() {
            if line.distance(*p) <= tolerance {
                let start = *run_start.get_or_insert(i);
                if (i - start) as f64 * SAMPLE_STEP >= minimum {
                    return Some(route.points[start]);
                }
            } else {
                run_start = None;
            }
        }
        None
    }

    pub fn crossings(route: &FeaturePolyline, line: &FeaturePolyline) -> Vec<(Point, f64)> {
        let mut hits = Vec::new();
        for (a, b) in route.edges() {
            let edge_bounds = Rect { x: a.x.min(b.x), y: a.y.min(b.y), width: (b.x - a.x).abs(), height: (b.y - a.y).abs() };
            if !(cg_intersects(&edge_bounds, &line.bounds) || line.bounds.contains(a)) {
                continue;
            }
            for (c, d) in line.edges() {
                if !(c.x.max(d.x) >= edge_bounds.min_x()
                    && c.x.min(d.x) <= edge_bounds.max_x()
                    && c.y.max(d.y) >= edge_bounds.min_y()
                    && c.y.min(d.y) <= edge_bounds.max_y())
                {
                    continue;
                }
                let Some(u) = Self::intersection(a, b, c, d) else { continue };
                let r = (b.y - a.y).atan2(b.x - a.x);
                let f = (d.y - c.y).atan2(d.x - c.x);
                let mut angle = (r - f).abs() % std::f64::consts::PI * 180.0 / std::f64::consts::PI;
                if angle > 90.0 {
                    angle = 180.0 - angle;
                }
                hits.push((a.lerp(b, u), angle));
            }
        }
        hits
    }

    pub fn intersection(a: Point, b: Point, c: Point, d: Point) -> Option<f64> {
        let r = Point::new(b.x - a.x, b.y - a.y);
        let s = Point::new(d.x - c.x, d.y - c.y);
        let denom = r.x * s.y - r.y * s.x;
        if !(denom.abs() > 1e-12) {
            return None;
        }
        let u = ((c.x - a.x) * s.y - (c.y - a.y) * s.x) / denom;
        let v = ((c.x - a.x) * r.y - (c.y - a.y) * r.x) / denom;
        ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some(u)
    }

    pub fn describe(origin: &FeatureOrigin, hit: &Hit) -> String {
        let name = match origin {
            FeatureOrigin::Underlay { isom, symbol } => format!("下絵の ISOM {isom}（記号 {symbol}）"),
            FeatureOrigin::Special { code, .. } => format!("特設記号 {code}"),
        };
        match hit.kind {
            FindingKind::Crosses => format!("{name}を横切っています"),
            FindingKind::Enters => format!("{name}に入っています"),
            FindingKind::RunsAlong => format!("{name}に沿って進んでいます"),
            FindingKind::CrossesObliquely => format!("{name}を {}° で斜めに横切っています", hit.angle_degrees.unwrap_or(0.0).round() as i64),
        }
    }
}
