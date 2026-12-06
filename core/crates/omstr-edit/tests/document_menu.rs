mod support;

use omstr_edit::map_menu::{MapMenuEntry, MapMenuItem};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::selection_group::SelectionGroup;
use omstr_edit::tool::Tool;
use omstr_model::event::{ControlKind, CourseElement, Event, LengthMeasure};
use support::{point, state, App, HARNESS_TOLERANCE};

struct Menu {
    title: String,
    picked: Selection,
    members: SelectionGroup,
    entries: Vec<MapMenuEntry>,
}

impl Menu {
    fn items(&self) -> Vec<&MapMenuItem> {
        self.entries.iter().flat_map(MapMenuEntry::items).collect()
    }

    fn item(&self, title: &str) -> &MapMenuItem {
        self.items().into_iter().find(|item| item.title == title).unwrap_or_else(|| panic!("no {title}"))
    }
}

fn build_course() -> App {
    let mut app = App { model: state(Event::new("新しい大会", 10000)) };
    app.model.set_stage(Stage::Course);
    app.model.add_course();
    app.model.set_tool(Tool::Add(ControlKind::Start));
    app.click(10.0, -10.0);
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(40.0, -20.0);
    app.click(70.0, -15.0);
    app.click(60.0, -45.0);
    app.model.set_tool(Tool::Add(ControlKind::Finish));
    app.click(90.0, -60.0);
    app.model.set_tool(Tool::Select);
    app.model.close_card();
    app
}

fn menu(app: &mut App, x: f64, y: f64) -> Option<Menu> {
    let at = point(x, y);
    let picked = app.model.menu_target(at, HARNESS_TOLERANCE)?;
    let members = app.model.prepare_menu(&picked);
    let entries = app.model.map_menu(&picked, &members, Some(at));
    Some(Menu { title: app.model.menu_title(&picked), picked, members, entries })
}

fn choose(app: &mut App, title: &str, menu: Option<Menu>) {
    let menu = menu.unwrap();
    let item = menu.item(title).clone();
    assert!(item.is_enabled, "{title}");
    app.model.run_menu_with_members(item.command, &menu.picked, &menu.members);
}

#[test]
fn right_clicking_a_control_takes_it_out_of_the_course_and_undo_puts_it_back() {
    let mut app = build_course();
    let found = menu(&mut app, 70.0, -15.0).unwrap();
    assert_eq!(found.item("このコースから外す").keys.as_deref(), Some("⌫"));
    assert_eq!(found.title, "コントロール 32");
    assert_eq!(found.items().iter().filter(|item| !item.is_enabled).map(|item| item.title.as_str()).collect::<Vec<_>>(), vec!["ゴールにする"]);
    assert_eq!(app.model.card(), None);
    choose(&mut app, "このコースから外す", Some(found));
    assert_eq!(app.codes(), vec!["S1", "31", "33", "F1"]);
    app.model.undo();
    assert_eq!(app.codes(), vec!["S1", "31", "32", "33", "F1"]);
}

#[test]
fn the_menu_adds_to_the_selection_takes_out_again_and_duplicates_beside_the_pressed_control() {
    let mut app = build_course();
    app.click(40.0, -20.0);
    let found = menu(&mut app, 70.0, -15.0);
    choose(&mut app, "選択に足す", found);
    let placed: Vec<_> = app.course().course_controls().iter().map(|placed| placed.id.clone()).collect();
    assert_eq!(app.model.group().members(), &[Selection::Control(placed[1].clone()), Selection::Control(placed[2].clone())]);
    let found = menu(&mut app, 70.0, -15.0);
    choose(&mut app, "選択から外す", found);
    assert_eq!(app.model.selection(), Some(&Selection::Control(placed[1].clone())));
    assert!(!app.model.group().is_group());

    let before = app.codes();
    let found = menu(&mut app, 60.0, -45.0);
    choose(&mut app, "複製", found);
    assert_eq!(app.codes().len(), before.len() + 1);
    let Some(Selection::Control(copy)) = app.model.selection().cloned() else { panic!("{:?}", app.model.selection()) };
    let copied = app.model.view().control_id_of(&copy).and_then(|id| app.model.event().control(&id).cloned()).unwrap();
    assert_eq!(copied.code, "34");
    assert!((copied.position.y + 45.0).abs() < 0.001);
    assert!(copied.position.x > 60.0);
    assert_eq!(app.model.undo_action_name(), Some("複製"));
    app.model.undo();
    assert_eq!(app.codes(), before);
}

#[test]
fn control_click_opens_the_same_menu_and_a_new_fork_goes_after_the_pressed_control() {
    let mut app = build_course();
    let found = menu(&mut app, 40.0, -20.0);
    choose(&mut app, "後に新しい分岐", found);
    assert!(matches!(app.course().elements[2], CourseElement::Fork(_)), "{:?}", app.course().elements);
    assert_eq!(app.model.selection(), Some(&Selection::Control(app.course().course_controls()[1].id.clone())));
}

#[test]
fn the_leg_menu_marks_the_route_and_checks_it() {
    let mut app = build_course();
    let found = menu(&mut app, 55.0, -17.5);
    choose(&mut app, "マークトルート", found);
    let course = app.course().id;
    let (from, to) = (app.controls()[1].id.clone(), app.controls()[2].id.clone());
    assert!(app.model.event().leg(&from, &to, &course).unwrap().marked_route.is_some());
    assert!(menu(&mut app, 55.0, -17.5).unwrap().item("マークトルート").is_checked);
    let found = menu(&mut app, 55.0, -17.5);
    choose(&mut app, "線に沿う", found);
    assert_eq!(app.model.event().leg(&from, &to, &course).unwrap().length_measure, LengthMeasure::AlongPath);
}

#[test]
fn no_menu_on_empty_map_or_on_objects_of_another_stage() {
    let mut app = build_course();
    assert!(menu(&mut app, 25.0, -50.0).is_none());
    app.model.set_stage(Stage::WhiteAndSpecial);
    assert!(menu(&mut app, 40.0, -20.0).is_none());
}
