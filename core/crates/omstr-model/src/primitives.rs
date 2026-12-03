use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use omstr_path::{AffineTransform, Point};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub struct EntityID<Tag> {
    raw_value: String,
    tag: PhantomData<fn() -> Tag>,
}

impl<Tag> EntityID<Tag> {
    pub fn new(raw_value: impl Into<String>) -> Self {
        EntityID { raw_value: raw_value.into(), tag: PhantomData }
    }

    pub fn from_random_bytes(bytes: [u8; 16]) -> Self {
        let mut uuid = bytes;
        uuid[6] = (uuid[6] & 0x0f) | 0x40;
        uuid[8] = (uuid[8] & 0x3f) | 0x80;
        let hex: Vec<String> = uuid.iter().map(|byte| format!("{byte:02x}")).collect();
        EntityID::new(format!(
            "{}-{}-{}-{}-{}",
            hex[0..4].concat(),
            hex[4..6].concat(),
            hex[6..8].concat(),
            hex[8..10].concat(),
            hex[10..16].concat()
        ))
    }

    pub fn raw_value(&self) -> &str {
        &self.raw_value
    }
}

impl<Tag> Clone for EntityID<Tag> {
    fn clone(&self) -> Self {
        EntityID::new(self.raw_value.clone())
    }
}

impl<Tag> PartialEq for EntityID<Tag> {
    fn eq(&self, other: &Self) -> bool {
        self.raw_value == other.raw_value
    }
}

impl<Tag> Eq for EntityID<Tag> {}

impl<Tag> Hash for EntityID<Tag> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw_value.hash(state);
    }
}

impl<Tag> PartialOrd for EntityID<Tag> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<Tag> Ord for EntityID<Tag> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw_value.cmp(&other.raw_value)
    }
}

impl<Tag> fmt::Debug for EntityID<Tag> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.raw_value, f)
    }
}

impl<Tag> fmt::Display for EntityID<Tag> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw_value)
    }
}

impl<Tag> Serialize for EntityID<Tag> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.raw_value)
    }
}

impl<'de, Tag> Deserialize<'de> for EntityID<Tag> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(EntityID::new)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapPoint {
    pub x: f64,
    pub y: f64,
}

impl MapPoint {
    pub const fn new(x: f64, y: f64) -> Self {
        MapPoint { x, y }
    }

    pub fn point(&self) -> Point {
        Point::new(self.x, self.y)
    }

    pub fn distance(&self, other: &MapPoint) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }
}

impl From<Point> for MapPoint {
    fn from(point: Point) -> Self {
        MapPoint::new(point.x, point.y)
    }
}

impl std::ops::Add for MapPoint {
    type Output = MapPoint;
    fn add(self, other: MapPoint) -> MapPoint {
        MapPoint::new(self.x + other.x, self.y + other.y)
    }
}

impl std::ops::Sub for MapPoint {
    type Output = MapPoint;
    fn sub(self, other: MapPoint) -> MapPoint {
        MapPoint::new(self.x - other.x, self.y - other.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRect {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl MapRect {
    pub const fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Self {
        MapRect { min_x, min_y, max_x, max_y }
    }

    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    pub fn height(&self) -> f64 {
        self.max_y - self.min_y
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AffineTransform2D {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub tx: f64,
    pub ty: f64,
}

impl AffineTransform2D {
    pub const IDENTITY: AffineTransform2D = AffineTransform2D { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 };

    pub fn affine_transform(&self) -> AffineTransform {
        AffineTransform::new(self.a, self.b, self.c, self.d, self.tx, self.ty)
    }

    pub fn apply(&self, p: MapPoint) -> MapPoint {
        self.affine_transform().apply(p.point()).into()
    }
}

impl From<AffineTransform> for AffineTransform2D {
    fn from(t: AffineTransform) -> Self {
        AffineTransform2D { a: t.a, b: t.b, c: t.c, d: t.d, tx: t.tx, ty: t.ty }
    }
}
