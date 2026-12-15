use omstr_edit::document_state::mask_list::{MaskListKey, MaskRowHalf};
use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::mask_ranges::{MaskSectionEnd, OrderedMaskSection};
use omstr_edit::mask_texts::{
    length_unit_label, mask_style_label, section_measure, section_size, section_size_title, swift_g, white_content_label, LENGTH_UNITS,
    MASK_STYLES, NO_EDITS_YET, OCAD_PAINTS_THE_WHITE, OVERVIEW_HAS_NO_WHITE, WHITE_CONTENTS, WHITE_LIST_HAS_NO_EFFECT_YET,
};
use omstr_edit::tool::{mask_edit_operation_label, MaskShapeKind, Tool, MASK_EDIT_OPERATIONS};
use omstr_model::course_mask::{LengthUnit, MapLength, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{Course, CourseControlID, CourseID};
use omstr_model::symbol_hiding::WhiteContent;
use omstr_model::symbology::CourseSymbolCatalog;
use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::prelude::*;

use super::editor::to_json;
use super::views::{
    TreeControlMenuItemView,
    ChoiceView, LengthView, MaskEditRowView, MaskEditToolView, MaskListView, MaskNoteView, MaskPanelView, MaskRowSectionView, MaskRowView,
    MaskSectionFormView, WhiteNoticeView, WhitePageView, WhiteSettingsView, DockChoiceView, DockWhiteView,
};
use super::CanvasSession;

const OPACITY_INFO: &str = "white-opacity";
const REDUCED_OPACITY_INFO: &str = "white-opacity-reduced";

pub fn wire_name<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => name,
        _ => String::new(),
    }
}

pub(super) fn from_wire<T: DeserializeOwned>(name: &str, what: &str) -> Result<T, JsError> {
    serde_json::from_value(serde_json::Value::String(name.to_owned())).map_err(|_| JsError::new(&format!("{what} {name} は無い")))
}

fn shape_name(shape: MaskShapeKind) -> &'static str {
    match shape {
        MaskShapeKind::Polygon => "polygon",
        MaskShapeKind::Circle => "circle",
        MaskShapeKind::Rectangle => "rectangle",
    }
}

fn shape_named(name: &str) -> Result<MaskShapeKind, JsError> {
    MaskShapeKind::ALL.into_iter().find(|kind| shape_name(*kind) == name).ok_or_else(|| JsError::new(&format!("白の形 {name} は無い")))
}

pub(super) fn length_view(title: &'static str, length: &MapLength) -> LengthView {
    LengthView { title, value: length.value, text: swift_g(length.value), unit: wire_unit(length.unit) }
}

pub(super) fn wire_unit(unit: LengthUnit) -> &'static str {
    match unit {
        LengthUnit::GroundMetres => "groundMetres",
        LengthUnit::MapMillimetres => "mapMillimetres",
        LengthUnit::PrintMillimetres => "printMillimetres",
        LengthUnit::PrintMillimetresScaledLikeCourseSymbols => "printMillimetresScaledLikeCourseSymbols",
    }
}

fn wire_style(style: MaskStyle) -> &'static str {
    match style {
        MaskStyle::Window => "window",
        MaskStyle::Corridor => "corridor",
    }
}

fn size_info(style: MaskStyle) -> &'static str {
    match style {
        MaskStyle::Window => "mask-radius",
        MaskStyle::Corridor => "mask-width",
    }
}

impl CanvasSession {
    pub(crate) fn dock_white_view(&self) -> Option<DockWhiteView> {
        let Tool::MaskEdit(operation, shape) = self.state.tool() else { return None };
        let adding = operation.adds();
        let range = self.dock_choices.white_range;
        let shapes = [MaskShapeKind::Rectangle, MaskShapeKind::Circle, MaskShapeKind::Polygon]
            .into_iter()
            .map(|kind| DockChoiceView { value: shape_name(kind).to_owned(), title: kind.label(), on: kind == *shape })
            .collect();
        let targets = vec![DockChoiceView { value: "white".to_owned(), title: "白", on: !range }, DockChoiceView { value: "range".to_owned(), title: "白の範囲", on: range }];
        Some(DockWhiteView { adding, title: if adding { "白を足す" } else { "白を消す" }, shapes, targets })
    }

    pub(crate) fn white_page_view(&self) -> Option<WhitePageView> {
        if self.pages.page != SidebarPage::White {
            return None;
        }
        let state = &self.state;
        let course = state.course();
        let notices = match (course, &self.every_course) {
            (Some(course), Some(found)) => found
                .mask_notices
                .iter()
                .filter(|notice| notice.course == course.id)
                .map(|notice| WhiteNoticeView { text: notice.message(), edit: notice.edit.raw_value().to_owned() })
                .collect(),
            _ => Vec::new(),
        };
        let has_sections = course.and_then(|course| course.mask.as_ref()).is_some_and(|mask| !mask.sections.is_empty());
        let edits = course.and_then(|course| course.mask.as_ref()).map(|mask| mask.edits.as_slice()).unwrap_or_default();
        let selected_edit = state.selected_mask_edit();
        Some(WhitePageView {
            drawing_hidden_notice: state.shows_drawing_hidden_notice().then(|| state.drawing_hidden_notice()),
            overview_notice: state.view().shows_overview.then_some(OVERVIEW_HAS_NO_WHITE),
            notices,
            ocad_notice: course
                .filter(|course| has_sections && course.mask.as_ref().is_some_and(|mask| mask.white_content == WhiteContent::MapWithoutHiddenSymbols))
                .map(|_| OCAD_PAINTS_THE_WHITE),
            list: state.mask_list_course().map(|course| self.mask_list_view(course)),
            white: course.filter(|_| has_sections).and_then(|course| self.white_settings_view(course)),
            edits: edits
                .iter()
                .enumerate()
                .map(|(index, edit)| MaskEditRowView {
                    id: edit.id.raw_value().to_owned(),
                    operation: mask_edit_operation_label(edit.operation),
                    shape: MaskShapeKind::of(&edit.shape).label(),
                    enabled: edit.is_enabled,
                    selected: selected_edit == Some(&edit.id),
                    first: index == 0,
                    last: index + 1 == edits.len(),
                })
                .collect(),
            no_edits: (course.is_some() && edits.is_empty()).then_some(NO_EDITS_YET),
            edit_tools: if state.mask_editable_course_id().is_some() {
                MASK_EDIT_OPERATIONS
                    .iter()
                    .flat_map(|operation| {
                        MaskShapeKind::ALL.iter().map(move |shape| MaskEditToolView {
                            title: format!("{}・{}", mask_edit_operation_label(*operation), shape.label()),
                            operation: wire_name(operation),
                            shape: shape_name(*shape).to_owned(),
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            },
            units: LENGTH_UNITS.iter().map(|unit| ChoiceView { value: wire_unit(*unit).to_owned(), title: length_unit_label(*unit).to_owned() }).collect(),
            styles: MASK_STYLES.iter().map(|style| ChoiceView { value: wire_style(*style).to_owned(), title: mask_style_label(*style).to_owned() }).collect(),
        })
    }

    fn white_settings_view(&self, course: &Course) -> Option<WhiteSettingsView> {
        let mask = course.mask.as_ref()?;
        let state = &self.state;
        let symbols_of = |id: &omstr_model::event::UnderlayID| self.underlays.iter().find(|loaded| &loaded.id == id).map(|loaded| loaded.symbols.clone()).unwrap_or_default();
        Some(WhiteSettingsView {
            opacity: mask.white_opacity_percent,
            opacity_info: match mask.white_content {
                WhiteContent::White => OPACITY_INFO,
                WhiteContent::MapWithoutHiddenSymbols => REDUCED_OPACITY_INFO,
            },
            content: wire_name(&mask.white_content),
            contents: WHITE_CONTENTS.iter().map(|content| ChoiceView { value: wire_name(content), title: white_content_label(*content).to_owned() }).collect(),
            list_empty_notice: (state.white_list_has_no_effect_yet(symbols_of) && !state.shows_drawing_hidden_notice()).then_some(WHITE_LIST_HAS_NO_EFFECT_YET),
            keep_clear: length_view("守る距離", &mask.keep_clear),
        })
    }

    fn mask_list_view(&self, course: &Course) -> MaskListView {
        let state = &self.state;
        let sections = state.mask_list_sections();
        let selected = state.selected_mask_section();
        let chosen = state.mask_rows().and_then(|rows| Some(course.top_level_index(&rows.first)?..=course.top_level_index(&rows.last)?));
        let listed = state.mask_list_rows();
        let names: Vec<String> = sections.iter().map(|span| state.mask_section_name_in(&span.section, &listed)).collect();
        let name_of = |span: &OrderedMaskSection| sections.iter().position(|known| known.section.id == span.section.id).map_or_else(String::new, |index| names[index].clone());
        let rows = listed
            .iter()
            .cloned()
            .map(|row| {
                let covering: Vec<&OrderedMaskSection> = sections.iter().filter(|span| span.range.contains(&row.element)).collect();
                let control = row.control().map(|id| id.raw_value().to_owned());
                let value = covering
                    .iter()
                    .map(|span| {
                        let name = format!("{} {}（{}）", name_of(span), mask_style_label(span.section.style), section_measure(&span.section));
                        if *span.range.start() == row.element {
                            format!("{name}の始め")
                        } else {
                            format!("{name}の中")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("、");
                MaskRowView {
                    element: row.element,
                    chosen: control.is_some() && chosen.as_ref().is_some_and(|range| range.contains(&row.element)),
                    sections: covering
                        .iter()
                        .map(|span| MaskRowSectionView {
                            id: span.section.id.raw_value().to_owned(),
                            selected: selected == Some(&span.section.id),
                            starts: *span.range.start() == row.element,
                            style: mask_style_label(span.section.style),
                            help: format!("{} {}", name_of(span), section_measure(&span.section)),
                        })
                        .collect(),
                    value,
                    order: row.order,
                    code: row.code,
                    visits_again: row.visits_again,
                    control,
                }
            })
            .collect();
        let panel = match (state.mask_rows_name(), state.selected_section()) {
            (Some(name), _) => MaskPanelView::Rows { name, clash: state.mask_rows_clash_text() },
            (None, Some(section)) => MaskPanelView::Section { form: self.section_form(section) },
            (None, None) => MaskPanelView::Guide { text: state.mask_guide_text().to_owned() },
        };
        let reveal = match state.mask_rows() {
            Some(rows) => {
                let moving = if rows.first == rows.anchor { &rows.last } else { &rows.first };
                course.top_level_index(moving)
            }
            None => state.selected_mask_section_row(),
        };
        MaskListView {
            troubles: state.mask_trouble_notices(),
            rows,
            panel,
            note: state.mask_note().map(|note| MaskNoteView { text: note.text.clone(), reselect: note.reselect.as_ref().map(|reselect| reselect.label.clone()) }),
            reveal,
        }
    }

    fn section_form(&self, section: &MaskSection) -> MaskSectionFormView {
        let state = &self.state;
        let listed = state.mask_list_rows();
        MaskSectionFormView {
            id: section.id.raw_value().to_owned(),
            name: state.mask_section_name_in(section, &listed),
            first: section.first.raw_value().to_owned(),
            last: section.last.raw_value().to_owned(),
            ends: listed.iter().filter_map(|row| row.control().map(|id| ChoiceView { value: id.raw_value().to_owned(), title: state.mask_row_label_in(id, &listed) })).collect(),
            style: wire_style(section.style),
            size: length_view(section_size_title(section.style), section_size(section)),
            size_info: size_info(section.style),
        }
    }

    fn mask_course(&self) -> Result<CourseID, JsError> {
        self.state.mask_editable_course_id().ok_or_else(|| JsError::new("白を直せるコースがない"))
    }

    fn after_white_change(&mut self) {
        self.after_change();
    }
}

pub fn white_info_text(id: &str) -> Option<&'static str> {
    match id {
        OPACITY_INFO => Some(omstr_edit::mask_texts::white_opacity_explanation(WhiteContent::White)),
        REDUCED_OPACITY_INFO => Some(omstr_edit::mask_texts::white_opacity_explanation(WhiteContent::MapWithoutHiddenSymbols)),
        _ => None,
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn choose_white(&mut self, adding: bool, shape: Option<String>, range: Option<bool>) -> Result<(), JsError> {
        let shape = shape.map(|name| shape_named(&name)).transpose()?;
        self.choosing_tool(|session| crate::dock::choose_white(adding, shape, range, &mut session.state, &mut session.dock_choices));
        self.after_change();
        Ok(())
    }

    pub fn click_mask_row(&mut self, element: u32, upper: bool, shift: bool) {
        self.state.click_mask_row(element as usize, if upper { MaskRowHalf::Upper } else { MaskRowHalf::Lower }, shift);
        self.after_white_change();
    }

    pub fn select_mask_section_of_row(&mut self, id: &str) {
        self.state.dismiss_mask_note();
        self.state.select_mask_section(Some(MaskSectionID::new(id)));
        self.after_white_change();
    }

    pub fn move_mask_rows(&mut self, up: bool, extending: bool) {
        self.state.move_mask_rows(if up { MaskListKey::Up } else { MaskListKey::Down }, extending);
        self.after_white_change();
    }

    pub fn return_in_mask_list(&mut self) {
        self.state.return_in_mask_list();
        self.after_white_change();
    }

    pub fn delete_selected_mask_section(&mut self) {
        self.state.delete_selected_mask_section();
        self.after_white_change();
    }

    pub fn show_mask_rows(&mut self, style: &str) -> Result<(), JsError> {
        let style: MaskStyle = from_wire(style, "見せ方")?;
        self.state.show_mask_rows(style);
        self.after_white_change();
        Ok(())
    }

    pub fn reselect_mask_rows(&mut self) {
        let Some(reselect) = self.state.mask_note().and_then(|note| note.reselect.clone()) else { return };
        self.state.reselect_mask_rows(&reselect);
        self.after_white_change();
    }

    pub fn toggle_draws_hidden_symbols(&mut self) {
        self.state.toggle_draws_hidden_symbols();
        self.after_white_change();
    }

    pub fn dismiss_mask_note(&mut self) {
        self.state.dismiss_mask_note();
    }

    pub fn mask_row_menu(&self, element: u32) -> String {
        let items: Vec<TreeControlMenuItemView> = self
            .state
            .mask_row_actions(element as usize)
            .into_iter()
            .enumerate()
            .map(|(index, action)| TreeControlMenuItemView { index, title: action.title, enabled: action.is_enabled, destructive: action.is_destructive, help: None })
            .collect();
        to_json(&items)
    }

    pub fn run_mask_row_action(&mut self, element: u32, index: u32) -> Result<(), JsError> {
        let action = self.state.mask_row_actions(element as usize).into_iter().nth(index as usize).ok_or_else(|| JsError::new(&format!("行の操作 {index} は無い")))?;
        if action.is_enabled {
            self.state.run_mask_row_action(&action.kind);
            self.after_white_change();
        }
        Ok(())
    }

    pub fn remove_selected_section(&mut self, id: &str) {
        self.state.remove_mask_section_noting(&MaskSectionID::new(id));
        self.after_white_change();
    }

    pub fn move_mask_section_end(&mut self, id: &str, end: &str, row: &str) -> Result<(), JsError> {
        let end = match end {
            "first" => MaskSectionEnd::First,
            "last" => MaskSectionEnd::Last,
            _ => return Err(JsError::new(&format!("区間の端 {end} は無い"))),
        };
        self.state.move_mask_section_end(end, &MaskSectionID::new(id), &CourseControlID::new(row));
        self.after_white_change();
        Ok(())
    }

    pub fn set_mask_section_style(&mut self, id: &str, style: &str) -> Result<(), JsError> {
        let style: MaskStyle = from_wire(style, "見せ方")?;
        let course = self.mask_course()?;
        self.state.update_mask_section(&MaskSectionID::new(id), &course, |section| section.style = style);
        self.after_white_change();
        Ok(())
    }

    pub fn set_mask_section_size(&mut self, id: &str, value: f64) -> Result<(), JsError> {
        if !(value > 0.0) {
            return Ok(());
        }
        let course = self.mask_course()?;
        self.state.update_mask_section(&MaskSectionID::new(id), &course, |section| match section.style {
            MaskStyle::Window => section.radius.value = value,
            MaskStyle::Corridor => section.width.value = value,
        });
        self.after_white_change();
        Ok(())
    }

    pub fn set_mask_section_unit(&mut self, id: &str, unit: &str) -> Result<(), JsError> {
        let unit: LengthUnit = from_wire(unit, "単位")?;
        let course = self.mask_course()?;
        let Some(section) = self.state.selected_section().filter(|section| section.id.raw_value() == id).cloned() else { return Ok(()) };
        let converted = self.state.converted(*section_size(&section), unit, CourseSymbolCatalog::isom2017_2());
        self.state.update_mask_section(&section.id, &course, |section| match section.style {
            MaskStyle::Window => section.radius = converted,
            MaskStyle::Corridor => section.width = converted,
        });
        self.after_white_change();
        Ok(())
    }

    pub fn change_white_opacity(&mut self, percent: f64) -> Result<(), JsError> {
        let course = self.mask_course()?;
        self.state.set_white_opacity(percent, &course);
        self.after_white_change();
        Ok(())
    }

    pub fn change_white_content(&mut self, content: &str) -> Result<(), JsError> {
        let content: WhiteContent = from_wire(content, "白の中身")?;
        self.state.set_white_content(content);
        self.after_white_change();
        Ok(())
    }

    pub fn set_keep_clear_value(&mut self, value: f64) -> Result<(), JsError> {
        if !(value > 0.0) {
            return Ok(());
        }
        let course = self.mask_course()?;
        let Some(keep_clear) = self.state.course().and_then(|course| course.mask.as_ref()).map(|mask| mask.keep_clear) else { return Ok(()) };
        self.state.set_keep_clear(MapLength::new(value, keep_clear.unit), &course);
        self.after_white_change();
        Ok(())
    }

    pub fn set_keep_clear_unit(&mut self, unit: &str) -> Result<(), JsError> {
        let unit: LengthUnit = from_wire(unit, "単位")?;
        let course = self.mask_course()?;
        let Some(keep_clear) = self.state.course().and_then(|course| course.mask.as_ref()).map(|mask| mask.keep_clear) else { return Ok(()) };
        let converted = self.state.converted(keep_clear, unit, CourseSymbolCatalog::isom2017_2());
        self.state.set_keep_clear(converted, &course);
        self.after_white_change();
        Ok(())
    }

    pub fn choose_mask_edit_tool(&mut self, operation: &str, shape: &str) -> Result<(), JsError> {
        let operation: MaskEditOperation = from_wire(operation, "手修正")?;
        let shape = MaskShapeKind::ALL.into_iter().find(|each| shape_name(*each) == shape).ok_or_else(|| JsError::new(&format!("形 {shape} は無い")))?;
        self.choosing_tool(|session| session.state.set_tool(Tool::MaskEdit(operation, shape)));
        self.after_white_change();
        Ok(())
    }

    pub fn select_mask_edit(&mut self, id: &str) {
        self.state.select_mask_edit(Some(MaskEditID::new(id)));
        self.after_white_change();
    }

    pub fn set_mask_edit_enabled(&mut self, id: &str, enabled: bool) -> Result<(), JsError> {
        let course = self.mask_course()?;
        self.state.set_mask_edit_enabled(&MaskEditID::new(id), enabled, &course);
        self.after_white_change();
        Ok(())
    }

    pub fn move_mask_edit(&mut self, id: &str, upward: bool) -> Result<(), JsError> {
        let course = self.mask_course()?;
        let id = MaskEditID::new(id);
        let Some(index) = self.state.course().and_then(|course| course.mask.as_ref()).and_then(|mask| mask.edits.iter().position(|edit| edit.id == id)) else { return Ok(()) };
        let target = if upward { index.checked_sub(1) } else { Some(index + 1) };
        if let Some(target) = target {
            self.state.move_mask_edit(&id, target, &course);
            self.after_white_change();
        }
        Ok(())
    }

    pub fn remove_mask_edit(&mut self, id: &str) -> Result<(), JsError> {
        let course = self.mask_course()?;
        self.state.remove_mask_edit(&MaskEditID::new(id), &course);
        self.after_white_change();
        Ok(())
    }
}
