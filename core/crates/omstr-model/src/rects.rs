use omstr_path::{AffineTransform, Point, Rect};

use crate::primitives::MapRect;

pub fn map_rect(rect: &MapRect) -> Rect {
    Rect::new(rect.min_x, rect.min_y, rect.max_x - rect.min_x, rect.max_y - rect.min_y)
}

pub fn rect_center(rect: &Rect) -> Point {
    Point::new(rect.mid_x(), rect.mid_y())
}

pub fn rect_intersection(a: &Rect, b: &Rect) -> Option<Rect> {
    let (a, b) = (Rect::new(a.x, a.y, a.width, a.height), Rect::new(b.x, b.y, b.width, b.height));
    let (min_x, max_x) = (a.min_x().max(b.min_x()), a.max_x().min(b.max_x()));
    let (min_y, max_y) = (a.min_y().max(b.min_y()), a.max_y().min(b.max_y()));
    (min_x <= max_x && min_y <= max_y).then(|| Rect::new(min_x, min_y, max_x - min_x, max_y - min_y))
}

pub fn rect_applying(rect: &Rect, transform: &AffineTransform) -> Rect {
    let corners = [
        Point::new(rect.min_x(), rect.min_y()),
        Point::new(rect.max_x(), rect.min_y()),
        Point::new(rect.min_x(), rect.max_y()),
        Point::new(rect.max_x(), rect.max_y()),
    ]
    .map(|corner| transform.apply(corner));
    let min_x = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let max_x = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let min_y = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let max_y = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

pub fn rect_is_finite(rect: &Rect) -> bool {
    [rect.x, rect.y, rect.width, rect.height].iter().all(|value| value.is_finite())
}
