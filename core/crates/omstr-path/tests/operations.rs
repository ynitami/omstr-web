mod support;

use omstr_path::{region, Fill, FillRule, Path, PathElement, Point, Rect};
use support::measure::Measure;
use support::{assert_close, p};

fn square(x: f64, y: f64, side: f64) -> Path {
    region::rectangle(Rect::new(x, y, side, side))
}

fn lengths(path: &Path) -> Vec<f64> {
    let mut lengths: Vec<f64> = path
        .flatten(omstr_path::DEFAULT_TOLERANCE)
        .iter()
        .map(|line| line.points.windows(2).map(|w| w[0].distance(w[1])).sum())
        .collect();
    lengths.sort_by(f64::total_cmp);
    lengths
}

fn rings(path: &Path) -> Vec<Vec<Point>> {
    path.flatten(omstr_path::DEFAULT_TOLERANCE).into_iter().map(|l| l.points).collect()
}

#[test]
fn intersection_of_two_squares_is_their_overlap() {
    let overlap = square(0.0, 0.0, 2.0).intersection(&square(1.0, 1.0, 2.0), Fill::WINDING);
    assert_close(Measure::of(&overlap).area, 1.0, 1e-9);
    assert_eq!(overlap.bounding_box(), Some(Rect::new(1.0, 1.0, 1.0, 1.0)));
}

#[test]
fn union_and_difference_of_two_squares() {
    let (a, b) = (square(0.0, 0.0, 2.0), square(1.0, 1.0, 2.0));
    assert_close(Measure::of(&a.union(&b, Fill::WINDING)).area, 7.0, 1e-9);
    assert_close(Measure::of(&a.subtracting(&b, Fill::WINDING)).area, 3.0, 1e-9);
}

#[test]
fn symmetric_difference_of_two_squares_leaves_two_pieces() {
    let xor = square(0.0, 0.0, 2.0).symmetric_difference(&square(1.0, 1.0, 2.0), Fill::WINDING);
    let m = Measure::of(&xor);
    assert_close(m.area, 6.0, 1e-9);
    assert_eq!(xor.components_separated(Fill::WINDING).len(), 2);
}

#[test]
fn the_fill_rule_decides_whether_a_nested_square_is_a_hole() {
    let mut nested = square(0.0, 0.0, 4.0);
    nested.add_path(&square(1.0, 1.0, 2.0));
    assert_eq!(nested.elements(), [square(0.0, 0.0, 4.0).elements(), square(1.0, 1.0, 2.0).elements()].concat());
    assert_close(Measure::of(&nested.normalized(Fill::WINDING)).area, 16.0, 1e-9);
    assert_close(Measure::of(&nested.normalized(Fill::EVEN_ODD)).area, 12.0, 1e-9);
    assert_eq!(Measure::of(&nested.normalized(FillRule::EvenOdd)).holes, 1);
    assert!(!nested.contains(p(2.0, 2.0), Fill::EVEN_ODD));
    assert!(nested.contains(p(2.0, 2.0), Fill::WINDING));
    assert!(nested.contains(p(0.5, 0.5), Fill::EVEN_ODD));
    assert!(!nested.contains(p(5.0, 5.0), Fill::WINDING));
}

#[test]
fn line_subtracting_keeps_the_pieces_outside_the_area() {
    let line = region::polyline(&[p(-1.0, 1.0), p(3.0, 1.0)]);
    let outside = line.line_subtracting(&square(0.0, 0.0, 2.0), Fill::WINDING);
    let got = lengths(&outside);
    assert_eq!(got.len(), 2);
    assert_close(got[0], 1.0, 1e-9);
    assert_close(got[1], 1.0, 1e-9);
    assert!(outside.elements().iter().all(|e| *e != PathElement::Close));
}

#[test]
fn line_intersection_keeps_the_piece_inside_the_area() {
    let line = region::polyline(&[p(-1.0, 1.0), p(3.0, 1.0)]);
    let inside = line.line_intersection(&square(0.0, 0.0, 2.0), Fill::WINDING);
    assert_eq!(lengths(&inside).len(), 1);
    assert_close(lengths(&inside)[0], 2.0, 1e-9);
}

#[test]
fn line_clipping_keeps_a_closed_outline_in_one_piece_across_its_start() {
    let outline = square(0.0, 0.0, 4.0);
    let right_middle = region::rectangle(Rect::new(3.0, 1.0, 2.0, 2.0));
    let outside = outline.line_subtracting(&right_middle, Fill::WINDING);
    assert_eq!(lengths(&outside).len(), 1);
    assert_close(lengths(&outside)[0], 14.0, 1e-9);
    let around_start = region::rectangle(Rect::new(-1.0, -1.0, 2.0, 2.0));
    let inside = outline.line_intersection(&around_start, Fill::WINDING);
    assert_eq!(lengths(&inside).len(), 1);
    assert_close(lengths(&inside)[0], 2.0, 1e-9);
}

#[test]
fn line_clipping_includes_the_closing_edge_of_a_closed_subpath() {
    let outline = square(0.0, 0.0, 4.0);
    let window = region::rectangle(Rect::new(-1.0, 1.0, 2.0, 2.0));
    let kept = outline.line_intersection(&window, Fill::WINDING);
    assert_eq!(lengths(&kept).len(), 1);
    assert_close(lengths(&kept)[0], 2.0, 1e-9);
    let mut open = Path::new();
    open.add_lines(&[p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0), p(0.0, 4.0)]);
    assert!(open.line_intersection(&window, Fill::WINDING).is_empty());
}

#[test]
fn has_area_is_false_for_lines_and_empty_paths() {
    assert!(square(0.0, 0.0, 1.0).has_area(Fill::WINDING));
    assert!(!region::polyline(&[p(0.0, 0.0), p(5.0, 0.0)]).has_area(Fill::WINDING));
    assert!(!Path::new().has_area(Fill::WINDING));
    let mut flat = Path::new();
    flat.add_lines(&[p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0)]).close();
    assert!(!flat.has_area(Fill::EVEN_ODD));
}

#[test]
fn components_keep_each_hole_with_its_outline() {
    let mut two = square(0.0, 0.0, 4.0);
    two.add_path(&square(1.0, 1.0, 2.0));
    two.add_path(&square(10.0, 0.0, 1.0));
    let parts = two.components_separated(Fill::EVEN_ODD);
    assert_eq!(parts.len(), 2);
    let mut ring_counts: Vec<usize> = parts.iter().map(|part| rings(part).len()).collect();
    ring_counts.sort();
    assert_eq!(ring_counts, vec![1, 2]);
}

#[test]
fn band_is_a_rectangle_along_the_segment() {
    let band = region::band(p(0.0, 0.0), p(10.0, 0.0), 1.0);
    assert_close(Measure::of(&band).area, 10.0, 1e-9);
    assert_eq!(band.bounding_box(), Some(Rect::new(0.0, -0.5, 10.0, 1.0)));
}

#[test]
fn an_unchanged_hole_keeps_its_point_list_after_another_hole_moves() {
    let white = |moving: Point| {
        region::subtract(
            &region::rectangle(Rect::new(0.0, 0.0, 100.0, 100.0)),
            &region::union(&[region::circle(moving, 10.0), region::circle(p(80.0, 80.0), 8.0)]),
        )
    };
    let still_ring = |path: &Path| {
        rings(path).into_iter().find(|ring| ring.iter().all(|q| q.distance(p(80.0, 80.0)) < 8.5)).expect("the still hole")
    };
    assert_eq!(still_ring(&white(p(30.0, 50.0))), still_ring(&white(p(33.0, 51.0))));
}

#[test]
fn bounding_box_follows_curve_extrema() {
    let circle = region::circle(p(10.0, 20.0), 5.0);
    let bounds = circle.bounding_box().expect("bounds");
    assert_close(bounds.min_x(), 5.0, 1e-9);
    assert_close(bounds.max_y(), 25.0, 1e-9);
    assert_eq!(Path::new().bounding_box(), None);
}
