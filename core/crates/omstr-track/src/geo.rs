const EARTH_RADIUS_M: f64 = 6_371_008.8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatLon {
    pub lat: f64,
    pub lon: f64,
}

impl LatLon {
    pub fn new(lat: f64, lon: f64) -> Self {
        LatLon { lat, lon }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Xy {
    pub x: f64,
    pub y: f64,
}

impl Xy {
    pub fn new(x: f64, y: f64) -> Self {
        Xy { x, y }
    }

    pub fn add(self, other: Xy) -> Xy {
        Xy::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(self, other: Xy) -> Xy {
        Xy::new(self.x - other.x, self.y - other.y)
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
        self.sub(other).length()
    }

    pub fn bearing_to(self, other: Xy) -> f64 {
        let d = other.sub(self);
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

pub fn distance_to_segment(p: Xy, a: Xy, b: Xy) -> f64 {
    let ab = b.sub(a);
    let length_squared = ab.dot(ab);
    if length_squared < 1e-12 {
        return p.distance(a);
    }
    let t = (p.sub(a).dot(ab) / length_squared).clamp(0.0, 1.0);
    p.distance(a.add(ab.scale(t)))
}

/// 数km四方なら誤差は数cm。地図座標が要る段では omstr-model の Georeferencer に差し替える
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalFrame {
    origin: LatLon,
    cos_lat: f64,
}

impl LocalFrame {
    pub fn new(origin: LatLon) -> Self {
        LocalFrame { origin, cos_lat: origin.lat.to_radians().cos() }
    }

    pub fn centered_on(points: &[LatLon]) -> Self {
        let count = points.len().max(1) as f64;
        let lat = points.iter().map(|p| p.lat).sum::<f64>() / count;
        let lon = points.iter().map(|p| p.lon).sum::<f64>() / count;
        LocalFrame::new(LatLon::new(lat, lon))
    }

    pub fn to_xy(&self, point: LatLon) -> Xy {
        Xy::new(
            (point.lon - self.origin.lon).to_radians() * EARTH_RADIUS_M * self.cos_lat,
            (point.lat - self.origin.lat).to_radians() * EARTH_RADIUS_M,
        )
    }

    pub fn to_lat_lon(&self, point: Xy) -> LatLon {
        LatLon::new(
            self.origin.lat + (point.y / EARTH_RADIUS_M).to_degrees(),
            self.origin.lon + (point.x / (EARTH_RADIUS_M * self.cos_lat)).to_degrees(),
        )
    }
}
