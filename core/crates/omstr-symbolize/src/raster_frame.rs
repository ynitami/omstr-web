use omstr_path::{Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RasterFrame {
    pub region: Rect,
    pub pixels_per_mm: f64,
}

impl RasterFrame {
    pub fn new(region: Rect, pixels_per_mm: f64) -> Self {
        RasterFrame { region, pixels_per_mm }
    }

    pub fn with_dpi(region: Rect, dpi: f64) -> Self {
        Self::new(region, dpi / 25.4)
    }

    pub fn pixel_width(&self) -> i64 {
        (self.region.width * self.pixels_per_mm).round() as i64
    }

    pub fn pixel_height(&self) -> i64 {
        (self.region.height * self.pixels_per_mm).round() as i64
    }

    pub fn pixel(&self, point: Point) -> Point {
        Point::new(
            (point.x - self.region.min_x()) * self.pixels_per_mm,
            (self.region.max_y() - point.y) * self.pixels_per_mm,
        )
    }
}
