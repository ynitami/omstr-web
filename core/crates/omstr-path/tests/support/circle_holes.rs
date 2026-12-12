use super::json::Json;
use super::scene::{point, rect};
use omstr_path::{region, Path, Rect};

pub const ROWS_PER_UNIT: f64 = 100.0;
pub const CIRCLE_TOLERANCE: f64 = 1e-6;

pub struct Holes {
    pub frame: Rect,
    pub circles: Vec<Path>,
}

impl Holes {
    pub fn of(white: &Json) -> Holes {
        assert_eq!(white.get("op").text(), "subtract");
        assert_eq!(white.get("base").get("op").text(), "rectangle");
        assert_eq!(white.get("cut").get("op").text(), "union");
        let circles = white
            .get("cut")
            .get("paths")
            .array()
            .iter()
            .map(|c| {
                assert_eq!(c.get("op").text(), "circle");
                region::circle(point(c.get("center")), c.get("radius").number())
            })
            .collect();
        Holes { frame: rect(white.get("base").get("rect")), circles }
    }

    fn spans(&self, rows: usize, side: usize, events: &mut [Vec<(f64, usize, i32)>]) {
        let row_y = |k: usize| self.frame.min_y() + (k as f64 + 0.5) / ROWS_PER_UNIT;
        for circle in &self.circles {
            for line in circle.flatten(CIRCLE_TOLERANCE) {
                let n = line.points.len();
                let mut crossings: Vec<(usize, f64)> = Vec::new();
                for i in 0..n {
                    let (a, b) = (line.points[i], line.points[(i + 1) % n]);
                    let lo = a.y.min(b.y);
                    let first = ((lo - self.frame.min_y()) * ROWS_PER_UNIT - 0.5).ceil().max(0.0) as usize;
                    for k in first..rows {
                        let y = row_y(k);
                        if y >= a.y.max(b.y) {
                            break;
                        }
                        if (a.y > y) != (b.y > y) {
                            crossings.push((k, a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y)));
                        }
                    }
                }
                crossings.sort_by(|p, q| p.0.cmp(&q.0).then(p.1.total_cmp(&q.1)));
                for pair in crossings.as_chunks::<2>().0 {
                    assert_eq!(pair[0].0, pair[1].0, "a circle crosses each row twice");
                    events[pair[0].0].push((pair[0].1, side, 1));
                    events[pair[0].0].push((pair[1].1, side, -1));
                }
            }
        }
    }

    pub fn symmetric_difference_scanline_area(&self, other: &Holes) -> f64 {
        assert_eq!(self.frame, other.frame);
        let rows = (self.frame.height * ROWS_PER_UNIT).round() as usize;
        let mut events: Vec<Vec<(f64, usize, i32)>> = vec![Vec::new(); rows];
        self.spans(rows, 0, &mut events);
        other.spans(rows, 1, &mut events);
        let (left, right) = (self.frame.min_x(), self.frame.max_x());
        events
            .iter_mut()
            .map(|row| {
                row.sort_by(|p, q| p.0.total_cmp(&q.0));
                let mut inside = [0i32; 2];
                let mut previous = left;
                let mut length = 0.0;
                for &(x, side, delta) in row.iter() {
                    let x = x.clamp(left, right);
                    if (inside[0] > 0) != (inside[1] > 0) {
                        length += x - previous;
                    }
                    previous = x;
                    inside[side] += delta;
                }
                length
            })
            .sum::<f64>()
            / ROWS_PER_UNIT
    }
}
