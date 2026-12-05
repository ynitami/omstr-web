use omstr_model::primitives::MapPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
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
