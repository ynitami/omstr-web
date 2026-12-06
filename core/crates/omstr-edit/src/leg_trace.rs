use std::ops::Index;

use omstr_model::event::LegSegment;
use omstr_model::primitives::MapPoint;
use serde::{Deserialize, Serialize};

use crate::trace_curve_fit::SplitTree;
use crate::trace_preparation::{first_greatest, PreparedTrace, TraceFrame, UsedTrace};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TraceTolerance {
    Loose,
    Normal,
    Exact,
}

impl TraceTolerance {
    pub const ALL_CASES: [TraceTolerance; 3] = [TraceTolerance::Loose, TraceTolerance::Normal, TraceTolerance::Exact];

    pub fn points(self) -> f64 {
        match self {
            TraceTolerance::Loose => 8.0,
            TraceTolerance::Normal => 5.0,
            TraceTolerance::Exact => 3.0,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            TraceTolerance::Loose => "おおまか",
            TraceTolerance::Normal => "ふつう",
            TraceTolerance::Exact => "ぴったり",
        }
    }

    pub fn raw_value(self) -> &'static str {
        match self {
            TraceTolerance::Loose => "loose",
            TraceTolerance::Normal => "normal",
            TraceTolerance::Exact => "exact",
        }
    }

    pub fn finest() -> TraceTolerance {
        let cases = TraceTolerance::ALL_CASES;
        let mut finest = cases[0];
        for tolerance in &cases[1..] {
            if tolerance.points() < finest.points() {
                finest = *tolerance;
            }
        }
        finest
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ControlCircle {
    pub center: MapPoint,
    pub radius: f64,
}

impl ControlCircle {
    pub fn new(center: MapPoint, radius: f64) -> Self {
        ControlCircle { center, radius }
    }

    pub fn contains(&self, point: MapPoint) -> bool {
        point.distance(&self.center) < self.radius
    }

    pub fn reach(&self, point: MapPoint) -> f64 {
        point.distance(&self.center) / self.radius
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegTrace {
    pub end: ControlCircle,
    pub map_per_point: f64,
    pub points: Vec<MapPoint>,
    pub start: ControlCircle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceBend {
    pub position: MapPoint,
    pub is_corner: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TraceFit {
    pub shape: Vec<LegSegment>,
    pub bends: Vec<TraceBend>,
    pub max_deviation_points: f64,
    pub map_per_point: f64,
}

impl TraceFit {
    pub fn max_deviation(&self) -> f64 {
        self.max_deviation_points * self.map_per_point
    }

    pub fn corner_count(&self) -> usize {
        self.bends.iter().filter(|bend| bend.is_corner).count()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TraceFits {
    pub smoothed: Vec<MapPoint>,
    loose: TraceFit,
    normal: TraceFit,
    exact: TraceFit,
}

impl Index<TraceTolerance> for TraceFits {
    type Output = TraceFit;

    fn index(&self, tolerance: TraceTolerance) -> &TraceFit {
        match tolerance {
            TraceTolerance::Loose => &self.loose,
            TraceTolerance::Normal => &self.normal,
            TraceTolerance::Exact => &self.exact,
        }
    }
}

impl LegTrace {
    pub const MINIMUM_OUTSIDE_POINTS: f64 = 8.0;

    pub fn new(points: Vec<MapPoint>, map_per_point: f64, start: ControlCircle, end: ControlCircle) -> LegTrace {
        LegTrace { points, map_per_point, start, end }
    }

    pub fn fitted(&self) -> Option<TraceFits> {
        let frame = TraceFrame { origin: self.start.center, map_per_point: self.map_per_point };
        if !(self.map_per_point > 0.0) || self.points.is_empty() {
            return None;
        }
        let used = UsedTrace::new(self, &frame)?;
        if !(used.length() >= LegTrace::MINIMUM_OUTSIDE_POINTS) {
            return None;
        }
        let prepared = PreparedTrace::new(used);
        let finest = TraceTolerance::finest().points();
        let trees: Vec<SplitTree> = prepared.pieces.iter().map(|piece| SplitTree::new(piece, finest)).collect();
        let fit = |tolerance: TraceTolerance| self.assemble(&prepared, &trees, tolerance.points(), &frame);
        let loose = fit(TraceTolerance::Loose);
        let normal = fit(TraceTolerance::Normal);
        let exact = fit(TraceTolerance::Exact);
        let smoothed = prepared.pieces.iter().flat_map(|piece| piece.measured_points().iter()).map(|&point| frame.map(point)).collect();
        Some(TraceFits { smoothed, loose, normal, exact })
    }

    fn assemble(&self, prepared: &PreparedTrace, trees: &[SplitTree], tolerance: f64, frame: &TraceFrame) -> TraceFit {
        if prepared.corners.is_empty() {
            let straight = prepared.straight_deviation();
            if straight <= tolerance {
                return TraceFit { shape: Vec::new(), bends: Vec::new(), max_deviation_points: straight, map_per_point: self.map_per_point };
            }
        }
        let spans: Vec<_> = prepared.pieces.iter().zip(trees).map(|(piece, tree)| tree.reduced(tolerance, piece)).collect();
        let deviations: Vec<f64> = spans.iter().flatten().map(|span| span.fit.max_deviation).collect();
        let deviation = first_greatest(&deviations, |a, b| a < b).unwrap_or(0.0);
        let mut shape = Vec::new();
        let mut bends = Vec::new();
        for (piece_index, piece_spans) in spans.iter().enumerate() {
            for (span_index, span) in piece_spans.iter().enumerate() {
                let is_last = piece_index == spans.len() - 1 && span_index == piece_spans.len() - 1;
                let curve = span.fit.curve;
                shape.push(LegSegment {
                    control1: Some(frame.map(curve.control1)),
                    control2: Some(frame.map(curve.control2)),
                    bend: if is_last { None } else { Some(frame.map(curve.end)) },
                });
                if !is_last {
                    bends.push(TraceBend { position: frame.map(curve.end), is_corner: span_index == piece_spans.len() - 1 });
                }
            }
        }
        TraceFit { shape, bends, max_deviation_points: deviation, map_per_point: self.map_per_point }
    }
}
