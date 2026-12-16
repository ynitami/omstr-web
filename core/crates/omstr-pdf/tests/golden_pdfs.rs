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
