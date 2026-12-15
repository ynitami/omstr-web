#[path = "support/fork_fixture.rs"]
mod fork_fixture;
#[path = "support/mask_cases.rs"]
mod mask_cases;
#[path = "support/mask_oracle.rs"]
mod mask_oracle;
#[path = "support/swift_event.rs"]
mod swift_event;

use std::collections::HashSet;

use fork_fixture::ForkFixture;
use mask_cases::{cases, RANDOM_COURSES, RANDOM_EDITS};
use mask_oracle::{MaskOracle, SplitMix64};
use omstr_model::course_mask::{CourseMask, LengthUnit, MapLength, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, Loop, LoopID};
use omstr_model::mask_generation::MaskDefaults;
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::symbology::{CourseSymbolCatalog, CourseSymbolID};
use omstr_path::{Fill, Point, Rect};

const TOLERANCE: f64 = 0.1;

fn close(a: f64, b: f64, accuracy: f64) -> bool {
    (a - b).abs() <= accuracy
}

fn cc(index: usize) -> CourseControlID {
    CourseControlID::new(format!("cc{index}"))
}

fn section(k: usize, first: usize, last: usize, style: MaskStyle) -> MaskSection {
    MaskSection::new(MaskSectionID::new(format!("section-{k}")), cc(first), cc(last), style)
}

fn print_area(course: &Course) -> Rect {
    let area = course.print_area.expect("a print area");
    Rect::new(area.min_x, area.min_y, area.width(), area.height())
}

fn line(points: &[(f64, f64)], window: &[usize], corridor: &[usize], keep_clear: MapLength) -> (Event, Course) {
    let mut event = Event::new("E", 10000);
    event.controls = points
        .iter()
        .enumerate()
        .map(|(i, p)| Control::new(ControlID::new(format!("c{i}")), format!("{}", 31 + i), ControlKind::Control, MapPoint::new(p.0, p.1)))
        .collect();
    let mut course = Course::new(CourseID::new("k"), "K", 10000);
    course.elements =
        (0..points.len()).map(|i| CourseElement::Control(CourseControl::new(cc(i), ControlID::new(format!("c{i}"))))).collect();
    course.print_area = Some(MapRect::new(0.0, -200.0, 200.0, 0.0));
    let mut sections = Vec::new();
    for (set, style) in [(window, MaskStyle::Window), (corridor, MaskStyle::Corridor)] {
        if let (Some(first), Some(last)) = (set.iter().min(), set.iter().max()) {
            sections.push(section(sections.len(), *first, *last, style));
        }
    }
    course.mask = Some(CourseMask { sections, keep_clear, ..CourseMask::default() });
    event.courses = vec![course.clone()];
    (event, course)
}

fn line_with(points: &[(f64, f64)], sections: Vec<MaskSection>, keep_clear: MapLength) -> (Event, Course) {
    let (mut event, mut course) = line(points, &[], &[], keep_clear);
    course.mask.as_mut().expect("a mask").sections = sections;
    event.courses = vec![course.clone()];
    (event, course)
}

fn white(event: &Event, course: &Course, x: f64, y: f64) -> bool {
    event.mask_geometry(course, print_area(course), None).expect("a mask").white.contains(Point::new(x, y), Fill::WINDING)
}

#[test]
fn printed_radius_and_width_at_one_to_ten_and_fifteen_thousand() {
    let catalog = CourseSymbolCatalog::isom2017_2();
    let (radius, width) = (MaskSection::DEFAULT_RADIUS, MaskSection::DEFAULT_WIDTH);
    assert!(close(radius.map_millimetres(10000, 10000, 100, catalog), 7.5, 1e-9));
    assert!(close(radius.map_millimetres(10000, 15000, 100, catalog), 7.5, 1e-9));
    assert!(close(radius.print_millimetres(10000, 10000, 100), 7.5, 1e-9));
    assert!(close(radius.print_millimetres(10000, 15000, 100), 5.0, 1e-9));
    assert!(close(width.print_millimetres(10000, 10000, 100), 10.0, 1e-9));
    assert!(close(width.print_millimetres(10000, 15000, 100), 20.0 / 3.0, 1e-9));
    assert!(close(CourseMask::DEFAULT_KEEP_CLEAR.print_millimetres(10000, 15000, 100), 5.0, 1e-9));
    assert!(close(MapLength::new(5.0, LengthUnit::PrintMillimetres).map_millimetres(10000, 15000, 100, catalog), 7.5, 1e-9));
    assert!(close(MapLength::new(5.0, LengthUnit::PrintMillimetresScaledLikeCourseSymbols).print_millimetres(10000, 10000, 100), 7.5, 1e-9));
    assert!(close(MapLength::new(5.0, LengthUnit::PrintMillimetresScaledLikeCourseSymbols).print_millimetres(10000, 15000, 100), 5.0, 1e-9));
}

#[test]
fn a_whole_course_window_whitens_everything_outside_the_circles_inside_the_print_area() {
    let (event, course) = line(&[(50.0, -50.0), (150.0, -50.0), (150.0, -150.0)], &[0, 1, 2], &[], CourseMask::DEFAULT_KEEP_CLEAR);
    assert!(!white(&event, &course, 50.0, -50.0));
    assert!(!white(&event, &course, 50.0 + 7.4, -50.0));
    assert!(white(&event, &course, 50.0 + 7.6, -50.0));
    assert!(white(&event, &course, 100.0, -50.0));
    assert!(white(&event, &course, 5.0, -195.0));
    assert!(!white(&event, &course, 205.0, -100.0));
}

#[test]
fn a_whole_course_corridor_leaves_the_legs_and_their_controls_visible() {
    let (event, course) = line(&[(50.0, -50.0), (150.0, -50.0), (150.0, -150.0)], &[], &[0, 1, 2], CourseMask::DEFAULT_KEEP_CLEAR);
    assert!(!white(&event, &course, 100.0, -50.0 + 4.9));
    assert!(white(&event, &course, 100.0, -50.0 + 5.1));
    assert!(!white(&event, &course, 150.0 + 4.9, -100.0));
    assert!(white(&event, &course, 100.0, -100.0));
}

#[test]
fn normal_legs_keep_their_surroundings_while_the_section_is_whitened() {
    let points = [(40.0, -100.0), (60.0, -100.0), (80.0, -100.0), (100.0, -100.0), (100.0, -60.0)];
    let (event, course) = line(&points, &[1, 2], &[], CourseMask::DEFAULT_KEEP_CLEAR);
    let geometry = event.mask_geometry(&course, print_area(&course), None).expect("a mask");
    assert!(!geometry.white.contains(Point::new(100.0, -80.0 + 7.4), Fill::WINDING));
    assert!(geometry.white_range.contains(Point::new(70.0, -120.0), Fill::WINDING));
    assert!(geometry.white.contains(Point::new(70.0, -120.0), Fill::WINDING));
    assert!(!geometry.white_range.contains(Point::new(70.0, -125.0), Fill::WINDING));
    assert!(!geometry.white.contains(Point::new(5.0, -5.0), Fill::WINDING));
}

#[test]
fn one_sections_white_range_does_not_whiten_another_sections_controls() {
    let points = [(40.0, -100.0), (55.0, -100.0), (70.0, -100.0), (80.0, -100.0), (95.0, -100.0)];
    let (event, course) = line(&points, &[0, 1, 2], &[3, 4], MapLength::metres(1.0));
    let geometry = event.mask_geometry(&course, print_area(&course), None).expect("a mask");
    let layout = event.mask_layout(&course, None).expect("a layout");
    let first_range = event.default_white_range(&layout.sections[0], 10000);
    let beside_the_second_section = Point::new(80.0, -100.0 + 4.5);
    assert!(first_range.contains(beside_the_second_section, Fill::WINDING));
    assert!(!geometry.white.contains(beside_the_second_section, Fill::WINDING));
    assert!(geometry.white.contains(Point::new(80.0, -100.0 + 5.5), Fill::WINDING));
}

#[test]
fn a_section_of_one_control_whitens_around_that_control() {
    let (event, course) = line(&[(40.0, -100.0), (100.0, -100.0), (160.0, -100.0)], &[1], &[], MapLength::metres(1.0));
    assert!(!white(&event, &course, 100.0, -100.0 + 7.4));
    assert!(white(&event, &course, 100.0, -100.0 + 7.6));
    assert!(white(&event, &course, 100.0, -100.0 + 22.4));
    assert!(!white(&event, &course, 100.0, -100.0 + 22.6));
}

#[test]
fn a_section_of_controls_on_one_slanted_line_ends_its_white_range_at_the_stated_distance() {
    let angle: f64 = 0.7;
    let along = Point::new(angle.cos(), angle.sin());
    let points: Vec<(f64, f64)> = (0..5).map(|i| (20.0 + 37.3 * i as f64 * along.x, -180.0 + 37.3 * i as f64 * along.y)).collect();
    let (event, course) = line(&points, &[1, 2, 3], &[], MapLength::metres(1.0));
    let end = Point::new(points[3].0, points[3].1);
    for turn in [-90.0, -60.0, -30.0, 30.0, 60.0, 90.0] {
        let t = angle + turn * std::f64::consts::PI / 180.0;
        let at = |r: f64| (end.x + r * t.cos(), end.y + r * t.sin());
        assert!(white(&event, &course, at(22.4).0, at(22.4).1), "{turn}");
        assert!(!white(&event, &course, at(22.6).0, at(22.6).1), "{turn}");
    }
}

#[test]
fn neighbouring_sections_share_their_boundary_control_and_each_leg_keeps_its_own_style() {
    let mut first = section(0, 0, 1, MaskStyle::Window);
    first.radius = MapLength::metres(30.0);
    let mut middle = section(1, 1, 2, MaskStyle::Corridor);
    middle.width = MapLength::metres(40.0);
    let mut last = section(2, 2, 3, MaskStyle::Window);
    last.radius = MapLength::metres(30.0);
    let (event, course) = line_with(&[(40.0, -100.0), (70.0, -100.0), (100.0, -100.0), (130.0, -100.0)], vec![first, middle, last], CourseMask::DEFAULT_KEEP_CLEAR);
    assert_eq!(course.mask_section_problems(), Vec::new());
    assert!(!white(&event, &course, 85.0, -100.0 + 1.9));
    assert!(white(&event, &course, 85.0, -100.0 + 2.1));
    assert!(white(&event, &course, 55.0, -100.0 + 2.1));
    assert!(white(&event, &course, 115.0, -100.0 + 2.1));
    assert!(!white(&event, &course, 130.0, -100.0 + 2.9));
}

#[test]
fn sections_sharing_a_leg_or_the_same_single_control_clash() {
    assert!(Course::sections_clash(&(0..=2), &(1..=3)));
    assert!(Course::sections_clash(&(0..=3), &(1..=2)));
    assert!(Course::sections_clash(&(2..=2), &(1..=3)));
    assert!(Course::sections_clash(&(2..=2), &(2..=2)));
    assert!(!Course::sections_clash(&(0..=2), &(2..=3)));
    assert!(!Course::sections_clash(&(2..=2), &(2..=3)));
    assert!(!Course::sections_clash(&(0..=1), &(2..=3)));
}

#[test]
fn a_section_control_next_to_a_normal_leg_shows_the_sections_radius_not_the_kept_distance() {
    let mut only = section(0, 1, 2, MaskStyle::Window);
    only.radius = MapLength::metres(30.0);
    let (event, course) = line_with(&[(40.0, -100.0), (100.0, -100.0), (160.0, -100.0)], vec![only], CourseMask::DEFAULT_KEEP_CLEAR);
    assert!(!white(&event, &course, 100.0, -100.0 + 2.9));
    assert!(white(&event, &course, 100.0, -100.0 + 3.1));
    assert!(white(&event, &course, 100.0, -100.0 + 5.0));
    assert!(white(&event, &course, 95.0, -100.0 + 4.0));
    assert!(!white(&event, &course, 85.0, -100.0 + 4.0));
    assert!(!white(&event, &course, 60.0, -100.0 + 7.4));
}

fn control_circle_radius() -> f64 {
    let sizing = CourseSymbolCatalog::isom2017_2().sizing(10000, 10000, 100).expect("a supported print scale");
    sizing.canonical_size(CourseSymbolID::Control, "circleDiameter").expect("a circle diameter") / 2.0
}

#[test]
fn a_narrow_corridor_still_leaves_each_control_symbol_unwhitened() {
    let circle = control_circle_radius();
    let mut only = section(0, 0, 2, MaskStyle::Corridor);
    only.width = MapLength::metres(10.0);
    let (event, course) = line_with(&[(40.0, -100.0), (100.0, -100.0), (160.0, -100.0)], vec![only], CourseMask::DEFAULT_KEEP_CLEAR);
    assert!(circle > 0.5 + 0.2);
    assert!(!white(&event, &course, 100.0, -100.0 + circle - 0.1));
    assert!(white(&event, &course, 100.0, -100.0 + circle + 0.1));
    assert!(!white(&event, &course, 70.0, -100.0 + 0.4));
    assert!(white(&event, &course, 70.0, -100.0 + 0.6));
}

#[test]
fn a_window_is_not_widened_to_the_control_symbol() {
    let circle = control_circle_radius();
    let mut only = section(0, 0, 2, MaskStyle::Window);
    only.radius = MapLength::metres(10.0);
    let (event, course) = line_with(&[(40.0, -100.0), (100.0, -100.0), (160.0, -100.0)], vec![only], CourseMask::DEFAULT_KEEP_CLEAR);
    assert!(white(&event, &course, 100.0, -100.0 + (1.0 + circle) / 2.0));
}

#[test]
fn a_course_with_only_edits_or_with_forking_elements_gets_no_mask() {
    let (_, mut course) = line(&[(50.0, -50.0), (150.0, -50.0)], &[0, 1], &[], CourseMask::DEFAULT_KEEP_CLEAR);
    let (event, _) = line(&[(50.0, -50.0), (150.0, -50.0)], &[0, 1], &[], CourseMask::DEFAULT_KEEP_CLEAR);
    let mask = course.mask.as_mut().expect("a mask");
    mask.sections = Vec::new();
    mask.edits = vec![MaskEdit {
        id: MaskEditID::new("edit-0"),
        operation: MaskEditOperation::AddWhite,
        shape: MaskShape::Rectangle(MapRect::new(0.0, -200.0, 200.0, 0.0)),
        is_enabled: true,
    }];
    assert!(event.mask_geometry(&course, print_area(&course), None).is_none());
    course.mask = None;
    assert!(event.mask_geometry(&course, print_area(&course), None).is_none());
}

#[test]
fn each_variation_is_whitened_from_the_controls_it_visits_and_the_overview_is_not() {
    let mut f = ForkFixture::new();
    let mut event = Event::new("Forked", 10000);
    let codes = ["s", "a", "x1", "x2", "m", "l1", "l2", "z"];
    event.controls = codes
        .iter()
        .enumerate()
        .map(|(i, code)| {
            Control::new(ControlID::new(*code), *code, ControlKind::Control, MapPoint::new(20.0 + 20.0 * i as f64, -100.0 + 30.0 * (i % 2) as f64))
        })
        .collect();
    let fork = Fork {
        id: ForkID::new("fx"),
        branches: vec![
            Branch { id: BranchID::new("b1"), elements: vec![f.c("x1")] },
            Branch { id: BranchID::new("b2"), elements: vec![f.c("x2")] },
        ],
    };
    event.set_fork(fork.clone()).expect("a valid fork");
    let centre = f.c("m");
    let loop_ = Loop {
        id: LoopID::new("ly"),
        center: centre.control().expect("a control").clone(),
        branches: vec![
            Branch { id: BranchID::new("y1"), elements: vec![f.c("l1")] },
            Branch { id: BranchID::new("y2"), elements: vec![f.c("l2")] },
        ],
    };
    let (first, last) = (f.c("a"), f.c("z"));
    let mut course = Course::new(CourseID::new("R"), "R", 10000);
    course.elements = vec![f.c("s"), first.clone(), CourseElement::Fork(fork.id.clone()), CourseElement::Loop(loop_), last.clone()];
    course.print_area = Some(MapRect::new(0.0, -200.0, 200.0, 0.0));
    course.mask = Some(CourseMask {
        sections: vec![MaskSection::new(
            MaskSectionID::new("section-0"),
            first.control().expect("a control").id.clone(),
            last.control().expect("a control").id.clone(),
            MaskStyle::Window,
        )],
        ..CourseMask::default()
    });
    event.courses = vec![course.clone()];
    assert!(course.mask_section_problems().is_empty());
    assert!(event.mask_geometry(&course, print_area(&course), None).is_none());
    for variation in event.variations(&course).expect("variations").variations {
        let flat = event.flattened(&course, &variation).expect("a flattened course");
        assert!(flat.course_controls().iter().any(|c| c.id.raw_value().ends_with("#2")));
        let geometry = event.mask_geometry(&flat, print_area(&flat), None).expect("a mask");
        let visited: HashSet<&ControlID> = flat.course_controls().iter().map(|c| &c.control_id).collect();
        for control in event.controls.iter().filter(|c| c.id != ControlID::new("s")) {
            let p = control.position.point();
            let whitened = geometry.white.contains(Point::new(p.x, p.y + 7.6 + 0.2), Fill::WINDING) && geometry.white.contains(p, Fill::WINDING);
            assert_eq!(whitened, !visited.contains(&control.id), "{} in {}", control.code, event.variation_name(&course, &variation));
        }
    }
}

#[test]
fn random_courses_cover_every_trait() {
    let mut traits: HashSet<String> = HashSet::new();
    for sample in cases(RANDOM_COURSES) {
        traits.extend(sample.traits.iter().cloned());
        let oracle = MaskOracle::new(&sample.event, sample.course(), sample.frame);
        if oracle.legs_from_different_groups_pass_within(10.0) {
            traits.insert("legs of different groups pass close".to_owned());
        }
    }
    let expected: HashSet<String> = [
        "tangent circles",
        "leg through a control",
        "legs through one point",
        "self-crossing curve",
        "bent leg",
        "whole course",
        "mixed",
        "shared boundary",
        "legs of different groups pass close",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(traits, expected);
}

const RANDOM_COURSE_COUNT: usize = 160;
const RANDOM_COURSE_PARTS: usize = 4;

fn check_random_courses(part: usize) {
    let all = cases(RANDOM_COURSES);
    assert_eq!(all.len(), RANDOM_COURSE_COUNT);
    let range = (RANDOM_COURSE_COUNT * (part - 1) / RANDOM_COURSE_PARTS)..(RANDOM_COURSE_COUNT * part / RANDOM_COURSE_PARTS);
    let samples = &all[range];
    let mut checked = 0;
    for sample in samples {
        let Some(geometry) = sample.event.mask_geometry(sample.course(), sample.frame, None) else {
            panic!("seed {} gave no mask", sample.seed);
        };
        let oracle = MaskOracle::new(&sample.event, sample.course(), sample.frame);
        let mut rng = SplitMix64::new(sample.seed);
        for section in &oracle.sections {
            for control in &section.controls {
                assert!(!geometry.white.contains(*control, Fill::WINDING), "seed {} control {control:?}", sample.seed);
            }
        }
        for _ in 0..300 {
            let p = rng.point();
            let is_white = geometry.white.contains(p, Fill::WINDING);
            let (visible, kept) = (oracle.visible_margin(p), oracle.kept_margin(p));
            if visible > TOLERANCE || kept > TOLERANCE {
                assert!(!is_white, "seed {} {p:?} visible {visible} kept {kept}", sample.seed);
            }
            if !sample.frame.inset_by(-TOLERANCE, -TOLERANCE).contains(p) {
                assert!(!is_white, "seed {} {p:?} outside the frame", sample.seed);
            }
            if !oracle.whole_course && oracle.outside_default_range(p, 0.5) {
                assert!(!is_white, "seed {} {p:?} outside the white range", sample.seed);
            }
            if oracle.whole_course && sample.frame.inset_by(TOLERANCE, TOLERANCE).contains(p) && visible < -TOLERANCE && kept < -TOLERANCE {
                assert!(is_white, "seed {} {p:?} should be white", sample.seed);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, samples.len() * 300);
}

fn part_tests(source: &str, prefix: &str) -> Vec<usize> {
    let mut parts: Vec<usize> = source
        .split("#[test]\nfn ")
        .skip(1)
        .filter_map(|rest| rest.strip_prefix(prefix))
        .filter_map(|rest| rest.split('(').next()?.parse().ok())
        .collect();
    parts.sort();
    parts
}

#[test]
fn every_part_of_the_random_courses_has_its_own_test() {
    let parts = part_tests(include_str!("mask_generation.rs"), "random_courses_keep_every_section_and_normal_leg_visible_part");
    assert_eq!(parts, (1..=RANDOM_COURSE_PARTS).collect::<Vec<_>>());
}

#[test]
fn random_courses_keep_every_section_and_normal_leg_visible_part1() {
    check_random_courses(1);
}

#[test]
fn random_courses_keep_every_section_and_normal_leg_visible_part2() {
    check_random_courses(2);
}

#[test]
fn random_courses_keep_every_section_and_normal_leg_visible_part3() {
    check_random_courses(3);
}

#[test]
fn random_courses_keep_every_section_and_normal_leg_visible_part4() {
    check_random_courses(4);
}

#[test]
fn random_edit_lists_are_applied_in_order_on_top_of_the_generated_white() {
    let samples = cases(RANDOM_EDITS);
    assert_eq!(samples.len(), 80);
    let mut operations: HashSet<MaskEditOperation> = HashSet::new();
    let mut compared = 0;
    for sample in &samples {
        let mask = sample.course().mask.as_ref().expect("a mask");
        assert!(!mask.edits.is_empty(), "seed {} has its edits", sample.seed);
        operations.extend(mask.edits.iter().map(|edit| edit.operation));
        let Some(geometry) = sample.event.mask_geometry(sample.course(), sample.frame, None) else {
            panic!("seed {} gave no mask", sample.seed);
        };
        let oracle = MaskOracle::new(&sample.event, sample.course(), sample.frame);
        let mut rng = SplitMix64::new(sample.seed);
        for _ in 0..200 {
            let p = rng.point();
            let Some(expected) = oracle.expected_white(p, TOLERANCE) else { continue };
            assert_eq!(geometry.white.contains(p, Fill::WINDING), expected, "seed {} {p:?}", sample.seed);
            compared += 1;
        }
    }
    assert!(compared > 80 * 100, "{compared}");
    let all: HashSet<MaskEditOperation> = [
        MaskEditOperation::AddToWhiteRange,
        MaskEditOperation::RemoveFromWhiteRange,
        MaskEditOperation::AddWhite,
        MaskEditOperation::RemoveWhite,
    ]
    .into_iter()
    .collect();
    assert_eq!(operations, all);
}

#[test]
fn a_leg_is_in_a_corridor_only_when_a_corridor_section_holds_both_of_its_controls() {
    let mut middle = section(1, 1, 2, MaskStyle::Corridor);
    middle.width = MapLength::metres(40.0);
    let (_, course) = line_with(
        &[(40.0, -100.0), (70.0, -100.0), (100.0, -100.0), (130.0, -100.0)],
        vec![section(0, 0, 1, MaskStyle::Window), middle],
        CourseMask::DEFAULT_KEEP_CLEAR,
    );
    assert!(course.corridor(&cc(0), &cc(1)).is_none());
    assert_eq!(course.corridor(&cc(1), &cc(2)).map(|found| found.width), Some(MapLength::metres(40.0)));
    assert!(course.corridor(&cc(2), &cc(3)).is_none());
}

#[test]
fn new_sections_and_keep_clear_start_at_the_control_footprint_of_the_course_scale() {
    assert_eq!(CourseMask::default_keep_clear(2500), MapLength::metres(15.0));
    assert_eq!(MaskDefaults::white_range_margin(10000), MapLength::metres(150.0));
}

#[test]
fn lengths_scaled_like_course_symbols_follow_the_course_symbol_size_percent() {
    let event = Event::new("E", 10000);
    let mut course = Course::new(CourseID::new("m"), "M", 4000);
    course.symbol_size_percent = 50;
    let scaled = MapLength { value: 5.0, unit: LengthUnit::PrintMillimetresScaledLikeCourseSymbols };
    assert!(close(event.print_millimetres(&scaled, &course), 3.0, 1e-9));
    assert!(close(event.print_millimetres(&MapLength::metres(24.0), &course), 6.0, 1e-9));
}

#[test]
fn an_eighty_percent_course_shrinks_the_section_and_symbol_radii_scaled_like_course_symbols() {
    let measured = |percent: i64| {
        let (mut event, mut course) = line(&[(20.0, -20.0), (60.0, -20.0), (100.0, -20.0)], &[0, 1, 2], &[], CourseMask::DEFAULT_KEEP_CLEAR);
        course.symbol_size_percent = percent;
        course.mask.as_mut().expect("a mask").sections[0].radius = MapLength::new(5.0, LengthUnit::PrintMillimetresScaledLikeCourseSymbols);
        event.courses = vec![course.clone()];
        let layout = event.mask_layout(&course, None).expect("a mask layout");
        let section = &layout.sections[0];
        (section.radius, section.symbol_radii.clone())
    };
    let (full_radius, full_symbols) = measured(100);
    let (smaller_radius, smaller_symbols) = measured(80);
    assert!(close(smaller_radius / full_radius, 0.8, 1e-9));
    assert!(full_symbols.iter().all(|radius| *radius > 0.0));
    for (smaller, full) in smaller_symbols.iter().zip(&full_symbols) {
        assert!(close(smaller / full, 0.8, 1e-9), "{smaller} / {full}");
    }
}
