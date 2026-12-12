use std::ops::{Add, Sub};

/// 地図の上の平面座標。単位は地上の m、y は地図の上向き
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Xy {
    pub x: f64,
    pub y: f64,
}

impl Add for Xy {
    type Output = Xy;

    fn add(self, other: Xy) -> Xy {
        Xy::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Xy {
    type Output = Xy;

    fn sub(self, other: Xy) -> Xy {
        Xy::new(self.x - other.x, self.y - other.y)
    }
}

impl Xy {
    pub const fn new(x: f64, y: f64) -> Self {
        Xy { x, y }
    }

    pub fn scale(self, factor: f64) -> Xy {
        Xy::new(self.x * factor, self.y * factor)
    }

    pub fn dot(self, other: Xy) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    pub fn distance(self, other: Xy) -> f64 {
        (self - other).length()
    }

    /// 地図の上を 0 度とし、時計回り
    pub fn bearing_to(self, other: Xy) -> f64 {
        let d = other - self;
        d.x.atan2(d.y).to_degrees().rem_euclid(360.0)
    }

    pub fn normalized(self) -> Option<Xy> {
        let length = self.length();
        (length > 1e-9).then(|| self.scale(1.0 / length))
    }
}

pub fn angle_difference(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

pub fn signed_turn(from_bearing: f64, to_bearing: f64) -> f64 {
    (to_bearing - from_bearing + 540.0).rem_euclid(360.0) - 180.0
}

pub fn distance_to_segment(p: Xy, a: Xy, b: Xy) -> f64 {
    let ab = b - a;
    let length_squared = ab.dot(ab);
    if length_squared < 1e-12 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / length_squared).clamp(0.0, 1.0);
    p.distance(a + ab.scale(t))
}

pub fn path_length(path: &[Xy]) -> f64 {
    path.windows(2).map(|pair| pair[0].distance(pair[1])).sum()
}

/// 道のりに沿って step_m ごとに置き直す。最初の点は残し、端数は捨てる
pub fn resample(path: &[Xy], step_m: f64) -> Vec<Xy> {
    let Some(&first) = path.first() else { return Vec::new() };
    let mut result = vec![first];
    let mut carried = 0.0;
    for pair in path.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = a.distance(b);
        let mut along = step_m - carried;
        while along <= length {
            result.push(a + (b - a).scale(along / length));
            along += step_m;
        }
        carried = (carried + length) % step_m;
    }
    result
}

/// 道のりを count 等分した点（両端を含む count + 1 個）
pub fn divide(path: &[Xy], count: usize) -> Vec<Xy> {
    let total = path_length(path);
    if path.len() < 2 || total < 1e-9 {
        return vec![path.first().copied().unwrap_or_default(); count + 1];
    }
    let mut result = Vec::with_capacity(count + 1);
    let mut segment = 0;
    let mut walked = 0.0;
    for i in 0..=count {
        let target = total * i as f64 / count as f64;
        while segment + 2 < path.len() && walked + path[segment].distance(path[segment + 1]) < target {
            walked += path[segment].distance(path[segment + 1]);
            segment += 1;
        }
        let (a, b) = (path[segment], path[segment + 1]);
        let length = a.distance(b);
        let t = if length < 1e-12 { 0.0 } else { ((target - walked) / length).clamp(0.0, 1.0) };
        result.push(a + (b - a).scale(t));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearings_are_clockwise_from_map_up() {
        let origin = Xy::default();
        assert_eq!(origin.bearing_to(Xy::new(0.0, 1.0)), 0.0);
        assert_eq!(origin.bearing_to(Xy::new(1.0, 0.0)), 90.0);
        assert_eq!(origin.bearing_to(Xy::new(0.0, -1.0)), 180.0);
        assert_eq!(angle_difference(350.0, 10.0), 20.0);
        assert_eq!(signed_turn(350.0, 10.0), 20.0);
    }

    #[test]
    fn dividing_a_bent_path_spaces_points_evenly() {
        let path = [Xy::new(0.0, 0.0), Xy::new(10.0, 0.0), Xy::new(10.0, 10.0)];
        let points = divide(&path, 4);
        assert_eq!(points.len(), 5);
        assert!(points[2].distance(Xy::new(10.0, 0.0)) < 1e-9);
        assert!(points[4].distance(Xy::new(10.0, 10.0)) < 1e-9);
    }
}
