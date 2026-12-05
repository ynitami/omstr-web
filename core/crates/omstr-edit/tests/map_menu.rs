mod support;

use std::collections::HashMap;

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::finish_conversion::FinishRefusal;
use omstr_edit::fork_editing::{insert_at, insert_fork, make_loop, remove_element, ElementContainer, ElementLocation};
use omstr_edit::leg_editing::{add_bend, add_gap, set_length_measure, set_marked_route};
use omstr_edit::leg_handles::is_smooth_bend;
use omstr_edit::map_menu::{map_menu, MapMenuCommand, MapMenuEntry, MapMenuItem, MapMenuState, MapMenuSubject};
use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseID, Event, LengthMeasure, MarkedSpan};
use support::{ids, point};

struct Subject {
    event: Event,
    course_id: CourseID,
    start: ControlID,
    one: ControlID,
    two: ControlID,
    finish: ControlID,
    placed: HashMap<ControlID, CourseControlID>,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let one = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
        let two = add_control(&mut event, ControlKind::Control, point(200.0, 0.0), None, &mut ids);
        let finish = add_control(&mut event, ControlKind::Finish, point(300.0, 0.0), None, &mut ids);
        let mut placed = HashMap::new();
        for control in [&start, &one, &finish] {
            placed.insert(control.clone(), insert_into(&mut event, control, &course_id, None, &mut ids).unwrap());
        }
        Subject { event, course_id, start, one, two, finish, placed }
    }

    fn state(&self) -> MapMenuState {
        MapMenuState::new(Some(self.course_id.clone()))
    }

    fn items_in(&self, subject: &MapMenuSubject, state: &MapMenuState) -> Vec<MapMenuItem> {
        map_menu(&self.event, subject, state).iter().flat_map(MapMenuEntry::items).cloned().collect()
    }

    fn items(&self, subject: &MapMenuSubject) -> Vec<MapMenuItem> {
        self.items_in(subject, &self.state())
    }

    fn titles(&self, subject: &MapMenuSubject) -> Vec<String> {
        self.items(subject).into_iter().map(|item| item.title).collect()
    }

    fn item(&self, title: &str, subject: &MapMenuSubject) -> MapMenuItem {
        self.items(subject).into_iter().find(|item| item.title == title).unwrap_or_else(|| panic!("no {title}"))
    }

    fn course_control(&self, control: &ControlID) -> MapMenuSubject {
        MapMenuSubject::CourseControl(self.placed[control].clone())
    }

    fn in_course(&self, index: usize) -> ElementLocation {
        ElementLocation::new(ElementContainer::Course(self.course_id.clone()), index)
    }
}

#[test]
fn a_control_on_the_main_line_offers_forks_loops_and_course_actions_with_only_keys_on_the_right() {
    let s = Subject::new();
    let subject = s.course_control(&s.one);
    assert_eq!(
        s.titles(&subject),
        ["後に新しい分岐", "周回をつくる…", "複製", "選択に足す", "このコースから外す", "ここでコースを分ける", "ゴールにする", "コントロールを消す…"]
    );
    assert_eq!(s.items(&subject).into_iter().filter_map(|item| item.keys).collect::<Vec<_>>(), ["⌫"]);
    assert_eq!(s.item("このコースから外す", &subject).command, MapMenuCommand::RemoveFromCourse);
    assert!(s.item("周回をつくる…", &subject).is_enabled);
    assert!(!s.item("ゴールにする", &subject).is_enabled);
    assert_eq!(s.item("ゴールにする", &subject).help, Some(FinishRefusal::NotLast.reason()));
    assert_eq!(s.item("ゴールにする", &subject).help.as_deref(), Some("コースの最後のコントロールだけをゴールにできます"));
    assert_eq!(s.item("コントロールを消す…", &subject).command, MapMenuCommand::DeleteControl(s.one.clone()));
    assert!(s.item("コントロールを消す…", &subject).is_destructive);
}

#[test]
fn duplicate_and_add_to_selection_are_enabled_and_adding_turns_into_removing_for_a_member_of_the_selection() {
    let s = Subject::new();
    let subject = s.course_control(&s.one);
    assert!(s.item("複製", &subject).is_enabled);
    assert!(s.item("選択に足す", &subject).is_enabled);
    let member = s.items_in(&subject, &MapMenuState { is_in_selection: true, ..s.state() });
    assert_eq!(member.into_iter().find(|item| item.command == MapMenuCommand::AddToSelection).map(|item| item.title), Some("選択から外す".to_string()));
}

#[test]
fn adding_a_branch_is_offered_only_inside_a_branch_of_a_fork() {
    let mut s = Subject::new();
    let location = s.in_course(2);
    let fork = insert_fork(&mut s.event, &location, 2, &mut ids).unwrap();
    let branch = s.event.fork(&fork).unwrap().branches[0].id.clone();
    let inside = insert_at(&mut s.event, &s.two.clone(), &ElementLocation::new(ElementContainer::Branch(branch), 0), &mut ids).unwrap();
    let first = s.items(&MapMenuSubject::CourseControl(inside)).into_iter().next().unwrap();
    assert_eq!(first.title, format!("分岐 {} に枝を足す", s.event.fork_label(&fork)));
    assert_eq!(first.title, "分岐 A/B に枝を足す");
    assert_eq!(first.command, MapMenuCommand::AddBranch(fork));
    assert!(!s.items(&s.course_control(&s.one)).iter().any(|item| matches!(item.command, MapMenuCommand::AddBranch(_))));
}

#[test]
fn the_start_the_finish_and_a_loop_centre_cannot_become_a_loop() {
    let mut s = Subject::new();
    assert!(!s.item("周回をつくる…", &s.course_control(&s.start)).is_enabled);
    assert!(!s.item("周回をつくる…", &s.course_control(&s.finish)).is_enabled);
    let location = s.in_course(1);
    make_loop(&mut s.event, &location, 2, &mut ids).unwrap();
    let centre = s.item("周回をつくる…", &s.course_control(&s.one));
    assert!(!centre.is_enabled);
    assert_eq!(centre.help.as_deref(), Some("周回の中心にできるのは、まだ周回の中心でないコントロールだけです"));
}

#[test]
fn the_last_control_of_a_course_without_a_finish_can_become_the_finish() {
    let mut s = Subject::new();
    let location = s.in_course(2);
    remove_element(&mut s.event, &location).unwrap();
    assert!(s.item("ゴールにする", &s.course_control(&s.one)).is_enabled);
}

#[test]
fn a_leg_offers_its_measure_marked_route_and_shape_actions() {
    let mut s = Subject::new();
    let subject = MapMenuSubject::Leg { from: s.start.clone(), to: s.one.clone() };
    let entries = map_menu(&s.event, &subject, &s.state());
    let Some(MapMenuEntry::Submenu(title, measures)) = entries.first() else { panic!("no measure submenu") };
    assert_eq!(title, "測り方");
    assert_eq!(measures.iter().filter(|item| item.is_checked).map(|item| item.command.clone()).collect::<Vec<_>>(), [MapMenuCommand::LengthMeasure(LengthMeasure::Straight)]);
    assert_eq!(s.titles(&subject), ["直線", "線に沿う", "マークトルート", "直線に戻す", "切れ目を消す"]);
    assert!(!s.item("マークトルート", &subject).is_checked);
    assert!(!s.item("直線に戻す", &subject).is_enabled);
    assert!(!s.item("切れ目を消す", &subject).is_enabled);
    let (start, one, course) = (s.start.clone(), s.one.clone(), s.course_id.clone());
    set_length_measure(&mut s.event, &start, &one, &course, LengthMeasure::AlongPath, &mut ids).unwrap();
    set_marked_route(&mut s.event, &start, &one, &course, Some(MarkedSpan::WHOLE_LEG), &mut ids).unwrap();
    add_bend(&mut s.event, &start, &one, &course, point(50.0, 20.0), &mut ids).unwrap();
    add_gap(&mut s.event, &start, &one, &course, 20.0, 2.0, &mut ids).unwrap();
    assert!(s.item("線に沿う", &subject).is_checked);
    assert!(s.item("マークトルート", &subject).is_checked);
    assert!(s.item("直線に戻す", &subject).is_enabled);
    assert!(s.item("切れ目を消す", &subject).is_enabled);
}

#[test]
fn a_bend_offers_corner_smooth_and_delete() {
    let mut s = Subject::new();
    let (start, one, course) = (s.start.clone(), s.one.clone(), s.course_id.clone());
    add_bend(&mut s.event, &start, &one, &course, point(50.0, 20.0), &mut ids).unwrap();
    let subject = MapMenuSubject::Bend { from: start.clone(), to: one.clone(), index: 0 };
    assert_eq!(s.titles(&subject), ["角", "なめらか", "消す"]);
    let expected = if is_smooth_bend(&s.event, &start, &one, &course, 0) { MapMenuCommand::Smooth } else { MapMenuCommand::Corner };
    assert_eq!(s.items(&subject).into_iter().filter(|item| item.is_checked).map(|item| item.command).collect::<Vec<_>>(), [expected]);
    assert!(!is_smooth_bend(&s.event, &start, &one, &course, 0));
    assert_eq!(s.item("消す", &subject).keys.as_deref(), Some("⌫"));
}

#[test]
fn a_control_outside_the_course_can_be_added_only_when_a_course_is_shown() {
    let s = Subject::new();
    let subject = MapMenuSubject::PoolControl(s.two.clone());
    assert!(s.item("このコースに入れる", &subject).is_enabled);
    assert!(!s.items_in(&subject, &MapMenuState::new(None)).into_iter().find(|item| item.command == MapMenuCommand::AddToCourse).unwrap().is_enabled);
    assert_eq!(s.item("コントロールを消す…", &subject).command, MapMenuCommand::DeleteControl(s.two.clone()));
}

#[test]
fn a_leg_menu_adds_a_bend_where_it_was_pressed_and_offers_only_that_in_the_white_stage() {
    let s = Subject::new();
    let subject = MapMenuSubject::Leg { from: s.start.clone(), to: s.one.clone() };
    let at = point(40.0, 3.0);
    let pressed = MapMenuState { point: Some(at), ..s.state() };
    assert_eq!(
        s.items_in(&subject, &pressed).into_iter().map(|item| item.title).collect::<Vec<_>>(),
        ["ここに曲げ点を足す", "直線", "線に沿う", "マークトルート", "直線に戻す", "切れ目を消す"]
    );
    assert_eq!(s.items_in(&subject, &pressed).first().map(|item| item.command.clone()), Some(MapMenuCommand::AddBendHere(at)));
    let white_stage = MapMenuState { point: Some(at), bends_only: true, ..s.state() };
    assert_eq!(s.items_in(&subject, &white_stage).into_iter().map(|item| item.title).collect::<Vec<_>>(), ["ここに曲げ点を足す"]);
}
