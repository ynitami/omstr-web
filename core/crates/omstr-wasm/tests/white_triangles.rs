use omstr_model::project_format::ProjectFormat;
use omstr_symbolize::omstr_path::{Fill, Path, Point};
use omstr_wasm::{area_triangles, counting_ids, CanvasSession};

const GRID_STEP: f64 = 0.25;

fn inside_triangle(t: &[f32], p: Point) -> bool {
    let [ax, ay, bx, by, cx, cy] = [t[0], t[1], t[2], t[3], t[4], t[5]].map(f64::from);
    let d1 = (p.x - bx) * (ay - by) - (ax - bx) * (p.y - by);
    let d2 = (p.x - cx) * (by - cy) - (bx - cx) * (p.y - cy);
    let d3 = (p.x - ax) * (cy - ay) - (cx - ax) * (p.y - ay);
    let negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(negative && positive)
}

fn disagreements(area: &Path, fill: Fill) -> (usize, usize) {
    let triangles = area_triangles(area);
    let bounds = area.bounding_box().expect("a white with an extent");
    let (mut inside, mut differing) = (0, 0);
    let mut y = bounds.min_y() + GRID_STEP / 2.0;
    while y < bounds.max_y() {
        let mut x = bounds.min_x() + GRID_STEP / 2.0;
        while x < bounds.max_x() {
            let point = Point::new(x, y);
            let filled = area.contains(point, fill);
            let covered = triangles.chunks(6).any(|t| inside_triangle(t, point));
            inside += usize::from(filled);
            differing += usize::from(filled != covered);
            x += GRID_STEP;
        }
        y += GRID_STEP;
    }
    (inside, differing)
}

fn rectangle(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Path {
    let mut path = Path::new();
    path.add_lines(&[Point::new(min_x, min_y), Point::new(max_x, min_y), Point::new(max_x, max_y), Point::new(min_x, max_y)]);
    path.close();
    path
}

#[test]
fn two_overlapping_white_edits_are_filled_by_the_winding_rule() {
    let mut area = rectangle(0.0, 0.0, 10.0, 10.0);
    area.add_path(&rectangle(5.0, 5.0, 15.0, 15.0));
    let (inside, differing) = disagreements(&area, Fill::WINDING);
    assert_eq!(inside, 175 * 16);
    assert_eq!(differing, 0);
}

#[test]
fn the_white_of_a_window_course_with_curved_holes_is_triangulated_where_the_white_is() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-paint/hide-in-white");
    let mut event = ProjectFormat::decode(&std::fs::read(folder.join("project.json")).unwrap()).unwrap();
    for section in event.courses.iter_mut().filter_map(|course| course.mask.as_mut()).flat_map(|mask| mask.sections.iter_mut()) {
        section.radius.value /= 2.0;
    }
    let mut session = CanvasSession::open(event, counting_ids());
    session.show(Some("A".to_owned()), false);
    session.set_stage(3).unwrap();
    let white = session.canvas_white().expect("course A has a white");
    let (inside, differing) = disagreements(&white.area, Fill::WINDING);
    assert!(inside > 0);
    assert!(differing * 1000 < inside, "{differing} of {inside} grid points disagree");
}
