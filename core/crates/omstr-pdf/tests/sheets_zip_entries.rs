#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/sheet_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod sheet_scenes;
use std::path::PathBuf;

use golden_scenes::japanese_library;
use omstr_model::event::CourseID;
use omstr_model::project_format::ProjectFormat;
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetWindow, SheetWindowID, WindowShape};
use omstr_pdf::sheet_pdf::SheetPdf;
use sheet_scenes::SheetScene;

const SCENE: &str = "sheet-dressed";

fn second_sheet(first: &PrintSheet) -> PrintSheet {
    let mut sheet = PrintSheet::new(SheetID::new("second-sheet"), "本番");
    sheet.paper = first.paper;
    let mut window = SheetWindow::new(SheetWindowID::new("second-window"), CourseID::new("RB"), WindowShape::Rectangle, PaperPoint::new(200.0, 100.0));
    window.rotation_degrees = 90.0;
    sheet.windows = vec![window];
    sheet
}

fn output_folder() -> Option<PathBuf> {
    std::env::var_os("OMSTR_TEST_OUT").map(|root| PathBuf::from(root).join("sheets-zip"))
}

#[test]
fn every_sheet_of_a_two_sheet_plan_is_written_on_its_own() {
    let scene = SheetScene::load(SCENE);
    let mut event = scene.event.clone();
    let second = second_sheet(&event.sheets[0]);
    event.sheets.push(second);
    let [first, second] = [&event.sheets[0], &event.sheets[1]];
    assert_ne!(first.name, second.name);
    assert_ne!(first.windows[0].course, second.windows[0].course);
    assert_ne!(first.windows[0].paper_center, second.windows[0].paper_center);
    let underlays = scene.underlays();
    let fonts = japanese_library();
    let written: Vec<(String, Vec<u8>)> = event.sheets.iter().map(|sheet| (format!("{}.pdf", sheet.name), SheetPdf::write(&event, sheet, &underlays, &fonts))).collect();
    assert_ne!(written[0].1, written[1].1);
    if let Some(folder) = output_folder() {
        std::fs::create_dir_all(&folder).expect("the output folder");
        std::fs::write(folder.join("project.json"), ProjectFormat::encode(&event).expect("an encodable plan")).expect("the plan");
        for (name, bytes) in &written {
            std::fs::write(folder.join(name), bytes).expect("a sheet PDF");
        }
    }
}
