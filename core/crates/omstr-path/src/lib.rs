mod engine;
mod fill_difference;
mod geometry;
mod loops;
mod ops;
mod path;
pub mod region;
pub mod registration;
mod segmented;
mod stroke;

pub use geometry::{bounds_of, AffineTransform, Point, Rect};
pub use loops::Loop;
pub use ops::{Fill, FillRule};
pub use path::{Path, PathElement, Polyline, DEFAULT_TOLERANCE, QUARTER_ARC_HANDLE};
pub use segmented::{circle_arcs, CubicBezier, Nearest, NearestFinder, PathSegment, SegmentedPath, ARC_LENGTH_STEP, NEAREST_STEP};
pub use stroke::{LineCap, LineJoin, StrokeError, StrokeStyle};
