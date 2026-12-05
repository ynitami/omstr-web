mod support;

use omstr_edit::event_editing::{add_control, add_course, add_special_symbol, insert_into};
use omstr_edit::fork_editing::{ElementContainer, ElementLocation};
use omstr_edit::insertion_anchor::{anchor_after, location_of_anchor};
use omstr_edit::picking::{CourseView, Selection};
use omstr_edit::press_rules::Stage;
use omstr_edit::selection_group::SelectionGroup;
use omstr_model::event::{ControlID, ControlKind, Course, CourseControlID, CourseID, Event, SpecialSymbolID};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::symbology::CourseSymbolID;
use support::{ids, point};

struct Subject {
    event: Event,
    course_id: CourseID,
    placed: Vec<CourseControlID>,
    pool: ControlID,
    aid: SpecialSymbolID,
    water: SpecialSymbolID,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("Jynkänvuori のコース設定", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let placed = [ControlKind::Start, ControlKind::Control, ControlKind::Control, ControlKind::Finish]
            .into_iter()
            .enumerate()
            .map(|(index, kind)| {
                let control = add_control(&mut event, kind, point(index as f64 * 100.0, 0.0), None, &mut ids);
                insert_into(&mut event, &control, &course_id, None, &mut ids).unwrap()
            })
            .collect();
        let pool = add_control(&mut event, ControlKind::Control, point(150.0, 80.0), None, &mut ids);
        let aid = add_special_symbol(&mut event, CourseSymbolID::FirstAidPost, vec![point(120.0, 40.0)], None, &mut ids);
        let water = add_special_symbol(&mut event, CourseSymbolID::RefreshmentPoint, vec![point(400.0, 40.0)], None, &mut ids);
        Subject { event, course_id, placed, pool, aid, water }
    }

    fn course(&self) -> &Course {
        self.event.course(&self.course_id).unwrap()
    }

    fn view(&self) -> CourseView<'_> {
        CourseView::new(&self.event, Some(&self.course_id))
    }

    fn codes(&self) -> Vec<String> {
        self.course().course_controls().into_iter().filter_map(|placed| self.event.control(&placed.control_id)).map(|control| control.code.clone()).collect()
    }

    fn position(&self, id: &CourseControlID) -> Option<MapPoint> {
        self.view().control_id_of(id).and_then(|control| self.event.control(&control)).map(|control| control.position)
    }

    fn special_points(&self, id: &SpecialSymbolID) -> Option<Vec<MapPoint>> {
        self.event.special_symbols.iter().find(|symbol| &symbol.id == id).map(|symbol| symbol.points.clone())
    }
}

#[test]
fn a_group_keeps_only_controls_pool_controls_and_special_symbols_once_each() {
    let s = Subject::new();
    let one = Selection::Control(s.placed[1].clone());
    let group = SelectionGroup::new(vec![
        one.clone(),
        Selection::Leg { from: s.placed[1].clone(), to: s.placed[2].clone() },
        one.clone(),
        Selection::PoolControl(s.pool.clone()),
        Selection::Special(s.aid.clone()),
    ]);
    assert_eq!(group.members(), [one.clone(), Selection::PoolControl(s.pool.clone()), Selection::Special(s.aid.clone())]);
    assert_eq!(group.toggling(&Selection::PoolControl(s.pool.clone())).members(), [one.clone(), Selection::Special(s.aid.clone())]);
    assert_eq!(SelectionGroup::new(vec![one.clone()]).toggling(&one).count(), 0);
    assert_eq!(SelectionGroup::new(vec![one.clone()]).single(), Some(&one));
    assert!(!SelectionGroup::new(vec![one]).is_group());
}

#[test]
fn enclosing_takes_the_objects_of_the_stage_whose_whole_shape_is_inside() {
    let s = Subject::new();
    let rect = MapRect { min_x: 50.0, min_y: -20.0, max_x: 250.0, max_y: 100.0 };
    let view = s.view();
    assert_eq!(
        view.members_in(&rect, Stage::Course),
        vec![Selection::Control(s.placed[1].clone()), Selection::Control(s.placed[2].clone()), Selection::PoolControl(s.pool.clone())]
    );
    assert_eq!(view.members_in(&rect, Stage::WhiteAndSpecial), vec![Selection::Special(s.aid.clone())]);
    assert_eq!(view.members_in(&rect, Stage::Output), Vec::new());
}

#[test]
fn moving_a_group_moves_every_control_and_symbol_by_the_same_amount() {
    let mut s = Subject::new();
    let group = SelectionGroup::new(vec![Selection::Control(s.placed[1].clone()), Selection::PoolControl(s.pool.clone()), Selection::Special(s.aid.clone())]);
    s.event = s.view().dragged_group(&group, point(0.0, 0.0), point(10.0, -5.0)).unwrap();
    assert_eq!(s.position(&s.placed[1]), Some(point(110.0, -5.0)));
    assert_eq!(s.event.control(&s.pool).map(|control| control.position), Some(point(160.0, 75.0)));
    assert_eq!(s.special_points(&s.aid), Some(vec![point(130.0, 35.0)]));
    assert_eq!(s.position(&s.placed[2]), Some(point(200.0, 0.0)));
    assert_eq!(s.special_points(&s.water), Some(vec![point(400.0, 40.0)]));
}

#[test]
fn deleting_a_group_takes_course_controls_off_the_course_and_deletes_pool_controls_and_symbols() {
    let mut s = Subject::new();
    let removed = s.view().control_id_of(&s.placed[1]).unwrap();
    let group = SelectionGroup::new(vec![
        Selection::Control(s.placed[1].clone()),
        Selection::Control(s.placed[2].clone()),
        Selection::PoolControl(s.pool.clone()),
        Selection::Special(s.aid.clone()),
    ]);
    s.event = s.view().deleting(&group).unwrap();
    assert_eq!(s.codes(), ["S1", "F1"]);
    assert!(s.event.control(&removed).is_some());
    assert!(s.event.control(&s.pool).is_none());
    assert_eq!(s.event.special_symbols.iter().map(|symbol| symbol.id.clone()).collect::<Vec<_>>(), vec![s.water.clone()]);
}

#[test]
fn duplicating_a_course_control_makes_a_new_code_after_the_anchor_and_follows_the_drag() {
    let mut s = Subject::new();
    let anchor = anchor_after(&s.event, &Selection::Control(s.placed[2].clone()), s.course()).unwrap();
    let original = s.event.control(&s.view().control_id_of(&s.placed[1]).unwrap()).unwrap().clone();
    let location = location_of_anchor(&s.event, Some(&anchor), s.course());
    let draft = s.view().duplicate_draft(&Selection::Control(s.placed[1].clone()), Some(&location), &mut ids).unwrap().unwrap();
    s.event = draft.dragged(point(30.0, 20.0));
    assert_eq!(s.codes(), ["S1", "31", "32", "34", "F1"]);
    let Selection::Control(copy) = &draft.copy else { panic!("{:?}", draft.copy) };
    assert_eq!(&s.course().course_controls()[3].id, copy);
    let copied = s.event.control(&s.view().control_id_of(copy).unwrap()).unwrap().clone();
    assert_eq!(copied.position, point(130.0, 20.0));
    assert_eq!(copied.kind, original.kind);
    assert_eq!(copied.description, original.description);
    assert_eq!(s.position(&s.placed[1]), Some(original.position));
}

#[test]
fn duplicating_a_pool_control_or_a_symbol_leaves_the_course_alone() {
    let mut s = Subject::new();
    let location = ElementLocation::new(ElementContainer::Course(s.course_id.clone()), 1);
    let pool_draft = s.view().duplicate_draft(&Selection::PoolControl(s.pool.clone()), Some(&location), &mut ids).unwrap().unwrap();
    s.event = pool_draft.dragged(point(5.0, 0.0));
    assert_eq!(s.codes(), ["S1", "31", "32", "F1"]);
    let Selection::PoolControl(copy) = &pool_draft.copy else { panic!("{:?}", pool_draft.copy) };
    assert_eq!(s.event.control(copy).map(|control| control.code.clone()), Some("34".to_string()));
    assert_eq!(s.event.control(copy).map(|control| control.position), Some(point(155.0, 80.0)));

    let symbol_draft = s.view().duplicate_draft(&Selection::Special(s.aid.clone()), None, &mut ids).unwrap().unwrap();
    s.event = symbol_draft.dragged(point(0.0, 10.0));
    assert_eq!(s.event.special_symbols.len(), 3);
    assert_eq!(s.event.special_symbols.last().map(|symbol| symbol.points.clone()), Some(vec![point(120.0, 50.0)]));
    assert_eq!(s.event.special_symbols.last().map(|symbol| symbol.symbol), Some(CourseSymbolID::FirstAidPost));
    assert_eq!(s.special_points(&s.aid), Some(vec![point(120.0, 40.0)]));
}
