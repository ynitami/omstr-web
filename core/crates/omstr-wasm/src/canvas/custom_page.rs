use omstr_edit::custom_editing::{layer_tier_label, text_alignment_label, CustomLayersReading, CustomSymbolKindReading};
use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::tool::{CustomSymbolShape, Tool};
use omstr_export::canvas_scene::custom_painting;
use omstr_model::custom_objects::{CustomColorID, CustomObjectID, CustomSymbol, CustomSymbolID, CustomSymbolKind, LayerTier, LineDash, TextAlignment};
use omstr_model::event::CourseID;
use omstr_model::north_lines::RGBColor;
use wasm_bindgen::prelude::*;

use super::views::{
    CustomColorChoiceView, CustomColorRowView, CustomCourseChoiceView, CustomNumberView, CustomObjectEditorView, CustomPageView, CustomShapeView,
    CustomSymbolRowView, CustomTierView, CustomToggleView,
};
use super::CanvasSession;

const TIERS: [LayerTier; 4] = [LayerTier::BelowUnderlay, LayerTier::BetweenUnderlayBands, LayerTier::AboveUnderlayBelowUpperPurple, LayerTier::Top];
const ALIGNMENTS: [TextAlignment; 3] = [TextAlignment::Left, TextAlignment::Centre, TextAlignment::Right];
const NEW_DASH: LineDash = LineDash::Dashed { dash: 2.0, gap: 1.0 };
const PRINT_MM: &str = "印刷 mm";

fn tier_name(tier: LayerTier) -> &'static str {
    match tier {
        LayerTier::BelowUnderlay => "belowUnderlay",
        LayerTier::BetweenUnderlayBands => "betweenUnderlayBands",
        LayerTier::AboveUnderlayBelowUpperPurple => "aboveUnderlayBelowUpperPurple",
        LayerTier::Top => "top",
    }
}

fn tier_short_label(tier: LayerTier) -> &'static str {
    match tier {
        LayerTier::BelowUnderlay => "下絵の下",
        LayerTier::BetweenUnderlayBands => "帯の間",
        LayerTier::AboveUnderlayBelowUpperPurple => "下絵の上",
        LayerTier::Top => "最上段",
    }
}

fn tier_named(name: &str) -> Result<LayerTier, JsError> {
    TIERS.into_iter().find(|tier| tier_name(*tier) == name).ok_or_else(|| JsError::new(&format!("段 {name} は無い")))
}

fn shape_name(shape: CustomSymbolShape) -> &'static str {
    match shape {
        CustomSymbolShape::Point => "point",
        CustomSymbolShape::Line => "line",
        CustomSymbolShape::Area => "area",
        CustomSymbolShape::Text => "text",
    }
}

fn alignment_name(alignment: TextAlignment) -> &'static str {
    match alignment {
        TextAlignment::Left => "left",
        TextAlignment::Centre => "centre",
        TextAlignment::Right => "right",
    }
}

fn hex(rgb: RGBColor) -> String {
    let channel = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", channel(rgb.red), channel(rgb.green), channel(rgb.blue))
}

fn parsed_hex(text: &str) -> Result<RGBColor, JsError> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6).ok_or_else(|| JsError::new(&format!("色 {text} は読めない")))?;
    let channel = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&digits[range], 16).map(|value| f64::from(value) / 255.0).map_err(|_| JsError::new(&format!("色 {text} は読めない")))
    };
    Ok(RGBColor { red: channel(0..2)?, green: channel(2..4)?, blue: channel(4..6)? })
}

fn color_choice(title: &'static str, part: &'static str, chosen: Option<&CustomColorID>, optional: bool) -> CustomColorChoiceView {
    CustomColorChoiceView { title, part, chosen: chosen.map(|id| id.raw_value().to_owned()), optional }
}

fn number(title: &'static str, part: &'static str, value: f64) -> CustomNumberView {
    CustomNumberView { title, part, value, unit: PRINT_MM }
}

fn symbol_row(symbol: &CustomSymbol, placing: bool, text_draft: &str) -> CustomSymbolRowView {
    let shape = symbol.kind.shape();
    let (colors, numbers, toggles, font_name) = match &symbol.kind {
        CustomSymbolKind::Point { color, diameter } => (vec![color_choice("色", "color", Some(color), false)], vec![number("直径", "diameter", *diameter)], vec![], None),
        CustomSymbolKind::Line { color, width, dash } => (
            vec![color_choice("色", "color", Some(color), false)],
            vec![number("線幅", "width", *width)],
            vec![CustomToggleView { title: "破線", part: "dashed", on: *dash != LineDash::Solid }],
            None,
        ),
        CustomSymbolKind::Area { fill, border, border_width } => (
            vec![color_choice("塗り", "fill", fill.as_ref(), true), color_choice("縁", "border", border.as_ref(), true)],
            if border.is_some() { vec![number("縁の線幅", "borderWidth", *border_width)] } else { vec![] },
            vec![],
            None,
        ),
        CustomSymbolKind::Text { color, font_name, size, bold, italic } => (
            vec![color_choice("色", "color", Some(color), false)],
            vec![number("大きさ", "size", *size)],
            vec![CustomToggleView { title: "太字", part: "bold", on: *bold }, CustomToggleView { title: "斜体", part: "italic", on: *italic }],
            Some(font_name.clone()),
        ),
    };
    CustomSymbolRowView {
        id: symbol.id.raw_value().to_owned(),
        name: symbol.name.clone(),
        shape: shape_name(shape),
        shape_label: shape.label(),
        placing,
        colors,
        numbers,
        toggles,
        font_name,
        text_draft: (placing && shape == CustomSymbolShape::Text).then(|| text_draft.to_owned()),
    }
}

impl CanvasSession {
    pub(crate) fn custom_page_view(&self) -> Option<CustomPageView> {
        if self.pages.page != SidebarPage::Custom {
            return None;
        }
        let state = &self.state;
        let custom = &state.event().custom;
        let placing = match state.tool() {
            Tool::Custom(id, _) => Some(id.clone()),
            _ => None,
        };
        let colors = TIERS
            .into_iter()
            .flat_map(|tier| {
                let in_tier = custom.colors_in(tier);
                let count = in_tier.len();
                in_tier.into_iter().enumerate().map(move |(index, color)| CustomColorRowView {
                    id: color.id.raw_value().to_owned(),
                    name: color.name.clone(),
                    rgb: hex(color.rgb),
                    tier: tier_name(tier),
                    can_raise: index + 1 < count,
                    can_lower: index > 0,
                })
            })
            .collect();
        let selected = state.selected_custom_object().and_then(|id| custom.object(id)).map(|object| {
            let symbol_name = custom.symbol(&object.symbol).map(|symbol| symbol.name.clone()).unwrap_or_default();
            CustomObjectEditorView {
                id: object.id.raw_value().to_owned(),
                caption: format!("選んだ物（{symbol_name}）"),
                text: object.text.as_ref().map(|text| text.string.clone()),
                alignment: object.text.as_ref().map(|text| alignment_name(text.alignment)),
                alignments: ALIGNMENTS.into_iter().map(|alignment| CustomShapeView { name: alignment_name(alignment), label: text_alignment_label(alignment) }).collect(),
                rotation_degrees: object.rotation_degrees,
                all_courses: object.courses.is_none(),
                courses: object
                    .courses
                    .as_ref()
                    .map(|shown| {
                        state
                            .event()
                            .courses
                            .iter()
                            .map(|course| CustomCourseChoiceView { id: course.id.raw_value().to_owned(), name: course.name.clone(), shown: shown.contains(&course.id) })
                            .collect()
                    })
                    .unwrap_or_default(),
            }
        });
        let substituted_fonts = custom_painting(state, &self.fonts)
            .substituted_fonts
            .iter()
            .map(|(family, replacements)| format!("{family} → {}", replacements.join("、")))
            .collect();
        Some(CustomPageView {
            tiers: TIERS.into_iter().map(|tier| CustomTierView { name: tier_name(tier), label: layer_tier_label(tier), short_label: tier_short_label(tier) }).collect(),
            colors,
            below_underlay_notice: (!custom.colors_in(LayerTier::BelowUnderlay).is_empty()).then(|| state.below_underlay_notice()),
            shapes: CustomSymbolShape::ALL.into_iter().map(|shape| CustomShapeView { name: shape_name(shape), label: shape.label() }).collect(),
            symbols: custom.symbols.iter().map(|symbol| symbol_row(symbol, placing.as_ref() == Some(&symbol.id), state.custom_text_draft())).collect(),
            selected,
            substituted_fonts,
        })
    }

    fn update_symbol_kind(&mut self, id: &str, change: impl FnOnce(&mut CustomSymbolKind)) {
        self.state.update_custom_symbol(&CustomSymbolID::new(id), |symbol| change(&mut symbol.kind));
        self.after_change();
    }

    fn update_selected_object(&mut self, name: &str, change: impl FnOnce(&mut omstr_model::custom_objects::CustomObject)) {
        let Some(id) = self.state.selected_custom_object().cloned() else { return };
        self.state.update_custom_object(&id, name, change);
        self.after_change();
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn add_custom_color(&mut self) {
        self.state.add_custom_color(LayerTier::AboveUnderlayBelowUpperPurple);
        self.after_change();
    }

    pub fn rename_custom_color(&mut self, id: &str, name: &str) {
        self.state.update_custom_color(&CustomColorID::new(id), Some(name), None);
        self.after_change();
    }

    pub fn set_custom_color_rgb(&mut self, id: &str, rgb: &str) -> Result<(), JsError> {
        let rgb = parsed_hex(rgb)?;
        self.state.update_custom_color(&CustomColorID::new(id), None, Some(rgb));
        self.after_change();
        Ok(())
    }

    pub fn set_custom_color_tier(&mut self, id: &str, tier: &str) -> Result<(), JsError> {
        let tier = tier_named(tier)?;
        self.state.move_custom_color(&CustomColorID::new(id), tier, i64::MAX);
        self.after_change();
        Ok(())
    }

    pub fn shift_custom_color(&mut self, id: &str, upward: bool) {
        let id = CustomColorID::new(id);
        let Some(color) = self.state.event().custom.color(&id).cloned() else { return };
        let tier = color.layer.tier;
        let Some(index) = self.state.event().custom.colors_in(tier).iter().position(|each| each.id == id) else { return };
        let index = index as i64;
        self.state.move_custom_color(&id, tier, if upward { index + 1 } else { index - 1 });
        self.after_change();
    }

    pub fn remove_custom_color(&mut self, id: &str) {
        self.state.remove_custom_color(&CustomColorID::new(id));
        self.after_change();
    }

    pub fn add_custom_symbol(&mut self, shape: &str) -> Result<(), JsError> {
        let shape = CustomSymbolShape::ALL.into_iter().find(|each| shape_name(*each) == shape).ok_or_else(|| JsError::new(&format!("記号の形 {shape} は無い")))?;
        self.state.add_custom_symbol(shape);
        self.after_change();
        Ok(())
    }

    pub fn remove_custom_symbol(&mut self, id: &str) {
        self.state.remove_custom_symbol(&CustomSymbolID::new(id));
        self.after_change();
    }

    pub fn rename_custom_symbol(&mut self, id: &str, name: &str) {
        let name = name.to_owned();
        self.state.update_custom_symbol(&CustomSymbolID::new(id), |symbol| symbol.name = name);
        self.after_change();
    }

    pub fn place_custom_symbol(&mut self, id: &str) {
        let id = CustomSymbolID::new(id);
        let Some(shape) = self.state.event().custom.symbol(&id).map(|symbol| symbol.kind.shape()) else { return };
        self.choosing_tool(|session| session.state.set_tool(Tool::Custom(id, shape)));
        self.after_change();
    }

    pub fn set_custom_symbol_color(&mut self, id: &str, part: &str, color: &str) {
        let chosen = (!color.is_empty()).then(|| CustomColorID::new(color));
        self.update_symbol_kind(id, |kind| match (kind, part, chosen) {
            (
                CustomSymbolKind::Point { color, .. } | CustomSymbolKind::Line { color, .. } | CustomSymbolKind::Text { color, .. },
                "color",
                Some(chosen),
            ) => *color = chosen,
            (CustomSymbolKind::Area { fill, .. }, "fill", chosen) => *fill = chosen,
            (CustomSymbolKind::Area { border, .. }, "border", chosen) => *border = chosen,
            _ => {}
        });
    }

    pub fn set_custom_symbol_number(&mut self, id: &str, part: &str, value: f64) {
        if !(value > 0.0) {
            return;
        }
        self.update_symbol_kind(id, |kind| match (kind, part) {
            (CustomSymbolKind::Point { diameter, .. }, "diameter") => *diameter = value,
            (CustomSymbolKind::Line { width, .. }, "width") => *width = value,
            (CustomSymbolKind::Area { border_width, .. }, "borderWidth") => *border_width = value,
            (CustomSymbolKind::Text { size, .. }, "size") => *size = value,
            _ => {}
        });
    }

    pub fn set_custom_symbol_toggle(&mut self, id: &str, part: &str, on: bool) {
        self.update_symbol_kind(id, |kind| match (kind, part) {
            (CustomSymbolKind::Line { dash, .. }, "dashed") => *dash = if on { NEW_DASH } else { LineDash::Solid },
            (CustomSymbolKind::Text { bold, .. }, "bold") => *bold = on,
            (CustomSymbolKind::Text { italic, .. }, "italic") => *italic = on,
            _ => {}
        });
    }

    pub fn set_custom_symbol_font(&mut self, id: &str, font_name: &str) {
        let font_name = font_name.to_owned();
        self.update_symbol_kind(id, |kind| {
            if let CustomSymbolKind::Text { font_name: current, .. } = kind {
                *current = font_name;
            }
        });
    }

    pub fn set_custom_text_draft(&mut self, draft: &str) {
        self.state.set_custom_text_draft(draft);
        self.after_change();
    }

    pub fn set_custom_object_text(&mut self, text: &str) {
        let text = text.to_owned();
        self.update_selected_object("文字を変える", |object| {
            if let Some(current) = object.text.as_mut() {
                current.string = text;
            }
        });
    }

    pub fn set_custom_object_alignment(&mut self, alignment: &str) {
        let Some(alignment) = ALIGNMENTS.into_iter().find(|each| alignment_name(*each) == alignment) else { return };
        self.update_selected_object("揃えを変える", |object| {
            if let Some(current) = object.text.as_mut() {
                current.alignment = alignment;
            }
        });
    }

    pub fn set_custom_object_rotation(&mut self, degrees: f64) {
        if !degrees.is_finite() {
            return;
        }
        self.update_selected_object("回転を変える", |object| object.rotation_degrees = degrees);
    }

    pub fn set_custom_object_on_every_course(&mut self, every: bool) {
        let current = self.state.course_id().cloned();
        self.update_selected_object("表示するコースを変える", |object| object.courses = if every { None } else { Some(current.into_iter().collect()) });
    }

    pub fn set_custom_object_on_course(&mut self, course: &str, shown: bool) {
        let course = CourseID::new(course);
        self.update_selected_object("表示するコースを変える", |object| {
            let mut list = object.courses.take().unwrap_or_default();
            if shown {
                list.push(course);
            } else {
                list.retain(|each| each != &course);
            }
            object.courses = Some(list);
        });
    }

    pub fn remove_selected_custom_object(&mut self) {
        let Some(id) = self.state.selected_custom_object().cloned() else { return };
        self.state.remove_custom_object(&id);
        self.after_change();
    }

    pub fn select_custom_object(&mut self, id: &str) {
        self.state.set_selected_custom_object(Some(CustomObjectID::new(id)));
        self.after_change();
    }
}
