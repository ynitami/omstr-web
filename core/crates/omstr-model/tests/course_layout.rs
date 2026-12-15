use std::collections::HashSet;

use omstr_model::course_layout::{CourseLayout, CourseLayoutError, LayoutItem, LayoutOwner, LayoutShape};
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegGap, LegID, LegSegment,
    MarkedSpan, SpecialSymbol, SpecialSymbolID,
};
use omstr_model::primitives::MapPoint;
use omstr_model::split_ranges::SplitRangeDrawing;
use omstr_model::symbology::{CourseSymbolID, PurpleLayer};
use omstr_path::{Point, SegmentedPath};

struct Fixture {
    event: Event,
    course: Course,
}

impl Fixture {
    fn new() -> Fixture {
        Fixture { event: Event::new("Test", 10000), course: Course::new(CourseID::new("course-a"), "A", 10000) }
    }

    fn add(&mut self, code: &str, kind: ControlKind, x: f64, y: f64) -> Control {
        let control = Control::new(ControlID::new(format!("control-{code}")), code, kind, MapPoint::new(x, y));
        self.event.controls.push(control.clone());
        self.visit(&control);
        control
    }

    fn visit(&mut self, control: &Control) {
        let id = CourseControlID::new(format!("a-{}", self.course.elements.len()));
        self.course.elements.push(CourseElement::Control(CourseControl::new(id, control.id.clone())));
    }

    fn commit(&mut self) {
        self.event.courses = vec![self.course.clone()];
    }

    fn layout(&self) -> CourseLayout<'static> {
        self.event.layout(&self.course).expect("a layout")
    }
}

fn leg(from: &Control, to: &Control) -> Leg {
    Leg::new(LegID::new("leg-0"), from.id.clone(), to.id.clone())
}

fn stroke_path(item: &LayoutItem) -> Option<SegmentedPath> {
    match &item.shape {
        LayoutShape::Stroke(stroke) => SegmentedPath::from_path(&stroke.path),
        LayoutShape::Fill(_) => None,
    }
}

fn leg_pieces(layout: &CourseLayout) -> Vec<SegmentedPath> {
    layout.items.iter().filter(|item| matches!(item.owner, LayoutOwner::Leg { .. })).filter_map(stroke_path).collect()
}

fn first_with(layout: &CourseLayout, symbol: CourseSymbolID) -> LayoutItem {
    layout.items.iter().find(|item| item.symbol == symbol).cloned().expect("an item of the symbol")
}

fn stroke_box_of(item: &LayoutItem) -> omstr_path::Rect {
    match &item.shape {
        LayoutShape::Stroke(stroke) => stroke.path.bounding_box().expect("a stroke with points"),
        LayoutShape::Fill(_) => panic!("a stroke"),
    }
}

fn close(a: f64, b: f64, accuracy: f64) -> bool {
    (a - b).abs() <= accuracy
}

fn any(_: &LayoutOwner) -> bool {
    true
}

#[test]
fn legs_stop_at_the_circle_line_of_each_end() {
    let mut f = Fixture::new();
    f.add("S1", ControlKind::Start, 0.0, 0.0);
    f.add("31", ControlKind::Control, 100.0, 0.0);
    f.add("F1", ControlKind::Finish, 100.0, 100.0);
    f.commit();
    let pieces = leg_pieces(&f.layout());
    assert_eq!(pieces.len(), 2);
    assert!(close(pieces[0].start.x, 6.0 * 1.5 / 3.0_f64.sqrt(), 1e-4));
    assert!(close(pieces[0].end().x, 100.0 - 3.75, 1e-4));
    assert!(close(pieces[1].start.y, 3.75, 1e-4));
    assert!(close(pieces[1].end().y, 100.0 - 4.5, 1e-4));
}

#[test]
fn a_leg_passing_through_another_circle_of_the_course_is_cut_there() {
    let mut f = Fixture::new();
    f.add("S1", ControlKind::Start, 0.0, 0.0);
    f.add("31", ControlKind::Control, 100.0, 0.0);
    f.add("32", ControlKind::Control, 50.0, 1.0);
    f.commit();
    let first_leg: Vec<SegmentedPath> =
        leg_pieces(&f.layout()).into_iter().filter(|p| p.start.y.abs() < 1e-6 && p.end().y.abs() < 1e-6).collect();
    assert_eq!(first_leg.len(), 2);
    assert!(first_leg[0].end().x < 50.0 - 3.75);
    assert!(first_leg[1].start.x > 50.0 + 3.75);
}

#[test]
fn manual_gaps_are_measured_from_the_start_control_centre() {
    let mut f = Fixture::new();
    let s = f.add("S1", ControlKind::Start, 0.0, 0.0);
    let c = f.add("31", ControlKind::Control, 100.0, 0.0);
    f.commit();
    let mut gapped = leg(&s, &c);
    gapped.gaps = vec![LegGap { start: 40.0, length: 10.0 }];
    f.event.courses[0].legs = vec![gapped];
    let pieces = leg_pieces(&f.event.layout(&f.event.courses[0]).expect("a layout"));
    assert_eq!(pieces.len(), 2);
    assert!(close(pieces[0].end().x, 40.0, 1e-4));
    assert!(close(pieces[1].start.x, 50.0, 1e-4));
}

#[test]
fn a_bezier_leg_is_cut_where_it_leaves_the_circle() {
    let mut f = Fixture::new();
    let s = f.add("S1", ControlKind::Start, 0.0, 0.0);
    let c = f.add("31", ControlKind::Control, 100.0, 0.0);
    f.commit();
    let mut curved = leg(&s, &c);
    curved.shape =
        vec![LegSegment { control1: Some(MapPoint::new(0.0, 60.0)), control2: Some(MapPoint::new(100.0, 60.0)), bend: None }];
    f.event.courses[0].legs = vec![curved];
    let pieces = leg_pieces(&f.event.layout(&f.event.courses[0]).expect("a layout"));
    assert_eq!(pieces.len(), 1);
    assert!(close(pieces[0].start.distance(Point::ZERO), 6.0 * 1.5 / 3.0_f64.sqrt(), 1e-3));
    assert!(close(pieces[0].end().distance(Point::new(100.0, 0.0)), 3.75, 1e-3));
}

#[test]
fn start_triangle_points_to_the_first_control() {
    let mut f = Fixture::new();
    f.add("S1", ControlKind::Start, 0.0, 0.0);
    f.add("31", ControlKind::Control, 0.0, 100.0);
    f.commit();
    let triangle = first_with(&f.layout(), CourseSymbolID::Start);
    let LayoutShape::Stroke(stroke) = &triangle.shape else { panic!("a stroke") };
    assert!(close(stroke.path.bounding_box().expect("points").max_y(), 6.0 * 1.5 / 3.0_f64.sqrt(), 1e-4));
    assert!(close(stroke.width, 0.35 * 1.5, 1e-9));
}

#[test]
fn numbers_count_only_controls_and_join_repeated_visits() {
    let mut f = Fixture::new();
    f.add("S1", ControlKind::Start, 0.0, 0.0);
    let a = f.add("31", ControlKind::Control, 10.0, 0.0);
    f.add("32", ControlKind::Control, 20.0, 0.0);
    f.visit(&a);
    f.add("F1", ControlKind::Finish, 30.0, 0.0);
    f.commit();
    let texts: HashSet<String> = f.event.number_text(&f.course).into_values().collect();
    assert_eq!(texts, ["1/3".to_owned(), "2".to_owned()].into_iter().collect());
}

#[test]
fn auto_number_goes_up_right_when_nothing_is_nearby_and_manual_offset_wins() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.commit();
    let auto = f.layout().numbers.first().cloned().expect("a number");
    assert!(auto.center.x > 0.0);
    assert!(auto.center.y > 0.0);
    assert!(close(auto.digit_height, 6.0, 1e-9));

    let CourseElement::Control(only) = &mut f.course.elements[0] else { panic!("a control") };
    only.number_offset = Some(MapPoint::new(-10.0, 0.0));
    f.commit();
    assert_eq!(f.layout().numbers.first().map(|n| n.center), Some(MapPoint::new(-10.0, 0.0)));
}

#[test]
fn auto_number_avoids_the_outgoing_leg() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.add("32", ControlKind::Control, 50.0, 30.0);
    f.commit();
    let number = f.layout().numbers.first().cloned().expect("a number");
    let outgoing = SegmentedPath::straight(Point::ZERO, Point::new(50.0, 30.0));
    assert!(outgoing.nearest(number.center.point()).distance > 3.0);
}

#[test]
fn print_scale_changes_canonical_symbol_size() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.course.print_scale = 15000;
    f.commit();
    let circle = first_with(&f.layout(), CourseSymbolID::Control);
    assert!(close(stroke_box_of(&circle).width, 7.5, 1e-6));
}

#[test]
fn the_course_symbol_size_percent_shrinks_the_drawn_circle() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.course.print_scale = 4000;
    f.course.symbol_size_percent = 80;
    f.commit();
    let circle = first_with(&f.layout(), CourseSymbolID::Control);
    assert!(close(stroke_box_of(&circle).width, 6.0 * 0.8 / 2.5, 1e-6));
}

#[test]
fn an_eighty_percent_course_drawn_for_a_split_range_shrinks_the_circle_too() {
    let diameter = |percent: i64| {
        let mut f = Fixture::new();
        f.add("31", ControlKind::Control, 0.0, 0.0);
        f.course.symbol_size_percent = percent;
        f.commit();
        let layout = f.event.layout_with_drawing(&f.course, &SplitRangeDrawing::default()).expect("a layout");
        stroke_box_of(&first_with(&layout, CourseSymbolID::Control)).width
    };
    assert!(close(diameter(80) / diameter(100), 0.8, 1e-9));
}

#[test]
fn unsupported_print_scale_is_refused() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.course.print_scale = 7500;
    f.commit();
    assert_eq!(f.event.layout(&f.course).err(), Some(CourseLayoutError::UnsupportedPrintScale(7500)));
}

fn special(id: &str, symbol: CourseSymbolID, points: &[MapPoint], courses: Option<Vec<CourseID>>) -> SpecialSymbol {
    SpecialSymbol { id: SpecialSymbolID::new(id), symbol, points: points.to_vec(), angle_degrees: 0.0, courses }
}

#[test]
fn special_symbols_appear_only_on_their_courses() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.commit();
    let other = CourseID::new("course-other");
    f.event.special_symbols = vec![
        special("special-0", CourseSymbolID::FirstAidPost, &[MapPoint::new(20.0, 20.0)], None),
        special(
            "special-1",
            CourseSymbolID::OutOfBoundsArea,
            &[MapPoint::new(0.0, 0.0), MapPoint::new(10.0, 0.0), MapPoint::new(10.0, 10.0)],
            Some(vec![other]),
        ),
    ];
    let symbols: Vec<CourseSymbolID> = f.layout().items.iter().map(|item| item.symbol).collect();
    assert!(symbols.contains(&CourseSymbolID::FirstAidPost));
    assert!(!symbols.contains(&CourseSymbolID::OutOfBoundsArea));
}

#[test]
fn every_special_symbol_kind_produces_a_shape() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.commit();
    let line = [MapPoint::new(0.0, 0.0), MapPoint::new(20.0, 0.0)];
    let area = [MapPoint::new(0.0, 0.0), MapPoint::new(10.0, 0.0), MapPoint::new(10.0, 10.0)];
    let kinds: Vec<(CourseSymbolID, Vec<MapPoint>)> = vec![
        (CourseSymbolID::OutOfBoundsBoundary, line.to_vec()),
        (CourseSymbolID::OutOfBoundsArea, area.to_vec()),
        (CourseSymbolID::CrossingPoint, vec![line[0]]),
        (CourseSymbolID::OutOfBoundsRoute, line.to_vec()),
        (CourseSymbolID::FirstAidPost, vec![line[0]]),
        (CourseSymbolID::RefreshmentPoint, vec![line[0]]),
        (CourseSymbolID::TemporaryConstruction, area.to_vec()),
    ];
    f.event.special_symbols =
        kinds.iter().enumerate().map(|(k, (symbol, points))| special(&format!("special-{k}"), *symbol, points, None)).collect();
    let symbols: HashSet<CourseSymbolID> = f.layout().items.iter().map(|item| item.symbol).collect();
    assert!(kinds.iter().all(|(symbol, _)| symbols.contains(symbol)));
}

#[test]
fn circles_of_nearby_controls_are_cut_where_they_overlap() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.add("32", ControlKind::Control, 6.0, 0.0);
    f.commit();
    let circle = first_with(&f.layout(), CourseSymbolID::Control);
    assert!(stroke_box_of(&circle).max_x() < 3.75 - 0.1);
}

#[test]
fn upper_and_lower_layers_come_from_symbology() {
    let mut f = Fixture::new();
    let s = f.add("S1", ControlKind::Start, 0.0, 0.0);
    let c = f.add("31", ControlKind::Control, 100.0, 0.0);
    f.commit();
    let mut marked = leg(&s, &c);
    marked.marked_route = Some(MarkedSpan::WHOLE_LEG);
    f.event.courses[0].legs = vec![marked];
    let layout = f.event.layout(&f.course).expect("a layout");
    let upper: Vec<CourseSymbolID> = layout.items_in(PurpleLayer::Upper).iter().map(|item| item.symbol).collect();
    assert_eq!(upper, vec![CourseSymbolID::MarkedRoute]);
}

#[test]
fn a_marked_span_between_bends_is_dashed_and_the_rest_is_a_course_line() {
    let mut f = Fixture::new();
    let s = f.add("S1", ControlKind::Start, 0.0, 0.0);
    let c = f.add("31", ControlKind::Control, 100.0, 0.0);
    f.commit();
    let mut bent = leg(&s, &c);
    bent.shape = vec![
        LegSegment { bend: Some(MapPoint::new(20.0, 0.0)), ..LegSegment::default() },
        LegSegment { bend: Some(MapPoint::new(60.0, 0.0)), ..LegSegment::default() },
        LegSegment::default(),
    ];
    bent.marked_route = Some(MarkedSpan { from_bend: Some(0), to_bend: Some(1) });
    f.event.courses[0].legs = vec![bent];
    let layout = f.event.layout(&f.event.courses[0]).expect("a layout");
    let marked: Vec<SegmentedPath> =
        layout.items.iter().filter(|item| item.symbol == CourseSymbolID::MarkedRoute).filter_map(stroke_path).collect();
    assert_eq!(marked.len(), 1);
    assert!(close(marked[0].start.x, 20.0, 1e-4));
    assert!(close(marked[0].end().x, 60.0, 1e-4));
    assert_eq!(leg_pieces(&layout).len(), 3);
    assert!(close(f.event.length(&f.event.courses[0]).millimetres, 100.0, 1e-6));
}

#[test]
fn hit_testing_prefers_numbers_over_circles() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.commit();
    let layout = f.layout();
    let number = layout.numbers.first().cloned().expect("a number");
    let only = f.course.course_controls()[0].id.clone();
    assert_eq!(layout.hit(number.center.point(), 0.5, any).map(|item| &item.owner), Some(&LayoutOwner::Number(only.clone())));
    assert_eq!(layout.hit(Point::new(3.75, 0.0), 0.5, any).map(|item| &item.owner), Some(&LayoutOwner::Control(only.clone())));
    assert_eq!(layout.hit(Point::new(1.0, -1.0), 0.5, any).map(|item| &item.owner), Some(&LayoutOwner::Control(only)));
}

fn leg_half_width(item: &LayoutItem) -> f64 {
    match &item.shape {
        LayoutShape::Stroke(stroke) => stroke.width / 2.0,
        LayoutShape::Fill(_) => f64::NAN,
    }
}

#[test]
fn a_diagonal_leg_is_hit_only_near_its_line_not_across_its_bounding_box() {
    let mut f = Fixture::new();
    f.add("31", ControlKind::Control, 0.0, 0.0);
    f.add("32", ControlKind::Control, 60.0, -60.0);
    f.commit();
    let layout = f.layout();
    let controls = f.course.course_controls();
    let owner = LayoutOwner::Leg { from: controls[0].id.clone(), to: controls[1].id.clone() };
    assert_eq!(layout.hit(Point::new(30.0, -30.0), 0.5, any).map(|item| &item.owner), Some(&owner));
    assert_eq!(layout.hit(Point::new(30.3, -29.7), 0.5, any).map(|item| &item.owner), Some(&owner));
    assert!(layout.hit(Point::new(40.0, -20.0), 0.5, any).is_none());
    let item = layout.pickable_items().find(|item| item.owner == owner).expect("the leg");
    assert!(close(item.hit_distance(Point::new(40.0, -20.0)), 10.0 * 2.0_f64.sqrt() - leg_half_width(item), 0.01));
}

#[test]
fn each_course_draws_its_own_shape_of_the_same_pair() {
    let mut f = Fixture::new();
    let s = f.add("S1", ControlKind::Start, 0.0, 0.0);
    let c = f.add("31", ControlKind::Control, 100.0, 0.0);
    f.commit();
    let mut other = Course::new(CourseID::new("course-b"), "B", 10000);
    other.elements = f
        .course
        .course_controls()
        .iter()
        .enumerate()
        .map(|(k, placed)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("b-{k}")), placed.control_id.clone())))
        .collect();
    f.event.courses.push(other);
    let mut marked = leg(&s, &c);
    marked.marked_route = Some(MarkedSpan::WHOLE_LEG);
    f.event.courses[0].legs = vec![marked];
    let upper = |course: &Course| -> Vec<CourseSymbolID> {
        f.event.layout(course).expect("a layout").items_in(PurpleLayer::Upper).iter().map(|item| item.symbol).collect()
    };
    assert_eq!(upper(&f.event.courses[0]), vec![CourseSymbolID::MarkedRoute]);
    assert_eq!(upper(&f.event.courses[1]), Vec::<CourseSymbolID>::new());
}
