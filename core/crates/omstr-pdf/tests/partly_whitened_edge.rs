#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;

use std::collections::HashMap;

use golden_scenes::{japanese_library, GoldenScene};
use omstr_export::class_label;
use omstr_model::event::{CourseID, Event};
use omstr_path::{Fill, Point, Rect};
use omstr_pdf::course_map::{label_ink, write_sheets, PdfUnderlay};
use omstr_pdf::geometry::PageGeometry;
use omstr_pdf::sheets::course_sheet;
use omstr_text::FontLibrary;

const STEP: f64 = 1.0 / 16.0;
const SIDE: f64 = 0.5;
const ROW_STEP: f64 = 0.9;

fn label_frame(event: &Event, underlays: &[PdfUnderlay], fonts: &FontLibrary) -> Option<Rect> {
    let course = event.course(&CourseID::new("A")).expect("course A");
    let sheet = course_sheet(event, course).expect("a sheet");
    let page = PageGeometry::of(event, course).expect("a page");
    let grid = label_ink(&page, &sheet.layout, underlays, &HashMap::new()).ink_grid();
    let ink = |rect: Rect| grid.ink(Some(rect));
    sheet.label.as_deref().map(|text| class_label::make(text, &sheet.layout.items, &page.label_page(), Some(&ink), None, fonts).frame().inset_by(-1.5, -1.5))
}

fn edge_points(event: &Event, overlays: &[Rect]) -> Vec<[Point; 3]> {
    let course = event.course(&CourseID::new("A")).expect("course A");
    let page = PageGeometry::of(event, course).expect("a page");
    let geometry = event.mask_geometry(course, page.print_area, None).expect("a mask");
    let controls: Vec<Point> = course.course_controls().iter().filter_map(|control| event.control(&control.control_id)).map(|control| Point::new(control.position.x, control.position.y)).collect();
    let tops = course.course_controls();
    let legs: Vec<_> = tops.iter().zip(tops.iter().skip(1)).filter_map(|(from, to)| event.leg_path(&from.control_id, &to.control_id, &course.id)).collect();
    let clear_of_purple = |p: Point| controls.iter().all(|c| (c.x - p.x).hypot(c.y - p.y) > 5.0) && legs.iter().all(|leg| leg.nearest(p).distance > 2.0);
    let clear_of_overlays = |p: Point| {
        let paper = page.paper_point(p);
        overlays.iter().all(|overlay| !overlay.contains(paper))
    };
    let is_white = |p: Point| geometry.white.contains(p, Fill::WINDING);
    let mut points = Vec::new();
    let mut y = -117.0;
    while y < -3.0 {
        let mut was_white = is_white(Point::new(3.0, y));
        let mut x = 3.0 + STEP;
        while x < 117.0 {
            let p = Point::new(x, y);
            let white = is_white(p);
            if white != was_white && clear_of_overlays(p) && clear_of_purple(p) {
                points.push([Point::new(x - SIDE, y), p, Point::new(x + SIDE, y)].map(|point| page.paper_point(point)));
            }
            was_white = white;
            x += STEP;
        }
        y += ROW_STEP;
    }
    points
}

#[test]
fn the_partly_whitened_edges_are_written_for_the_course_pdf_spec() {
    let Some(root) = std::env::var_os("OMSTR_TEST_OUT") else { return };
    let fonts = japanese_library();
    let window = GoldenScene::load("masked-window-50-ocad-insert");
    let mask = window.event.course(&CourseID::new("A")).and_then(|course| course.mask.clone()).expect("the window mask");
    let out = std::path::PathBuf::from(root).join("course-pdf/probes");
    std::fs::create_dir_all(&out).expect("the output folder");
    let mut rows = Vec::new();
    for (name, plain) in [("image", "unmasked-image-course-A"), ("ocad-insert", "unmasked-ocad-insert-course-A")] {
        let scene = GoldenScene::load(plain);
        let mut masked = scene.event.clone();
        masked.courses.iter_mut().find(|course| course.id == CourseID::new("A")).expect("course A").mask = Some(mask.clone());
        for (suffix, event) in [("plain", &scene.event), ("50", &masked)] {
            let course = event.course(&CourseID::new("A")).expect("course A");
            let bytes = write_sheets(&[course_sheet(event, course).expect("a sheet")], event, &scene.underlays, name, &fonts);
            std::fs::write(out.join(format!("edge-{name}-{suffix}.pdf")), bytes).expect("written");
        }
        let overlays: Vec<Rect> = label_frame(&masked, &scene.underlays, &fonts).into_iter().collect();
        let points = edge_points(&masked, &overlays);
        assert!(points.len() > 20, "{name}: {}", points.len());
        let listed: Vec<String> = points.iter().map(|three| format!("[{}]", three.iter().map(|p| format!("[{},{}]", p.x, p.y)).collect::<Vec<_>>().join(","))).collect();
        rows.push(format!("\"{name}\":[{}]", listed.join(",")));
    }
    std::fs::write(out.join("edges.json"), format!("{{{}}}\n", rows.join(","))).expect("written");
}
