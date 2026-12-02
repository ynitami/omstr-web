use omstr_path::Point;

pub struct DistanceFieldOracle {
    pub circles: Vec<(Point, f64)>,
    pub segments: Vec<(Point, Point)>,
    pub half_width: f64,
}

impl DistanceFieldOracle {
    pub fn new(circles: Vec<(Point, f64)>, polylines: &[Vec<Point>], half_width: f64) -> Self {
        let segments = polylines.iter().flat_map(|line| line.windows(2).map(|w| (w[0], w[1]))).collect();
        DistanceFieldOracle { circles, segments, half_width }
    }

    pub fn covers(&self, p: Point) -> bool {
        if self.circles.iter().any(|(c, r)| p.distance(*c) <= *r) {
            return true;
        }
        self.segments.iter().any(|(a, b)| {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy)) <= self.half_width
        })
    }

    pub fn area(&self) -> f64 {
        self.area_with_step(0.01)
    }

    pub fn area_with_step(&self, step: f64) -> f64 {
        let h = self.half_width;
        let xs: Vec<f64> = self
            .circles
            .iter()
            .flat_map(|(c, r)| [c.x - r, c.x + r])
            .chain(self.segments.iter().flat_map(|(a, b)| [a.x - h, b.x - h, a.x + h, b.x + h]))
            .collect();
        let ys: Vec<f64> = self
            .circles
            .iter()
            .flat_map(|(c, r)| [c.y - r, c.y + r])
            .chain(self.segments.iter().flat_map(|(a, b)| [a.y - h, b.y - h, a.y + h, b.y + h]))
            .collect();
        if xs.is_empty() {
            return 0.0;
        }
        let min_x = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let min_y = ys.iter().copied().fold(f64::INFINITY, f64::min);
        let max_y = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut count = 0usize;
        let mut y = min_y + step / 2.0;
        while y < max_y {
            let mut x = min_x + step / 2.0;
            while x < max_x {
                if self.covers(Point::new(x, y)) {
                    count += 1;
                }
                x += step;
            }
            y += step;
        }
        count as f64 * step * step
    }
}
