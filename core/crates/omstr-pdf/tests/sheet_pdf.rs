#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;
#[path = "support/zip_entries.rs"]
mod zip_entries;

use golden_scenes::{japanese_library, GoldenScene};
use omstr_model::course_splits::{CourseSplit, SplitRangeReference};
use omstr_model::event::{ControlID, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{ManualWindowFrame, PaperOrientation, PaperPoint, PaperSize, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::WindowSizing;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_pdf::export::{every_sheet_pdf_names, sheets_zip};
use omstr_pdf::sheet_pdf::SheetPdf;
use zip_entries::zip_entries;

const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;
const A3_LANDSCAPE: SheetPaper = SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Landscape };

fn synthetic() -> GoldenScene {
    GoldenScene::load("unmasked-ocad-insert-course-A")
}

fn practice_sheet(name: &str, paper: SheetPaper) -> PrintSheet {
    let mut sheet = PrintSheet::new(SheetID::new(name), name);
    sheet.paper = paper;
    sheet.draws_title = false;
    sheet.draws_cut_lines = false;
    sheet.windows = vec![SheetWindow::new(SheetWindowID::new("w-A-0"), CourseID::new("A"), WindowShape::Circle, PaperPoint::new(150.0, 105.0))];
    sheet
}

fn page_size_in_millimetres(pdf: &[u8]) -> (f64, f64) {
    assert_eq!(pdf_facts::page_count(pdf), 1);
    let boxes = pdf_facts::media_boxes(pdf);
    let [left, bottom, right, top] = boxes[0];
    ((right - left) * MILLIMETRES_PER_POINT, (top - bottom) * MILLIMETRES_PER_POINT)
}

fn assert_size(size: (f64, f64), expected: (f64, f64)) {
    assert!((size.0 - expected.0).abs() < 0.01 && (size.1 - expected.1).abs() < 0.01, "{size:?} {expected:?}");
}

#[test]
fn pages_have_the_paper_size() {
    let scene = synthetic();
    let fonts = japanese_library();
    let landscape = SheetPdf::write(&scene.event, &practice_sheet("練習", SheetPaper::A4_LANDSCAPE), &scene.underlays, &fonts);
    assert_size(page_size_in_millimetres(&landscape), (297.0, 210.0));
    let a3_portrait = SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Portrait };
    let portrait = SheetPdf::write(&scene.event, &practice_sheet("練習", a3_portrait), &scene.underlays, &fonts);
    assert_size(page_size_in_millimetres(&portrait), (297.0, 420.0));
}

#[test]
fn writing_every_sheet_puts_them_in_a_sheets_folder() {
    let scene = synthetic();
    let mut event = scene.event.clone();
    let mut slashed = PrintSheet::new(SheetID::new("slashed"), "1:2/3");
    slashed.windows = practice_sheet("練習", SheetPaper::A4_LANDSCAPE).windows;
    let mut repeated = practice_sheet("練習", SheetPaper::A4_LANDSCAPE);
    repeated.id = SheetID::new("repeated");
    event.sheets = vec![practice_sheet("練習", SheetPaper::A4_LANDSCAPE), slashed, repeated];
    let sheets: Vec<&PrintSheet> = event.sheets.iter().collect();
    assert_eq!(every_sheet_pdf_names(&sheets), ["練習.pdf", "1-2-3.pdf", "練習（2）.pdf"]);
    let zip = sheets_zip(&event, &sheets, &scene.underlays, &japanese_library()).expect("a zip");
    let entries = zip_entries(&zip);
    assert_eq!(entries.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["練習.pdf", "1-2-3.pdf", "練習（2）.pdf"]);
    for (name, pdf) in &entries {
        assert!(pdf.starts_with(b"%PDF"), "{name}");
        assert_eq!(pdf_facts::page_count(pdf), 1, "{name}");
    }
}

fn course_control(event: &Event, code: &str) -> CourseControlID {
    let course = event.course(&CourseID::new("A")).expect("course A");
    course.course_controls().into_iter().find(|control| control.control_id == ControlID::new(code)).expect("the control").id.clone()
}

fn split_course_a_at(event: &mut Event, code: &str) {
    let course = event.courses.iter_mut().find(|course| course.id == CourseID::new("A")).expect("course A");
    for element in &mut course.elements {
        if let CourseElement::Control(control) = element {
            if control.control_id == ControlID::new(code) {
                control.split = Some(CourseSplit::default());
            }
        }
    }
}

fn range_window(name: &str, x: f64, range: Option<SplitRangeReference>, manual: Option<ManualWindowFrame>) -> SheetWindow {
    let mut window = SheetWindow::new(SheetWindowID::new(name), CourseID::new("A"), WindowShape::Rectangle, PaperPoint::new(x, 148.5));
    window.manual_frame = manual;
    window.range = range;
    window
}

#[test]
fn a_fitted_range_window_is_smaller_than_the_whole_course_window() {
    let mut event = synthetic().event;
    split_course_a_at(&mut event, "33");
    let after = SplitRangeReference { after: Some(course_control(&event, "33")) };
    let mut sheet = PrintSheet::new(SheetID::new("split"), "分割");
    sheet.paper = A3_LANDSCAPE;
    sheet.draws_title = false;
    sheet.windows = vec![range_window("first", 105.0, Some(SplitRangeReference::FIRST), None), range_window("second", 315.0, Some(after), None)];
    let catalog = CourseSymbolCatalog::isom2017_2();
    let whole = event.window_layout(&range_window("whole", 105.0, None, None), 1, A3_LANDSCAPE, catalog).expect("the whole course window");
    let whole_area = whole.size.width * whole.size.height;
    let layouts = event.window_layouts(&sheet, catalog);
    assert_eq!(layouts.len(), 2);
    for layout in &layouts {
        let number = layout.range.as_ref().map(|range| range.number);
        assert_eq!(layout.sizing(), WindowSizing::Fitted, "range {number:?}");
        assert!(layout.size.width * layout.size.height < whole_area, "range {number:?}");
    }
    assert_eq!(layouts.iter().map(|layout| layout.range.as_ref().map(|range| range.number)).collect::<Vec<_>>(), [Some(1), Some(2)]);
    let manual = ManualWindowFrame { map_center: MapPoint::new(60.0, -60.0), width: 118.0, height: 118.0 };
    assert_eq!(event.window_layout(&range_window("manual", 105.0, None, Some(manual)), 1, A3_LANDSCAPE, catalog).expect("a manual window").sizing(), WindowSizing::Manual);
}
