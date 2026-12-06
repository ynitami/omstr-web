use omstr_model::custom_objects::{
    CustomColorID, CustomGeometry, CustomObject, CustomObjectID, CustomSymbol, CustomSymbolID, CustomSymbolKind, CustomText, LayerTier,
    LineDash, TextAlignment,
};
use omstr_model::event::{Event, UnderlayKind};
use omstr_model::north_lines::RGBColor;
use omstr_model::primitives::MapPoint;

use super::DocumentState;
use crate::custom_editing::{
    add_custom_color, add_custom_object, add_custom_symbol, move_custom_color, move_custom_object, move_custom_object_vertex, remove_custom_color, remove_custom_object,
    remove_custom_symbol, update_custom_color, update_custom_object, update_custom_symbol, CustomLayersReading,
    CustomSymbolKindReading,
};
use crate::event_editing::new_id;
use crate::tool::{CustomSymbolShape, Tool};

pub const DEFAULT_CUSTOM_TEXT: &str = "文字";

const NEW_COLOR: RGBColor = RGBColor { red: 0.85, green: 0.1, blue: 0.1 };

impl DocumentState {
    pub fn custom_text_draft(&self) -> &str {
        &self.custom_text_draft
    }

    pub fn set_custom_text_draft(&mut self, draft: &str) {
        self.custom_text_draft = draft.to_string();
    }

    pub fn set_selected_custom_object(&mut self, id: Option<CustomObjectID>) {
        self.selected_custom_object = id;
    }

    pub fn below_underlay_notice(&self) -> String {
        let opaque = self.event.underlays.iter().any(|underlay| underlay.kind != UnderlayKind::Ocad);
        let mut notice = "下絵より下の色は、下絵の塗りに隠れます。見えるのは、白（不透明度 100 %）の中と、下絵が何も描いていない所だけです".to_string();
        if opaque {
            notice.push_str("。PDF・画像の下絵は紙の白も塗るので、白の外ではほとんど見えません");
        }
        notice
    }

    pub fn add_custom_color(&mut self, tier: LayerTier) -> Option<CustomColorID> {
        let mut added = None;
        self.perform("色を足す", |event, random_bytes| {
            let name = format!("色 {}", event.custom.colors.len() + 1);
            added = Some(add_custom_color(event, &name, NEW_COLOR, tier, random_bytes));
            Ok(())
        });
        added
    }

    pub fn update_custom_color(&mut self, id: &CustomColorID, name: Option<&str>, rgb: Option<RGBColor>) {
        let title = if name.is_some() { "色の名前を変える" } else { "色を変える" };
        self.perform(title, |event, _| Ok(update_custom_color(event, id, name, rgb)?));
    }

    pub fn move_custom_color(&mut self, id: &CustomColorID, tier: LayerTier, index: i64) {
        self.perform("色の重なり順を変える", |event, _| Ok(move_custom_color(event, id, tier, index)?));
    }

    pub fn remove_custom_color(&mut self, id: &CustomColorID) {
        self.perform("色を消す", |event, _| Ok(remove_custom_color(event, id)?));
    }

    pub fn add_custom_symbol(&mut self, shape: CustomSymbolShape) -> Option<CustomSymbolID> {
        let mut added = None;
        self.perform("記号を足す", |event, random_bytes| {
            let color = match event.custom.colors.first() {
                Some(color) => color.id.clone(),
                None => add_custom_color(event, "色 1", NEW_COLOR, LayerTier::AboveUnderlayBelowUpperPurple, random_bytes),
            };
            let kind = match shape {
                CustomSymbolShape::Point => CustomSymbolKind::Point { color, diameter: 1.5 },
                CustomSymbolShape::Line => CustomSymbolKind::Line { color, width: 0.35, dash: LineDash::Solid },
                CustomSymbolShape::Area => CustomSymbolKind::Area { fill: Some(color), border: None, border_width: 0.25 },
                CustomSymbolShape::Text => {
                    CustomSymbolKind::Text { color, font_name: "Hiragino Sans".to_string(), size: 4.0, bold: false, italic: false }
                }
            };
            let name = format!("{}の記号 {}", shape.label(), event.custom.symbols.len() + 1);
            added = Some(add_custom_symbol(event, CustomSymbol { id: new_id(random_bytes), name, kind })?);
            Ok(())
        });
        added
    }

    pub fn update_custom_symbol(&mut self, id: &CustomSymbolID, body: impl FnOnce(&mut CustomSymbol)) {
        self.perform("記号を変える", |event, _| {
            Ok(update_custom_symbol(event, id, |symbol| {
                body(symbol);
                Ok(())
            })?)
        });
    }

    pub fn remove_custom_symbol(&mut self, id: &CustomSymbolID) {
        self.perform("記号を消す", |event, _| Ok(remove_custom_symbol(event, id)?));
        if matches!(&self.tool, Tool::Custom(symbol, _) if symbol == id) {
            self.set_tool(Tool::Select);
        }
    }

    pub fn update_custom_object(&mut self, id: &CustomObjectID, name: &str, body: impl FnOnce(&mut CustomObject)) {
        self.perform(name, |event, _| {
            Ok(update_custom_object(event, id, |object| {
                body(object);
                Ok(())
            })?)
        });
    }

    pub fn remove_custom_object(&mut self, id: &CustomObjectID) {
        self.perform("オブジェクトを消す", |event, _| Ok(remove_custom_object(event, id)?));
        if self.selected_custom_object.as_ref() == Some(id) {
            self.selected_custom_object = None;
        }
    }

    pub fn place_custom_object(&mut self, symbol_id: &CustomSymbolID, points: &[MapPoint]) {
        let Some(symbol) = self.event.custom.symbol(symbol_id).cloned() else { return };
        let shape = symbol.kind.shape();
        if points.len() < shape.minimum_points() {
            return;
        }
        let geometry = match shape {
            CustomSymbolShape::Point | CustomSymbolShape::Text => CustomGeometry::Point(points[0]),
            CustomSymbolShape::Line => CustomGeometry::Path { points: points.to_vec(), closed: false },
            CustomSymbolShape::Area => CustomGeometry::Path { points: points.to_vec(), closed: true },
        };
        let text = (shape == CustomSymbolShape::Text).then(|| {
            let string = if self.custom_text_draft.is_empty() { DEFAULT_CUSTOM_TEXT.to_string() } else { self.custom_text_draft.clone() };
            CustomText { string, alignment: TextAlignment::Left, size: None }
        });
        let mut added = None;
        self.perform(&format!("{}を置く", symbol.name), |event, random_bytes| {
            let object =
                CustomObject { id: new_id(random_bytes), symbol: symbol_id.clone(), geometry, rotation_degrees: 0.0, text, courses: None };
            added = Some(add_custom_object(event, object)?);
            Ok(())
        });
        self.selected_custom_object = added;
    }

    pub fn custom_object_vertex(&self, point: MapPoint, tolerance: f64) -> Option<usize> {
        let id = self.selected_custom_object.as_ref()?;
        let CustomGeometry::Path { points, .. } = &self.event.custom.object(id)?.geometry else { return None };
        points.iter().position(|vertex| vertex.distance(&point) <= tolerance * 1.5)
    }
}

pub(super) fn moved_custom_object(base: &Event, id: &CustomObjectID, start: MapPoint, point: MapPoint) -> Option<Event> {
    let mut edited = base.clone();
    move_custom_object(&mut edited, id, point.x - start.x, point.y - start.y).ok().map(|_| edited)
}

pub(super) fn moved_custom_vertex(base: &Event, id: &CustomObjectID, vertex: usize, point: MapPoint) -> Option<Event> {
    let mut edited = base.clone();
    move_custom_object_vertex(&mut edited, id, vertex, point).ok().map(|_| edited)
}
