use omstr_export::course_painter::{course_marks, purple};
use omstr_export::mark::Blend;
use omstr_model::course_layout::{LayoutItem, LayoutOwner, LayoutShape};
use omstr_model::event::CourseControlID;
use omstr_model::symbology::{CourseSymbolID, PurpleLayer};
use omstr_symbolize::omstr_path::{Path, Point};
use omstr_text::{BundledFace, FontLibrary};
use omstr_wasm::mark_mesh;

fn square(x: f64, y: f64, side: f64) -> Path {
    let mut path = Path::new();
    path.add_lines(&[Point::new(x, y), Point::new(x + side, y), Point::new(x + side, y + side), Point::new(x, y + side)]);
    path.close();
    path
}

fn triangle_area(vertices: &[f32]) -> f64 {
    vertices
        .chunks(6)
        .map(|t| {
            let [ax, ay, bx, by, cx, cy] = [t[0], t[1], t[2], t[3], t[4], t[5]].map(f64::from);
            ((bx - ax) * (cy - ay) - (cx - ax) * (by - ay)).abs() / 2.0
        })
        .sum()
}

#[test]
fn a_number_with_overlapping_outlines_is_triangulated_by_the_winding_rule() {
    let mut doubled = square(0.0, 0.0, 4.0);
    doubled.add_path(&square(2.0, 2.0, 4.0));
    let item = LayoutItem { symbol: CourseSymbolID::ControlNumber, layer: PurpleLayer::Upper, shape: LayoutShape::Fill(doubled), owner: LayoutOwner::Number(CourseControlID::new("c")), interior: None };
    let marks = course_marks([&item], purple(), Blend::Normal);
    let mesh = mark_mesh(&marks, FontLibrary::shared_latin());
    assert!(!mesh.triangle_vertices().is_empty());
    let area = triangle_area(mesh.triangle_vertices());
    assert!((area - 28.0).abs() < 1e-3, "winding area 28, even-odd would be 24: {area}");
}

#[test]
fn every_number_glyph_is_triangulated_to_its_winding_area() {
    let fonts = FontLibrary::shared_latin();
    for text in ["0", "4", "8", "36", "100"] {
        let outline = fonts.line_outline(&fonts.layout_line(text, BundledFace::LatinRegular, 4.0), Point::new(0.0, 0.0));
        let item = LayoutItem { symbol: CourseSymbolID::ControlNumber, layer: PurpleLayer::Upper, shape: LayoutShape::Fill(outline), owner: LayoutOwner::Number(CourseControlID::new("c")), interior: None };
        let marks = course_marks([&item], purple(), Blend::Normal);
        let ink = marks[0].ink(fonts);
        let mesh = mark_mesh(&marks, fonts);
        let sampled = sampled_winding_area(&ink);
        let area = triangle_area(mesh.triangle_vertices());
        assert!(area > 0.0, "{text}");
        assert!((area - sampled).abs() <= sampled * 0.02, "{text}: triangles {area}, winding {sampled}");
    }
}

fn sampled_winding_area(ink: &Path) -> f64 {
    let bounds = ink.bounding_box().expect("ink");
    let steps = 400;
    let dx = (bounds.max_x() - bounds.min_x()) / steps as f64;
    let dy = (bounds.max_y() - bounds.min_y()) / steps as f64;
    let polygons: Vec<Vec<Point>> = ink.flatten(0.001).into_iter().map(|line| line.points).collect();
    let mut inside = 0usize;
    for i in 0..steps {
        for j in 0..steps {
            let p = Point::new(bounds.min_x() + (i as f64 + 0.5) * dx, bounds.min_y() + (j as f64 + 0.5) * dy);
            let winding: i32 = polygons.iter().map(|polygon| winding_number(polygon, p)).sum();
            if winding != 0 {
                inside += 1;
            }
        }
    }
    inside as f64 * dx * dy
}

fn winding_number(polygon: &[Point], p: Point) -> i32 {
    let mut winding = 0;
    for index in 0..polygon.len() {
        let a = polygon[index];
        let b = polygon[(index + 1) % polygon.len()];
        let cross = (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y);
        if a.y <= p.y && b.y > p.y && cross > 0.0 {
            winding += 1;
        } else if a.y > p.y && b.y <= p.y && cross < 0.0 {
            winding -= 1;
        }
    }
    winding
}
