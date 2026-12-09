use omstr_path::{Point, Rect};

pub fn intersects(a: &Rect, b: &Rect) -> bool {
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

pub fn contains(rect: &Rect, point: Point) -> bool {
    point.x >= rect.min_x() && point.x < rect.max_x() && point.y >= rect.min_y() && point.y < rect.max_y()
}
