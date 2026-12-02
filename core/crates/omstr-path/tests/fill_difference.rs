mod support;

use omstr_path::{region, Fill, Path, Point, Rect};
use support::rng::SplitMix64;
use support::{assert_close, p};

fn frame() -> Rect {
    Rect::new(0.0, 0.0, 100.0, 100.0)
}

fn white(holes: &[(Point, f64)]) -> Path {
    let circles: Vec<Path> = holes.iter().map(|(c, r)| region::circle(*c, *r)).collect();
    region::subtract(&region::rectangle(frame()), &region::union(&circles))
}

#[test]
fn the_same_path_has_no_difference() {
    let path = white(&[(p(30.0, 50.0), 10.0)]);
    assert_eq!(path.fill_difference_bounds(&path), None);
}

#[test]
fn moving_one_hole_bounds_only_that_hole_before_and_after() {
    let still = (p(80.0, 80.0), 8.0);
    let before = white(&[(p(30.0, 50.0), 10.0), still]);
    let after = white(&[(p(33.0, 50.0), 10.0), still]);
    let bounds = before.fill_difference_bounds(&after).expect("a difference");
    assert_close(bounds.min_x(), 20.0, 0.01);
    assert_close(bounds.max_x(), 43.0, 0.01);
    assert_close(bounds.min_y(), 40.0, 0.01);
    assert_close(bounds.max_y(), 60.0, 0.01);
}

#[test]
fn an_open_subpath_is_compared_with_the_line_that_closes_its_fill() {
    let triangle = |apex: f64| {
        let mut path = Path::new();
        path.add_lines(&[p(0.0, 0.0), p(10.0, 0.0), p(5.0, apex)]);
        path
    };
    assert_eq!(triangle(10.0).fill_difference_bounds(&triangle(12.0)), Some(Rect::new(0.0, 0.0, 10.0, 12.0)));
}

#[test]
fn every_point_outside_the_bounds_is_filled_alike_after_random_moves() {
    let mut random = SplitMix64::new(0x0B5E_55ED);
    for _ in 0..40 {
        let mut holes: Vec<(Point, f64)> =
            (0..6).map(|_| (p(random.range(10.0, 90.0), random.range(10.0, 90.0)), random.range(3.0, 15.0))).collect();
        let before = white(&holes);
        let moved = random.index(holes.len());
        holes[moved].0.x += random.range(-6.0, 6.0);
        holes[moved].0.y += random.range(-6.0, 6.0);
        let after = white(&holes);
        let bounds = before.fill_difference_bounds(&after).map(|b| b.inset_by(-0.01, -0.01));
        for _ in 0..400 {
            let q = p(random.range(-5.0, 105.0), random.range(-5.0, 105.0));
            if bounds.is_some_and(|b| b.contains(q)) {
                continue;
            }
            assert_eq!(before.contains(q, Fill::WINDING), after.contains(q, Fill::WINDING), "{q:?} outside {bounds:?}");
        }
        if let Some(exact) = before.symmetric_difference(&after, Fill::WINDING).bounding_box() {
            let bounds = bounds.expect("a changed fill has bounds");
            assert!(bounds.contains_rect(&exact), "{exact:?} not in {bounds:?}");
        }
    }
}

#[test]
fn bounds_cover_the_rust_symmetric_difference_inside_the_swift_bounds() {
    let scenes = support::scene::scenes().get("scenes").array();
    let mut checked = 0;
    for (index, scene) in scenes.iter().enumerate() {
        let Some(swift) = scene.find("fillDifferenceBoundsFromPrevious") else { continue };
        let name = scene.get("name").text();
        let previous = support::scene::build(scenes[index - 1].get("input"));
        let current = support::scene::build(scene.get("input"));
        let bounds = previous.fill_difference_bounds(&current);
        let changed = previous.symmetric_difference(&current, Fill::WINDING).bounding_box();
        if matches!(swift, support::json::Json::Text(text) if text == "null") {
            assert_eq!((bounds, changed), (None, None), "{name}");
            continue;
        }
        let grid = 2f64.powi(-20);
        let swift = support::scene::rect(swift);
        let bounds = bounds.unwrap_or_else(|| panic!("{name}: no bounds"));
        let changed = changed.unwrap_or_else(|| panic!("{name}: no symmetric difference"));
        assert!(bounds.inset_by(-grid, -grid).contains_rect(&changed), "{name}: {bounds:?} does not cover {changed:?}");
        assert!(swift.inset_by(-grid, -grid).contains_rect(&bounds), "{name}: {bounds:?} is not inside the Swift {swift:?}");
        checked += 1;
    }
    assert_eq!(checked, 5);
}
