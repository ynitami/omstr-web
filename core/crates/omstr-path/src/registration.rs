use crate::geometry::{AffineTransform, Point};

pub const MINIMUM_POINTS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointCorrespondence {
    pub source: Point,
    pub target: Point,
}

impl PointCorrespondence {
    pub fn new(source: Point, target: Point) -> Self {
        PointCorrespondence { source, target }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegistrationFit {
    pub transform: AffineTransform,
    pub residuals: Vec<f64>,
}

impl RegistrationFit {
    pub fn root_mean_square(&self) -> f64 {
        if self.residuals.is_empty() {
            return 0.0;
        }
        (self.residuals.iter().map(|r| r * r).sum::<f64>() / self.residuals.len() as f64).sqrt()
    }

    pub fn scale(&self) -> f64 {
        self.transform.a.hypot(self.transform.b)
    }

    pub fn rotation_degrees(&self) -> f64 {
        self.transform.b.atan2(self.transform.a).to_degrees()
    }
}

pub fn similarity(pairs: &[PointCorrespondence]) -> Option<RegistrationFit> {
    if pairs.len() < MINIMUM_POINTS {
        return None;
    }
    let n = pairs.len() as f64;
    let mean = |pick: fn(&PointCorrespondence) -> Point| {
        Point::new(pairs.iter().map(|p| pick(p).x).sum::<f64>() / n, pairs.iter().map(|p| pick(p).y).sum::<f64>() / n)
    };
    let s_mean = mean(|p| p.source);
    let t_mean = mean(|p| p.target);
    let (mut spread, mut dot, mut cross) = (0.0, 0.0, 0.0);
    for p in pairs {
        let s = p.source - s_mean;
        let t = p.target - t_mean;
        spread += s.dot(s);
        dot += s.dot(t);
        cross += s.cross(t);
    }
    if spread <= 1e-12 {
        return None;
    }
    let (a, b) = (dot / spread, cross / spread);
    let transform =
        AffineTransform::new(a, b, -b, a, t_mean.x - (a * s_mean.x - b * s_mean.y), t_mean.y - (b * s_mean.x + a * s_mean.y));
    let residuals = pairs.iter().map(|p| transform.apply(p.source).distance(p.target)).collect();
    Some(RegistrationFit { transform, residuals })
}
