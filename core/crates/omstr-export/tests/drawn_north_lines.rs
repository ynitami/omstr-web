use std::f64::consts::PI;

use omstr_export::drawn_north_lines::{azimuth_between, north_direction, parallel_lines, DrawnNorthLinePainting};
use omstr_export::mask_painting::MaskPainting;
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::geodesy::GeographicCoordinate;
use omstr_model::north_lines::{DrawnNorthLineExtent, NorthAngleReference};
use omstr_path::{Path, PathElement, Point, Rect};

fn segments(path: &Path) -> Vec<(Point, Point)> {
    let mut found = Vec::new();
    let mut start = None;
    for element in path.elements() {
        match element {
            PathElement::MoveTo(point) => start = Some(*point),
            PathElement::LineTo(point) => found.push((start.take().expect("a line follows a move"), *point)),
            other => panic!("north lines hold only moves and lines, not {other:?}"),
        }
    }
    found
}

fn close(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
}

fn event_at(angle: f64) -> Event {
    let mut event = Event::new("Test", 10000);
    event.drawn_north_lines.angle_degrees = angle;
    event.drawn_north_lines.angle_reference = NorthAngleReference::MapUp;
    event
}

#[test]
fn a_positive_angle_turns_the_lines_clockwise_from_map_up() {
    let frame = Rect::new(0.0, 0.0, 10.0, 10.0);
    assert_eq!(north_direction(&event_at(0.0), frame), Some(PI / 2.0));
    assert!((north_direction(&event_at(30.0), frame).unwrap() - PI / 3.0).abs() < 1e-12);
    assert!((north_direction(&event_at(-45.0), frame).unwrap() - 3.0 * PI / 4.0).abs() < 1e-12);
}

#[test]
fn the_map_up_azimuth_measures_east_against_north() {
    let equator = GeographicCoordinate { latitude: 0.0, longitude: 0.0 };
    assert!((azimuth_between(equator, GeographicCoordinate { latitude: 0.0, longitude: 1.0 }) - PI / 2.0).abs() < 1e-12);
    assert_eq!(azimuth_between(equator, GeographicCoordinate { latitude: 1.0, longitude: 0.0 }), 0.0);
    let sixty = GeographicCoordinate { latitude: 60.0, longitude: 0.0 };
    let north_east = GeographicCoordinate { latitude: 60.001, longitude: 0.002 };
    assert!((azimuth_between(sixty, north_east) - PI / 4.0).abs() < 1e-6);
}

#[test]
fn parallel_lines_start_at_the_first_multiple_inside_and_include_one_on_the_far_edge() {
    let away = segments(&parallel_lines(0.0, 10.0, Rect::new(0.0, 20.0, 10.0, 20.0)));
    assert_eq!(away, vec![(Point::new(0.0, 40.0), Point::new(10.0, 40.0)), (Point::new(0.0, 30.0), Point::new(10.0, 30.0)), (Point::new(0.0, 20.0), Point::new(10.0, 20.0))]);

    let across_origin = segments(&parallel_lines(PI / 2.0, 10.0, Rect::new(-15.0, -5.0, 30.0, 10.0)));
    let expected = [(-10.0, -5.0, -10.0, 5.0), (0.0, -5.0, 0.0, 5.0), (10.0, -5.0, 10.0, 5.0)];
    assert_eq!(across_origin.len(), expected.len());
    for ((from, to), (x0, y0, x1, y1)) in across_origin.iter().zip(expected) {
        assert!(close(*from, Point::new(x0, y0)) && close(*to, Point::new(x1, y1)), "{from:?} {to:?}");
    }

    let leaning = segments(&parallel_lines(PI / 4.0, 10.0, Rect::new(20.0, 20.0, 10.0, 10.0)));
    assert_eq!(leaning.len(), 1, "the corners lie within 7.07 of the line through the origin, so only offset 0 is a multiple of 10");
    let (from, to) = leaning[0];
    assert!(close(from, Point::new(20.0, 20.0)) && close(to, Point::new(30.0, 30.0)), "{from:?} {to:?}");
}

#[test]
fn north_lines_over_the_whole_map_have_no_clip_and_in_the_white_area_follow_the_white() {
    let mut event = event_at(0.0);
    let course = Course::new(CourseID::new("A"), "A", 10000);
    let frame = Rect::new(0.0, 0.0, 100.0, 100.0);
    let mut white = Path::new();
    white.add_rect(Rect::new(10.0, 10.0, 20.0, 20.0));
    let mask = MaskPainting { white: white.clone(), opacity: 0.8, north_lines: Default::default(), reduced_maps: Default::default() };

    event.drawn_north_lines.extent = DrawnNorthLineExtent::WholeMap;
    let whole = DrawnNorthLinePainting::make(&event, &course, frame, Some(&mask), false).expect("lines over the whole map");
    assert_eq!(whole.clip, None);
    assert!(!segments(&whole.lines).is_empty());

    event.drawn_north_lines.extent = DrawnNorthLineExtent::WhiteArea;
    let in_white = DrawnNorthLinePainting::make(&event, &course, frame, Some(&mask), false).expect("lines in the white");
    assert_eq!(in_white.clip, Some(white));
    assert_eq!(in_white.unclipped().clip, None);
    assert_eq!(DrawnNorthLinePainting::make(&event, &course, frame, None, false), None);
}
