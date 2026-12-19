#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;

use golden_scenes::{japanese_library, GoldenScene};
use omstr_export::drawn_north_lines::DrawnNorthLinePainting;
use omstr_export::mask_painting::MaskPainting;
use omstr_model::course_mask::{LengthUnit, MapLength};
use omstr_model::event::{CourseID, Event};
use omstr_model::north_lines::{DrawnNorthLineExtent, DrawnNorthLines, NorthAngleReference, PurpleSide, RGBColor};
use omstr_model::symbol_hiding::UnderlaySymbolHiding;
use omstr_pdf::course_map::write_sheets;
use omstr_pdf::geometry::PageGeometry;
use omstr_pdf::sheets::course_sheet;

const EXTENTS: [DrawnNorthLineExtent; 4] = [DrawnNorthLineExtent::Off, DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, DrawnNorthLineExtent::WhiteArea, DrawnNorthLineExtent::WholeMap];

fn course_a() -> CourseID {
    CourseID::new("A")
}

fn masked_project(extent: DrawnNorthLineExtent, omits: bool) -> Event {
    let mut event = GoldenScene::load("drawn-white-below-true-north").event;
    event.drawn_north_lines.extent = extent;
    event.courses.iter_mut().find(|course| course.id == course_a()).expect("course A").omits_north_lines = omits;
    event
}

fn drawn(event: &Event, underlays_have_north_lines: bool) -> Option<DrawnNorthLinePainting> {
    let course = event.course(&course_a()).expect("course A");
    let page = PageGeometry::of(event, course).expect("a page");
    let mask = MaskPainting::make(event, course, page.print_area, None);
    DrawnNorthLinePainting::make(event, course, page.print_area, mask.as_ref(), underlays_have_north_lines)
}

#[test]
fn an_omitting_course_gets_no_drawn_north_lines_for_every_extent() {
    for extent in EXTENTS {
        for underlay_lines in [false, true] {
            assert!(drawn(&masked_project(extent, true), underlay_lines).is_none(), "{extent:?} {underlay_lines}");
        }
    }
}

#[test]
fn a_drawing_course_keeps_todays_drawn_north_lines() {
    let rows = [
        (DrawnNorthLineExtent::Off, false, false),
        (DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, false, true),
        (DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, true, false),
        (DrawnNorthLineExtent::WhiteArea, true, true),
        (DrawnNorthLineExtent::WholeMap, true, true),
    ];
    for (extent, underlay_lines, expected) in rows {
        assert_eq!(drawn(&masked_project(extent, false), underlay_lines).is_some(), expected, "{extent:?} {underlay_lines}");
    }
    assert!(drawn(&masked_project(DrawnNorthLineExtent::WholeMap, false), false).expect("lines").clip.is_none());
    assert!(drawn(&masked_project(DrawnNorthLineExtent::WhiteArea, false), false).expect("lines").clip.is_some());
}

#[test]
fn the_synthetic_map_has_black_and_blue_north_line_symbols() {
    let scene = GoldenScene::load("unmasked-ocad-insert-course-A");
    let mut codes: Vec<String> = scene.underlays[0].north_line_codes().into_iter().collect();
    codes.sort();
    assert_eq!(codes, ["601.0", "601.1"]);
}

#[derive(Clone, Copy, PartialEq)]
enum Variant {
    Drawing,
    Omitting,
    NorthSymbolsHiddenAndNoDrawnLines,
    NoDrawnLines,
}

const RED_STROKE: &str = "1 0 0 RG";

fn course_pdf(variant: Variant, white: bool) -> Vec<u8> {
    let scene = GoldenScene::load("unmasked-ocad-insert-course-A");
    let mut event = scene.event.clone();
    let hides = matches!(variant, Variant::NorthSymbolsHiddenAndNoDrawnLines | Variant::NoDrawnLines);
    event.drawn_north_lines = DrawnNorthLines {
        extent: if hides { DrawnNorthLineExtent::Off } else { DrawnNorthLineExtent::WholeMap },
        angle_degrees: 0.0,
        angle_reference: NorthAngleReference::MapUp,
        spacing: MapLength::new(7.0, LengthUnit::MapMillimetres),
        line_width: MapLength::new(1.0, LengthUnit::PrintMillimetres),
        color: RGBColor { red: 1.0, green: 0.0, blue: 0.0 },
        purple_side: PurpleSide::AbovePurple,
    };
    let white_mask = GoldenScene::load("masked-window-100-ocad-insert").event.course(&course_a()).and_then(|course| course.mask.clone());
    let underlay = scene.event.underlays[0].id.clone();
    let mut codes: Vec<String> = scene.underlays[0].north_line_codes().into_iter().collect();
    codes.sort();
    let course = event.courses.iter_mut().find(|course| course.id == course_a()).expect("course A");
    if white {
        course.mask = white_mask;
    }
    course.omits_north_lines = variant == Variant::Omitting;
    if variant == Variant::NorthSymbolsHiddenAndNoDrawnLines {
        course.symbol_hiding = vec![UnderlaySymbolHiding { underlay, hidden_everywhere: codes, hidden_in_white: Vec::new() }];
    }
    let course = event.course(&course_a()).expect("course A");
    write_sheets(&[course_sheet(&event, course).expect("a sheet")], &event, &scene.underlays, "A", &japanese_library())
}

fn has_red_lines(pdf: &[u8]) -> bool {
    pdf_facts::decoded_streams(pdf).iter().any(|stream| stream.contains(RED_STROKE))
}

#[test]
fn an_omitting_course_pdf_looks_like_hiding_the_north_line_symbols_without_drawn_lines() {
    for white in [false, true] {
        let omitting = course_pdf(Variant::Omitting, white);
        assert!(omitting == course_pdf(Variant::NorthSymbolsHiddenAndNoDrawnLines, white), "white {white}");
        assert!(!has_red_lines(&omitting), "white {white}");
        assert!(has_red_lines(&course_pdf(Variant::Drawing, white)), "white {white}");
        assert!(omitting != course_pdf(Variant::NoDrawnLines, white), "white {white}");
    }
}

#[test]
fn the_pdf_counts_north_line_symbols_of_any_underlay_whether_or_not_the_course_has_a_white() {
    let unmasked = GoldenScene::load("unmasked-ocad-insert-course-A");
    assert!(unmasked.event.course(&course_a()).expect("course A").mask.is_none());
    assert!(omstr_pdf::course_map::pdf_underlays_have_north_lines(&unmasked.underlays));
    let masked = GoldenScene::load("masked-window-100-ocad-insert");
    assert!(masked.event.course(&course_a()).and_then(|course| course.mask.as_ref()).is_some_and(|mask| mask.whitens()));
    assert!(omstr_pdf::course_map::pdf_underlays_have_north_lines(&masked.underlays));
    assert!(!omstr_pdf::course_map::pdf_underlays_have_north_lines(&GoldenScene::load("unmasked-image-course-A").underlays));
}
