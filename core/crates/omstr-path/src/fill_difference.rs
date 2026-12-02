use crate::geometry::{bounds_of, Point, Rect};
use crate::path::{Path, PathElement};
use std::collections::HashMap;

impl Path {
    pub fn fill_difference_bounds(&self, other: &Path) -> Option<Rect> {
        let mut counts: HashMap<Vec<u64>, (Vec<Point>, i64)> = HashMap::new();
        for (segment, delta) in self.directed_segments().into_iter().map(|s| (s, 1)).chain(other.directed_segments().into_iter().map(|s| (s, -1))) {
            let entry = counts.entry(key(&segment)).or_insert((segment, 0));
            entry.1 += delta;
        }
        bounds_of(counts.into_values().filter(|(_, count)| *count != 0).flat_map(|(points, _)| points))
    }

    fn directed_segments(&self) -> Vec<Vec<Point>> {
        let mut segments = Vec::new();
        let (mut current, mut start, mut open) = (Point::ZERO, Point::ZERO, false);
        let close_implicitly = |segments: &mut Vec<Vec<Point>>, current: Point, start: Point, open: &mut bool| {
            if *open && current != start {
                segments.push(vec![current, start]);
            }
            *open = false;
        };
        for element in self.elements() {
            match *element {
                PathElement::MoveTo(p) => {
                    close_implicitly(&mut segments, current, start, &mut open);
                    current = p;
                    start = p;
                    open = true;
                }
                PathElement::LineTo(p) => {
                    segments.push(vec![current, p]);
                    current = p;
                }
                PathElement::QuadTo(c, p) => {
                    segments.push(vec![current, c, p]);
                    current = p;
                }
                PathElement::CubicTo(c1, c2, p) => {
                    segments.push(vec![current, c1, c2, p]);
                    current = p;
                }
                PathElement::Close => {
                    close_implicitly(&mut segments, current, start, &mut open);
                    current = start;
                }
            }
        }
        close_implicitly(&mut segments, current, start, &mut open);
        segments
    }
}

fn key(points: &[Point]) -> Vec<u64> {
    points.iter().flat_map(|p| [p.x, p.y]).map(|v| if v == 0.0 { 0.0f64.to_bits() } else { v.to_bits() }).collect()
}
