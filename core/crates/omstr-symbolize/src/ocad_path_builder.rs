use omstr_ocad::OcadCoordinate;
use omstr_path::{Path, Point};

pub struct OcadPathBuilder;

impl OcadPathBuilder {
    pub fn point(c: &OcadCoordinate) -> Point {
        Point::new(c.x_mm(), c.y_mm())
    }

    pub fn subpaths(coords: &[OcadCoordinate]) -> Vec<&[OcadCoordinate]> {
        let mut result = Vec::new();
        let mut begin = 0;
        for (i, c) in coords.iter().enumerate() {
            if c.starts_hole() && i > begin {
                result.push(&coords[begin..i]);
                begin = i;
            }
        }
        if begin < coords.len() {
            result.push(&coords[begin..]);
        }
        result
    }

    pub fn path(coords: &[OcadCoordinate], closed: bool) -> Path {
        let mut path = Path::new();
        for sub in Self::subpaths(coords) {
            Self::append(sub, &mut path, closed);
        }
        path
    }

    pub fn append(coords: &[OcadCoordinate], path: &mut Path, closed: bool) {
        let Some(first) = coords.iter().position(|c| !c.is_bezier_control()) else {
            return;
        };
        path.move_to(Self::point(&coords[first]));
        let mut i = first + 1;
        while i < coords.len() {
            let c = &coords[i];
            if c.is_first_bezier_control()
                && i + 2 < coords.len()
                && coords[i + 1].is_second_bezier_control()
                && !coords[i + 2].is_bezier_control()
            {
                path.cubic_to(Self::point(c), Self::point(&coords[i + 1]), Self::point(&coords[i + 2]));
                i += 3;
            } else if c.is_bezier_control() {
                i += 1;
            } else {
                path.line_to(Self::point(c));
                i += 1;
            }
        }
        if closed {
            path.close();
        }
    }
}
