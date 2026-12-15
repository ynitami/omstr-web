#[path = "../../omstr-model/tests/support/golden_shapes.rs"]
mod golden_shapes;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use golden_shapes::area;
use omstr_export::course_painter::{course_marks, purple};
use omstr_export::dashing::dashed;
use omstr_export::mark::{Blend, Mark, MarkShape, PaintColor, StrokeMark};
use omstr_model::course_layout::{LayoutItem, LayoutOwner, LayoutShape, LayoutStroke};
use omstr_model::event::CourseControlID;
use omstr_model::symbology::{CourseSymbolID, PurpleLayer};
use omstr_path::{Fill, FillRule, LineCap, LineJoin, Path, PathElement, Point};
use omstr_text::FontLibrary;

fn subpaths(path: &Path) -> Vec<Vec<Point>> {
    let mut found: Vec<Vec<Point>> = Vec::new();
    for element in path.elements() {
        match element {
            PathElement::MoveTo(p) => found.push(vec![*p]),
            PathElement::LineTo(p) => found.last_mut().expect("a line follows a move").push(*p),
            other => panic!("a dashed polyline holds only moves and lines, not {other:?}"),
        }
    }
    found
}

fn polyline(points: &[(f64, f64)], closed: bool) -> Path {
    let mut path = Path::new();
    path.add_lines(&points.iter().map(|(x, y)| Point::new(*x, *y)).collect::<Vec<_>>());
    if closed {
        path.close();
    }
    path
}

fn stroke_item(path: Path, width: f64, dash: Vec<f64>, clip: Option<Path>) -> LayoutItem {
    LayoutItem {
        symbol: CourseSymbolID::CourseLine,
        layer: PurpleLayer::Lower,
        shape: LayoutShape::Stroke(LayoutStroke { path, width, dash, clip }),
        owner: LayoutOwner::Control(CourseControlID::new("c")),
        interior: None,
    }
}

fn fill_item(path: Path) -> LayoutItem {
    LayoutItem { symbol: CourseSymbolID::ControlNumber, layer: PurpleLayer::Upper, shape: LayoutShape::Fill(path), owner: LayoutOwner::Number(CourseControlID::new("c")), interior: None }
}

fn ink_of(item: LayoutItem) -> Path {
    course_marks([&item], purple(), Blend::Normal)[0].ink(FontLibrary::shared_latin())
}

#[test]
fn a_dash_starts_over_at_the_head_of_each_subpath() {
    let mut two = polyline(&[(0.0, 0.0), (5.0, 0.0)], false);
    two.add_path(&polyline(&[(0.0, 5.0), (5.0, 5.0)], false));
    let pieces = subpaths(&dashed(&two, &[2.0, 1.0]));
    assert_eq!(pieces.len(), 4);
    assert_eq!(pieces[0], vec![Point::new(0.0, 0.0), Point::new(2.0, 0.0)]);
    assert_eq!(pieces[1], vec![Point::new(3.0, 0.0), Point::new(5.0, 0.0)]);
    assert_eq!(pieces[2], vec![Point::new(0.0, 5.0), Point::new(2.0, 5.0)]);
}

#[test]
fn an_odd_dash_list_repeats_so_its_lengths_alternate_between_ink_and_gap() {
    let pieces = subpaths(&dashed(&polyline(&[(0.0, 0.0), (5.0, 0.0)], false), &[2.0]));
    assert_eq!(pieces, vec![vec![Point::new(0.0, 0.0), Point::new(2.0, 0.0)], vec![Point::new(4.0, 0.0), Point::new(5.0, 0.0)]]);
}

#[test]
fn a_closed_square_dashes_round_its_corners_without_joining_its_last_dash_to_its_first() {
    let square = polyline(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], true);
    let pieces = subpaths(&dashed(&square, &[4.0, 2.0]));
    assert_eq!(pieces.len(), 7);
    assert_eq!(pieces[0], vec![Point::new(0.0, 0.0), Point::new(4.0, 0.0)]);
    assert_eq!(pieces[3], vec![Point::new(10.0, 8.0), Point::new(10.0, 10.0), Point::new(8.0, 10.0)]);
    assert_eq!(pieces[6], vec![Point::new(0.0, 4.0), Point::new(0.0, 0.0)]);

    let ink = ink_of(stroke_item(square.clone(), 1.0, vec![4.0, 2.0], None));
    assert!(ink.contains(Point::new(10.3, 10.3), Fill::WINDING), "a dash across a corner keeps its miter");
    assert!(ink.contains(Point::new(0.2, -0.3), Fill::WINDING));
    assert!(ink.contains(Point::new(-0.3, 0.2), Fill::WINDING));
    assert!(!ink.contains(Point::new(-0.3, -0.3), Fill::WINDING), "the butt ends meet at the start corner");
    let solid = ink_of(stroke_item(square, 1.0, Vec::new(), None));
    assert!(solid.contains(Point::new(-0.3, -0.3), Fill::WINDING));
}

fn sharp_corner() -> (Path, Point) {
    let angle = 15.0_f64.to_radians();
    let path = polyline(&[(0.0, 0.0), (10.0, 0.0), (10.0 - 10.0 * angle.cos(), 10.0 * angle.sin())], false);
    let half = 7.5_f64.to_radians();
    let tip = Point::new(10.0 + 3.5 * half.cos(), -3.5 * half.sin());
    (path, tip)
}

#[test]
fn a_course_line_keeps_a_fifteen_degree_miter_under_the_core_graphics_limit_of_ten() {
    assert!(1.0 / 7.5_f64.to_radians().sin() > 4.0 && 1.0 / 7.5_f64.to_radians().sin() < 10.0);
    let (path, tip) = sharp_corner();
    let ink = ink_of(stroke_item(path.clone(), 1.0, Vec::new(), None));
    assert!(ink.contains(tip, Fill::WINDING));
    let MarkShape::Stroke(stroke) = &course_marks([&stroke_item(path, 1.0, Vec::new(), None)], purple(), Blend::Normal)[0].shape else { panic!("a stroke") };
    assert_eq!((stroke.cap, stroke.join, stroke.miter_limit), (LineCap::Butt, LineJoin::Miter, 10.0));
    let map_limit = StrokeMark { miter_limit: 4.0, ..stroke.clone() };
    assert!(!map_limit.ink().contains(tip, Fill::WINDING), "the map's limit of 4 bevels the same corner");
}

#[test]
fn a_clipped_course_line_inks_only_inside_its_clip() {
    let line = polyline(&[(0.0, 0.0), (10.0, 0.0)], false);
    let clip = polyline(&[(0.0, -5.0), (5.0, -5.0), (5.0, 5.0), (0.0, 5.0)], true);
    let ink = ink_of(stroke_item(line.clone(), 1.0, Vec::new(), Some(clip)));
    assert!(ink.contains(Point::new(2.0, 0.0), Fill::WINDING));
    assert!(!ink.contains(Point::new(8.0, 0.0), Fill::WINDING));
    assert!((area(&ink) - 5.0).abs() < 1e-6);
    assert!((area(&ink_of(stroke_item(line, 1.0, Vec::new(), None))) - 10.0).abs() < 1e-6);
}

#[test]
fn a_course_fill_takes_the_winding_rule_where_its_outlines_overlap() {
    let mut doubled = polyline(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)], true);
    doubled.add_path(&polyline(&[(2.0, 2.0), (6.0, 2.0), (6.0, 6.0), (2.0, 6.0)], true));
    let ink = ink_of(fill_item(doubled.clone()));
    assert!((area(&ink) - 28.0).abs() < 1e-6, "winding fills the overlap: {}", area(&ink));
    assert!((area(&doubled.normalized(FillRule::EvenOdd)) - 24.0).abs() < 1e-6, "even-odd would leave it empty");
    let MarkShape::Fill { rule, .. } = &course_marks([&fill_item(doubled)], purple(), Blend::Normal)[0].shape else { panic!("a fill") };
    assert_eq!(*rule, FillRule::Winding);
}

#[test]
fn the_course_purple_is_the_naive_conversion_of_cmyk_35_85_0_0() {
    let color = purple();
    assert!((color.red - 0.65).abs() < 1e-12 && (color.green - 0.15).abs() < 1e-12 && (color.blue - 1.0).abs() < 1e-12);
    assert_eq!(color.alpha, 1.0);
    let mark = Mark { shape: MarkShape::Fill { path: Path::new(), rule: FillRule::Winding }, color: PaintColor::opaque(0.25, 0.5, 0.75), blend: Blend::Multiply };
    assert_eq!(mark.color, PaintColor { red: 0.25, green: 0.5, blue: 0.75, alpha: 1.0 });
}
