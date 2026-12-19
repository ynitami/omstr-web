#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;

use golden_scenes::GoldenScene;
use omstr_model::event::{CourseID, Event};
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetWindow, SheetWindowID, WindowShape};
use omstr_pdf::export::{every_sheet_pdf_names, sheet_courses};
use omstr_pdf::sheets::{ExportPaths, ExportUnits};

const SYNTHETIC_PDFS: [&str; 12] = [
    "A.pdf",
    "RA.pdf",
    "variations/RA ADE.pdf",
    "variations/RA AED.pdf",
    "variations/RA BDE.pdf",
    "variations/RA BED.pdf",
    "variations/RA CDE.pdf",
    "variations/RA CED.pdf",
    "RB.pdf",
    "variations/RB A.pdf",
    "variations/RB B.pdf",
    "variations/RB C.pdf",
];

fn window(id: &str, course: &str, shape: WindowShape, x: f64) -> SheetWindow {
    SheetWindow::new(SheetWindowID::new(id), CourseID::new(course), shape, PaperPoint::new(x, 100.0))
}

fn sheet(name: &str, windows: Vec<SheetWindow>) -> PrintSheet {
    let mut sheet = PrintSheet::new(SheetID::new(name), name);
    sheet.windows = windows;
    sheet
}

fn with_sheets() -> Event {
    let mut event = GoldenScene::load("unmasked-ocad-insert-course-A").event;
    event.sheets = vec![
        sheet("Only A", vec![window("only-a", "A", WindowShape::Circle, 100.0)]),
        sheet("A/RB", vec![window("a", "A", WindowShape::Circle, 80.0), window("rb", "RB", WindowShape::Rectangle, 200.0)]),
        sheet("Empty", Vec::new()),
    ];
    event
}

fn pdf_paths(units: &ExportUnits) -> Vec<String> {
    units.courses.iter().flat_map(|unit| std::iter::once(ExportPaths::course(&unit.course)).chain(unit.variations.iter().map(ExportPaths::variation))).collect()
}

fn sheets_with_windows_of(event: &Event, course: &str) -> Vec<String> {
    event.sheets.iter().filter(|sheet| sheet_courses(event, &[sheet]).iter().any(|found| found.name == course)).map(|sheet| sheet.name.clone()).collect()
}

#[test]
fn every_sheet_is_a_unit_under_sheets_and_one_course_keeps_only_the_sheets_with_its_windows() {
    let event = with_sheets();
    let sheets: Vec<&PrintSheet> = event.sheets.iter().collect();
    assert_eq!(every_sheet_pdf_names(&sheets), ["Only A.pdf", "A-RB.pdf", "Empty.pdf"]);
    assert_eq!(pdf_paths(&ExportUnits::make(&event, None).expect("units")), SYNTHETIC_PDFS);
    assert_eq!(sheets_with_windows_of(&event, "RB"), ["A/RB"]);
    assert!(sheets_with_windows_of(&event, "RA").is_empty());
}
