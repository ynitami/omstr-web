#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;

use golden_scenes::{japanese_library, GoldenScene};
use omstr_model::course_mask::{LengthUnit, MapLength};
use omstr_model::event::CourseID;
use omstr_model::north_lines::{DrawnNorthLineExtent, DrawnNorthLines, NorthAngleReference, PurpleSide, RGBColor};
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::symbol_hiding::UnderlaySymbolHiding;
use omstr_pdf::sheet_pdf::SheetPdf;

const RED_STROKE: &str = "1 0 0 RG";
const TURNS: [f64; 4] = [0.0, 90.0, 135.0, 200.0];

#[derive(Clone, Copy, PartialEq)]
enum Variant {
    Drawing,
    Omitting,
    NorthSymbolsHiddenAndNoDrawnLines,
}

fn turned_windows_sheet() -> PrintSheet {
    let mut sheet = PrintSheet::new(SheetID::new("turned"), "回す");
    sheet.paper = SheetPaper::A4_LANDSCAPE;
    sheet.draws_title = false;
    sheet.draws_cut_lines = false;
    sheet.windows = TURNS
        .iter()
        .enumerate()
        .map(|(index, degrees)| {
            let mut window = SheetWindow::new(SheetWindowID::new(format!("w{}", index + 1)), CourseID::new("A"), WindowShape::Circle, PaperPoint::new(40.0 + index as f64 * 72.0, 105.0));
            window.rotation_degrees = *degrees;
            window
        })
        .collect();
    sheet
}

fn sheet_pdf(variant: Variant) -> Vec<u8> {
    let scene = GoldenScene::load("unmasked-ocad-insert-course-A");
    let mut event = scene.event.clone();
    event.drawn_north_lines = DrawnNorthLines {
        extent: if variant == Variant::NorthSymbolsHiddenAndNoDrawnLines { DrawnNorthLineExtent::Off } else { DrawnNorthLineExtent::WholeMap },
        angle_degrees: 0.0,
        angle_reference: NorthAngleReference::MapUp,
        spacing: MapLength::new(7.0, LengthUnit::MapMillimetres),
        line_width: MapLength::new(1.0, LengthUnit::PrintMillimetres),
        color: RGBColor { red: 1.0, green: 0.0, blue: 0.0 },
        purple_side: PurpleSide::AbovePurple,
    };
    let underlay = scene.event.underlays[0].id.clone();
    let mut codes: Vec<String> = scene.underlays[0].north_line_codes().into_iter().collect();
    codes.sort();
    let course = event.courses.iter_mut().find(|course| course.id == CourseID::new("A")).expect("course A");
    course.omits_north_lines = variant == Variant::Omitting;
    if variant == Variant::NorthSymbolsHiddenAndNoDrawnLines {
        course.symbol_hiding = vec![UnderlaySymbolHiding { underlay, hidden_everywhere: codes, hidden_in_white: Vec::new() }];
    }
    SheetPdf::write(&event, &turned_windows_sheet(), &scene.underlays, &japanese_library())
}

fn has_red_lines(pdf: &[u8]) -> bool {
    pdf_facts::decoded_streams(pdf).iter().any(|stream| stream.contains(RED_STROKE))
}

#[test]
fn an_omitting_course_sheet_has_no_north_lines_in_any_turned_window() {
    let omitting = sheet_pdf(Variant::Omitting);
    assert!(omitting == sheet_pdf(Variant::NorthSymbolsHiddenAndNoDrawnLines));
    assert!(!has_red_lines(&omitting));
    assert!(has_red_lines(&sheet_pdf(Variant::Drawing)));
}
