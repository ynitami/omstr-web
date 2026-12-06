mod support;

use omstr_edit::description_cell::{description_cells, DescriptionCellContent};
use omstr_edit::map_press::MapCard;
use omstr_edit::picking::Selection;
use omstr_edit::tool::Tool;
use omstr_model::competition_class::CompetitionClass;
use omstr_model::control_description::{ControlDescription, DescriptionDimensions, DescriptionInstruction};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use omstr_model::project_format::ProjectFormat;
use omstr_model::relay::RelayLeg;
use omstr_model::symbology::{DescriptionColumn, DescriptionSymbol};
use support::{ids, point, print_area, state, App};

fn built() -> App {
    let mut app = App::new();
    app.model.set_tool(Tool::Add(ControlKind::Start));
    app.click(10.0, -10.0);
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    app.click(70.0, -15.0);
    app.click(60.0, -45.0);
    app.model.set_tool(Tool::Add(ControlKind::Finish));
    app.click(90.0, -60.0);
    app.model.set_tool(Tool::Select);
    app
}

fn placed(app: &App, code: &str) -> CourseControlID {
    app.course().course_controls().into_iter().find(|placed| app.model.event().control(&placed.control_id).map(|control| control.code.as_str()) == Some(code)).unwrap().id.clone()
}

fn description(app: &App, code: &str) -> Option<ControlDescription> {
    app.model.event().controls.iter().find(|control| control.code == code).map(|control| control.description.clone())
}

fn feature(app: &App, code: &str) -> Option<String> {
    description(app, code).and_then(|description| description.feature)
}

fn open_card(app: &mut App, code: &str) {
    let id = placed(app, code);
    app.model.open_card_on(Selection::Control(id));
}

fn symbol(app: &App, id: &str) -> DescriptionSymbol {
    app.model.description_catalog().symbol(id).unwrap().clone()
}

fn instruction_after(app: &App, code: &str) -> Option<DescriptionInstruction> {
    let id = placed(app, code);
    app.course().course_controls().into_iter().find(|placed| placed.id == id).and_then(|placed| placed.instruction_after.clone())
}

fn instruction(symbol: &str, length: f64) -> DescriptionInstruction {
    DescriptionInstruction { symbol: symbol.to_string(), length: Some(length) }
}

fn forked_relay_event() -> Event {
    let mut event = Event::new("Relay", 10000);
    let kinds = [("S1", ControlKind::Start), ("31", ControlKind::Control), ("32", ControlKind::Control), ("33", ControlKind::Control), ("F1", ControlKind::Finish)];
    event.controls = kinds
        .iter()
        .enumerate()
        .map(|(index, (code, kind))| Control::new(ControlID::new(*code), *code, *kind, point(20.0 * index as f64, -10.0 * (index % 2) as f64)))
        .collect();
    let placed = |id: &str, tag: &str| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}-{tag}")), ControlID::new(id)));
    event
        .set_fork(Fork {
            id: ForkID::new("fork"),
            branches: vec![
                Branch { id: BranchID::new("left"), elements: vec![placed("31", "left")] },
                Branch { id: BranchID::new("right"), elements: vec![placed("32", "right")] },
            ],
        })
        .unwrap();
    let mut course = Course::new(CourseID::new("R"), "R", 10000);
    course.kind = CourseKind::RelayLeg;
    course.elements = vec![placed("S1", "start"), CourseElement::Fork(ForkID::new("fork")), placed("33", "after"), placed("F1", "finish")];
    let relay = omstr_model::competition_class::CompetitionClassID::new("relay");
    event.classes = vec![CompetitionClass {
        id: relay.clone(),
        name: "Relay".to_string(),
        course_id: None,
        relay_legs: Some(vec![RelayLeg { course_id: Some(course.id.clone()) }, RelayLeg { course_id: Some(course.id.clone()) }]),
    }];
    event.courses = vec![course];
    let mut random_bytes = ids;
    event.add_teams(2, &relay, 1, &mut random_bytes);
    event.assign_relay(&relay).unwrap();
    event
}

fn plain_event_with_print_area() -> Event {
    let mut event = forked_relay_event();
    event.courses[0].print_area = Some(print_area());
    event.courses[0].elements = event.shown_course(&event.courses[0]).elements;
    event
}

#[test]
fn choosing_from_the_grid_fills_the_field_closes_the_grid_and_undoes_redoes_and_saves() {
    let mut app = built();
    open_card(&mut app, "31");
    app.model.select_description_field(DescriptionColumn::D);
    app.model.choose_description_symbol(&symbol(&app, "1.7"));
    assert_eq!(feature(&app, "31").as_deref(), Some("1.7"));
    assert_eq!(app.model.selected_description_field(), None);
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
    assert_eq!(app.model.recent_description_symbols().symbols(DescriptionColumn::D).iter().map(|symbol| symbol.id.as_str()).collect::<Vec<_>>(), vec!["1.7"]);
    app.model.undo();
    assert_eq!(feature(&app, "31"), None);
    app.model.redo();
    assert_eq!(feature(&app, "31").as_deref(), Some("1.7"));
    let reopened = ProjectFormat::decode(&ProjectFormat::encode(app.model.event()).unwrap()).unwrap();
    assert_eq!(reopened.controls.iter().find(|control| control.code == "31").unwrap().description.feature.as_deref(), Some("1.7"));
    let reopened_model = state(reopened);
    let cells = description_cells(&reopened_model.event().controls.iter().find(|control| control.code == "31").unwrap().description);
    assert_eq!(cells[1].symbol().map(|symbol| symbol.id.as_str()), Some("1.7"));
}

#[test]
fn the_card_cells_show_the_symbols_of_the_control() {
    let mut app = built();
    open_card(&mut app, "31");
    app.model.set_description(DescriptionColumn::D, Some("1.7".to_string()));
    app.model.set_description(DescriptionColumn::F, Some("2|3".to_string()));
    let cells = app.model.description_cells_of_target();
    assert_eq!(
        cells.iter().map(|cell| cell.column).collect::<Vec<_>>(),
        vec![DescriptionColumn::C, DescriptionColumn::D, DescriptionColumn::E, DescriptionColumn::F, DescriptionColumn::G, DescriptionColumn::H]
    );
    assert_eq!(cells[1].symbol().map(|symbol| symbol.id.as_str()), Some("1.7"));
    assert_eq!(cells[3].content, DescriptionCellContent::Text("2|3".to_string()));
    assert_eq!(app.model.instruction_cell_of_target().map(|cell| cell.column), Some(DescriptionColumn::Instruction));
    open_card(&mut app, "S1");
    assert_eq!(app.model.instruction_cell_of_target().map(|cell| cell.column), Some(DescriptionColumn::StartDistance));
    open_card(&mut app, "F1");
    assert_eq!(app.model.instruction_cell_of_target(), None);
}

#[test]
fn the_instruction_after_a_control_is_chosen_from_its_wide_symbols_and_keeps_its_length() {
    let mut app = built();
    open_card(&mut app, "32");
    app.model.select_description_field(DescriptionColumn::Instruction);
    app.model.choose_description_symbol(&symbol(&app, "15.3"));
    app.model.set_instruction_length(Some(80.0));
    assert_eq!(instruction_after(&app, "32"), Some(instruction("15.3", 80.0)));
    app.model.select_description_field(DescriptionColumn::Instruction);
    app.model.choose_description_symbol(&symbol(&app, "15.2"));
    assert_eq!(instruction_after(&app, "32"), Some(instruction("15.2", 80.0)));
}

#[test]
fn the_finish_instruction_is_chosen_in_the_course_settings() {
    let mut app = built();
    app.model.choose_finish_instruction(Some(&symbol(&app, "16.2")));
    assert_eq!(app.course().finish_instruction.map(|instruction| instruction.symbol).as_deref(), Some("16.2"));
    assert_eq!(
        app.model.control_list().last().and_then(|row| row.instruction.as_ref()).and_then(|cell| cell.symbol()).map(|symbol| symbol.id.clone()).as_deref(),
        Some("16.2")
    );
    app.model.undo();
    assert_eq!(app.course().finish_instruction, None);
}

#[test]
fn delete_empties_the_selected_field_instead_of_taking_the_control_out_of_the_course() {
    let mut app = built();
    open_card(&mut app, "31");
    app.model.set_description(DescriptionColumn::D, Some("1.7".to_string()));
    app.model.select_description_field(DescriptionColumn::D);
    app.model.delete_key_pressed();
    assert_eq!(feature(&app, "31"), None);
    assert_eq!(app.course().course_controls().len(), 5);
    assert_eq!(app.model.selected_description_field(), Some(DescriptionColumn::D));
    app.model.cancel_on_escape();
    app.model.delete_key_pressed();
    assert_eq!(app.course().course_controls().len(), 4);
}

#[test]
fn with_a_field_selected_the_arrow_moves_on_and_escape_closes_the_grid_then_the_card_then_moves_the_anchor_to_the_end() {
    let mut app = built();
    open_card(&mut app, "31");
    app.model.select_description_field(DescriptionColumn::D);
    app.model.show_adjacent_control(1);
    assert_eq!(app.model.selection(), Some(&Selection::Control(placed(&app, "32"))));
    assert_eq!(app.model.selected_description_field(), Some(DescriptionColumn::D));
    assert_eq!(app.model.insertion_target_title(), "32 の後");
    app.model.cancel_on_escape();
    assert_eq!(app.model.selected_description_field(), None);
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
    app.model.cancel_on_escape();
    assert_eq!(app.model.card(), None);
    assert!(!app.model.is_inserting_at_end());
    app.model.cancel_on_escape();
    assert!(app.model.is_inserting_at_end());
}

#[test]
fn a_chosen_symbol_goes_into_its_column_and_is_undoable() {
    let mut app = App::with(plain_event_with_print_area());
    let row = app.model.control_list().into_iter().find(|row| row.code == "31").unwrap();
    app.model.select_control_list_row(&row);
    assert_eq!(app.model.description_target().map(|target| target.control.code), Some("31".to_string()));
    app.model.set_description(DescriptionColumn::D, Some("1.8".to_string()));
    app.model.set_description(DescriptionColumn::F, Some("2|3".to_string()));
    app.model.set_description(DescriptionColumn::G, Some("12.1NE".to_string()));
    let description = app.model.event().control(&row.control_id).unwrap().description.clone();
    assert_eq!(description.feature.as_deref(), Some("1.8"));
    assert_eq!(description.dimensions, Some(DescriptionDimensions::Text("2|3".to_string())));
    assert_eq!(description.location.as_deref(), Some("12.1NE"));
    app.model.undo();
    app.model.undo();
    app.model.undo();
    assert_eq!(app.model.event().control(&row.control_id).unwrap().description.feature, None);
}

#[test]
fn the_start_that_opens_the_course_takes_the_distance_to_the_start_triangle() {
    let mut model = state(plain_event_with_print_area());
    let start = model.control_list().into_iter().find(|row| row.kind == ControlKind::Start).unwrap();
    model.select_control_list_row(&start);
    assert_eq!(model.description_target().map(|target| target.starts_the_course), Some(true));
    model.set_instruction_after_selection(Some(instruction("14.1", 150.0)));
    let control = model.control_list().into_iter().find(|row| row.kind == ControlKind::Control).unwrap();
    model.select_control_list_row(&control);
    assert_eq!(model.description_target().map(|target| target.starts_the_course), Some(false));
}
