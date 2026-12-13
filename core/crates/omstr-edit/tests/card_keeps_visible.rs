mod support;

use omstr_edit::picking::Selection;
use omstr_edit::selection_group::SelectionGroup;
use omstr_model::event::CourseControlID;
use omstr_model::primitives::MapPoint;
use support::{point, App};

fn built() -> App {
    let mut app = App::new();
    app.build_course();
    assert_eq!(app.codes(), vec!["S1", "31", "32", "F1"]);
    app
}

fn placed(app: &App, code: &str) -> CourseControlID {
    let course = app.course();
    course.course_controls().iter().find(|placed| app.model.event().control(&placed.control_id).unwrap().code == code).unwrap().id.clone()
}

fn close(a: MapPoint, b: MapPoint) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
}

fn along(from: MapPoint, to: MapPoint, steps: usize) -> Vec<MapPoint> {
    (0..=steps).map(|step| step as f64 / steps as f64).map(|t| point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t)).collect()
}

fn rim(app: &App, code: &str, centre: MapPoint) -> Vec<MapPoint> {
    let radius = app.model.view().trace_circle(&placed(app, code)).unwrap().radius;
    (0..=8).map(|step| step as f64 * std::f64::consts::FRAC_PI_4).map(|angle| point(centre.x + angle.cos() * radius, centre.y + angle.sin() * radius)).collect()
}

fn same(found: &[MapPoint], expected: &[MapPoint]) {
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (index, (a, b)) in found.iter().zip(expected).enumerate() {
        assert!(close(*a, *b), "{index}: {a:?} と {b:?}");
    }
}

#[test]
fn the_card_keeps_clear_of_the_points_swift_keeps_visible() {
    let mut app = built();
    let start = point(10.0, -10.0);
    let c31 = point(40.0, -20.0);
    let c32 = point(70.0, -15.0);
    let finish = point(90.0, -60.0);

    app.model.open_card_on(Selection::Control(placed(&app, "31")));
    same(&app.model.card_keeps_visible(), &[c31, start, c31, c32]);
    assert!(app.model.card_keeps_visible_first().is_empty());

    app.model.open_card_on(Selection::Control(placed(&app, "S1")));
    same(&app.model.card_keeps_visible(), &[start, c31]);

    app.model.open_card_on(Selection::Leg { from: placed(&app, "31"), to: placed(&app, "32") });
    let there = along(c31, c32, 24);
    let expected: Vec<MapPoint> = there.iter().rev().chain(there.iter()).copied().chain(rim(&app, "32", c32)).chain(along(c32, finish, 16)).collect();
    same(&app.model.card_keeps_visible(), &expected);
    same(&app.model.card_keeps_visible_first(), &rim(&app, "32", c32));

    app.model.open_card_on(Selection::Bend { from: placed(&app, "31"), to: placed(&app, "32"), index: 0 });
    same(&app.model.card_keeps_visible_first(), &rim(&app, "32", c32));

    app.model.open_card_on(Selection::Leg { from: placed(&app, "32"), to: placed(&app, "F1") });
    let last = along(c32, finish, 24);
    let expected: Vec<MapPoint> = last.iter().rev().chain(last.iter()).copied().chain(rim(&app, "F1", finish)).collect();
    same(&app.model.card_keeps_visible(), &expected);

    app.model.show_group(SelectionGroup::new(vec![Selection::Control(placed(&app, "31")), Selection::Control(placed(&app, "F1"))]));
    same(&app.model.card_keeps_visible(), &[c31, finish]);
    assert!(app.model.card_keeps_visible_first().is_empty());

    let pool = app.course().course_controls().iter().find(|placed| app.model.event().control(&placed.control_id).unwrap().code == "32").unwrap().control_id.clone();
    app.model.open_card_on(Selection::Control(placed(&app, "32")));
    app.model.remove_selection_from_course();
    app.model.open_card_on(Selection::PoolControl(pool));
    same(&app.model.card_keeps_visible(), &[c32]);
    assert!(app.model.card_keeps_visible_first().is_empty());

    app.model.close_card();
    assert!(app.model.card_keeps_visible().is_empty());
}
