mod support;

use omstr_edit::document_state::card as card_note;
use omstr_edit::leg_editing::bends;
use omstr_edit::map_menu::{MapMenuCommand, MapMenuEntry};
use omstr_edit::map_press::MapCard;
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::Tool;
use omstr_model::course_mask::{CourseMask, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegGap, LegID, LegSegment};
use omstr_model::primitives::{MapPoint, MapRect};
use support::{point, App, HARNESS_TOLERANCE};

fn course_id() -> CourseID {
    CourseID::new("plain")
}

fn from() -> CourseControlID {
    CourseControlID::new("cc1")
}

fn to() -> CourseControlID {
    CourseControlID::new("cc2")
}

fn leg_selection() -> Selection {
    Selection::Leg { from: from(), to: to() }
}

fn event(corridor: bool) -> Event {
    let mut event = Event::new("Stage three", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0), (90.0, -30.0)]
        .iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), format!("{}", 31 + offset), ControlKind::Control, point(*x, *y)))
        .collect();
    let mut leg = Leg::new(LegID::new("leg"), ControlID::new("c1"), ControlID::new("c2"));
    leg.shape = vec![LegSegment { bend: Some(point(40.0, -36.0)), ..LegSegment::default() }, LegSegment::default()];
    leg.gaps = vec![LegGap { start: 4.0, length: 1.0 }];
    let mut course = Course::new(course_id(), "Plain", 10000);
    course.elements = (0..5).map(|index| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("cc{index}")), ControlID::new(format!("c{index}"))))).collect();
    course.legs = vec![leg];
    course.print_area = Some(MapRect::new(0.0, -60.0, 100.0, 0.0));
    let mut mask = CourseMask::default();
    if corridor {
        mask.sections = vec![MaskSection::new(MaskSectionID::new("k"), CourseControlID::new("cc0"), CourseControlID::new("cc3"), MaskStyle::Corridor)];
    }
    course.mask = Some(mask);
    event.courses = vec![course];
    event
}

fn open_in_stage_three(corridor: bool) -> App {
    let mut app = App::with(event(corridor));
    app.model.set_course_id(Some(course_id()));
    app.model.enter(Stage::WhiteAndSpecial);
    app.model.set_tool(Tool::Select);
    app
}

fn select_leg(app: &mut App) {
    app.click(45.0, -33.0);
    assert_eq!(app.model.selection(), Some(&leg_selection()));
}

fn current_bends(app: &App) -> Vec<MapPoint> {
    bends(app.model.event(), &ControlID::new("c1"), &ControlID::new("c2"), &course_id())
}

fn is_section_card(app: &App) -> bool {
    matches!(app.model.card(), Some(MapCard::Section { .. }))
}

fn menu_titles(app: &mut App, at: MapPoint) -> Option<Vec<String>> {
    let picked = app.model.menu_target(at, HARNESS_TOLERANCE)?;
    let members = app.model.prepare_menu(&picked);
    let mut titles = vec![app.model.menu_title(&picked)];
    titles.extend(app.model.map_menu(&picked, &members, Some(at)).iter().flat_map(MapMenuEntry::items).map(|item| item.title.clone()));
    Some(titles)
}

#[test]
fn selecting_a_leg_in_stage_three_shows_the_section_card_with_its_bends_and_pluses() {
    let mut app = open_in_stage_three(true);
    select_leg(&mut app);
    assert!(matches!(app.model.card(), Some(MapCard::Section { from: f, to: t, .. }) if *f == from() && *t == to()));
    assert_eq!(app.model.drawn_bends(), current_bends(&app));
    assert_eq!(app.pluses().len(), 2);
    assert_eq!(app.model.section_card_bend_note(&from(), &to()), "曲げ点・方向線・＋ を引くと、コリドーも一緒に変わります");
}

#[test]
fn outside_a_corridor_the_card_says_the_leg_changes_shape() {
    let mut app = open_in_stage_three(false);
    select_leg(&mut app);
    assert_eq!(app.model.section_card_bend_note(&from(), &to()), "曲げ点・方向線・＋ を引くと、レッグの形が変わります");
}

#[test]
fn dragging_a_bend_in_stage_three_lightens_the_white_moves_the_corridor_and_undoes_in_one_step() {
    let mut app = open_in_stage_three(true);
    select_leg(&mut app);
    let original = app.model.event().clone();
    let mut path = vec![point(40.0, -36.0)];
    path.extend((37..=44).map(|y| point(40.0, -(y as f64))));
    app.drag_through(&path, true);
    assert!((current_bends(&app)[0].y + 44.0).abs() < 0.01);
    assert!(is_section_card(&app));
    assert_eq!(app.pluses().len(), 2);
    assert_ne!(app.model.event(), &original);
    app.model.undo();
    assert_eq!(app.model.event(), &original);
}

#[test]
fn clicking_a_bend_selects_it_and_the_card_stays() {
    let mut app = open_in_stage_three(true);
    select_leg(&mut app);
    app.click(40.0, -36.0);
    assert_eq!(app.model.selection(), Some(&Selection::Bend { from: from(), to: to(), index: 0 }));
    assert!(is_section_card(&app));
}

#[test]
fn a_bend_of_an_unselected_leg_acts_as_the_leg_line() {
    let mut app = open_in_stage_three(true);
    assert!(app.model.drawn_bends().is_empty());
    app.click(40.0, -36.0);
    assert_eq!(app.model.selection(), Some(&leg_selection()));
    assert!(is_section_card(&app));
}

#[test]
fn dragging_a_plus_in_stage_three_adds_a_bend_and_keeps_the_card() {
    let mut app = open_in_stage_three(true);
    select_leg(&mut app);
    let plus = app.pluses()[0].position;
    app.drag(plus, point(plus.x, plus.y - 4.0));
    assert_eq!(current_bends(&app).len(), 2);
    assert_eq!(app.model.undo_action_name(), Some("レッグを曲げる"));
    assert!(is_section_card(&app));
}

#[test]
fn delete_on_a_leg_in_stage_three_keeps_its_shape_and_gaps_and_says_where() {
    let mut app = open_in_stage_three(true);
    select_leg(&mut app);
    let shape = current_bends(&app);
    app.model.delete_key_pressed();
    assert_eq!(current_bends(&app), shape);
    assert_eq!(app.model.event().leg(&ControlID::new("c1"), &ControlID::new("c2"), &course_id()).unwrap().gaps, vec![LegGap { start: 4.0, length: 1.0 }]);
    assert_eq!(app.model.press_note(), Some(card_note::WHITE_STAGE_KEEPS_LEG_NOTE));
    assert_eq!(card_note::WHITE_STAGE_KEEPS_LEG_NOTE, "段階 3 ではレッグをまっすぐにしません。段階 2 で消せます");
}

#[test]
fn right_clicking_the_selected_legs_bend_or_line_in_stage_three_shows_a_menu() {
    let mut app = open_in_stage_three(true);
    select_leg(&mut app);
    let bend_menu = menu_titles(&mut app, point(40.0, -36.0)).unwrap();
    assert!(bend_menu.iter().any(|title| title == "なめらか"));
    assert!(is_section_card(&app));

    app.model.set_selection(Some(leg_selection()));
    let line_menu = menu_titles(&mut app, point(45.0, -33.0)).unwrap();
    assert_eq!(line_menu, vec!["レッグ 32→33", "ここに曲げ点を足す"]);
}

#[test]
fn add_bend_here_from_the_menu_keeps_the_shape() {
    let mut app = open_in_stage_three(true);
    select_leg(&mut app);
    let (a, b) = (ControlID::new("c1"), ControlID::new("c2"));
    let path = app.model.event().leg_path(&a, &b, &course_id()).unwrap();
    let on_path = MapPoint::from(path.point_at_distance(path.length() * 0.7));
    app.model.run_menu(MapMenuCommand::AddBendHere(on_path), &leg_selection());
    assert_eq!(current_bends(&app).len(), 2);
    assert_eq!(app.model.undo_action_name(), Some("曲げ点を足す"));
    let after = app.model.event().leg_path(&a, &b, &course_id()).unwrap();
    for step in 0..=20 {
        let sample = path.point_at_distance(path.length() * step as f64 / 20.0);
        assert!(after.nearest(sample).distance <= 0.01);
    }
    assert!(is_section_card(&app));
}
