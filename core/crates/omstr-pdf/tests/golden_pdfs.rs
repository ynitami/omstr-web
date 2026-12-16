#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;

use golden_scenes::{japanese_library, scene_names, GoldenScene};
use omstr_pdf::course_map::write_sheets;

#[test]
fn every_golden_scene_writes_a_pdf_with_as_many_pages_as_swift() {
    let fonts = japanese_library();
    let out = std::env::var_os("OMSTR_PDF_OUT").map(std::path::PathBuf::from);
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
