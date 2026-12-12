#[path = "support/mask_cases.rs"]
mod mask_cases;
#[path = "support/swift_event.rs"]
mod swift_event;

use std::collections::HashMap;
use std::f64::consts::PI;

use mask_cases::{cases, RANDOM_CORRIDORS};
use omstr_model::course_mask::{CourseMask, MapLength, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegID, LegSegment};
use omstr_model::mask_generation::MaskLayout;
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_path::{region, Fill, Path, PathElement, Point, Rect};

const PROBE: f64 = 0.05;
const STEP: f64 = 0.25;

fn samples(path: &Path) -> Vec<Point> {
    let mut points = Vec::new();
    let (mut current, mut start) = (Point::ZERO, Point::ZERO);
    let line = |points: &mut Vec<Point>, from: Point, to: Point| {
        let count = ((from.distance(to) / STEP).ceil() as usize).max(1);
        points.extend((0..=count).map(|k| from.lerp(to, k as f64 / count as f64)));
    };
    let curve = |points: &mut Vec<Point>, from: Point, controls: &[Point]| {
        let polygon: Vec<Point> = std::iter::once(from).chain(controls.iter().copied()).collect();
        let length: f64 = polygon.windows(2).map(|w| w[0].distance(w[1])).sum();
        let count = ((length / STEP).ceil() as usize).max(2);
        points.extend((0..=count).map(|k| {
            let t = k as f64 / count as f64;
            let u = 1.0 - t;
            if controls.len() == 2 {
                let (c, e) = (controls[0], controls[1]);
                Point::new(u * u * from.x + 2.0 * u * t * c.x + t * t * e.x, u * u * from.y + 2.0 * u * t * c.y + t * t * e.y)
            } else {
                let (a, b, d, e) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                let (c1, c2, to) = (controls[0], controls[1], controls[2]);
                Point::new(a * from.x + b * c1.x + d * c2.x + e * to.x, a * from.y + b * c1.y + d * c2.y + e * to.y)
            }
        }));
    };
    for element in path.elements() {
        match *element {
            PathElement::MoveTo(p) => {
                current = p;
                start = p;
            }
            PathElement::LineTo(p) => {
                line(&mut points, current, p);
                current = p;
            }
            PathElement::QuadTo(c, p) => {
                curve(&mut points, current, &[c, p]);
                current = p;
            }
            PathElement::CubicTo(c1, c2, p) => {
                curve(&mut points, current, &[c1, c2, p]);
                current = p;
            }
            PathElement::Close => {
                line(&mut points, current, start);
                current = start;
            }
        }
    }
    points
}

fn around(p: Point, r: f64, directions: usize) -> Vec<Point> {
    (0..directions)
        .map(|k| {
            let a = k as f64 * 2.0 * PI / directions as f64;
            Point::new(p.x + r * a.cos(), p.y + r * a.sin())
        })
        .collect()
}

fn on_boundary(region: &Path, p: Point) -> bool {
    [12, 72].into_iter().any(|directions| {
        let inside: Vec<bool> = around(p, PROBE, directions).into_iter().map(|q| region.contains(q, Fill::WINDING)).collect();
        inside.contains(&true) && inside.contains(&false)
    })
}

fn deep_inside(region: &Path, p: Point) -> bool {
    std::iter::once(p).chain(around(p, PROBE, 12)).all(|q| region.contains(q, Fill::WINDING))
}

fn near(region: &Path, p: Point, r: f64) -> bool {
    std::iter::once(p).chain(around(p, r, 12)).any(|q| region.contains(q, Fill::WINDING))
}

struct Points {
    cells: HashMap<(i64, i64), Vec<Point>>,
}

impl Points {
    const CELL: f64 = 1.0;

    fn new(points: &[Point]) -> Points {
        let mut cells: HashMap<(i64, i64), Vec<Point>> = HashMap::new();
        for p in points {
            cells.entry(Points::key(*p)).or_default().push(*p);
        }
        Points { cells }
    }

    fn key(p: Point) -> (i64, i64) {
        ((p.x / Points::CELL).floor() as i64, (p.y / Points::CELL).floor() as i64)
    }

    fn contains_near(&self, p: Point, r: f64) -> bool {
        let k = Points::key(p);
        (-1..=1).any(|dx| {
            (-1..=1).any(|dy| self.cells.get(&(k.0 + dx, k.1 + dy)).is_some_and(|cell| cell.iter().any(|q| q.distance(p) <= r)))
        })
    }
}

fn traces(path: &Path, p: Point) -> bool {
    Points::new(&samples(path)).contains_near(p, 2.0 * PROBE + 0.125)
}

fn failures(event: &Event, course: &Course) -> Vec<String> {
    let layout = event.mask_layout(course, None).expect("a mask layout");
    let mut edges: HashMap<MaskSectionID, Path> = HashMap::new();
    for (section, edge) in layout.corridor_edges() {
        edges.entry(section).or_insert(edge);
    }
    let mut found = Vec::new();
    for (index, section) in layout.sections.iter().enumerate().filter(|(_, s)| s.section.style == MaskStyle::Corridor) {
        let edge = edges.get(&section.section.id).expect("an edge for each corridor");
        let visible = section.visible_area();
        let neighbours: Vec<Path> = (0..layout.sections.len())
            .filter(|other| *other != index)
            .map(|other| layout.sections[other].visible_area())
            .chain(layout.normal_controls.iter().map(|c| region::circle(*c, layout.keep_clear)))
            .chain(layout.normal_legs.iter().map(|leg| leg.kept_clear(layout.keep_clear)))
            .collect();
        let neighbours = region::union(&neighbours);
        let edge_points = samples(edge);
        let line = Points::new(&edge_points);
        for p in &edge_points {
            if !on_boundary(&visible, *p) {
                found.push(format!("edge off the corridor's outline at {:.2},{:.2}", p.x, p.y));
            }
            if deep_inside(&neighbours, *p) {
                found.push(format!("edge inside a neighbour at {:.2},{:.2}", p.x, p.y));
            }
        }
        let outline = visible.dropping_closed_loops(MaskLayout::UNION_SLIVER_AREA);
        for p in samples(&outline) {
            if !near(&neighbours, p, 3.0 * PROBE) && on_boundary(&visible, p) && !line.contains_near(p, 2.0 * PROBE + 0.125) {
                found.push(format!("outline without edge at {:.2},{:.2}", p.x, p.y));
            }
        }
    }
    found
}

fn assert_clean(event: &Event, course: &Course, label: &str) {
    let found = failures(event, course);
    assert!(found.is_empty(), "{label}: {} points, first {:?}", found.len(), &found[..found.len().min(3)]);
}

fn cc(index: usize) -> CourseControlID {
    CourseControlID::new(format!("cc{index}"))
}

type SectionsAlong = dyn Fn(&[CourseControlID]) -> Vec<MaskSection>;

fn corridor_course(
    positions: &[(f64, f64)],
    visits: &[usize],
    legs: Vec<Leg>,
    sections: Option<&SectionsAlong>,
) -> (Event, Course) {
    let mut event = Event::new("E", 10000);
    event.controls = positions
        .iter()
        .enumerate()
        .map(|(i, p)| Control::new(ControlID::new(format!("c{i}")), format!("{}", 31 + i), ControlKind::Control, MapPoint::new(p.0, p.1)))
        .collect();
    let mut course = Course::new(CourseID::new("k"), "K", 10000);
    course.legs = legs;
    let ids: Vec<CourseControlID> = (0..visits.len()).map(cc).collect();
    course.elements = visits
        .iter()
        .enumerate()
        .map(|(k, control)| CourseElement::Control(CourseControl::new(ids[k].clone(), ControlID::new(format!("c{control}")))))
        .collect();
    course.print_area = Some(MapRect::new(0.0, -200.0, 200.0, 0.0));
    let made = match sections {
        Some(make) => make(&ids),
        None => {
            let mut whole = MaskSection::new(MaskSectionID::new("section-0"), ids[0].clone(), ids[ids.len() - 1].clone(), MaskStyle::Corridor);
            whole.width = MapLength::metres(60.0);
            vec![whole]
        }
    };
    course.mask = Some(CourseMask { sections: made, ..CourseMask::default() });
    event.courses = vec![course.clone()];
    (event, course)
}

fn curve(from: usize, to: usize, c1: (f64, f64), c2: (f64, f64)) -> Leg {
    let mut leg = Leg::new(LegID::new("leg-0"), ControlID::new(format!("c{from}")), ControlID::new(format!("c{to}")));
    leg.shape = vec![LegSegment { control1: Some(MapPoint::new(c1.0, c1.1)), control2: Some(MapPoint::new(c2.0, c2.1)), bend: None }];
    leg
}

#[test]
fn a_sharp_s_curve_tighter_than_half_the_width() {
    let (event, course) = corridor_course(&[(40.0, -100.0), (160.0, -100.0)], &[0, 1], vec![curve(0, 1, (140.0, -20.0), (60.0, -180.0))], None);
    assert_clean(&event, &course, "S curve");
}

#[test]
fn a_leg_that_loops_over_itself() {
    let (event, course) = corridor_course(&[(60.0, -100.0), (140.0, -100.0)], &[0, 1], vec![curve(0, 1, (190.0, -30.0), (10.0, -30.0))], None);
    assert_clean(&event, &course, "self-crossing leg");
}

#[test]
fn a_ring_course_that_returns_to_its_first_control_encloses_white_and_edges_both_sides() {
    let ring: Vec<(f64, f64)> = (0..6)
        .map(|k| {
            let a = k as f64 * PI / 3.0;
            (100.0 + 50.0 * a.cos(), -100.0 + 50.0 * a.sin())
        })
        .collect();
    let (event, course) = corridor_course(&ring, &[0, 1, 2, 3, 4, 5, 0], Vec::new(), None);
    assert_clean(&event, &course, "ring");
    let layout = event.mask_layout(&course, None).expect("a mask layout");
    let (_, edge) = layout.corridor_edges().into_iter().next().expect("an edge");
    let apothem = 50.0 * (PI / 6.0).cos();
    for distance in [apothem - 3.0, apothem + 3.0] {
        assert!(traces(&edge, Point::new(100.0 + distance * (PI / 6.0).cos(), -100.0 + distance * (PI / 6.0).sin())), "{distance}");
    }
    let frame = Rect::new(0.0, -200.0, 200.0, 200.0);
    assert!(event.mask_geometry(&course, frame, None).expect("a mask").white.contains(Point::new(100.0, -100.0), Fill::WINDING));
}

#[test]
fn a_figure_eight_whose_legs_cross() {
    let (event, course) =
        corridor_course(&[(50.0, -50.0), (150.0, -150.0), (150.0, -50.0), (50.0, -150.0)], &[0, 1, 2, 3, 0], Vec::new(), None);
    assert_clean(&event, &course, "figure eight");
}

#[test]
fn an_out_and_back_over_the_same_ground() {
    let (event, course) = corridor_course(
        &[(50.0, -100.0), (150.0, -100.0), (100.0, -70.0)],
        &[0, 1, 0, 2],
        vec![curve(1, 0, (120.0, -110.0), (80.0, -90.0))],
        None,
    );
    assert_clean(&event, &course, "out and back");
}

#[test]
fn a_looping_corridor_between_a_window_and_a_normal_leg() {
    let sections = |ids: &[CourseControlID]| {
        let mut window = MaskSection::new(MaskSectionID::new("section-0"), ids[0].clone(), ids[1].clone(), MaskStyle::Window);
        window.radius = MapLength::metres(80.0);
        let mut corridor = MaskSection::new(MaskSectionID::new("section-1"), ids[1].clone(), ids[5].clone(), MaskStyle::Corridor);
        corridor.width = MapLength::metres(50.0);
        vec![window, corridor]
    };
    let (event, course) = corridor_course(
        &[(30.0, -100.0), (60.0, -100.0), (100.0, -60.0), (140.0, -100.0), (100.0, -140.0), (170.0, -100.0)],
        &[0, 1, 2, 3, 4, 1, 5],
        Vec::new(),
        Some(&sections),
    );
    assert_clean(&event, &course, "loop next to a window and a normal leg");
}

#[test]
fn random_courses_with_bent_and_self_crossing_legs() {
    let all = cases(RANDOM_CORRIDORS);
    assert_eq!(all.len(), 60);
    let mut corridors = 0;
    for case in &all {
        let course = case.course();
        let has_corridor = course.mask.as_ref().is_some_and(|mask| mask.sections.iter().any(|s| s.style == MaskStyle::Corridor));
        if !has_corridor || case.event.mask_layout(course, None).is_none() {
            continue;
        }
        corridors += 1;
        let mut traits = case.traits.clone();
        traits.sort();
        assert_clean(&case.event, course, &format!("seed {} {traits:?}", case.seed));
    }
    assert!(corridors > 15, "{corridors}");
}
