#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_path::region::subtract;
use omstr_path::{Fill, Path, Point, Polyline};
use serde_json::Value;

use crate::path_support::hausdorff::{directed, hausdorff};
use crate::path_support::measure::{contains, sample_point, signed_area};

pub const FLATTENING: f64 = 1e-4;
pub const AREA_FLOOR: f64 = 0.001;
pub const RELATIVE_AREA: f64 = 0.001;
pub const BOOLEAN_HAUSDORFF: f64 = 0.05;
pub const PLAIN_HAUSDORFF: f64 = 0.001;

fn point(value: &Value) -> Point {
    let xy = value.as_array().expect("a point is an array");
    Point::new(xy[0].as_f64().expect("x"), xy[1].as_f64().expect("y"))
}

pub fn swift_path(value: &Value) -> Path {
    let mut path = Path::new();
    for element in value.as_array().expect("a path is a list of elements") {
        let points: Vec<Point> = element["points"].as_array().map(|list| list.iter().map(point).collect()).unwrap_or_default();
        match element["type"].as_str().expect("an element type") {
            "move" => path.move_to(points[0]),
            "line" => path.line_to(points[0]),
            "quad" => path.quad_to(points[0], points[1]),
            "cubic" => path.cubic_to(points[0], points[1], points[2]),
            "close" => path.close(),
            other => panic!("unknown element type {other}"),
        };
    }
    path
}

pub fn outline(path: &Path) -> Vec<Polyline> {
    path.flatten(FLATTENING).into_iter().filter(|line| line.points.len() > 1).collect()
}

fn length(contour: &[Point]) -> f64 {
    contour.iter().zip(contour.iter().cycle().skip(1)).map(|(a, b)| a.distance(*b)).sum()
}

struct Piece {
    area: f64,
    boundary: f64,
}

fn pieces(path: &Path) -> Vec<Piece> {
    let contours: Vec<Vec<Point>> = outline(path).into_iter().map(|line| line.points).filter(|c| c.len() > 2).collect();
    let inside = |i: usize, j: usize| j != i && contains(sample_point(&contours[i], &contours[j]), &contours[j]);
    let depth: Vec<usize> = (0..contours.len()).map(|i| (0..contours.len()).filter(|&j| inside(i, j)).count()).collect();
    let outers: Vec<usize> = (0..contours.len()).filter(|&i| depth[i].is_multiple_of(2)).collect();
    let mut pieces: Vec<Piece> =
        outers.iter().map(|&i| Piece { area: signed_area(&contours[i]).abs(), boundary: length(&contours[i]) }).collect();
    for hole in (0..contours.len()).filter(|&i| depth[i] % 2 == 1) {
        if let Some(owner) = outers.iter().position(|&o| depth[o] + 1 == depth[hole] && inside(hole, o)) {
            pieces[owner].area -= signed_area(&contours[hole]).abs();
            pieces[owner].boundary += length(&contours[hole]);
        }
    }
    pieces
}

pub fn area(path: &Path) -> f64 {
    pieces(path).iter().map(|piece| piece.area).sum()
}

pub fn widest_piece(path: &Path) -> f64 {
    pieces(path).iter().filter(|piece| piece.boundary > 0.0).map(|piece| 2.0 * piece.area / piece.boundary).fold(0.0, f64::max)
}

pub fn area_difference(swift: &Path, rust: &Path) -> Option<String> {
    let (swift_area, rust_area) = (area(&swift.normalized(Fill::EVEN_ODD)), area(&rust.normalized(Fill::EVEN_ODD)));
    let allowed = (swift_area * RELATIVE_AREA).max(AREA_FLOOR);
    ((swift_area - rust_area).abs() > allowed).then(|| format!("area {rust_area} against Swift {swift_area} (allowed {allowed})"))
}

pub fn widest_difference(swift: &Path, rust: &Path) -> f64 {
    let (swift, rust) = (swift.normalized(Fill::EVEN_ODD), rust.normalized(Fill::EVEN_ODD));
    if area(&swift) <= AREA_FLOOR && area(&rust) <= AREA_FLOOR {
        return 0.0;
    }
    widest_piece(&subtract(&swift, &rust)).max(widest_piece(&subtract(&rust, &swift)))
}

pub fn region_difference(swift: &Path, rust: &Path, width_limit: f64) -> Option<String> {
    area_difference(swift, rust).or_else(|| {
        let width = widest_difference(swift, rust);
        (width > width_limit).then(|| format!("a piece of the difference is {width} wide on average, over {width_limit}"))
    })
}

fn solid_outline(path: &Path) -> Vec<Polyline> {
    outline(&path.normalized(Fill::EVEN_ODD)).into_iter().filter(|line| signed_area(&line.points).abs() >= AREA_FLOOR).collect()
}

pub fn rust_outline_off_swift(swift: &Path, rust: &Path) -> f64 {
    let (swift, rust) = (solid_outline(swift), solid_outline(rust));
    if rust.is_empty() {
        return 0.0;
    }
    if swift.is_empty() {
        return f64::INFINITY;
    }
    directed(&rust, &swift)
}

pub fn line_hausdorff(swift: &Path, rust: &Path) -> f64 {
    hausdorff(&outline(swift), &outline(rust))
}

pub fn closed_loops(path: &Path) -> usize {
    outline(path).iter().filter(|line| line.closed).count()
}

pub fn line_difference(swift: &Path, rust: &Path, hausdorff_limit: f64) -> Option<String> {
    let distance = hausdorff(&outline(swift), &outline(rust));
    (distance > hausdorff_limit).then(|| format!("Hausdorff distance {distance} over {hausdorff_limit}"))
}

pub fn number_difference(name: &str, swift: f64, rust: f64) -> Option<String> {
    ((swift - rust).abs() > 1e-9).then(|| format!("{name} {rust} against Swift {swift}"))
}
