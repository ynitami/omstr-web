use std::collections::HashSet;

use omstr_model::custom_objects::{
    CustomColor, CustomColorID, CustomGeometry, CustomLayers, CustomObject, CustomObjectID, CustomSymbol, CustomSymbolID, CustomSymbolKind,
    LayerOrder, LayerTier, LineDash, TextAlignment,
};
use omstr_model::event::{CourseID, Event};
use omstr_model::north_lines::RGBColor;
use omstr_model::primitives::MapPoint;
use omstr_model::text::is_whitespace_or_newline;

use crate::event_editing::new_id;
use crate::tool::CustomSymbolShape;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CustomEditError {
    NoSuchColor,
    NoSuchSymbol,
    NoSuchObject,
    ColorInUse(CustomColorID),
    SymbolInUse(CustomSymbolID),
    NonPositiveSize,
    GeometryDoesNotFitSymbol,
    EmptyText,
    UnknownCourse(CourseID),
}

impl CustomEditError {
    pub fn error_description(&self) -> &'static str {
        match self {
            CustomEditError::NoSuchColor => "色が見つかりません",
            CustomEditError::NoSuchSymbol => "記号が見つかりません",
            CustomEditError::NoSuchObject => "オブジェクトが見つかりません",
            CustomEditError::ColorInUse(_) => "この色を使う記号があります。先に記号の色を変えるか、記号を消してください",
            CustomEditError::SymbolInUse(_) => "この記号を使うオブジェクトが地図にあります。先にオブジェクトを消してください",
            CustomEditError::NonPositiveSize => "大きさは 0 より大きくしてください",
            CustomEditError::GeometryDoesNotFitSymbol => "記号の種類と形が合いません。線は 2 点以上、面は 3 点以上が要ります",
            CustomEditError::EmptyText => "文字を入れてください",
            CustomEditError::UnknownCourse(_) => "表示するコースに、無いコースが入っています",
        }
    }
}

pub fn layer_tier_label(tier: LayerTier) -> &'static str {
    match tier {
        LayerTier::BelowUnderlay => "下絵より下",
        LayerTier::BetweenUnderlayBands => "下絵の 2 つの帯の間（Lower purple と同じ段）",
        LayerTier::AboveUnderlayBelowUpperPurple => "下絵より上・Upper purple より下",
        LayerTier::Top => "最上段",
    }
}

pub fn text_alignment_label(alignment: TextAlignment) -> &'static str {
    match alignment {
        TextAlignment::Left => "左",
        TextAlignment::Centre => "中央",
        TextAlignment::Right => "右",
    }
}

pub trait CustomSymbolKindReading {
    fn shape(&self) -> CustomSymbolShape;
    fn colors(&self) -> Vec<CustomColorID>;
    fn sizes(&self) -> Vec<f64>;
}

impl CustomSymbolKindReading for CustomSymbolKind {
    fn shape(&self) -> CustomSymbolShape {
        match self {
            CustomSymbolKind::Point { .. } => CustomSymbolShape::Point,
            CustomSymbolKind::Line { .. } => CustomSymbolShape::Line,
            CustomSymbolKind::Area { .. } => CustomSymbolShape::Area,
            CustomSymbolKind::Text { .. } => CustomSymbolShape::Text,
        }
    }

    fn colors(&self) -> Vec<CustomColorID> {
        match self {
            CustomSymbolKind::Point { color, .. } | CustomSymbolKind::Line { color, .. } | CustomSymbolKind::Text { color, .. } => {
                vec![color.clone()]
            }
            CustomSymbolKind::Area { fill, border, .. } => [fill, border].into_iter().flatten().cloned().collect(),
        }
    }

    fn sizes(&self) -> Vec<f64> {
        match self {
            CustomSymbolKind::Point { diameter, .. } => vec![*diameter],
            CustomSymbolKind::Line { width, dash: LineDash::Solid, .. } => vec![*width],
            CustomSymbolKind::Line { width, dash: LineDash::Dashed { dash, gap }, .. } => vec![*width, *dash, *gap],
            CustomSymbolKind::Area { border, border_width, .. } => {
                if border.is_some() {
                    vec![*border_width]
                } else {
                    Vec::new()
                }
            }
            CustomSymbolKind::Text { size, .. } => vec![*size],
        }
    }
}

pub trait CustomGeometryReading {
    fn fits(&self, shape: CustomSymbolShape) -> bool;
    fn moved(&self, dx: f64, dy: f64) -> CustomGeometry;
}

impl CustomGeometryReading for CustomGeometry {
    fn fits(&self, shape: CustomSymbolShape) -> bool {
        match (shape, self) {
            (CustomSymbolShape::Point | CustomSymbolShape::Text, CustomGeometry::Point(_)) => true,
            (CustomSymbolShape::Line, CustomGeometry::Path { points, .. }) => points.len() >= 2,
            (CustomSymbolShape::Area, CustomGeometry::Path { points, .. }) => points.len() >= 3,
            (CustomSymbolShape::Point | CustomSymbolShape::Text, CustomGeometry::Path { .. })
            | (CustomSymbolShape::Line | CustomSymbolShape::Area, CustomGeometry::Point(_)) => false,
        }
    }

    fn moved(&self, dx: f64, dy: f64) -> CustomGeometry {
        let shift = |p: &MapPoint| MapPoint::new(p.x + dx, p.y + dy);
        match self {
            CustomGeometry::Point(p) => CustomGeometry::Point(shift(p)),
            CustomGeometry::Path { points, closed } => CustomGeometry::Path { points: points.iter().map(shift).collect(), closed: *closed },
        }
    }
}

pub trait CustomLayersReading {
    fn color(&self, id: &CustomColorID) -> Option<&CustomColor>;
    fn symbol(&self, id: &CustomSymbolID) -> Option<&CustomSymbol>;
    fn object(&self, id: &CustomObjectID) -> Option<&CustomObject>;
    fn colors_in(&self, tier: LayerTier) -> Vec<&CustomColor>;
}

impl CustomLayersReading for CustomLayers {
    fn color(&self, id: &CustomColorID) -> Option<&CustomColor> {
        self.colors.iter().find(|color| &color.id == id)
    }

    fn symbol(&self, id: &CustomSymbolID) -> Option<&CustomSymbol> {
        self.symbols.iter().find(|symbol| &symbol.id == id)
    }

    fn object(&self, id: &CustomObjectID) -> Option<&CustomObject> {
        self.objects.iter().find(|object| &object.id == id)
    }

    fn colors_in(&self, tier: LayerTier) -> Vec<&CustomColor> {
        let mut colors: Vec<&CustomColor> = self.colors.iter().filter(|color| color.layer.tier == tier).collect();
        colors.sort_by_key(|color| color.layer.position);
        colors
    }
}

fn check_symbol(layers: &CustomLayers, symbol: &CustomSymbol) -> Result<(), CustomEditError> {
    if symbol.kind.colors().iter().any(|color| layers.color(color).is_none()) {
        return Err(CustomEditError::NoSuchColor);
    }
    if let CustomSymbolKind::Area { fill: None, border: None, .. } = symbol.kind {
        return Err(CustomEditError::NoSuchColor);
    }
    if !symbol.kind.sizes().iter().all(|&size| size > 0.0) {
        return Err(CustomEditError::NonPositiveSize);
    }
    Ok(())
}

fn check_object(layers: &CustomLayers, object: &CustomObject, known: &HashSet<CourseID>) -> Result<(), CustomEditError> {
    let symbol = layers.symbol(&object.symbol).ok_or(CustomEditError::NoSuchSymbol)?;
    let shape = symbol.kind.shape();
    if !object.geometry.fits(shape) {
        return Err(CustomEditError::GeometryDoesNotFitSymbol);
    }
    if shape == CustomSymbolShape::Text {
        let text = object
            .text
            .as_ref()
            .filter(|text| !text.string.trim_matches(is_whitespace_or_newline).is_empty())
            .ok_or(CustomEditError::EmptyText)?;
        if text.size.is_some_and(|size| size <= 0.0) {
            return Err(CustomEditError::NonPositiveSize);
        }
    }
    if let Some(unknown) = object.courses.iter().flatten().find(|course| !known.contains(*course)) {
        return Err(CustomEditError::UnknownCourse(unknown.clone()));
    }
    Ok(())
}

fn renumber(layers: &mut CustomLayers, tier: LayerTier) {
    let ordered: Vec<CustomColorID> = layers.colors_in(tier).into_iter().map(|color| color.id.clone()).collect();
    for (position, id) in ordered.iter().enumerate() {
        if let Some(color) = layers.colors.iter_mut().find(|color| &color.id == id) {
            color.layer.position = position as i64;
        }
    }
}

fn course_ids(event: &Event) -> HashSet<CourseID> {
    event.courses.iter().map(|course| course.id.clone()).collect()
}

pub fn add_custom_color(
    event: &mut Event,
    name: &str,
    rgb: RGBColor,
    tier: LayerTier,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> CustomColorID {
    let position = event.custom.colors_in(tier).iter().map(|color| color.layer.position).max().unwrap_or(-1) + 1;
    let color = CustomColor { id: new_id(random_bytes), name: name.to_string(), rgb, layer: LayerOrder { tier, position } };
    let id = color.id.clone();
    event.custom.colors.push(color);
    id
}

pub fn update_custom_color(event: &mut Event, id: &CustomColorID, name: Option<&str>, rgb: Option<RGBColor>) -> Result<(), CustomEditError> {
    let color = event.custom.colors.iter_mut().find(|color| &color.id == id).ok_or(CustomEditError::NoSuchColor)?;
    if let Some(name) = name {
        color.name = name.to_string();
    }
    if let Some(rgb) = rgb {
        color.rgb = rgb;
    }
    Ok(())
}

pub fn move_custom_color(event: &mut Event, id: &CustomColorID, tier: LayerTier, index: i64) -> Result<(), CustomEditError> {
    let current = event.custom.color(id).ok_or(CustomEditError::NoSuchColor)?.layer.tier;
    let mut others: Vec<CustomColorID> =
        event.custom.colors_in(tier).into_iter().filter(|color| &color.id != id).map(|color| color.id.clone()).collect();
    let at = index.clamp(0, others.len() as i64) as usize;
    others.insert(at, id.clone());
    for (position, other) in others.iter().enumerate() {
        if let Some(color) = event.custom.colors.iter_mut().find(|color| &color.id == other) {
            color.layer = LayerOrder { tier, position: position as i64 };
        }
    }
    if current != tier {
        renumber(&mut event.custom, current);
    }
    Ok(())
}

pub fn remove_custom_color(event: &mut Event, id: &CustomColorID) -> Result<(), CustomEditError> {
    let tier = event.custom.color(id).ok_or(CustomEditError::NoSuchColor)?.layer.tier;
    if event.custom.symbols.iter().any(|symbol| symbol.kind.colors().contains(id)) {
        return Err(CustomEditError::ColorInUse(id.clone()));
    }
    event.custom.colors.retain(|color| &color.id != id);
    renumber(&mut event.custom, tier);
    Ok(())
}

pub fn add_custom_symbol(event: &mut Event, symbol: CustomSymbol) -> Result<CustomSymbolID, CustomEditError> {
    check_symbol(&event.custom, &symbol)?;
    let id = symbol.id.clone();
    event.custom.symbols.push(symbol);
    Ok(id)
}

pub fn update_custom_symbol(
    event: &mut Event,
    id: &CustomSymbolID,
    body: impl FnOnce(&mut CustomSymbol) -> Result<(), CustomEditError>,
) -> Result<(), CustomEditError> {
    let index = event.custom.symbols.iter().position(|symbol| &symbol.id == id).ok_or(CustomEditError::NoSuchSymbol)?;
    let mut updated = event.custom.clone();
    body(&mut updated.symbols[index])?;
    updated.symbols[index].id = id.clone();
    check_symbol(&updated, &updated.symbols[index])?;
    let known = course_ids(event);
    for object in updated.objects.iter().filter(|object| &object.symbol == id) {
        check_object(&updated, object, &known)?;
    }
    event.custom = updated;
    Ok(())
}

pub fn remove_custom_symbol(event: &mut Event, id: &CustomSymbolID) -> Result<(), CustomEditError> {
    if event.custom.symbol(id).is_none() {
        return Err(CustomEditError::NoSuchSymbol);
    }
    if event.custom.objects.iter().any(|object| &object.symbol == id) {
        return Err(CustomEditError::SymbolInUse(id.clone()));
    }
    event.custom.symbols.retain(|symbol| &symbol.id != id);
    Ok(())
}

pub fn add_custom_object(event: &mut Event, object: CustomObject) -> Result<CustomObjectID, CustomEditError> {
    check_object(&event.custom, &object, &course_ids(event))?;
    let id = object.id.clone();
    event.custom.objects.push(object);
    Ok(id)
}

pub fn update_custom_object(
    event: &mut Event,
    id: &CustomObjectID,
    body: impl FnOnce(&mut CustomObject) -> Result<(), CustomEditError>,
) -> Result<(), CustomEditError> {
    let index = event.custom.objects.iter().position(|object| &object.id == id).ok_or(CustomEditError::NoSuchObject)?;
    let mut object = event.custom.objects[index].clone();
    body(&mut object)?;
    object.id = id.clone();
    check_object(&event.custom, &object, &course_ids(event))?;
    event.custom.objects[index] = object;
    Ok(())
}

pub fn move_custom_object(event: &mut Event, id: &CustomObjectID, dx: f64, dy: f64) -> Result<(), CustomEditError> {
    update_custom_object(event, id, |object| {
        object.geometry = object.geometry.moved(dx, dy);
        Ok(())
    })
}

pub fn move_custom_object_vertex(event: &mut Event, id: &CustomObjectID, vertex: usize, point: MapPoint) -> Result<(), CustomEditError> {
    update_custom_object(event, id, |object| match &mut object.geometry {
        CustomGeometry::Path { points, .. } if vertex < points.len() => {
            points[vertex] = point;
            Ok(())
        }
        CustomGeometry::Path { .. } | CustomGeometry::Point(_) => Err(CustomEditError::GeometryDoesNotFitSymbol),
    })
}

pub fn remove_custom_object(event: &mut Event, id: &CustomObjectID) -> Result<(), CustomEditError> {
    if event.custom.object(id).is_none() {
        return Err(CustomEditError::NoSuchObject);
    }
    event.custom.objects.retain(|object| &object.id != id);
    Ok(())
}
