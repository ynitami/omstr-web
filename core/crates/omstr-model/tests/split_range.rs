#[path = "support/golden_shapes.rs"]
mod golden_shapes;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

use golden_shapes::line_hausdorff;
use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutOwner, LayoutShape, NumberLabel};
use omstr_model::course_mask::{CourseMask, LengthUnit, MapLength, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use omstr_model::course_splits::{CourseSplit, SplitNumbering, SplitRangeReference, SplitStartMark};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::ForkID;
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::SheetRotation;
use omstr_model::sheet_title::SheetTitle;
use omstr_model::split_ranges::{SplitRange, SplitRangeDrawing};
use omstr_model::symbology::{CourseSymbolCatalog, SymbolSizing};
use omstr_model::symbology::CourseSymbolID;
use omstr_path::{Path, PathElement, Point, Rect};

const CORRIDOR_FLATTENING: f64 = 0.001;
const CORRIDOR_SAMPLE_STEP: f64 = 0.01;

struct SplitSubject {
    event: Event,
    course: Course,
}

impl SplitSubject {
    fn new(spots: &[(&str, ControlKind, f64, f64)], visits: Option<&[&str]>) -> SplitSubject {
        let mut event = Event::new("Split", 10000);
        event.controls = spots.iter().map(|(code, kind, x, y)| Control::new(ControlID::new(*code), *code, *kind, MapPoint::new(*x, *y))).collect();
        let codes: Vec<&str> = visits.map_or_else(|| spots.iter().map(|spot| spot.0).collect(), <[&str]>::to_vec);
        let mut course = Course::new(CourseID::new("course-split"), "分ける", 10000);
        course.elements =
            codes.iter().enumerate().map(|(index, code)| CourseElement::Control(CourseControl::new(SplitSubject::id(index), ControlID::new(*code)))).collect();
        let mut subject = SplitSubject { event, course };
        subject.commit();
        subject
    }

    fn commit(&mut self) {
        self.event.courses = vec![self.course.clone()];
    }

    fn split(&mut self, index: usize, mark: SplitStartMark, numbering: SplitNumbering) {
        self.update(index, |control| control.split = Some(CourseSplit { start_mark: mark, numbering }));
    }

    fn split_plain(&mut self, index: usize) {
        self.split(index, SplitStartMark::Start, SplitNumbering::Continuing);
    }

    fn update(&mut self, index: usize, change: impl FnOnce(&mut CourseControl)) {
        if let CourseElement::Control(control) = &mut self.course.elements[index] {
            change(control);
        }
        self.commit();
    }

    fn id(index: usize) -> CourseControlID {
        CourseControlID::new(format!("cc-{index}"))
    }

    fn range(&self, number: usize) -> SplitRange {
        self.course.split_ranges()[number - 1].clone()
    }

    fn layout(&self, number: usize) -> CourseLayout<'static> {
        self.layout_in(number, &self.event)
    }

    fn layout_in(&self, number: usize, event: &Event) -> CourseLayout<'static> {
        let course = event.course(&self.course.id).expect("the course");
        event.split_range_layout(&course.split_ranges()[number - 1], course).expect("a range layout")
    }

    fn whole(&self) -> CourseLayout<'static> {
        self.event.layout(&self.course).expect("a layout")
    }

    fn sizing(&self) -> SymbolSizing<'static> {
        CourseSymbolCatalog::isom2017_2().sizing(10000, 10000, 100).expect("a sizing")
    }

    fn line() -> SplitSubject {
        let mut subject = SplitSubject::new(
            &[
                ("S", ControlKind::Start, 0.0, 0.0),
                ("31", ControlKind::Control, 40.0, 0.0),
                ("32", ControlKind::Control, 80.0, 0.0),
                ("33", ControlKind::Control, 100.0, 30.0),
                ("M1", ControlKind::MapExchange, 160.0, 0.0),
                ("34", ControlKind::Control, 160.0, 40.0),
                ("35", ControlKind::Control, 200.0, 40.0),
                ("F", ControlKind::Finish, 240.0, 40.0),
            ],
            None,
        );
        subject.split_plain(2);
        subject.split(4, SplitStartMark::MapExchange, SplitNumbering::Restarting);
        subject
    }
}

fn id(index: usize) -> CourseControlID {
    SplitSubject::id(index)
}

fn owned_controls(layout: &CourseLayout) -> HashSet<CourseControlID> {
    layout
        .items
        .iter()
        .flat_map(|item| match &item.owner {
            LayoutOwner::Control(id) | LayoutOwner::Number(id) => vec![id.clone()],
            LayoutOwner::Leg { from, to } => vec![from.clone(), to.clone()],
            LayoutOwner::Special(_) | LayoutOwner::CorridorEdge(_) => Vec::new(),
        })
        .collect()
}

fn item<'l>(layout: &'l CourseLayout, symbol: CourseSymbolID, of: &CourseControlID) -> Option<&'l LayoutItem> {
    layout.items.iter().find(|item| item.symbol == symbol && item.owner == LayoutOwner::Control(of.clone()))
}

fn number<'l>(layout: &'l CourseLayout, of: &CourseControlID) -> Option<&'l NumberLabel> {
    layout.numbers.iter().find(|number| &number.course_control == of)
}

fn leg_pieces<'l>(layout: &'l CourseLayout, from: &CourseControlID, to: &CourseControlID) -> Vec<&'l LayoutItem> {
    let owner = LayoutOwner::Leg { from: from.clone(), to: to.clone() };
    layout.pickable_items().filter(|item| item.owner == owner).collect()
}

fn outline_path(item: &LayoutItem) -> &Path {
    match &item.shape {
        LayoutShape::Stroke(stroke) => &stroke.path,
        LayoutShape::Fill(path) => path,
    }
}

fn vertices(path: &Path) -> Vec<Vec<Point>> {
    let mut subpaths: Vec<Vec<Point>> = Vec::new();
    for element in path.elements() {
        match *element {
            PathElement::MoveTo(p) => subpaths.push(vec![p]),
            PathElement::LineTo(p) | PathElement::QuadTo(_, p) | PathElement::CubicTo(_, _, p) => {
                subpaths.last_mut().expect("a subpath").push(p)
            }
            PathElement::Close => {}
        }
    }
    subpaths
}

fn dense_points(path: &Path) -> Vec<Point> {
    path.flatten(CORRIDOR_FLATTENING)
        .into_iter()
        .flat_map(|line| {
            let points = line.points;
            let mut dense = Vec::new();
            for pair in points.windows(2) {
                let steps = (pair[0].distance(pair[1]) / CORRIDOR_SAMPLE_STEP).ceil().max(1.0) as usize;
                dense.extend((0..steps).map(|k| {
                    let t = k as f64 / steps as f64;
                    Point::new(pair[0].x + (pair[1].x - pair[0].x) * t, pair[0].y + (pair[1].y - pair[0].y) * t)
                }));
            }
            dense.extend(points.last().copied());
            dense
        })
        .collect()
}

fn first_point(item: Option<&LayoutItem>) -> Option<Point> {
    vertices(outline_path(item?)).first()?.first().copied()
}

fn close(a: f64, b: f64, accuracy: f64) -> bool {
    (a - b).abs() <= accuracy
}

#[test]
fn ranges_run_from_split_to_split_including_both_ends() {
    type Case<'a> = (&'a str, &'a [&'a str], &'a [usize], &'a [(usize, usize)]);
    let cases: [Case; 5] = [
        ("no split", &["S", "31", "32", "F"], &[], &[]),
        ("one split", &["S", "31", "32", "F"], &[2], &[(0, 2), (2, 3)]),
        ("two splits", &["S", "31", "32", "33", "F"], &[1, 3], &[(0, 1), (1, 3), (3, 4)]),
        ("adjacent splits", &["S", "31", "32", "33", "F"], &[2, 3], &[(0, 2), (2, 3), (3, 4)]),
        ("a control visited twice", &["S", "31", "32", "31", "33", "F"], &[1, 3], &[(0, 1), (1, 3), (3, 5)]),
    ];
    for (name, visits, splits, bounds) in cases {
        let mut subject = SplitSubject::new(
            &[
                ("S", ControlKind::Start, 0.0, 0.0),
                ("31", ControlKind::Control, 10.0, 0.0),
                ("32", ControlKind::Control, 20.0, 0.0),
                ("33", ControlKind::Control, 30.0, 0.0),
                ("F", ControlKind::Finish, 40.0, 0.0),
            ],
            Some(visits),
        );
        for index in splits {
            subject.split_plain(*index);
        }
        let ranges = subject.course.split_ranges();
        let found: Vec<(usize, usize)> = ranges.iter().map(|range| (*range.bounds.start(), *range.bounds.end())).collect();
        assert_eq!(found, bounds.to_vec(), "{name}");
        assert_eq!(ranges.iter().map(|range| range.number).collect::<Vec<_>>(), (1..=bounds.len()).collect::<Vec<_>>(), "{name}");
        if !splits.is_empty() {
            for leg in 0..visits.len() - 1 {
                assert_eq!(ranges.iter().filter(|range| range.contains_leg(leg)).count(), 1, "{name} leg {leg}");
            }
        }
    }
}

#[test]
fn ranges_are_named_by_the_split_they_start_at() {
    let subject = SplitSubject::line();
    let after = |index| SplitRangeReference { after: Some(id(index)) };
    assert_eq!(subject.course.split_ranges().into_iter().map(|range| range.reference).collect::<Vec<_>>(), vec![SplitRangeReference::FIRST, after(2), after(4)]);
    assert_eq!(subject.course.split_range(Some(&after(4))).map(|range| range.number), Some(3));
    assert_eq!(subject.course.split_range(Some(&after(3))), None);
    assert_eq!(subject.course.split_range(None), None);
}

#[test]
fn where_a_split_can_go_depends_on_position_not_kind() {
    let subject = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("S2", ControlKind::Start, 10.0, 0.0),
            ("F2", ControlKind::Finish, 20.0, 0.0),
            ("31", ControlKind::Control, 30.0, 0.0),
            ("F", ControlKind::Finish, 40.0, 0.0),
        ],
        None,
    );
    let cases = [
        ("the first element", 0, false),
        ("a start in the middle", 1, true),
        ("a finish in the middle", 2, true),
        ("a control in the middle", 3, true),
        ("the last element", 4, false),
    ];
    for (name, index, allowed) in cases {
        assert_eq!(subject.course.split_placement_allowed(index), allowed, "{name}");
    }
    let mut forked = subject.course.clone();
    forked.elements.insert(2, CourseElement::Fork(ForkID::new("fork")));
    assert!(!forked.split_placement_allowed(1));
}

#[test]
fn the_default_start_mark_is_the_start_triangle_except_on_a_map_exchange() {
    assert_eq!(SplitStartMark::default_mark(Some(ControlKind::Control)), SplitStartMark::Start);
    assert_eq!(SplitStartMark::default_mark(Some(ControlKind::Finish)), SplitStartMark::Start);
    assert_eq!(SplitStartMark::default_mark(Some(ControlKind::Start)), SplitStartMark::Start);
    assert_eq!(SplitStartMark::default_mark(Some(ControlKind::MapExchange)), SplitStartMark::MapExchange);
    assert_eq!(CourseSplit::default().start_mark, SplitStartMark::Start);
    assert_eq!(CourseSplit::default().numbering, SplitNumbering::Continuing);
}

#[test]
fn a_range_window_shows_only_its_own_symbols() {
    let subject = SplitSubject::line();
    for number in 1..=3 {
        let range = subject.range(number);
        let own: HashSet<CourseControlID> = range.bounds.clone().map(id).collect();
        let layout = subject.layout(number);
        assert_eq!(owned_controls(&layout), own, "range {number}");
        assert!(layout.numbers.iter().all(|number| own.contains(&number.course_control)));
    }
    assert!(item(&subject.layout(1), CourseSymbolID::Start, &id(0)).is_some());
    assert!(!subject.layout(1).items.iter().any(|item| item.symbol == CourseSymbolID::Finish));
    assert!(item(&subject.layout(3), CourseSymbolID::Finish, &id(7)).is_some());
    assert!(item(&subject.layout(3), CourseSymbolID::Start, &id(0)).is_none());
}

#[test]
fn the_end_of_a_range_is_drawn_as_on_the_whole_map_but_a_map_exchange_becomes_a_plain_circle() {
    let subject = SplitSubject::line();
    let first = subject.layout(1);
    let whole = subject.whole();
    assert_eq!(item(&first, CourseSymbolID::Control, &id(2)).map(outline_path), item(&whole, CourseSymbolID::Control, &id(2)).map(outline_path));
    assert_eq!(number(&first, &id(2)).map(|number| number.text.as_str()), Some("2"));
    let second = subject.layout(2);
    let exchange = item(&second, CourseSymbolID::Control, &id(4)).expect("a plain circle on the map exchange");
    assert!(!second.items.iter().any(|item| item.symbol == CourseSymbolID::MapExchange));
    assert!(number(&second, &id(4)).is_none());
    let width = outline_path(exchange).bounding_box().expect("a box").width;
    assert!(close(width, 2.0 * subject.sizing().radius_for(ControlKind::Control).apparent, 1e-6));
}

#[test]
fn the_start_mark_sits_on_the_split_and_faces_the_next_control() {
    let subject = SplitSubject::line();
    let second = subject.layout(2);
    let triangle = item(&second, CourseSymbolID::Start, &id(2)).expect("a start triangle");
    let r = subject.sizing().radius_for(ControlKind::Start).apparent;
    let tip = first_point(Some(triangle)).expect("a tip");
    assert!(close((tip.y - 0.0).atan2(tip.x - 80.0), 30f64.atan2(20.0), 1e-6));
    assert!(close((tip.x - 80.0).hypot(tip.y), r, 1e-6));
    assert!(number(&second, &id(2)).is_none());
    let third = subject.layout(3);
    let exchange = item(&third, CourseSymbolID::MapExchange, &id(4)).expect("a map exchange");
    let triangle_tip = *vertices(outline_path(exchange)).last().and_then(|points| points.first()).expect("a triangle");
    assert!(close((triangle_tip.y - 0.0).atan2(triangle_tip.x - 160.0), PI / 2.0, 1e-6));
    assert!(number(&third, &id(4)).is_none());
}

fn texts(pairs: &[(usize, &str)]) -> HashMap<CourseControlID, String> {
    pairs.iter().map(|(index, text)| (id(*index), text.to_string())).collect()
}

#[test]
fn numbers_continue_or_restart_and_the_next_range_follows_its_own_split() {
    let mut subject = SplitSubject::line();
    let found = subject.event.split_range_number_texts(&subject.course);
    assert_eq!(found[&1], texts(&[(1, "1"), (2, "2")]));
    assert_eq!(found[&2], texts(&[(3, "3")]));
    assert_eq!(found[&3], texts(&[(5, "1"), (6, "2")]));
    subject.update(4, |control| control.split.as_mut().expect("a split").numbering = SplitNumbering::Continuing);
    subject.update(2, |control| control.split.as_mut().expect("a split").numbering = SplitNumbering::Restarting);
    let found = subject.event.split_range_number_texts(&subject.course);
    assert_eq!(found[&2], texts(&[(3, "1")]));
    assert_eq!(found[&3], texts(&[(5, "2"), (6, "3")]));
    subject.update(2, |control| control.split.as_mut().expect("a split").numbering = SplitNumbering::Continuing);
    let whole = subject.event.number_text(&subject.course);
    let mut joined: HashMap<CourseControlID, String> = HashMap::new();
    for texts in subject.event.split_range_number_texts(&subject.course).into_values() {
        for (key, text) in texts {
            joined.entry(key).or_insert(text);
        }
    }
    assert_eq!(joined, whole);
    assert_eq!(number(&subject.layout(3), &id(5)).map(|number| number.text.as_str()), Some("4"));
}

#[test]
fn repeated_controls_join_only_their_visits_inside_the_range() {
    let mut twice = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("31", ControlKind::Control, 40.0, 0.0),
            ("32", ControlKind::Control, 80.0, 0.0),
            ("33", ControlKind::Control, 120.0, 0.0),
            ("34", ControlKind::Control, 160.0, 0.0),
            ("F", ControlKind::Finish, 200.0, 0.0),
        ],
        Some(&["S", "31", "32", "31", "33", "31", "34", "F"]),
    );
    twice.split_plain(4);
    assert_eq!(twice.event.number_text(&twice.course).get(&id(1)).map(String::as_str), Some("1/3/5"));
    let found = twice.event.split_range_number_texts(&twice.course);
    assert_eq!(found[&1], texts(&[(1, "1/3"), (2, "2"), (4, "4")]));
    assert_eq!(found[&2], texts(&[(5, "5"), (6, "6")]));

    let mut on_the_mark = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("31", ControlKind::Control, 40.0, 0.0),
            ("32", ControlKind::Control, 80.0, 0.0),
            ("F", ControlKind::Finish, 120.0, 0.0),
        ],
        Some(&["S", "31", "32", "31", "F"]),
    );
    on_the_mark.split_plain(1);
    assert_eq!(on_the_mark.event.split_range_number_texts(&on_the_mark.course)[&2], texts(&[(2, "2"), (3, "3")]));
    let second = on_the_mark.layout(2);
    assert!(item(&second, CourseSymbolID::Start, &id(1)).is_some());
    assert!(item(&second, CourseSymbolID::Control, &id(3)).is_some());
    assert!(item(&second, CourseSymbolID::Start, &id(3)).is_none());
    assert_eq!(number(&second, &id(3)).map(|number| number.text.as_str()), Some("3"));
    assert_eq!(on_the_mark.event.control(&ControlID::new("31")).map(|control| control.kind), Some(ControlKind::Control));
}

#[test]
fn numbers_keep_their_whole_course_place_or_are_placed_among_the_range_only() {
    let mut subject = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("31", ControlKind::Control, 40.0, 0.0),
            ("32", ControlKind::Control, 80.0, 0.0),
            ("33", ControlKind::Control, 100.0, 30.0),
            ("F", ControlKind::Finish, 140.0, 30.0),
        ],
        Some(&["S", "31", "32", "33", "31", "F"]),
    );
    subject.update(3, |control| control.number_offset = Some(MapPoint::new(-6.0, 4.0)));
    subject.split_plain(2);
    let whole = subject.whole();
    let second = subject.layout(2);
    assert_eq!(number(&second, &id(3)).map(|number| number.center), number(&whole, &id(3)).map(|number| number.center));
    assert_eq!(number(&second, &id(3)).map(|number| number.center), Some(MapPoint::new(94.0, 34.0)));
    assert!(number(&whole, &id(4)).is_none());
    let revisit = number(&second, &id(4)).expect("a number on the revisit");
    assert_eq!(revisit.text, "4");
    let drawing = SplitRangeDrawing {
        points: subject.event.split_range_drawing(&subject.course, &subject.range(2)).points,
        number_texts: texts(&[(4, "4")]),
        number_centers: HashMap::new(),
    };
    let alone = subject.event.layout_with_drawing(&subject.course.split_range_copy(&subject.range(2)), &drawing).expect("a layout");
    assert_eq!(Some(revisit.center), number(&alone, &id(4)).map(|number| number.center));
    subject.update(4, |control| control.number_offset = Some(MapPoint::new(5.0, -5.0)));
    assert_eq!(number(&subject.layout(2), &id(4)).map(|number| number.center), Some(MapPoint::new(45.0, -5.0)));
    let first = subject.layout(1);
    assert_eq!(number(&first, &id(1)).map(|number| number.text.as_str()), Some("1"));
    assert_eq!(number(&first, &id(1)).map(|number| number.center), number(&whole, &id(1)).map(|number| number.center));
}

#[test]
fn legs_from_a_start_mark_are_cut_at_the_mark_size() {
    let subject = SplitSubject::line();
    let sizing = subject.sizing();
    let second = subject.layout(2);
    let start = first_point(leg_pieces(&second, &id(2), &id(3)).first().copied()).expect("a leg");
    assert!(close((start.x - 80.0).hypot(start.y), sizing.radius_for(ControlKind::Start).leg, 1e-3));
    let whole = subject.whole();
    let whole_start = first_point(leg_pieces(&whole, &id(2), &id(3)).first().copied()).expect("a leg");
    assert!(close(whole_start.distance(Point::new(80.0, 0.0)), sizing.radius_for(ControlKind::Control).leg, 1e-3));
    let third = subject.layout(3);
    let exchange_start = first_point(leg_pieces(&third, &id(4), &id(5)).first().copied()).expect("a leg");
    assert!(close(exchange_start.distance(Point::new(160.0, 0.0)), sizing.radius_for(ControlKind::MapExchange).leg, 1e-3));
}

#[test]
fn the_white_and_the_corridor_edge_go_around_the_start_mark_at_its_size() {
    let mut subject = SplitSubject::line();
    let mut section = MaskSection::new(MaskSectionID::new("section-0"), id(1), id(3), MaskStyle::Corridor);
    section.width = MapLength::new(2.0, LengthUnit::MapMillimetres);
    subject.course.mask = Some(CourseMask { sections: vec![section], ..CourseMask::default() });
    subject.commit();
    let sizing = subject.sizing();
    let range = subject.range(2);
    let copy = subject.course.split_range_copy(&range);
    let drawing = subject.event.split_range_drawing(&subject.course, &range);
    let mask = subject.event.mask_layout(&copy, Some(&drawing)).expect("a mask layout");
    let start = sizing.radius_for(ControlKind::Start).apparent;
    assert!(close(mask.sections[0].symbol_radii.first().copied().unwrap_or(0.0), start, 1e-6));
    assert!(mask.sections[0].half_width < start);
    let plain = subject.event.mask_layout(&copy, None).expect("a mask layout");
    assert!(close(plain.sections[0].symbol_radii.first().copied().unwrap_or(0.0), sizing.radius_for(ControlKind::Control).apparent, 1e-6));
    let second = subject.layout(2);
    let edge = second.items.iter().find(|item| matches!(item.owner, LayoutOwner::CorridorEdge(_))).expect("a corridor edge");
    let behind = dense_points(outline_path(edge))
        .into_iter()
        .filter(|p| p.y.abs() < 0.3 && p.x < 80.0 && p.x > 70.0)
        .map(|p| p.x)
        .fold(80.0, f64::min);
    assert!(close(80.0 - behind, start, 0.05), "{behind}");
}

#[test]
fn the_end_of_a_range_at_a_mid_course_start_or_map_issue_faces_the_way_it_does_on_the_whole_map() {
    for kind in [ControlKind::Start, ControlKind::MapIssue] {
        let mut subject = SplitSubject::new(
            &[
                ("S", ControlKind::Start, 0.0, 0.0),
                ("31", ControlKind::Control, 40.0, 0.0),
                ("K", kind, 80.0, 0.0),
                ("32", ControlKind::Control, 80.0, 40.0),
                ("F", ControlKind::Finish, 120.0, 40.0),
            ],
            None,
        );
        subject.split_plain(2);
        let symbol = if kind == ControlKind::Start { CourseSymbolID::Start } else { CourseSymbolID::MapIssuePoint };
        let first = subject.layout(1);
        let whole = subject.whole();
        let ended = item(&first, symbol, &id(2)).expect("the end of the first range");
        let drawn = item(&whole, symbol, &id(2)).expect("the control on the whole map");
        assert!(line_hausdorff(outline_path(ended), outline_path(drawn)) <= 1e-6, "{kind:?}");
    }
}

#[test]
fn a_mid_course_finish_ends_one_range_with_its_double_circle_and_starts_the_next_with_the_mark() {
    let mut subject = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("31", ControlKind::Control, 40.0, 0.0),
            ("F2", ControlKind::Finish, 80.0, 0.0),
            ("32", ControlKind::Control, 120.0, 0.0),
            ("F", ControlKind::Finish, 160.0, 0.0),
        ],
        None,
    );
    subject.split_plain(2);
    assert!(item(&subject.layout(1), CourseSymbolID::Finish, &id(2)).is_some());
    assert!(item(&subject.layout(2), CourseSymbolID::Start, &id(2)).is_some());
    assert!(item(&subject.layout(2), CourseSymbolID::Finish, &id(2)).is_none());
}

#[test]
fn other_ranges_neither_break_legs_nor_cut_circles() {
    let mut subject = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("31", ControlKind::Control, 100.0, 0.0),
            ("32", ControlKind::Control, 100.0, 40.0),
            ("33", ControlKind::Control, 50.0, 1.0),
            ("F", ControlKind::Finish, 50.0, 60.0),
        ],
        None,
    );
    subject.split_plain(2);
    let pieces = |layout: &CourseLayout| leg_pieces(layout, &id(0), &id(1)).iter().map(|item| vertices(outline_path(item)).len()).sum::<usize>();
    assert_eq!(pieces(&subject.whole()), 2);
    assert_eq!(pieces(&subject.layout(1)), 1);
    let mut crowded = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("31", ControlKind::Control, 40.0, 0.0),
            ("32", ControlKind::Control, 80.0, 40.0),
            ("33", ControlKind::Control, 44.0, 3.0),
            ("F", ControlKind::Finish, 80.0, 80.0),
        ],
        None,
    );
    crowded.split_plain(2);
    let whole_layout = crowded.whole();
    let first_layout = crowded.layout(1);
    let whole = item(&whole_layout, CourseSymbolID::Control, &id(1)).expect("a circle");
    let first = item(&first_layout, CourseSymbolID::Control, &id(1)).expect("a circle");
    let towards_other = Point::new(40.0 + 3.75 * 0.8, 3.75 * 0.6);
    let near = |item: &LayoutItem| dense_points(outline_path(item)).iter().any(|p| p.distance(towards_other) < 0.2);
    assert!(!near(whole));
    assert!(near(first));
}

#[test]
fn a_turned_range_layout_is_the_plain_one_turned_except_numbers() {
    let subject = SplitSubject::line();
    let pivot = MapPoint::new(120.0, 20.0);
    for degrees in [90.0, 135.0] {
        let turned = subject.event.rotated_copy(pivot, degrees);
        let rotation = SheetRotation::about(pivot.point(), degrees);
        for number in 1..=3 {
            let plain = subject.layout(number);
            let after = subject.layout_in(number, &turned);
            assert_eq!(plain.items.len(), after.items.len());
            for (a, b) in plain.items.iter().zip(&after.items) {
                if matches!(a.owner, LayoutOwner::Number(_)) {
                    continue;
                }
                let distance = line_hausdorff(&outline_path(a).transformed(&rotation), outline_path(b));
                assert!(distance <= 0.01, "{:?} {number} {degrees} {distance}", a.symbol);
            }
        }
    }
}

#[test]
fn range_lengths_add_up_to_the_course_length() {
    let subject = SplitSubject::line();
    let parts: Vec<f64> = subject.course.split_ranges().iter().map(|range| subject.event.split_range_length(range, &subject.course).millimetres).collect();
    assert!(close(parts.iter().sum::<f64>(), subject.event.length(&subject.course).millimetres, 1e-9));
    assert!(close(parts[0], 80.0, 1e-9));
}

#[test]
fn the_title_names_the_range_and_gives_its_length() {
    let mut subject = SplitSubject::line();
    let course = subject.course.clone();
    let mut sheet = PrintSheet::new(SheetID::new("sheet"), "分けて練習");
    let mut ranged = SheetWindow::new(SheetWindowID::new("window-1"), course.id.clone(), WindowShape::Circle, PaperPoint::new(160.0, 60.0));
    ranged.range = Some(SplitRangeReference { after: Some(id(2)) });
    sheet.windows = vec![SheetWindow::new(SheetWindowID::new("window-0"), course.id.clone(), WindowShape::Circle, PaperPoint::new(60.0, 60.0)), ranged];
    subject.event.sheets = vec![sheet];
    let entries = SheetTitle::entries(&subject.event, &subject.event.sheets[0]);
    assert_eq!(entries.windows.iter().map(|entry| entry.course.as_str()).collect::<Vec<_>>(), vec!["分ける", "分ける・分割範囲 2"]);
    let whole = format!("{:.2} km", subject.event.length(&course).metres / 1000.0);
    let second = format!("{:.2} km", subject.event.split_range_length(&subject.range(2), &course).metres / 1000.0);
    assert_ne!(second, whole);
    assert_eq!(entries.windows.iter().map(|entry| entry.detail.clone()).collect::<Vec<_>>(), vec![format!("{whole}・北が上"), format!("{second}・北が上")]);
}

fn white_subject(sections: &[(usize, usize)], edits: Vec<MaskEdit>) -> SplitSubject {
    let mut subject = SplitSubject::new(
        &[
            ("S", ControlKind::Start, 0.0, 0.0),
            ("31", ControlKind::Control, 40.0, 0.0),
            ("32", ControlKind::Control, 80.0, 0.0),
            ("33", ControlKind::Control, 120.0, 0.0),
            ("34", ControlKind::Control, 160.0, 0.0),
            ("35", ControlKind::Control, 200.0, 0.0),
            ("F", ControlKind::Finish, 240.0, 0.0),
        ],
        None,
    );
    subject.course.mask = Some(CourseMask {
        sections: sections
            .iter()
            .enumerate()
            .map(|(offset, (first, last))| MaskSection::new(MaskSectionID::new(format!("section-{offset}")), id(*first), id(*last), MaskStyle::Window))
            .collect(),
        edits,
        ..CourseMask::default()
    });
    subject.split_plain(3);
    subject
}

fn cut(subject: &SplitSubject, number: usize) -> Vec<String> {
    let copy = subject.course.split_range_copy(&subject.range(number));
    let short = |id: &CourseControlID| id.raw_value()[3..].to_string();
    copy.mask.map_or_else(Vec::new, |mask| {
        mask.sections.iter().map(|section| format!("{} {}-{}", section.id.raw_value(), short(&section.first), short(&section.last))).collect()
    })
}

#[test]
fn only_the_ranges_sections_whiten_and_sections_across_a_split_are_cut_there() {
    type Case<'a> = (&'a str, &'a [(usize, usize)], &'a [&'a str], &'a [&'a str]);
    let cases: [Case; 6] = [
        ("one section in each range", &[(1, 2), (4, 5)], &["section-0 1-2"], &["section-1 4-5"]),
        ("a section across the split", &[(1, 5)], &["section-0 1-3"], &["section-0 3-5"]),
        ("a section ending at the split", &[(1, 3)], &["section-0 1-3"], &[]),
        ("a section starting at the split", &[(3, 5)], &[], &["section-0 3-5"]),
        ("a single control section at the split", &[(3, 3)], &["section-0 3-3"], &["section-0 3-3"]),
        ("a single control section inside a range", &[(1, 1)], &["section-0 1-1"], &[]),
    ];
    for (name, sections, first, second) in cases {
        let subject = white_subject(sections, Vec::new());
        assert_eq!(cut(&subject, 1), first.to_vec(), "{name}");
        assert_eq!(cut(&subject, 2), second.to_vec(), "{name}");
        for number in 1..=2 {
            assert_eq!(subject.course.split_range_copy(&subject.range(number)).mask_section_problems().len(), 0, "{name}");
        }
    }
}

const WHITE_FRAME: Rect = Rect { x: -20.0, y: -60.0, width: 300.0, height: 120.0 };

#[test]
fn kept_clear_paths_and_the_whole_cover_check_stay_inside_the_range() {
    let subject = white_subject(&[(3, 6)], Vec::new());
    let first = subject.course.split_range_copy(&subject.range(1));
    assert!(subject.event.mask_layout(&first, None).is_none());
    let second = subject.course.split_range_copy(&subject.range(2));
    let layout = subject.event.mask_layout(&second, None).expect("a mask layout");
    assert!(layout.covers_whole_course);
    assert_eq!(layout.normal_legs.len(), 0);
    assert_eq!(layout.normal_controls.len(), 0);
    assert!(!subject.event.mask_layout(&subject.course, None).expect("a mask layout").covers_whole_course);
    let geometry = subject.event.mask_geometry(&second, WHITE_FRAME, None).expect("a mask geometry");
    assert!(geometry.white.contains(Point::new(40.0, 0.0), omstr_path::Fill::WINDING));
    assert!(geometry.white.contains(Point::new(20.0, 0.0), omstr_path::Fill::WINDING));
}

#[test]
fn hand_edits_stay_with_the_course_and_work_in_every_range() {
    let hole = MaskEdit {
        id: MaskEditID::new("edit-0"),
        operation: MaskEditOperation::RemoveWhite,
        shape: MaskShape::Circle { center: MapPoint::new(200.0, 30.0), radius: 8.0 },
        is_enabled: true,
    };
    let subject = white_subject(&[(3, 6)], vec![hole.clone()]);
    let second = subject.course.split_range_copy(&subject.range(2));
    let mask = second.mask.as_ref().expect("a mask");
    let original = subject.course.mask.as_ref().expect("a mask");
    assert_eq!(mask.edits, vec![hole]);
    assert_eq!(mask.white_opacity_percent, original.white_opacity_percent);
    assert_eq!(mask.keep_clear, original.keep_clear);
    let geometry = subject.event.mask_geometry(&second, WHITE_FRAME, None).expect("a mask geometry");
    assert!(!geometry.white.contains(Point::new(200.0, 30.0), omstr_path::Fill::WINDING));
    assert!(geometry.white.contains(Point::new(180.0, 30.0), omstr_path::Fill::WINDING));
}

#[test]
fn the_end_of_a_range_faces_the_next_control_beyond_it_when_that_is_not_straight_up() {
    for kind in [ControlKind::Start, ControlKind::MapIssue] {
        let mut subject = SplitSubject::new(
            &[
                ("S", ControlKind::Start, 0.0, 0.0),
                ("31", ControlKind::Control, 40.0, 0.0),
                ("K", kind, 80.0, 0.0),
                ("32", ControlKind::Control, 120.0, -30.0),
                ("F", ControlKind::Finish, 160.0, -30.0),
            ],
            None,
        );
        subject.split_plain(2);
        let symbol = if kind == ControlKind::Start { CourseSymbolID::Start } else { CourseSymbolID::MapIssuePoint };
        let first = subject.layout(1);
        let whole = subject.whole();
        let ended = item(&first, symbol, &id(2)).expect("the end of the first range");
        let drawn = item(&whole, symbol, &id(2)).expect("the control on the whole map");
        assert!(line_hausdorff(outline_path(ended), outline_path(drawn)) <= 1e-6, "{kind:?}");
    }
}
