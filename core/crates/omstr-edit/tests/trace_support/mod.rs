#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::collections::HashMap;
use std::f64::consts::PI;
use std::ops::{Add, Mul, Sub};
use std::sync::OnceLock;

use omstr_edit::leg_trace::{ControlCircle, LegTrace, TraceFit, TraceFits, TraceTolerance};
use omstr_model::primitives::MapPoint;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V2 {
    pub x: f64,
    pub y: f64,
}

impl V2 {
    pub const ZERO: V2 = V2 { x: 0.0, y: 0.0 };

    pub const fn new(x: f64, y: f64) -> V2 {
        V2 { x, y }
    }

    pub fn norm(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn unit(self) -> V2 {
        let n = self.norm();
        if n > 0.0 {
            V2::new(self.x / n, self.y / n)
        } else {
            V2::ZERO
        }
    }

    pub fn distance(self, other: V2) -> f64 {
        (other - self).norm()
    }
}

impl Add for V2 {
    type Output = V2;
    fn add(self, other: V2) -> V2 {
        V2::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for V2 {
    type Output = V2;
    fn sub(self, other: V2) -> V2 {
        V2::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f64> for V2 {
    type Output = V2;
    fn mul(self, scale: f64) -> V2 {
        V2::new(self.x * scale, self.y * scale)
    }
}

pub enum TraceStroke {
    Line(f64),
    Turn(f64),
    Arc { radius: f64, degrees: f64 },
}

#[derive(Clone, Debug)]
pub struct TraceShape {
    pub name: String,
    pub points: Vec<V2>,
    pub corners: Vec<V2>,
    pub inflections: Vec<V2>,
}

pub const CIRCLE_RADIUS: f64 = 10.0;
pub const ORIGIN: MapPoint = MapPoint::new(40.0, 70.0);
pub const ACTUAL_SIZE_MAP_PER_POINT: f64 = 25.4 / 72.0;
pub const ZOOMS: [f64; 3] = [0.5, 1.0, 2.0];
pub const SEEDS: [u64; 10] = [1, 2, 3, 5, 8, 13, 21, 34, 55, 89];

impl TraceShape {
    pub fn new(name: &str, strokes: &[TraceStroke]) -> TraceShape {
        let mut position = V2::ZERO;
        let mut heading: f64 = 0.0;
        let mut points = vec![position];
        let mut corners = Vec::new();
        let mut inflections = Vec::new();
        let mut last_turn_sign = 0.0;
        for stroke in strokes {
            match *stroke {
                TraceStroke::Line(length) => {
                    for _ in 0..(length.round() as i64) {
                        position = position + V2::new(heading.cos(), heading.sin());
                        points.push(position);
                    }
                }
                TraceStroke::Turn(degrees) => {
                    heading += degrees * PI / 180.0;
                    corners.push(position);
                }
                TraceStroke::Arc { radius, degrees } => {
                    let sign = if degrees > 0.0 { 1.0 } else { -1.0 };
                    if last_turn_sign != 0.0 && last_turn_sign != sign {
                        inflections.push(position);
                    }
                    last_turn_sign = sign;
                    let steps = (radius * degrees.abs() * PI / 180.0).round() as i64;
                    let step_angle = degrees * PI / 180.0 / steps as f64;
                    for _ in 0..steps {
                        let center = position + V2::new(-heading.sin(), heading.cos()) * (radius * sign);
                        heading += step_angle;
                        position = center - V2::new(-heading.sin(), heading.cos()) * (radius * sign);
                        points.push(position);
                    }
                }
            }
        }
        TraceShape { name: name.to_string(), points, corners, inflections }
    }

    pub fn straight() -> TraceShape {
        TraceShape::new("直線", &[TraceStroke::Line(200.0)])
    }

    pub fn gentle_arc() -> TraceShape {
        TraceShape::new("ゆるい弧", &[TraceStroke::Arc { radius: 300.0, degrees: 60.0 }])
    }

    pub fn s_curve() -> TraceShape {
        TraceShape::new("S 字", &[TraceStroke::Arc { radius: 40.0, degrees: 180.0 }, TraceStroke::Arc { radius: 40.0, degrees: -180.0 }])
    }

    pub fn one_corner() -> TraceShape {
        TraceShape::new("角 1 つ", &[TraceStroke::Line(125.0), TraceStroke::Turn(90.0), TraceStroke::Line(125.0)])
    }

    pub fn zigzag() -> TraceShape {
        TraceShape::new(
            "ジグザグ",
            &[TraceStroke::Line(100.0), TraceStroke::Turn(90.0), TraceStroke::Line(100.0), TraceStroke::Turn(-90.0), TraceStroke::Line(100.0)],
        )
    }

    pub fn all() -> Vec<TraceShape> {
        vec![TraceShape::straight(), TraceShape::gentle_arc(), TraceShape::s_curve(), TraceShape::one_corner(), TraceShape::zigzag()]
    }

    pub fn last(&self) -> V2 {
        self.points[self.points.len() - 1]
    }

    pub fn renamed(&self, name: &str) -> TraceShape {
        TraceShape { name: name.to_string(), ..self.clone() }
    }

    pub fn with_points(&self, points: Vec<V2>) -> TraceShape {
        TraceShape { points, ..self.clone() }
    }

    pub fn thinned(&self, step: usize) -> TraceShape {
        let points = (0..self.points.len()).filter(|&index| index % step == 0 || index == self.points.len() - 1).map(|index| self.points[index]).collect();
        self.with_points(points)
    }

    pub fn jittered(&self, seed: u64) -> TraceShape {
        self.with_points(swift_export().variant_points(&format!("{} 種 {}", self.name, seed)))
    }

    pub fn thinned_jittered(&self, step: usize, seed: u64) -> TraceShape {
        let shaky = swift_export().variant_points(&format!("{} 間引き {} 種 {}", self.name, step, seed));
        let thinned = self.thinned(step);
        assert_eq!(shaky.len(), thinned.points.len());
        thinned.with_points(shaky)
    }

    pub fn trace(&self) -> LegTrace {
        self.trace_with(1.0, None, None)
    }

    pub fn trace_with(&self, zoom: f64, start: Option<V2>, end: Option<V2>) -> LegTrace {
        let map_per_point = ACTUAL_SIZE_MAP_PER_POINT / zoom;
        let map = |v: V2| MapPoint::new(ORIGIN.x + v.x * map_per_point, ORIGIN.y + v.y * map_per_point);
        LegTrace::new(
            self.points.iter().map(|&v| map(v)).collect(),
            map_per_point,
            ControlCircle::new(map(start.unwrap_or(self.points[0])), CIRCLE_RADIUS * map_per_point),
            ControlCircle::new(map(end.unwrap_or(self.last())), CIRCLE_RADIUS * map_per_point),
        )
    }
}

pub fn local(fit: &TraceFit, point: MapPoint) -> V2 {
    V2::new((point.x - ORIGIN.x) / fit.map_per_point, (point.y - ORIGIN.y) / fit.map_per_point)
}

pub fn corner_positions(fit: &TraceFit) -> Vec<V2> {
    fit.bends.iter().filter(|bend| bend.is_corner).map(|bend| local(fit, bend.position)).collect()
}

pub fn bend_positions(fit: &TraceFit) -> Vec<V2> {
    fit.bends.iter().map(|bend| local(fit, bend.position)).collect()
}

pub fn fits(shape: &TraceShape, zoom: f64) -> TraceFits {
    shape.trace_with(zoom, None, None).fitted().unwrap_or_else(|| panic!("{}", shape.name))
}

pub struct SplitMix64 {
    pub state: u64,
}

impl SplitMix64 {
    pub fn new(state: u64) -> SplitMix64 {
        SplitMix64 { state }
    }

    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[derive(Deserialize)]
pub struct ExportedSegment {
    pub control1: Option<[f64; 2]>,
    pub control2: Option<[f64; 2]>,
    pub bend: Option<[f64; 2]>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedBend {
    pub position: [f64; 2],
    pub is_corner: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedFit {
    pub shape: Vec<ExportedSegment>,
    pub bends: Vec<ExportedBend>,
    pub corner_count: usize,
    pub max_deviation_points: f64,
    pub bend_positions: Vec<[f64; 2]>,
}

#[derive(Deserialize)]
pub struct ExportedCircle {
    pub center: [f64; 2],
    pub radius: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedTrace {
    pub id: String,
    pub variant: Option<String>,
    pub record: Option<String>,
    pub zoom: f64,
    pub start: Option<[f64; 2]>,
    pub end: Option<[f64; 2]>,
    pub map_per_point: f64,
    pub point_count: usize,
    pub first_point: [f64; 2],
    pub last_point: [f64; 2],
    pub start_circle: ExportedCircle,
    pub end_circle: ExportedCircle,
    pub fits: Option<HashMap<String, ExportedFit>>,
}

#[derive(Deserialize)]
pub struct ExportedVariant {
    pub name: String,
    pub points: Vec<[f64; 2]>,
}

#[derive(Deserialize)]
pub struct SwiftExport {
    pub seeds: Vec<u64>,
    pub zooms: Vec<f64>,
    pub variants: Vec<ExportedVariant>,
    pub traces: Vec<ExportedTrace>,
}

impl SwiftExport {
    pub fn variant_points(&self, name: &str) -> Vec<V2> {
        let variant = self.variants.iter().find(|variant| variant.name == name).unwrap_or_else(|| panic!("no exported variant {name}"));
        variant.points.iter().map(|&[x, y]| V2::new(x, y)).collect()
    }
}

pub fn fixture_path(relative: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(relative)
}

pub fn swift_export() -> &'static SwiftExport {
    static EXPORT: OnceLock<SwiftExport> = OnceLock::new();
    EXPORT.get_or_init(|| serde_json::from_slice(&std::fs::read(fixture_path("trace-fits/fits.json")).unwrap()).unwrap())
}

pub fn tolerance_key(tolerance: TraceTolerance) -> &'static str {
    match tolerance {
        TraceTolerance::Loose => "loose",
        TraceTolerance::Normal => "normal",
        TraceTolerance::Exact => "exact",
    }
}
