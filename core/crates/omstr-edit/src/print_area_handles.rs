use omstr_model::primitives::{MapPoint, MapRect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Low,
    Middle,
    High,
}

impl Side {
    pub const ALL: [Side; 3] = [Side::Low, Side::Middle, Side::High];

    fn coordinate(self, low: f64, high: f64) -> f64 {
        match self {
            Side::Low => low,
            Side::Middle => (low + high) / 2.0,
            Side::High => high,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PrintAreaHandle {
    pub x: Side,
    pub y: Side,
}

impl PrintAreaHandle {
    pub const fn new(x: Side, y: Side) -> PrintAreaHandle {
        PrintAreaHandle { x, y }
    }

    pub fn all() -> Vec<PrintAreaHandle> {
        Side::ALL
            .iter()
            .flat_map(|y| Side::ALL.iter().map(move |x| PrintAreaHandle::new(*x, *y)))
            .filter(|handle| handle.x != Side::Middle || handle.y != Side::Middle)
            .collect()
    }

    pub fn position(&self, rect: &MapRect) -> MapPoint {
        MapPoint::new(self.x.coordinate(rect.min_x, rect.max_x), self.y.coordinate(rect.min_y, rect.max_y))
    }

    pub fn resized(&self, rect: &MapRect, point: MapPoint, minimum_size: f64) -> MapRect {
        let mut resized = *rect;
        match self.x {
            Side::Low => resized.min_x = point.x.min(rect.max_x - minimum_size),
            Side::High => resized.max_x = point.x.max(rect.min_x + minimum_size),
            Side::Middle => {}
        }
        match self.y {
            Side::Low => resized.min_y = point.y.min(rect.max_y - minimum_size),
            Side::High => resized.max_y = point.y.max(rect.min_y + minimum_size),
            Side::Middle => {}
        }
        resized
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrintAreaHit {
    Handle(PrintAreaHandle),
    Inside,
}

impl PrintAreaHit {
    pub fn hit(point: MapPoint, rect: &MapRect, handle_radius: f64, edge_tolerance: f64) -> Option<PrintAreaHit> {
        let mut nearest: Option<(PrintAreaHandle, f64)> = None;
        for handle in PrintAreaHandle::all() {
            let distance = handle.position(rect).distance(&point);
            if nearest.is_none_or(|(_, best)| distance < best) {
                nearest = Some((handle, distance));
            }
        }
        if let Some((handle, distance)) = nearest {
            if distance <= handle_radius {
                return Some(PrintAreaHit::Handle(handle));
            }
        }
        let within_x = point.x >= rect.min_x - edge_tolerance && point.x <= rect.max_x + edge_tolerance;
        let within_y = point.y >= rect.min_y - edge_tolerance && point.y <= rect.max_y + edge_tolerance;
        if !within_x || !within_y {
            return None;
        }
        if (point.x - rect.min_x).abs() <= edge_tolerance {
            return Some(PrintAreaHit::Handle(PrintAreaHandle::new(Side::Low, Side::Middle)));
        }
        if (point.x - rect.max_x).abs() <= edge_tolerance {
            return Some(PrintAreaHit::Handle(PrintAreaHandle::new(Side::High, Side::Middle)));
        }
        if (point.y - rect.min_y).abs() <= edge_tolerance {
            return Some(PrintAreaHit::Handle(PrintAreaHandle::new(Side::Middle, Side::Low)));
        }
        if (point.y - rect.max_y).abs() <= edge_tolerance {
            return Some(PrintAreaHit::Handle(PrintAreaHandle::new(Side::Middle, Side::High)));
        }
        Some(PrintAreaHit::Inside)
    }
}

pub fn moved(rect: &MapRect, dx: f64, dy: f64) -> MapRect {
    MapRect::new(rect.min_x + dx, rect.min_y + dy, rect.max_x + dx, rect.max_y + dy)
}
