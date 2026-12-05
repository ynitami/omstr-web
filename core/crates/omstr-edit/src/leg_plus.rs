use omstr_model::primitives::MapPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegPlus {
    pub segment: usize,
    pub position: MapPoint,
}

impl LegPlus {
    pub const REACH_POINTS: f64 = 9.0;

    pub fn new(segment: usize, position: MapPoint) -> Self {
        LegPlus { segment, position }
    }
}
