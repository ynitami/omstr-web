use omstr_model::primitives::{AffineTransform2D, MapPoint, MapRect};

pub const DEFAULT_PIXELS_PER_MILLIMETRE: f64 = 300.0 / 25.4;
pub const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NativeSize {
    PdfMediaBox(MapRect),
    Image { width: u32, height: u32 },
}

pub fn native_bounds(size: NativeSize, pixels_per_millimetre: Option<f64>) -> MapRect {
    match size {
        NativeSize::PdfMediaBox(box_) => {
            let s = MILLIMETRES_PER_POINT;
            MapRect::new(box_.min_x * s, box_.min_y * s, box_.min_x * s + box_.width() * s, box_.min_y * s + box_.height() * s)
        }
        NativeSize::Image { width, height } => {
            let ppmm = pixels_per_millimetre.unwrap_or(DEFAULT_PIXELS_PER_MILLIMETRE);
            MapRect::new(0.0, -f64::from(height) / ppmm, f64::from(width) / ppmm, 0.0)
        }
    }
}

pub fn reference_bounds(native: MapRect, to_reference: &AffineTransform2D) -> MapRect {
    let corners = [
        MapPoint { x: native.min_x, y: native.min_y },
        MapPoint { x: native.max_x, y: native.min_y },
        MapPoint { x: native.min_x, y: native.max_y },
        MapPoint { x: native.max_x, y: native.max_y },
    ]
    .map(|p| to_reference.apply(p));
    let fold = |pick: fn(&MapPoint) -> f64, better: fn(f64, f64) -> f64| corners.iter().map(pick).fold(pick(&corners[0]), better);
    MapRect::new(fold(|p| p.x, f64::min), fold(|p| p.y, f64::min), fold(|p| p.x, f64::max), fold(|p| p.y, f64::max))
}
