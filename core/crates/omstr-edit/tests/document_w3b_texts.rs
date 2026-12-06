mod support;

use omstr_edit::custom_editing::{CustomLayersReading, CustomSymbolKindReading};
use omstr_edit::document_state::escape::EscapeStep;
use omstr_edit::event_editing::add_control;
use omstr_edit::picking::Selection;
use omstr_edit::tool::CustomSymbolShape;
use omstr_model::control_description::DescriptionInstruction;
use omstr_model::custom_objects::{CustomColor, CustomSymbolKind, LayerOrder, LayerTier, LineDash};
use omstr_model::event::{ControlKind, CourseControlID, Event};
use omstr_model::north_lines::RGBColor;
use omstr_model::symbology::DescriptionColumn;
use support::{ids, point, App};

const NEW_COLOR: RGBColor = RGBColor { red: 0.85, green: 0.1, blue: 0.1 };

fn built() -> App {
    let mut app = App::new();
    app.build_course();
    app
}

fn placed(app: &App, index: usize) -> CourseControlID {
    app.course().course_controls()[index].id.clone()
}

fn undoes_in_one_step(app: &mut App, name: &str, edit: impl FnOnce(&mut App)) -> Event {
    let before = app.model.event().clone();
    let steps = app.model.undo_count();
    edit(app);
    assert_ne!(app.model.event(), &before, "{name}");
    assert_eq!(app.model.undo_count(), steps + 1, "{name}");
    assert_eq!(app.model.undo_action_name(), Some(name));
    let after = app.model.event().clone();
    app.model.undo();
    assert_eq!(app.model.event(), &before, "{name}");
    app.model.redo();
    assert_eq!(app.model.event(), &after, "{name}");
    after
}

#[test]
fn each_custom_edit_undoes_in_one_step_under_its_swift_name() {
    let mut app = built();
    let mut ids_seen = Vec::new();
    undoes_in_one_step(&mut app, "色を足す", |app| ids_seen.push(app.model.add_custom_color(LayerTier::Top).unwrap()));
    let red = ids_seen[0].clone();
    undoes_in_one_step(&mut app, "色の名前を変える", |app| app.model.update_custom_color(&red, Some("赤"), None));
    undoes_in_one_step(&mut app, "色を変える", |app| app.model.update_custom_color(&red, None, Some(RGBColor::BLACK)));
    undoes_in_one_step(&mut app, "色の重なり順を変える", |app| app.model.move_custom_color(&red, LayerTier::BelowUnderlay, 0));
    let line = app.model.add_custom_symbol(CustomSymbolShape::Line).unwrap();
    undoes_in_one_step(&mut app, "記号を変える", |app| app.model.update_custom_symbol(&line, |symbol| symbol.name = "道".to_string()));
    app.model.place_custom_object(&line, &[point(0.0, 0.0), point(10.0, 0.0)]);
    assert_eq!(app.model.undo_action_name(), Some("道を置く"));
    let object = app.model.selected_custom_object().unwrap().clone();
    undoes_in_one_step(&mut app, "オブジェクトを変える", |app| {
        app.model.update_custom_object(&object, "オブジェクトを変える", |object| object.rotation_degrees = 30.0)
    });
    undoes_in_one_step(&mut app, "オブジェクトを消す", |app| app.model.remove_custom_object(&object));
    app.model.remove_custom_object(&object);
    undoes_in_one_step(&mut app, "記号を消す", |app| app.model.remove_custom_symbol(&line));
    app.model.remove_custom_symbol(&line);
    undoes_in_one_step(&mut app, "色を消す", |app| app.model.remove_custom_color(&red));
    let after_add = undoes_in_one_step(&mut app, "記号を足す", |app| {
        app.model.add_custom_symbol(CustomSymbolShape::Point);
    });
    assert_eq!(after_add.custom.symbols.len(), 1);
}

#[test]
fn each_description_edit_undoes_in_one_step_under_its_swift_name() {
    let mut app = built();
    let first = placed(&app, 1);
    app.model.open_card_on(Selection::Control(first));
    undoes_in_one_step(&mut app, "定義の D 欄を変える", |app| app.model.set_description(DescriptionColumn::D, Some("1.3".to_string())));
    undoes_in_one_step(&mut app, "定義の F 欄を変える", |app| app.model.set_dimensions(" 3x4\u{200B} "));
    assert_eq!(app.model.description_target().unwrap().control.description.dimensions, Some(omstr_model::control_description::DescriptionDimensions::Text("3x4".to_string())));
    undoes_in_one_step(&mut app, "特別指示を変える", |app| {
        app.model.set_instruction_after_selection(Some(DescriptionInstruction { symbol: "13.1".to_string(), length: None }))
    });
    undoes_in_one_step(&mut app, "特別指示を変える", |app| app.model.set_instruction_length(Some(120.0)));
    undoes_in_one_step(&mut app, "フィニッシュへの指示を変える", |app| {
        app.model.set_finish_instruction(Some(DescriptionInstruction { symbol: "14.2".to_string(), length: None }))
    });
    undoes_in_one_step(&mut app, "フィニッシュへの指示を変える", |app| app.model.set_finish_instruction_length(Some(150.0)));
}

#[test]
fn a_pool_control_field_is_emptied_by_delete_and_closed_by_escape() {
    let mut app = built();
    let mut event = app.model.event().clone();
    let mut random_bytes = ids;
    let pool = add_control(&mut event, ControlKind::Control, point(25.0, -45.0), Some("77"), &mut random_bytes);
    app.model.replace_without_undo(event);
    app.model.open_card_on(Selection::PoolControl(pool.clone()));
    app.model.set_description(DescriptionColumn::D, Some("1.3".to_string()));
    assert_eq!(app.model.event().control(&pool).unwrap().description.feature.as_deref(), Some("1.3"));
    app.model.select_description_field(DescriptionColumn::D);
    assert_eq!(app.model.selected_description_field(), Some(DescriptionColumn::D));
    app.model.delete_key_pressed();
    assert_eq!(app.model.event().control(&pool).unwrap().description.feature, None);
    assert!(app.model.event().control(&pool).is_some());
    assert_eq!(app.model.selection(), Some(&Selection::PoolControl(pool)));
    assert_eq!(app.model.cancel_on_escape(), EscapeStep::DescriptionField);
    assert_eq!(app.model.selected_description_field(), None);
    assert_eq!(app.model.description_field(), None);
}

#[test]
fn the_instruction_field_of_the_finish_is_not_a_selected_field() {
    let mut app = built();
    let finish = placed(&app, 3);
    app.model.open_card_on(Selection::Control(finish));
    app.model.select_description_field(DescriptionColumn::Instruction);
    assert_eq!(app.model.description_field(), Some(DescriptionColumn::Instruction));
    assert_eq!(app.model.instruction_column_of_target(), None);
    assert_eq!(app.model.selected_description_field(), None);
    app.model.select_description_field(DescriptionColumn::G);
    assert_eq!(app.model.selected_description_field(), Some(DescriptionColumn::G));

    let first = placed(&app, 1);
    app.model.open_card_on(Selection::Control(first));
    app.model.select_description_field(DescriptionColumn::Instruction);
    assert_eq!(app.model.selected_description_field(), Some(DescriptionColumn::Instruction));
    app.model.select_description_field(DescriptionColumn::StartDistance);
    assert_eq!(app.model.selected_description_field(), None);
}

#[test]
fn custom_defaults_are_the_swift_numbers_and_names() {
    let mut app = built();
    let point_symbol = app.model.add_custom_symbol(CustomSymbolShape::Point).unwrap();
    let made = app.model.event().custom.colors[0].clone();
    assert_eq!(
        made,
        CustomColor {
            id: made.id.clone(),
            name: "色 1".to_string(),
            rgb: NEW_COLOR,
            layer: LayerOrder { tier: LayerTier::AboveUnderlayBelowUpperPurple, position: 0 },
        }
    );
    let second = app.model.add_custom_color(LayerTier::BelowUnderlay).unwrap();
    let second = app.model.event().custom.color(&second).unwrap().clone();
    assert_eq!((second.name.as_str(), second.rgb, second.layer), ("色 2", NEW_COLOR, LayerOrder { tier: LayerTier::BelowUnderlay, position: 0 }));

    let line = app.model.add_custom_symbol(CustomSymbolShape::Line).unwrap();
    let area = app.model.add_custom_symbol(CustomSymbolShape::Area).unwrap();
    let text = app.model.add_custom_symbol(CustomSymbolShape::Text).unwrap();
    let color = made.id.clone();
    let custom = &app.model.event().custom;
    let named = |id| {
        let symbol = custom.symbol(id).unwrap();
        (symbol.name.clone(), symbol.kind.clone())
    };
    assert_eq!(named(&point_symbol), ("点の記号 1".to_string(), CustomSymbolKind::Point { color: color.clone(), diameter: 1.5 }));
    assert_eq!(named(&line), ("線の記号 2".to_string(), CustomSymbolKind::Line { color: color.clone(), width: 0.35, dash: LineDash::Solid }));
    assert_eq!(named(&area), ("面の記号 3".to_string(), CustomSymbolKind::Area { fill: Some(color.clone()), border: None, border_width: 0.25 }));
    assert_eq!(
        named(&text),
        (
            "文字の記号 4".to_string(),
            CustomSymbolKind::Text { color, font_name: "Hiragino Sans".to_string(), size: 4.0, bold: false, italic: false }
        )
    );
    assert_eq!(custom.symbol(&text).unwrap().kind.shape(), CustomSymbolShape::Text);
    assert_eq!(custom.colors.len(), 2);
}
