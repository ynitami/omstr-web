use crate::geometry::{Point, Rect};
use crate::ops::Fill;
use crate::path::Path;
use crate::stroke::{LineCap, LineJoin, StrokeStyle};

pub fn circle(center: Point, radius: f64) -> Path {
    let mut path = Path::new();
    path.add_ellipse(Rect::new(center.x - radius, center.y - radius, 2.0 * radius, 2.0 * radius));
    path
}

pub fn rectangle(rect: Rect) -> Path {
    let mut path = Path::new();
    path.add_rect(rect);
    path
}

pub fn polyline(points: &[Point]) -> Path {
    let mut path = Path::new();
    if points.len() >= 2 {
        path.add_lines(points);
    }
    path
}

pub fn corridor(leg: &Path, width: f64) -> Path {
    let style = StrokeStyle::new(width).cap(LineCap::Round).join(LineJoin::Round);
    leg.stroked(&style).expect("a corridor width is finite and not negative").normalized(Fill::WINDING)
}

pub fn band(start: Point, end: Point, width: f64) -> Path {
    let style = StrokeStyle::new(width).cap(LineCap::Butt).join(LineJoin::Miter).miter_limit(1.0);
    polyline(&[start, end]).stroked(&style).expect("a band width is finite and not negative")
}

pub fn union(paths: &[Path]) -> Path {
    let mut combined = Path::new();
    for p in paths {
        combined.add_path(p);
    }
    combined.normalized(Fill::WINDING)
}

pub fn union_pairwise(paths: &[Path]) -> Path {
    let Some((first, rest)) = paths.split_first() else {
        return Path::new();
    };
    rest.iter().fold(first.normalized(Fill::WINDING), |result, p| result.union(p, Fill::WINDING))
}

pub fn subtract(base: &Path, cut: &Path) -> Path {
    base.subtracting(cut, Fill::WINDING)
}

pub fn window(controls: &[Point], radius: f64) -> Path {
    union(&controls.iter().map(|c| circle(*c, radius)).collect::<Vec<_>>())
}

pub fn visible_area(controls: &[Point], radius: f64, legs: &[Path], width: f64) -> Path {
    let shapes: Vec<Path> = controls.iter().map(|c| circle(*c, radius)).chain(legs.iter().map(|l| corridor(l, width))).collect();
    union(&shapes)
}

pub fn mask(extent: Rect, visible: &Path) -> Path {
    subtract(&rectangle(extent), visible)
}
