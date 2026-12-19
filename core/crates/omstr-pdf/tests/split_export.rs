#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;
#[path = "support/zip_entries.rs"]
mod zip_entries;

use golden_scenes::{japanese_library, GoldenScene};
use omstr_model::course_splits::{CourseSplit, SplitNumbering, SplitRangeReference, SplitStartMark};
use omstr_model::event::{CourseElement, CourseID, Event};
use omstr_model::project_format::ProjectFormat;
use omstr_model::sheet::{PaperOrientation, PaperPoint, PaperSize, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_pdf::course_map::{write_sheets, PdfUnderlay};
use omstr_pdf::export::{descriptions_pdf, sheets_zip, DESCRIPTIONS_PDF_NAME};
use omstr_pdf::sheets::{ExportPaths, ExportUnits};
use omstr_text::FontLibrary;
use zip_entries::zip_entries;

fn course_a() -> CourseID {
    CourseID::new("A")
}

fn split_window(name: &str, x: f64, range: SplitRangeReference) -> SheetWindow {
    let mut window = SheetWindow::new(SheetWindowID::new(name), course_a(), WindowShape::Circle, PaperPoint::new(x, 148.0));
    window.range = Some(range);
    window
}

fn splitting(event: &mut Event) {
    let course = event.courses.iter_mut().find(|course| course.id == course_a()).expect("course A");
    let mut seen = 0;
    for element in &mut course.elements {
        let CourseElement::Control(control) = element else { continue };
        seen += 1;
        if seen == 3 {
            control.split = Some(CourseSplit { start_mark: SplitStartMark::Start, numbering: SplitNumbering::Restarting });
        }
        if seen == 4 {
            control.split = Some(CourseSplit { start_mark: SplitStartMark::MapExchange, numbering: SplitNumbering::Continuing });
        }
    }
    let splits: Vec<_> = course.split_controls().into_iter().map(|control| control.id.clone()).collect();
    let mut sheet = PrintSheet::new(SheetID::new("split"), "分割");
    sheet.paper = SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Landscape };
    sheet.windows = vec![
        split_window("first", 80.0, SplitRangeReference::FIRST),
        split_window("second", 210.0, SplitRangeReference { after: Some(splits[0].clone()) }),
        split_window("third", 340.0, SplitRangeReference { after: Some(splits[1].clone()) }),
    ];
    event.sheets = vec![sheet];
}

fn saved_and_read(event: &Event) -> Event {
    ProjectFormat::decode(&ProjectFormat::encode(event).expect("encoded")).expect("decoded")
}

fn projects() -> (Event, Event, Vec<PdfUnderlay>) {
    let scene = GoldenScene::load("unmasked-ocad-insert-course-A");
    let plain = saved_and_read(&scene.event);
    let mut split = scene.event.clone();
    splitting(&mut split);
    let split = saved_and_read(&split);
    assert_eq!(split.course(&course_a()).expect("course A").split_ranges().len(), 3);
    (plain, split, scene.underlays)
}

fn course_maps(event: &Event, underlays: &[PdfUnderlay], fonts: &FontLibrary) -> Vec<(String, Vec<u8>)> {
    let units = ExportUnits::make(event, None).expect("units");
    let mut written = Vec::new();
    for unit in &units.courses {
        written.push((ExportPaths::course(&unit.course), write_sheets(std::slice::from_ref(&unit.sheet), event, underlays, &unit.course.name, fonts)));
        for sheet in &unit.variations {
            written.push((ExportPaths::variation(sheet), write_sheets(std::slice::from_ref(sheet), event, underlays, &sheet.title, fonts)));
        }
    }
    for unit in units.relays.iter().filter(|unit| !unit.pages.is_empty()) {
        let sheets: Vec<_> = unit.pages.iter().map(|page| page.sheet.clone()).collect();
        written.push((ExportPaths::relay(&unit.relay), write_sheets(&sheets, event, underlays, &unit.relay.name, fonts)));
    }
    written.push((DESCRIPTIONS_PDF_NAME.to_owned(), descriptions_pdf(event, fonts).0));
    written.sort_by(|a, b| a.0.cmp(&b.0));
    written
}

#[test]
fn course_maps_and_descriptions_do_not_change_with_splits() {
    let (plain, split, underlays) = projects();
    let fonts = japanese_library();
    let plain_maps = course_maps(&plain, &underlays, &fonts);
    let split_maps = course_maps(&split, &underlays, &fonts);
    let paths: Vec<&str> = plain_maps.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(split_maps.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>(), paths);
    assert!(paths.contains(&"A.pdf"));
    assert!(paths.contains(&"descriptions.pdf"));
    for ((path, before), (_, after)) in plain_maps.iter().zip(&split_maps) {
        assert!(before == after, "{path}");
    }
}

#[test]
fn the_sheets_folder_gets_one_sheet_with_every_range_window() {
    let (_, split, underlays) = projects();
    let sheets: Vec<&PrintSheet> = split.sheets.iter().collect();
    let zip = sheets_zip(&split, &sheets, &underlays, &japanese_library()).expect("a zip");
    let entries = zip_entries(&zip);
    assert_eq!(entries.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["分割.pdf"]);
    assert_eq!(pdf_facts::page_count(&entries[0].1), 1);
    let numbers: Vec<Option<usize>> = split.window_layouts(&split.sheets[0], CourseSymbolCatalog::isom2017_2()).iter().map(|layout| layout.range.as_ref().map(|range| range.number)).collect();
    assert_eq!(numbers, [Some(1), Some(2), Some(3)]);
}
