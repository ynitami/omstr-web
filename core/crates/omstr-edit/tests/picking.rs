mod support;

use omstr_edit::course_structure::insertion_location;
use omstr_edit::event_editing::{add_control, add_course, add_special_symbol, insert_into};
use omstr_edit::fork_editing::{ElementContainer, ElementLocation};
use omstr_edit::leg_editing::{add_bend, bends};
use omstr_edit::picking::{CourseDisplay, CourseView, Selection};
use omstr_model::course_mask::{CourseMask, MapLength, MaskSection, MaskStyle};
use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseID, Event};
use omstr_model::symbology::CourseSymbolID;
use omstr_model::variations::{ForkChoice, Variation};
use support::{ids, point, Forked};

struct Subject {
    event: Event,
    course_id: CourseID,
    a: ControlID,
    b: ControlID,
    pool: ControlID,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let a = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let b = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
        let pool = add_control(&mut event, ControlKind::Control, point(50.0, 60.0), None, &mut ids);
        insert_into(&mut event, &a, &course_id, None, &mut ids).unwrap();
        insert_into(&mut event, &b, &course_id, None, &mut ids).unwrap();
        Subject { event, course_id, a, b, pool }
    }

    fn view(&self) -> CourseView<'_> {
        CourseView::new(&self.event, Some(&self.course_id))
    }

    fn placed(&self) -> Vec<CourseControlID> {
        self.view().course.unwrap().course_controls().into_iter().map(|placed| placed.id.clone()).collect()
    }
}

fn anything(_: &Selection) -> bool {
    true
}

#[test]
fn picking_finds_controls_legs_and_pool_controls() {
    let s = Subject::new();
    let ids = s.placed();
    let view = s.view();
    assert_eq!(view.pick(point(100.0, 3.7), 0.5, None, anything), Some(Selection::Control(ids[1].clone())));
    assert_eq!(view.pick(point(50.0, 0.2), 0.5, None, anything), Some(Selection::Leg { from: ids[0].clone(), to: ids[1].clone() }));
    assert_eq!(view.pick(point(52.0, 60.0), 0.5, None, anything), Some(Selection::PoolControl(s.pool.clone())));
    assert_eq!(view.pick(point(50.0, 30.0), 0.5, None, anything), None);
}

#[test]
fn a_corridor_leg_whose_line_is_not_drawn_is_still_picked_and_highlighted_but_its_outline_is_not() {
    let mut s = Subject::new();
    let placed = s.placed();
    let index = s.event.courses.iter().position(|course| course.id == s.course_id).unwrap();
    let mut section = MaskSection::new(omstr_model::primitives::EntityID::from_random_bytes(ids()), placed[0].clone(), placed[1].clone(), MaskStyle::Corridor);
    section.width = MapLength::metres(40.0);
    s.event.courses[index].mask = Some(CourseMask { sections: vec![section], ..CourseMask::default() });
    let leg = Selection::Leg { from: placed[0].clone(), to: placed[1].clone() };
    let view = s.view();
    assert_eq!(view.pick(point(50.0, 0.2), 0.5, None, anything), Some(leg.clone()));
    assert_eq!(view.pick(point(50.0, 2.0), 0.5, None, anything), None);
    assert!(!view.items_of(&leg).is_empty());
}

#[test]
fn bends_win_over_their_leg() {
    let mut s = Subject::new();
    add_bend(&mut s.event, &s.a, &s.b, &s.course_id, point(50.0, 0.0), &mut ids).unwrap();
    let placed = s.placed();
    assert_eq!(
        s.view().pick(point(50.2, 0.0), 0.5, None, anything),
        Some(Selection::Bend { from: placed[0].clone(), to: placed[1].clone(), index: 0 })
    );
}

#[test]
fn dragging_a_control_moves_it_in_the_pool() {
    let s = Subject::new();
    let id = s.placed()[1].clone();
    let edited = s.view().dragged(&Selection::Control(id), point(100.0, 3.0), point(110.0, 8.0), true, &mut ids).unwrap();
    assert_eq!(edited.control(&s.b).unwrap().position, point(110.0, 5.0));
}

#[test]
fn dragging_a_number_stores_a_manual_offset() {
    let s = Subject::new();
    let id = s.placed()[1].clone();
    let view = s.view();
    let centre = view.number_center(&id).unwrap();
    let edited = view.dragged(&Selection::Number(id), centre, centre + point(1.0, 2.0), true, &mut ids).unwrap();
    let offset = edited.course(&s.course_id).unwrap().course_controls()[1].number_offset.unwrap();
    assert_eq!(offset, centre + point(1.0, 2.0) - point(100.0, 0.0));
}

#[test]
fn dragging_a_leg_creates_a_bend_where_it_was_grabbed() {
    let s = Subject::new();
    let placed = s.placed();
    let edited =
        s.view().dragged(&Selection::Leg { from: placed[0].clone(), to: placed[1].clone() }, point(30.0, 0.0), point(30.0, 20.0), true, &mut ids).unwrap();
    assert_eq!(bends(&edited, &s.a, &s.b, &s.course_id), vec![point(30.0, 20.0)]);
}

#[test]
fn new_controls_go_after_the_selected_one() {
    let s = Subject::new();
    let placed = s.placed();
    let view = s.view();
    let course = view.course.as_ref().unwrap();
    let container = ElementContainer::Course(course.id.clone());
    assert_eq!(insertion_location(view.event, Some(&Selection::Control(placed[0].clone())), course), ElementLocation::new(container.clone(), 1));
    assert_eq!(
        insertion_location(view.event, Some(&Selection::Leg { from: placed[0].clone(), to: placed[1].clone() }), course),
        ElementLocation::new(container.clone(), 1)
    );
    assert_eq!(insertion_location(view.event, None, course), ElementLocation::new(container, course.elements.len()));
}

#[test]
fn a_refused_item_in_front_gives_way_to_the_accepted_one_behind_it() {
    let mut s = Subject::new();
    let aid = add_special_symbol(&mut s.event, CourseSymbolID::FirstAidPost, vec![point(100.0, 0.0)], None, &mut ids);
    let near = add_control(&mut s.event, ControlKind::Control, point(50.0, 80.0), None, &mut ids);
    let far = add_control(&mut s.event, ControlKind::Control, point(53.0, 80.0), None, &mut ids);
    let placed = s.placed();
    let view = s.view();
    assert_eq!(view.pick(point(100.0, 0.0), 0.5, None, |selection| !matches!(selection, Selection::Special(_))), Some(Selection::Control(placed[1].clone())));
    assert_eq!(view.pick(point(100.0, 0.0), 0.5, None, |selection| !matches!(selection, Selection::Control(_))), Some(Selection::Special(aid)));
    assert_eq!(view.pick(point(51.0, 80.0), 0.5, None, anything), Some(Selection::PoolControl(near.clone())));
    assert_eq!(view.pick(point(51.0, 80.0), 0.5, None, |selection| selection != &Selection::PoolControl(near.clone())), Some(Selection::PoolControl(far)));
}

#[test]
fn a_forked_course_picks_from_the_shown_variation_and_nothing_in_the_overview() {
    let forked = Forked::new();
    let view = forked.view(CourseDisplay::Variation);
    assert!(!view.shows_overview);
    assert!(view.shown_variation.is_some());
    let shown: Vec<ControlID> = view.shown_course.as_ref().unwrap().course_controls().into_iter().map(|placed| placed.control_id.clone()).collect();
    let (chosen, other) = if shown.contains(&forked.up) { (&forked.up, &forked.down) } else { (&forked.down, &forked.up) };
    assert!(!shown.contains(other));
    let at = |control: &ControlID| forked.event.control(control).unwrap().position;
    let picked = view.pick(at(chosen), 0.5, None, anything);
    let Some(Selection::Control(id)) = &picked else { panic!("{picked:?}") };
    assert_eq!(view.control_id_of(id).as_ref(), Some(chosen));
    assert_eq!(view.pick(at(other), 0.5, None, anything), None);

    let overview = forked.view(CourseDisplay::Overview);
    assert!(overview.shows_overview);
    assert!(overview.layout.is_some());
    assert_eq!(overview.pick(at(chosen), 0.5, None, anything), None);
    assert_eq!(overview.pick(at(other), 0.5, None, anything), None);
}

#[test]
fn a_course_without_forks_asked_for_the_overview_picks_as_usual() {
    let s = Subject::new();
    let view = CourseView::with(&s.event, Some(&s.course_id), CourseDisplay::Overview, None, true);
    assert!(!view.shows_overview);
    assert!(view.draws_printed_course());
    assert_eq!(view.pick(point(100.0, 3.7), 0.5, None, anything), Some(Selection::Control(s.placed()[1].clone())));
}

#[test]
fn the_distance_along_a_leg_is_measured_from_its_start() {
    let s = Subject::new();
    let placed = s.placed();
    let along = s.view().distance_along_leg(&placed[0], &placed[1], point(30.0, 5.0)).unwrap();
    assert!((along - 30.0).abs() <= 0.5, "{along}");
}

#[test]
fn a_preferred_variation_is_picked_from_its_own_flattened_layout() {
    let forked = Forked::new();
    let fork = forked.event.forks()[0].clone();
    let second = fork.branches[1].id.clone();
    let preferred = Variation { choices: vec![ForkChoice { fork: fork.id.clone(), branch: second }], loop_orders: Vec::new() };
    let view = CourseView::with(&forked.event, Some(&forked.course_id), CourseDisplay::Variation, Some(&preferred), true);
    assert_eq!(view.shown_variation.as_ref(), Some(&preferred));
    let shown: Vec<ControlID> = view.shown_course.as_ref().unwrap().course_controls().into_iter().map(|placed| placed.control_id.clone()).collect();
    assert!(shown.contains(&forked.down));
    assert!(!shown.contains(&forked.up));
    let at = |control: &ControlID| forked.event.control(control).unwrap().position;
    let picked = view.pick(at(&forked.down), 0.5, None, anything);
    let Some(Selection::Control(id)) = &picked else { panic!("{picked:?}") };
    assert_eq!(view.control_id_of(id), Some(forked.down.clone()));
    assert_eq!(view.pick(at(&forked.up), 0.5, None, anything), None);
}

#[test]
fn the_editing_grips_skip_a_refused_handle_or_bend_for_the_accepted_one_behind_it() {
    let mut f = support::LegCourseFixture::new();
    omstr_edit::leg_handles::move_handle(&mut f.event, &f.one, &f.two, &f.course_id, 0, omstr_edit::leg_handles::HandleEnd::Start, point(150.0, 10.0), true, &mut ids).unwrap();
    omstr_edit::leg_handles::move_handle(&mut f.event, &f.one, &f.two, &f.course_id, 0, omstr_edit::leg_handles::HandleEnd::End, point(150.8, 10.0), true, &mut ids).unwrap();
    let (from, to) = (f.placed(&f.one), f.placed(&f.two));
    let start = Selection::Handle { from: from.clone(), to: to.clone(), segment: 0, end: omstr_edit::leg_handles::HandleEnd::Start };
    let end = Selection::Handle { from: from.clone(), to: to.clone(), segment: 0, end: omstr_edit::leg_handles::HandleEnd::End };
    let tolerance = support::LegCourseFixture::TOLERANCE;
    assert_eq!(f.view().pick(point(150.0, 10.0), tolerance, Some((&from, &to)), |_| true), Some(start.clone()));
    assert_eq!(f.view().pick(point(150.0, 10.0), tolerance, Some((&from, &to)), |selection| selection != &start), Some(end));

    let mut g = support::LegCourseFixture::new();
    let (one, two) = (g.one.clone(), g.two.clone());
    g.bend(&one, &two, &[point(150.0, 20.0), point(150.8, 20.0)]);
    let found = bends(&g.event, &one, &two, &g.course_id);
    let nearer = found.iter().position(|bend| bend.distance(&point(150.0, 20.0)) < 1e-6).unwrap();
    let (from, to) = (g.placed(&one), g.placed(&two));
    let refused = Selection::Bend { from: from.clone(), to: to.clone(), index: nearer };
    assert_eq!(g.view().pick(point(150.0, 20.0), tolerance, Some((&from, &to)), |_| true), Some(refused.clone()));
    assert_eq!(
        g.view().pick(point(150.0, 20.0), tolerance, Some((&from, &to)), |selection| selection != &refused),
        Some(Selection::Bend { from, to, index: 1 - nearer })
    );
}
