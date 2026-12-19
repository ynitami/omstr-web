#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;

use golden_scenes::{japanese_library, scene_names, GoldenScene};
use omstr_pdf::course_map::write_sheets;

#[test]
fn every_golden_scene_writes_a_pdf_with_as_many_pages_as_swift() {
    let fonts = japanese_library();
    let out = std::env::var_os("OMSTR_PDF_OUT").map(std::path::PathBuf::from).or_else(|| std::env::var_os("OMSTR_TEST_OUT").map(|root| std::path::PathBuf::from(root).join("course-pdf/web")));
    for name in scene_names() {
        let scene = GoldenScene::load(&name);
        let sheets = scene.sheets();
        let bytes = write_sheets(&sheets, &scene.event, &scene.underlays, &name, &fonts);
        assert!(bytes.starts_with(b"%PDF-"), "{name}");
        assert_eq!(sheets.len(), scene.record["pages"].as_array().expect("pages").len(), "{name}");
        if let Some(out) = &out {
            std::fs::create_dir_all(out).expect("the output folder");
            std::fs::write(out.join(format!("{name}.pdf")), &bytes).expect("written");
        }
    }
}

#[test]
fn the_editor_scenes_write_every_course_like_the_export_menu() {
    let fonts = japanese_library();
    let Some(root) = std::env::var_os("OMSTR_TEST_OUT") else { return };
    for name in ["unmasked-ocad-insert-overview-RA", "omit-north-lines-ocad-insert"] {
        let scene = GoldenScene::load(name);
        let out = std::path::PathBuf::from(&root).join("course-pdf/web-export").join(name);
        std::fs::create_dir_all(&out).expect("the output folder");
        for (course, file) in scene.event.courses.iter().zip(omstr_pdf::export::every_course_pdf_names(&scene.event)) {
            let bytes = omstr_pdf::export::course_pdf(&scene.event, course, &scene.underlays, &fonts).expect("a PDF");
            std::fs::write(out.join(file), bytes).expect("written");
        }
    }
}

#[test]
fn every_golden_page_puts_the_paper_and_circles_where_swift_did() {
    let mut circles = 0;
    for name in scene_names() {
        let scene = GoldenScene::load(&name);
        let pages = scene.record["pages"].as_array().expect("pages");
        for (sheet, record) in scene.sheets().iter().zip(pages) {
            let course = &sheet.layout.course;
            let page = omstr_pdf::geometry::PageGeometry::of(&scene.event, course).expect("a page");
            let numbers = |key: &str| record[key].as_array().expect(key).iter().map(|value| value.as_f64().expect("a number")).collect::<Vec<f64>>();
            let close = |a: &[f64], b: &[f64], what: &str| {
                assert_eq!(a.len(), b.len(), "{name} {what}");
                for (x, y) in a.iter().zip(b) {
                    assert!((x - y).abs() < 1e-6, "{name} {what}: {a:?} {b:?}");
                }
            };
            let frame = &scene.record["frame"];
            close(&[page.paper_size.0, page.paper_size.1], &[frame["width"].as_f64().expect("a width"), frame["height"].as_f64().expect("a height")], "paper");
            let swift_paper = numbers("paperSize");
            let offset = ((swift_paper[0] - page.paper_size.0) / 2.0, (swift_paper[1] - page.paper_size.1) / 2.0);
            let to_paper = page.canonical_to_paper();
            close(&[to_paper.a, to_paper.b, to_paper.c, to_paper.d, to_paper.tx + offset.0, to_paper.ty + offset.1], &numbers("canonicalToPaper"), "canonical to paper");
            for disc in record["discs"].as_array().expect("discs") {
                let owner = disc["owner"].as_str().expect("an owner");
                let Some(id) = owner.strip_prefix("control ") else { continue };
                let control_id = id.split_once('@').map(|(control, _)| control).expect("an id written as control@serial");
                let control = scene.event.control(&omstr_model::event::ControlID::new(control_id)).unwrap_or_else(|| panic!("{name} {owner}"));
                let centre = page.paper_point(omstr_path::Point::new(control.position.x, control.position.y));
                let recorded: Vec<f64> = disc["centre"].as_array().expect("a centre").iter().map(|value| value.as_f64().expect("a number")).collect();
                close(&[centre.x + offset.0, centre.y + offset.1], &recorded, owner);
                circles += 1;
            }
        }
    }
    assert!(circles > 100, "{circles}");
}


fn first_control_circle(scene: &GoldenScene) -> (omstr_path::Point, f64, f64) {
    let sheet = &scene.sheets()[0];
    let item = sheet
        .layout
        .items
        .iter()
        .find(|item| matches!(item.owner, omstr_model::course_layout::LayoutOwner::Control(_)) && matches!(item.shape, omstr_model::course_layout::LayoutShape::Stroke(_)))
        .expect("a control circle");
    let omstr_model::course_layout::LayoutShape::Stroke(stroke) = &item.shape else { unreachable!() };
    let bounds = stroke.path.bounding_box().expect("bounds");
    let page = omstr_pdf::geometry::PageGeometry::of(&scene.event, &sheet.layout.course).expect("a page");
    let disc = scene.record["pages"][0]["discs"].as_array().expect("discs").iter().find(|disc| disc["owner"].as_str().is_some_and(|owner| owner.starts_with("control "))).expect("a recorded disc");
    (omstr_path::Point::new(bounds.mid_x(), bounds.mid_y()), bounds.width / 2.0 * page.paper_per_canonical, disc["radius"].as_f64().expect("a radius"))
}

#[test]
fn the_frame_scenes_put_a_control_where_the_print_scale_and_the_frame_centre_say() {
    for name in ["frame-a5-portrait", "frame-a5-landscape", "frame-a4-portrait", "frame-a4-landscape", "frame-a3-portrait", "frame-a3-landscape", "print-scale-4000"] {
        let scene = GoldenScene::load(name);
        let sheet = &scene.sheets()[0];
        let course = &sheet.layout.course;
        let area = course.print_area.expect("a print area");
        let paper = &scene.record["frame"];
        let (width, height) = (paper["width"].as_f64().expect("a width"), paper["height"].as_f64().expect("a height"));
        let scale = scene.event.map_scale as f64 / course.print_scale as f64;
        let (centre, _, _) = first_control_circle(&scene);
        let expected = (width / 2.0 + (centre.x - (area.min_x + area.max_x) / 2.0) * scale, height / 2.0 + (centre.y - (area.min_y + area.max_y) / 2.0) * scale);
        let page = omstr_pdf::geometry::PageGeometry::of(&scene.event, course).expect("a page");
        let found = page.paper_point(centre);
        assert!((found.x - expected.0).abs() <= 0.05 && (found.y - expected.1).abs() <= 0.05, "{name}: {found:?} {expected:?}");
        assert!(page.paper_size.0 == width && page.paper_size.1 == height, "{name}");
    }
}

#[test]
fn circles_keep_swifts_radius_when_the_print_scale_or_the_symbol_size_changes() {
    let (_, base, base_record) = first_control_circle(&GoldenScene::load("unmasked-ocad-insert-course-A"));
    for name in ["print-scale-4000", "symbol-size-150"] {
        let (_, radius, record) = first_control_circle(&GoldenScene::load(name));
        assert!((radius - base * record / base_record).abs() <= 0.05, "{name}: {radius} against {}", base * record / base_record);
        assert!((radius - base).abs() > 0.5, "{name}: {radius} {base}");
    }
}
