mod support;

use omstr_edit::event_editing::{
    add_control, add_course, add_special_symbol, delete_control, delete_course, insert_into, move_control, move_special_symbol, next_code,
    register, set_climb, set_print_area, set_print_scale, set_symbol_size_percent, EditError,
};
use omstr_edit::leg_editing::add_gap;
use omstr_model::event::{ControlKind, Correspondence, Course, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::MapRect;
use omstr_model::symbology::CourseSymbolID;
use support::{ids, point};

struct Subject {
    event: Event,
    course_id: CourseID,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        Subject { event, course_id }
    }

    fn course(&self) -> &Course {
        self.event.course(&self.course_id).unwrap()
    }

    fn control_ids(&self, course: &Course) -> Vec<omstr_model::event::ControlID> {
        course.course_controls().into_iter().map(|placed| placed.control_id.clone()).collect()
    }
}

#[test]
fn codes_start_at_thirty_one_and_skip_used_ones() {
    let mut s = Subject::new();
    add_control(&mut s.event, ControlKind::Control, point(0.0, 0.0), None, &mut ids);
    add_control(&mut s.event, ControlKind::Control, point(0.0, 0.0), Some("32"), &mut ids);
    assert_eq!(next_code(&s.event, ControlKind::Control), "33");
    assert_eq!(next_code(&s.event, ControlKind::Start), "S1");
    add_control(&mut s.event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
    assert_eq!(next_code(&s.event, ControlKind::Start), "S2");
}

#[test]
fn one_pool_control_can_be_used_by_two_courses() {
    let mut s = Subject::new();
    let shared = add_control(&mut s.event, ControlKind::Control, point(10.0, 0.0), None, &mut ids);
    let other = add_course(&mut s.event, "B", 15000, &mut ids);
    insert_into(&mut s.event, &shared, &s.course_id, None, &mut ids).unwrap();
    insert_into(&mut s.event, &shared, &other, None, &mut ids).unwrap();
    move_control(&mut s.event, &shared, point(20.0, 0.0)).unwrap();
    let used: Vec<_> = s.event.courses.iter().map(|course| s.control_ids(course)).collect();
    assert_eq!(used, vec![vec![shared.clone()], vec![shared.clone()]]);
    assert_eq!(s.event.control(&shared).unwrap().position, point(20.0, 0.0));
}

#[test]
fn inserting_in_the_middle_keeps_order() {
    let mut s = Subject::new();
    let a = add_control(&mut s.event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
    let b = add_control(&mut s.event, ControlKind::Finish, point(10.0, 0.0), None, &mut ids);
    let c = add_control(&mut s.event, ControlKind::Control, point(5.0, 5.0), None, &mut ids);
    insert_into(&mut s.event, &a, &s.course_id, None, &mut ids).unwrap();
    insert_into(&mut s.event, &b, &s.course_id, None, &mut ids).unwrap();
    insert_into(&mut s.event, &c, &s.course_id, Some(1), &mut ids).unwrap();
    assert_eq!(s.control_ids(s.course()), vec![a, c, b]);
}

#[test]
fn deleting_a_control_removes_it_from_courses_and_legs() {
    let mut s = Subject::new();
    let a = add_control(&mut s.event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
    let b = add_control(&mut s.event, ControlKind::Control, point(10.0, 0.0), None, &mut ids);
    insert_into(&mut s.event, &a, &s.course_id, None, &mut ids).unwrap();
    insert_into(&mut s.event, &b, &s.course_id, None, &mut ids).unwrap();
    add_gap(&mut s.event, &a, &b, &s.course_id, 5.0, 1.0, &mut ids).unwrap();
    assert_eq!(s.course().legs.len(), 1);
    delete_control(&mut s.event, &b);
    assert_eq!(s.control_ids(s.course()), vec![a]);
    assert!(s.course().legs.is_empty());
}

#[test]
fn only_supported_print_scales_are_accepted() {
    let mut s = Subject::new();
    set_print_scale(&mut s.event, 15000, &s.course_id).unwrap();
    assert_eq!(s.course().print_scale, 15000);
    assert_eq!(set_print_scale(&mut s.event, 5000, &s.course_id), Err(EditError::UnsupportedPrintScale(5000)));
}

#[test]
fn a_new_print_scale_keeps_the_paper_orientation_and_centre_of_the_frame() {
    let mut s = Subject::new();
    set_print_area(&mut s.event, Some(MapRect { min_x: -55.0, min_y: -168.5, max_x: 155.0, max_y: 128.5 }), &s.course_id).unwrap();
    set_print_scale(&mut s.event, 15000, &s.course_id).unwrap();
    assert_eq!(s.course().print_area, Some(MapRect { min_x: 50.0 - 157.5, min_y: -20.0 - 222.75, max_x: 50.0 + 157.5, max_y: -20.0 + 222.75 }));
}

#[test]
fn a_new_print_scale_leaves_an_area_that_matches_no_paper() {
    let mut s = Subject::new();
    let unmatched = MapRect { min_x: 0.0, min_y: 0.0, max_x: 100.0, max_y: 50.0 };
    set_print_area(&mut s.event, Some(unmatched), &s.course_id).unwrap();
    set_print_scale(&mut s.event, 15000, &s.course_id).unwrap();
    assert_eq!(s.course().print_area, Some(unmatched));
}

#[test]
fn the_symbol_size_percent_is_refused_outside_fifty_to_two_hundred() {
    let mut s = Subject::new();
    set_symbol_size_percent(&mut s.event, 150, &s.course_id).unwrap();
    assert_eq!(s.course().symbol_size_percent, 150);
    for refused in [49, 201] {
        let error = set_symbol_size_percent(&mut s.event, refused, &s.course_id).unwrap_err();
        assert_eq!(error, EditError::SymbolSizePercentOutOfRange(refused));
        assert_eq!(error.description(), format!("記号の大きさ {refused} % は 50〜200 % の範囲にしてください"));
    }
    assert_eq!(s.course().symbol_size_percent, 150);
}

#[test]
fn climb_and_print_area_are_stored_per_course() {
    let mut s = Subject::new();
    set_climb(&mut s.event, Some(120.0), &s.course_id).unwrap();
    set_print_area(&mut s.event, Some(MapRect { min_x: 0.0, min_y: 0.0, max_x: 100.0, max_y: 50.0 }), &s.course_id).unwrap();
    assert_eq!(s.course().climb, Some(120.0));
    assert_eq!(s.course().print_area.map(|area| area.width()), Some(100.0));
}

#[test]
fn registration_stores_the_fit_and_its_points() {
    let mut s = Subject::new();
    let id = UnderlayID::new("u");
    s.event.underlays = vec![Underlay::new(id.clone(), UnderlayKind::Image, "scan.png")];
    let pairs = vec![
        Correspondence { underlay: point(0.0, 0.0), reference: point(10.0, 10.0) },
        Correspondence { underlay: point(100.0, 0.0), reference: point(10.0, 210.0) },
    ];
    let fit = register(&mut s.event, &id, pairs.clone()).unwrap();
    assert!((fit.scale() - 2.0).abs() <= 1e-9);
    assert_eq!(s.event.underlays[0].correspondences, pairs);
    assert!((s.event.underlays[0].to_reference.apply(point(50.0, 0.0)).y - 110.0).abs() <= 1e-9);
    assert!(register(&mut s.event, &id, vec![pairs[0]]).is_err());
}

#[test]
fn special_symbols_can_be_limited_to_courses_and_moved() {
    let mut s = Subject::new();
    let id = add_special_symbol(&mut s.event, CourseSymbolID::FirstAidPost, vec![point(1.0, 1.0)], Some(vec![s.course_id.clone()]), &mut ids);
    move_special_symbol(&mut s.event, &id, point(2.0, 0.0));
    assert_eq!(s.event.special_symbols_shown_on(&s.course_id).first().map(|symbol| symbol.points.clone()), Some(vec![point(3.0, 1.0)]));
    delete_course(&mut s.event, &s.course_id.clone());
    assert_eq!(s.event.special_symbols.first().and_then(|symbol| symbol.courses.clone()), Some(Vec::new()));
}
