use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutOwner, LayoutShape};
use omstr_model::course_mask::{CourseMask, MapLength, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::symbology::CourseSymbolID;
use omstr_path::{Fill, LineCap, LineJoin, Point, StrokeStyle};

fn cc(index: usize) -> CourseControlID {
    CourseControlID::new(format!("cc{index}"))
}

fn window_corridor_and_normal_leg(white_opacity_percent: f64) -> CourseLayout<'static> {
    let mut event = Event::new("E", 10000);
    let xs = [40.0, 70.0, 100.0, 130.0];
    event.controls = xs
        .iter()
        .enumerate()
        .map(|(i, x)| Control::new(ControlID::new(format!("c{i}")), format!("{}", 31 + i), ControlKind::Control, MapPoint::new(*x, -100.0)))
        .collect();
    let mut course = Course::new(CourseID::new("k"), "K", 10000);
    course.elements =
        (0..xs.len()).map(|i| CourseElement::Control(CourseControl::new(cc(i), ControlID::new(format!("c{i}"))))).collect();
    course.print_area = Some(MapRect::new(0.0, -200.0, 200.0, 0.0));
    let mut window = MaskSection::new(MaskSectionID::new("section-0"), cc(0), cc(1), MaskStyle::Window);
    window.radius = MapLength::metres(30.0);
    let mut corridor = MaskSection::new(MaskSectionID::new("section-1"), cc(1), cc(2), MaskStyle::Corridor);
    corridor.width = MapLength::metres(40.0);
    course.mask = Some(CourseMask { sections: vec![window, corridor], white_opacity_percent, ..CourseMask::default() });
    event.courses = vec![course.clone()];
    event.layout(&course).expect("a layout")
}

fn edges<'a>(layout: &'a CourseLayout) -> Vec<&'a LayoutItem> {
    layout.items.iter().filter(|item| matches!(item.owner, LayoutOwner::CorridorEdge(_))).collect()
}

fn on_edge(layout: &CourseLayout, x: f64, y: f64) -> bool {
    edges(layout).iter().any(|item| match &item.shape {
        LayoutShape::Stroke(stroke) => {
            let style = StrokeStyle::new(stroke.width).cap(LineCap::Butt).join(LineJoin::Miter).miter_limit(4.0);
            stroke.path.stroked(&style).expect("a finite width").contains(Point::new(x, y), Fill::WINDING)
        }
        LayoutShape::Fill(_) => false,
    })
}

fn draws_leg(layout: &CourseLayout, from: usize, to: usize) -> bool {
    let owner = LayoutOwner::Leg { from: cc(from), to: cc(to) };
    layout.items.iter().any(|item| item.owner == owner)
}

#[test]
fn a_corridor_is_outlined_in_lower_purple_along_both_edges_of_its_white_gap() {
    let layout = window_corridor_and_normal_leg(100.0);
    assert!(!edges(&layout).is_empty());
    let course_line = layout.sizing.layer_of(CourseSymbolID::CourseLine);
    assert!(edges(&layout).iter().all(|item| item.symbol == CourseSymbolID::CourseLine && item.layer == course_line));
    assert!(on_edge(&layout, 85.0, -98.0));
    assert!(on_edge(&layout, 85.0, -102.0));
    assert!(!on_edge(&layout, 85.0, -100.0));
}

#[test]
fn the_outline_stops_where_the_neighbouring_window_is_already_visible() {
    let layout = window_corridor_and_normal_leg(100.0);
    assert!(!on_edge(&layout, 71.0, -98.0));
    assert!(on_edge(&layout, 74.0, -98.0));
}

#[test]
fn the_corridor_leg_is_not_drawn_but_can_still_be_picked() {
    let layout = window_corridor_and_normal_leg(100.0);
    assert!(!draws_leg(&layout, 1, 2));
    assert!(draws_leg(&layout, 0, 1));
    assert!(draws_leg(&layout, 2, 3));
    let picked = layout.hit(Point::new(85.0, -100.0), 0.5, |_| true).map(|item| item.owner.clone());
    assert_eq!(picked, Some(LayoutOwner::Leg { from: cc(1), to: cc(2) }));
}

#[test]
fn without_white_the_corridor_keeps_its_leg_line_and_has_no_outline() {
    let layout = window_corridor_and_normal_leg(0.0);
    assert!(edges(&layout).is_empty());
    assert!(draws_leg(&layout, 1, 2));
}
