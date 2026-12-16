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

