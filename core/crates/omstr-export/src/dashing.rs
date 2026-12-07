use omstr_path::{Path, Point, DEFAULT_TOLERANCE};

pub fn dashed(path: &Path, lengths: &[f64]) -> Path {
    if !draws_dashes(lengths) {
        return path.clone();
    }
    let mut result = Path::new();
    for line in path.flatten(DEFAULT_TOLERANCE) {
        let mut points = line.points;
        if line.closed && points.first() != points.last() {
            points.push(points[0]);
        }
        for piece in DashWalk::new(lengths).pieces(&points) {
            result.add_lines(&piece);
        }
    }
    result
}

fn draws_dashes(lengths: &[f64]) -> bool {
    !lengths.is_empty() && lengths.iter().all(|length| length.is_finite() && *length >= 0.0) && lengths.iter().sum::<f64>() > 0.0
}

struct DashWalk<'a> {
    lengths: &'a [f64],
    index: usize,
    left: f64,
    on: bool,
}

impl<'a> DashWalk<'a> {
    fn new(lengths: &'a [f64]) -> DashWalk<'a> {
        DashWalk { lengths, index: 0, left: lengths[0], on: true }
    }

    fn advance(&mut self) {
        self.index = (self.index + 1) % self.lengths.len();
        self.left = self.lengths[self.index];
        self.on = !self.on;
    }

    fn pieces(mut self, points: &[Point]) -> Vec<Vec<Point>> {
        let mut pieces = Vec::new();
        let mut current: Vec<Point> = Vec::new();
        if self.on {
            current.push(points[0]);
        }
        for pair in points.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            let length = start.distance(end);
            let mut travelled = 0.0;
            while length - travelled > self.left {
                travelled += self.left;
                let at = start.lerp(end, travelled / length);
                if self.on {
                    current.push(at);
                    pieces.push(std::mem::take(&mut current));
                } else {
                    current = vec![at];
                }
                self.advance();
            }
            self.left -= length - travelled;
            if self.on {
                current.push(end);
            }
        }
        if self.on {
            pieces.push(current);
        }
        pieces.into_iter().filter(|piece| has_length(piece)).collect()
    }
}

fn has_length(piece: &[Point]) -> bool {
    piece.windows(2).any(|pair| pair[0] != pair[1])
}
