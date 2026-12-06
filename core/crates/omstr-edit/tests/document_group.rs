mod support;

use omstr_edit::map_press::{CardSubject, MapCard};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{PressModifiers, Stage};
use omstr_edit::tool::Tool;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, SpecialSymbol, SpecialSymbolID};
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::CourseSymbolID;
use support::{point, App};

fn id(code: &str) -> CourseControlID {
    CourseControlID::new(format!("A-{code}"))
}

fn open() -> App {
    let mut event = Event::new("Jynkänvuori のコース設定", 10000);
    let placed: Vec<Control> = [("S1", ControlKind::Start, 0.0, 0.0), ("31", ControlKind::Control, 40.0, 0.0), ("32", ControlKind::Control, 40.0, -30.0), ("33", ControlKind::Control, 80.0, -30.0), ("F1", ControlKind::Finish, 100.0, 0.0)]
        .into_iter()
        .map(|(code, kind, x, y)| Control::new(ControlID::new(code), code, kind, point(x, y)))
        .collect();
    let mut course = Course::new(CourseID::new("A"), "A", 10000);
    course.elements = placed.iter().map(|control| CourseElement::Control(CourseControl::new(id(&control.code), control.id.clone()))).collect();
    event.controls = placed;
    event.controls.push(Control::new(ControlID::new("34"), "34", ControlKind::Control, point(60.0, -50.0)));
    event.courses = vec![course];
    event.special_symbols = vec![
        SpecialSymbol { id: SpecialSymbolID::new("aid"), symbol: CourseSymbolID::FirstAidPost, points: vec![point(20.0, -60.0)], angle_degrees: 0.0, courses: None },
        SpecialSymbol { id: SpecialSymbolID::new("drinks"), symbol: CourseSymbolID::RefreshmentPoint, points: vec![point(90.0, -60.0)], angle_degrees: 0.0, courses: None },
    ];
    let mut app = App::with(event);
    app.model.set_stage(Stage::Course);
    app.model.set_tool(Tool::Select);
    app
}

fn position(app: &App, code: &str) -> Option<MapPoint> {
    app.model.event().controls.iter().find(|control| control.code == code).map(|control| control.position)
}

fn assert_near(found: Option<MapPoint>, x: f64, y: f64) {
    let found = found.unwrap();
    assert!((found.x - x).abs() < 0.001 && (found.y - y).abs() < 0.001, "{found:?}");
}

fn shift_drag(app: &mut App, from: MapPoint, to: MapPoint) {
    let input = app.input(from).modifiers(PressModifiers::SHIFT);
    app.drag_with(input, to);
}

#[test]
fn shift_dragging_from_empty_encloses_controls_and_the_card_shows_only_the_count_and_delete() {
    let mut app = open();
    shift_drag(&mut app, point(30.0, 10.0), point(50.0, -40.0));
    assert_eq!(app.model.group().members(), &[Selection::Control(id("31")), Selection::Control(id("32"))]);
    assert_eq!(app.model.selection(), None);
    assert_eq!(app.model.card(), Some(&MapCard::Group));
    let subject = app.model.card_subject().unwrap();
    assert_eq!(app.model.card_title(&subject), "2 個を選択");
    assert!(matches!(subject, CardSubject::Group(_)));
    app.model.delete_group();
    assert_eq!(app.codes(), vec!["S1", "33", "F1"]);
    assert_eq!(app.model.undo_action_name(), Some("2 個を削除"));
    assert_eq!(app.model.card(), None);
    app.model.undo();
    assert_eq!(app.codes(), vec!["S1", "31", "32", "33", "F1"]);
}

#[test]
fn shift_click_adds_and_removes_and_dragging_a_member_moves_the_whole_group_in_one_undo() {
    let mut app = open();
    app.click(40.0, 0.0);
    assert_eq!(app.model.selection(), Some(&Selection::Control(id("31"))));
    for (x, y) in [(80.0, -30.0), (60.0, -50.0)] {
        let input = app.input(point(x, y)).modifiers(PressModifiers::SHIFT);
        app.click_with(input);
    }
    assert_eq!(app.model.group().members(), &[Selection::Control(id("31")), Selection::Control(id("33")), Selection::PoolControl(ControlID::new("34"))]);
    let input = app.input(point(40.0, 0.0)).modifiers(PressModifiers::SHIFT);
    app.click_with(input);
    assert_eq!(app.model.group().members(), &[Selection::Control(id("33")), Selection::PoolControl(ControlID::new("34"))]);

    app.drag(point(80.0, -30.0), point(90.0, -35.0));
    assert_near(position(&app, "33"), 90.0, -35.0);
    assert_near(position(&app, "34"), 70.0, -55.0);
    assert_near(position(&app, "31"), 40.0, 0.0);
    assert_eq!(app.model.card(), Some(&MapCard::Group));
    assert_eq!(app.model.undo_action_name(), Some("2 個を動かす"));
    app.model.undo();
    assert_near(position(&app, "33"), 80.0, -30.0);
    assert_near(position(&app, "34"), 60.0, -50.0);

    let input = app.input(point(60.0, -50.0)).modifiers(PressModifiers::SHIFT);
    app.click_with(input);
    assert_eq!(app.model.selection(), Some(&Selection::Control(id("33"))));
    assert!(!app.model.group().is_group());
    app.click(20.0, 20.0);
    assert!(app.model.highlighted().is_empty());
}

#[test]
fn option_dragging_a_control_makes_a_new_control_with_a_new_code_after_the_anchor() {
    let mut app = open();
    app.click(40.0, 0.0);
    let input = app.input(point(40.0, -30.0)).modifiers(PressModifiers::OPTION);
    app.drag_with(input, point(55.0, -15.0));
    assert_eq!(app.codes(), vec!["S1", "31", "35", "32", "33", "F1"]);
    assert_near(position(&app, "35"), 55.0, -15.0);
    assert_near(position(&app, "32"), 40.0, -30.0);
    let copy = app.course().course_controls()[2].id.clone();
    assert_eq!(app.model.selection(), Some(&Selection::Control(copy.clone())));
    assert_eq!(app.model.card(), Some(&MapCard::Selection));
    assert_eq!(app.model.insertion_target().and_then(|anchor| anchor.element()), Some(&omstr_edit::insertion_anchor::ElementKey::Control(copy)));
    assert_eq!(app.model.undo_action_name(), Some("複製"));
    app.model.undo();
    assert_eq!(app.codes(), vec!["S1", "31", "32", "33", "F1"]);
    assert_eq!(position(&app, "35"), None);
}

#[test]
fn in_the_white_stage_symbols_are_duplicated_enclosed_and_deleted_together() {
    let mut app = open();
    app.model.set_stage(Stage::WhiteAndSpecial);
    let input = app.input(point(20.0, -60.0)).modifiers(PressModifiers::OPTION);
    app.drag_with(input, point(30.0, -70.0));
    assert_eq!(app.model.event().special_symbols.len(), 3);
    assert_near(app.model.event().special_symbols.last().and_then(|special| special.points.first().copied()), 30.0, -70.0);
    assert_eq!(app.model.event().special_symbols.iter().find(|special| special.id == SpecialSymbolID::new("aid")).unwrap().points, vec![point(20.0, -60.0)]);

    shift_drag(&mut app, point(5.0, -45.0), point(110.0, -85.0));
    assert_eq!(app.model.group().count(), 3);
    assert_eq!(app.codes().len(), 5);
    app.model.delete_key_pressed();
    assert_eq!(app.model.event().special_symbols.len(), 0);
    assert_eq!(app.codes().len(), 5);
    app.model.undo();
    assert_eq!(app.model.event().special_symbols.len(), 3);
}
