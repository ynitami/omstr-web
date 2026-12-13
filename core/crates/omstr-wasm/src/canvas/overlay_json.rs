use omstr_export::canvas_overlay::{FillRule, OverlayItem, OverlayPart, OverlayStroke, Rgba};
use omstr_symbolize::omstr_path::{Path, PathElement};
use serde::ser::{SerializeSeq, SerializeStruct};
use serde::{Serialize, Serializer};

pub fn overlay_json(items: &[OverlayItem]) -> String {
    serde_json::to_string(&items.iter().map(ItemJson).collect::<Vec<_>>()).unwrap_or_else(|_| "[]".to_string())
}

struct ItemJson<'a>(&'a OverlayItem);
struct PartsJson<'a>(&'a [OverlayPart]);
struct PartJson<'a>(&'a OverlayPart);
struct PathJson<'a>(&'a Path);
struct ElementJson<'a>(&'a PathElement);
struct FillJson(Rgba, FillRule);
struct StrokeJson<'a>(&'a OverlayStroke);
struct RgbaJson<'a>(&'a Rgba);

impl Serialize for ItemJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let item = self.0;
        let mut fields = serializer.serialize_struct("OverlayItem", 5)?;
        fields.serialize_field("clipOut", &PartsJson(&item.clip_out))?;
        fields.serialize_field("fill", &item.fill.map(|(color, rule)| FillJson(color, rule)))?;
        fields.serialize_field("kind", item.kind)?;
        fields.serialize_field("parts", &PartsJson(&item.parts))?;
        fields.serialize_field("stroke", &item.stroke.as_ref().map(StrokeJson))?;
        fields.end()
    }
}

impl Serialize for PartsJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(PartJson))
    }
}

impl Serialize for PartJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (anchor, path) = match self.0 {
            OverlayPart::Map(path) => (None, path),
            OverlayPart::Screen { anchor, path } => (Some([anchor.x, anchor.y]), path),
        };
        let mut fields = serializer.serialize_struct("OverlayPart", 2)?;
        fields.serialize_field("anchor", &anchor)?;
        fields.serialize_field("d", &PathJson(path))?;
        fields.end()
    }
}

impl Serialize for PathJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.elements().iter().map(ElementJson))
    }
}

impl Serialize for ElementJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (letter, numbers): (&str, &[f64]) = match self.0 {
            PathElement::MoveTo(p) => ("M", &[p.x, p.y]),
            PathElement::LineTo(p) => ("L", &[p.x, p.y]),
            PathElement::QuadTo(c, p) => ("Q", &[c.x, c.y, p.x, p.y]),
            PathElement::CubicTo(a, b, p) => ("C", &[a.x, a.y, b.x, b.y, p.x, p.y]),
            PathElement::Close => ("Z", &[]),
        };
        let mut sequence = serializer.serialize_seq(Some(1 + numbers.len()))?;
        sequence.serialize_element(letter)?;
        for number in numbers {
            sequence.serialize_element(number)?;
        }
        sequence.end()
    }
}

impl Serialize for FillJson {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("OverlayFill", 2)?;
        fields.serialize_field("color", &RgbaJson(&self.0))?;
        fields.serialize_field("rule", if self.1 == FillRule::EvenOdd { "evenodd" } else { "nonzero" })?;
        fields.end()
    }
}

impl Serialize for StrokeJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let stroke = self.0;
        let mut fields = serializer.serialize_struct("OverlayStroke", 4)?;
        fields.serialize_field("color", &RgbaJson(&stroke.color))?;
        fields.serialize_field("dash", &stroke.dash)?;
        fields.serialize_field("round", &stroke.round)?;
        fields.serialize_field("width", &stroke.width)?;
        fields.end()
    }
}

impl Serialize for RgbaJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let color = self.0;
        [color.red, color.green, color.blue, color.alpha].serialize(serializer)
    }
}
