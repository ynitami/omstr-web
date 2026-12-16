#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/sheet_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod sheet_scenes;

use std::path::PathBuf;

use golden_scenes::japanese_library;
use omstr_model::course_layout::{LayoutItem, LayoutOwner, LayoutShape};
use omstr_model::course_mask::{CourseMask, MapLength, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::course_splits::{CourseSplit, SplitRangeReference, SplitStartMark};
use omstr_model::event::{ControlID, CourseControlID, CourseElement, CourseID, Event, SpecialSymbol, SpecialSymbolID};
use omstr_model::primitives::MapPoint;
use omstr_model::rects::rect_applying;
use omstr_model::sheet::{ManualWindowFrame, PaperOrientation, PaperPoint, PaperSize, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{SheetMeasure, SheetWindowLayout, WindowOutline};
use omstr_model::symbol_hiding::UnderlaySymbolHiding;
use omstr_model::symbology::{CourseSymbolCatalog, CourseSymbolID};
use omstr_path::{PathElement, Point, Rect};
use omstr_pdf::course_map::PdfUnderlay;
use omstr_pdf::sheet_pdf::SheetPdf;
use omstr_text::FontLibrary;
use serde_json::{json, Value};
use sheet_scenes::{sheet_scene_names, SheetScene};

const NORTH_LINE_CROSS: MapPoint = MapPoint { x: 48.0, y: -72.0 };
const A3_PORTRAIT: SheetPaper = SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Portrait };
const A3_LANDSCAPE: SheetPaper = SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Landscape };
const WHOLE_MAP: ManualWindowFrame = ManualWindowFrame { map_center: MapPoint { x: 60.0, y: -60.0 }, width: 118.0, height: 118.0 };
const SWIFT_DEFAULT_WINDOW_DIAMETER: MapLength = MapLength::metres(75.0);
const SWIFT_DEFAULT_CORRIDOR_WIDTH: MapLength = MapLength::metres(75.0);

fn output_folder() -> Option<PathBuf> {
    std::env::var_os("OMSTR_TEST_OUT").map(|root| PathBuf::from(root).join("sheet-pdf-flows"))
}

struct Synthetic {
    event: Event,
    underlays: Vec<PdfUnderlay>,
}

impl Synthetic {
    fn load(scene: &str) -> Synthetic {
        let scene = SheetScene::load(scene);
        let underlays = scene.underlays();
        let mut event = scene.event;
        event.sheets.clear();
        Synthetic { event, underlays }
    }

    fn insert() -> Synthetic {
        Synthetic::load("sheet-circle-insert")
    }
}

struct Writer {
    fonts: FontLibrary,
    catalog: &'static CourseSymbolCatalog,
}

impl Writer {
    fn new() -> Writer {
        Writer { fonts: japanese_library(), catalog: CourseSymbolCatalog::isom2017_2() }
    }

    fn layouts<'a>(&'a self, event: &Event, sheet: &PrintSheet) -> Vec<SheetWindowLayout<'a>> {
        let layouts = event.window_layouts(sheet, self.catalog);
        assert_eq!(layouts.len(), sheet.windows.len(), "{}", sheet.name);
        layouts
    }

    fn write(&self, name: &str, synthetic: &Synthetic, event: &Event, sheet: &PrintSheet, facts: Value) {
        let pdf = SheetPdf::write(event, sheet, &synthetic.underlays, &self.fonts);
        assert!(pdf.starts_with(b"%PDF"), "{name}");
        let (width, height) = sheet.paper.millimetres();
        let windows: Vec<Value> = self.layouts(event, sheet).iter().map(|layout| window_facts(layout, sheet.draws_cut_lines)).collect();
        let record = json!({ "name": name, "paper": [width, height], "windows": windows, "facts": facts });
        if let Some(folder) = output_folder() {
            std::fs::create_dir_all(&folder).expect("the output folder");
            std::fs::write(folder.join(format!("{name}.pdf")), &pdf).expect("the PDF");
            std::fs::write(folder.join(format!("{name}.json")), serde_json::to_vec_pretty(&record).expect("json")).expect("the facts");
        }
    }
}

fn outline_facts(outline: WindowOutline) -> Value {
    match outline {
        WindowOutline::Circle { center, radius } => json!({ "kind": "circle", "centre": [center.x, center.y], "radius": radius }),
        WindowOutline::Rectangle(rect) => json!({ "kind": "rectangle", "rect": [rect.x, rect.y, rect.width, rect.height] }),
    }
}

fn window_facts(layout: &SheetWindowLayout<'_>, draws_cut_lines: bool) -> Value {
    let badge = layout.badge_center(draws_cut_lines);
    json!({
        "outline": outline_facts(layout.outline()),
        "cutLine": outline_facts(layout.cut_line_outline()),
        "badge": [badge.x, badge.y],
        "paperCentre": [layout.window.paper_center.x, layout.window.paper_center.y],
        "symbolsFit": layout.symbols_fit,
        "range": layout.range.as_ref().map(|range| range.number),
        "frameLineWidth": SheetMeasure::FRAME_LINE_WIDTH,
    })
}

fn sheet(name: &str, paper: SheetPaper, windows: Vec<SheetWindow>) -> PrintSheet {
    let mut sheet = PrintSheet::new(SheetID::new(name), name);
    sheet.paper = paper;
    sheet.draws_title = false;
    sheet.draws_cut_lines = false;
    sheet.windows = windows;
    sheet
}

fn window(course: &str, center: PaperPoint, degrees: f64, shape: WindowShape, manual: Option<ManualWindowFrame>) -> SheetWindow {
    let mut window = SheetWindow::new(SheetWindowID::new(format!("w-{course}-{degrees}")), CourseID::new(course), shape, center);
    window.rotation_degrees = degrees;
    window.manual_frame = manual;
    window
}

fn plain_window() -> SheetWindow {
    window("A", PaperPoint::new(150.0, 105.0), 0.0, WindowShape::Circle, None)
}

fn course_control(event: &Event, code: &str) -> CourseControlID {
    let course = event.course(&CourseID::new("A")).expect("course A");
    course.course_controls().into_iter().find(|control| control.control_id == ControlID::new(code)).expect("the control").id.clone()
}

fn position(event: &Event, code: &str) -> MapPoint {
    event.control(&ControlID::new(code)).expect("the control").position
}

fn middle(event: &Event, a: &str, b: &str) -> MapPoint {
    let (p, q) = (position(event, a), position(event, b));
    MapPoint::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0)
}

fn move_control(event: &mut Event, code: &str, to: MapPoint) {
    event.controls.iter_mut().find(|control| control.id == ControlID::new(code)).expect("the control").position = to;
}

fn course_a(event: &mut Event) -> &mut omstr_model::event::Course {
    event.courses.iter_mut().find(|course| course.id == CourseID::new("A")).expect("course A")
}

fn split_at(event: &mut Event, code: &str, start_mark: SplitStartMark) {
    for element in &mut course_a(event).elements {
        if let CourseElement::Control(control) = element {
            if control.control_id == ControlID::new(code) {
                control.split = Some(CourseSplit { start_mark, ..CourseSplit::default() });
            }
        }
    }
}

fn page_point(paper_height: f64, point: Point) -> [f64; 2] {
    [point.x, paper_height - point.y]
}

fn map_on_page(layout: &SheetWindowLayout<'_>, point: MapPoint) -> [f64; 2] {
    page_point(layout.paper_size.height, layout.paper_from_map.apply(point.point()))
}

fn item_path(item: &LayoutItem) -> &omstr_path::Path {
    match &item.shape {
        LayoutShape::Fill(path) => path,
        LayoutShape::Stroke(stroke) => &stroke.path,
    }
}

fn items_of<'l>(layout: &'l SheetWindowLayout<'_>, owner: &LayoutOwner) -> Vec<&'l LayoutItem> {
    layout.rotated_layout.as_ref().expect("a course layout").items.iter().filter(|item| &item.owner == owner).collect()
}

fn on_paper(layout: &SheetWindowLayout<'_>, item: &LayoutItem) -> Rect {
    rect_applying(&item_path(item).bounding_box().expect("a box"), &layout.paper_from_rotated_map)
}

fn assert_close(found: Point, expected: Point, tolerance: f64, what: &str) {
    assert!((found.x - expected.x).abs() <= tolerance && (found.y - expected.y).abs() <= tolerance, "{what}: {found:?} {expected:?}");
}

fn checks(layout: &SheetWindowLayout<'_>, spots: &[(String, MapPoint, f64, bool)]) -> Vec<Value> {
    spots.iter().map(|(what, spot, within, shown)| json!({ "what": what, "at": map_on_page(layout, *spot), "within": within, "shown": shown })).collect()
}

#[test]
fn an_unturned_circle_cuts_the_map_but_not_the_course_in_both_purple_modes() {
    let writer = Writer::new();
    for (name, scene) in [("circle-insert", "sheet-circle-insert"), ("circle-multiply", "sheet-circle-multiply")] {
        let synthetic = Synthetic::load(scene);
        let event = &synthetic.event;
        let sheet = sheet("練習", SheetPaper::A4_LANDSCAPE, vec![plain_window()]);
        let layouts = writer.layouts(event, &sheet);
        let layout = &layouts[0];
        let tops: Vec<[f64; 2]> = items_of(layout, &LayoutOwner::Control(course_control(event, "31")))
            .into_iter()
            .map(|item| {
                let found = on_paper(layout, item);
                page_point(layout.paper_size.height, Point::new(found.mid_x(), found.max_y()))
            })
            .collect();
        assert!(!tops.is_empty(), "{name}");
        writer.write(name, &synthetic, event, &sheet, json!({ "tops": tops }));
    }
}

#[test]
fn a_far_special_symbol_neither_grows_the_window_nor_prints_outside_it() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let mut event = synthetic.event.clone();
    let sheet = sheet("練習", SheetPaper::A4_LANDSCAPE, vec![plain_window()]);
    let before = writer.layouts(&event, &sheet)[0].size;
    event.special_symbols.push(SpecialSymbol {
        id: SpecialSymbolID::new("far"),
        symbol: CourseSymbolID::OutOfBoundsArea,
        points: vec![MapPoint::new(2.0, -2.0), MapPoint::new(12.0, -2.0), MapPoint::new(12.0, -10.0)],
        angle_degrees: 0.0,
        courses: None,
    });
    let after = writer.layouts(&event, &sheet);
    assert_eq!(after[0].size, before);
    assert!(!after[0].special_items().is_empty());
    writer.write("far-special", &synthetic, &event, &sheet, json!({}));
}

#[test]
fn the_course_sits_on_the_map_in_turned_fitted_and_hand_set_windows() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let mut event = synthetic.event.clone();
    move_control(&mut event, "36", NORTH_LINE_CROSS);
    let mut written = Vec::new();
    for degrees in [90.0, 135.0] {
        for (kind, manual) in [("fitted", None), ("hand", Some(ManualWindowFrame { map_center: MapPoint::new(60.0, -62.0), width: 150.0, height: 150.0 }))] {
            let name = format!("registration-{degrees}-{kind}");
            let sheet = sheet("練習", A3_PORTRAIT, vec![window("A", PaperPoint::new(150.0, 105.0), degrees, WindowShape::Circle, manual)]);
            let layouts = writer.layouts(&event, &sheet);
            let layout = &layouts[0];
            let circle = items_of(layout, &LayoutOwner::Control(course_control(&event, "36")))[0];
            let found = on_paper(layout, circle);
            let mark = layout.paper_from_map.apply(NORTH_LINE_CROSS.point());
            assert_close(Point::new(found.mid_x(), found.mid_y()), mark, 0.1, &name);
            writer.write(&name, &synthetic, &event, &sheet, json!({ "mark": page_point(layout.paper_size.height, mark), "degrees": degrees, "kind": kind }));
            written.push(name);
        }
    }
    assert_eq!(written.len(), 4);
}

#[test]
fn a_quarter_turn_puts_the_north_east_of_the_map_at_the_bottom_right() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let manual = Some(ManualWindowFrame { map_center: MapPoint::new(60.0, -60.0), width: 110.0, height: 110.0 });
    let quarter_sheet = |degrees: f64| sheet("練習", SheetPaper::A4_LANDSCAPE, vec![window("A", PaperPoint::new(150.0, 105.0), degrees, WindowShape::Rectangle, manual)]);
    let plain_layout = &writer.layouts(&synthetic.event, &quarter_sheet(0.0))[0];
    let height = plain_layout.paper_size.height;
    let swifts_green_on_the_plain_page = Point::new(150.0 + 33.0, 105.0 - 22.0);
    let north_east = plain_layout.paper_from_map.inverted().expect("an inverse").apply(Point::new(swifts_green_on_the_plain_page.x, height - swifts_green_on_the_plain_page.y));
    let north_east = MapPoint::new(north_east.x, north_east.y);
    assert!(north_east.x > 60.0 && north_east.y > -60.0, "{north_east:?}");
    for (name, degrees) in [("quarter", 90.0), ("quarter-plain", 0.0)] {
        let sheet = quarter_sheet(degrees);
        let layout = &writer.layouts(&synthetic.event, &sheet)[0];
        let at = map_on_page(layout, north_east);
        writer.write(name, &synthetic, &synthetic.event, &sheet, json!({ "degrees": degrees, "mapNorthEast": at }));
        if degrees == 90.0 {
            assert_close(Point::new(at[0], at[1]), Point::new(150.0 + 22.0, 105.0 + 33.0), 1e-6, name);
        }
    }
}

#[test]
fn course_symbols_that_no_longer_fit_a_hand_set_window_print_outside_it_without_the_map() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let manual = Some(ManualWindowFrame { map_center: MapPoint::new(60.0, -60.0), width: 40.0, height: 40.0 });
    let sheet = sheet("練習", A3_PORTRAIT, vec![window("A", PaperPoint::new(150.0, 105.0), 0.0, WindowShape::Circle, manual)]);
    let layout = &writer.layouts(&synthetic.event, &sheet)[0];
    assert!(!layout.symbols_fit);
    assert_eq!(layout.outline(), WindowOutline::Circle { center: Point::new(150.0, 105.0), radius: 20.0 });
    writer.write("overflow", &synthetic, &synthetic.event, &sheet, json!({}));
}

#[test]
fn hiding_and_white_work_inside_the_window() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let sheet = sheet("練習", SheetPaper::A4_LANDSCAPE, vec![window("A", PaperPoint::new(150.0, 105.0), 0.0, WindowShape::Rectangle, Some(WHOLE_MAP))]);
    let mut hidden = synthetic.event.clone();
    let underlay = hidden.underlays[0].id.clone();
    course_a(&mut hidden).symbol_hiding = vec![UnderlaySymbolHiding { underlay, hidden_everywhere: vec!["406.0".to_owned()], hidden_in_white: Vec::new() }];
    let swift_hidden = SheetScene::load("sheet-hidden").event;
    assert_eq!(hidden.course(&CourseID::new("A")).expect("A").symbol_hiding, swift_hidden.course(&CourseID::new("A")).expect("A").symbol_hiding);
    let swift_white = SheetScene::load("sheet-white").event;
    let swift_course = swift_white.course(&CourseID::new("A")).expect("A");
    let mut white = synthetic.event.clone();
    course_a(&mut white).mask = swift_course.mask.clone();
    course_a(&mut white).symbol_hiding = swift_course.symbol_hiding.clone();
    assert!(white.course(&CourseID::new("A")).expect("A").mask.as_ref().is_some_and(CourseMask::whitens));
    writer.write("hidden", &synthetic, &hidden, &sheet, json!({}));
    writer.write("shown", &synthetic, &synthetic.event, &sheet, json!({}));
    writer.write("white", &synthetic, &white, &sheet, json!({}));
}

#[test]
fn title_and_cut_lines_print_only_when_asked() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let windows = vec![window("A", PaperPoint::new(80.0, 110.0), 0.0, WindowShape::Circle, None)];
    let bare = sheet("練習", SheetPaper::A4_LANDSCAPE, windows.clone());
    let mut dressed = sheet("練習", SheetPaper::A4_LANDSCAPE, windows);
    dressed.draws_title = true;
    dressed.draws_cut_lines = true;
    writer.write("bare", &synthetic, &synthetic.event, &bare, json!({}));
    writer.write("dressed", &synthetic, &synthetic.event, &dressed, json!({}));
}

#[test]
fn a_window_of_a_forked_course_prints_only_the_map() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let sheet = sheet("練習", SheetPaper::A4_LANDSCAPE, vec![window("RA", PaperPoint::new(150.0, 105.0), 0.0, WindowShape::Circle, Some(WHOLE_MAP))]);
    let layout = &writer.layouts(&synthetic.event, &sheet)[0];
    assert!(!layout.draws_course);
    writer.write("forked", &synthetic, &synthetic.event, &sheet, json!({}));
}

fn range_window(name: &str, x: f64, range: Option<SplitRangeReference>, degrees: f64, manual: Option<ManualWindowFrame>) -> SheetWindow {
    let mut window = SheetWindow::new(SheetWindowID::new(name), CourseID::new("A"), WindowShape::Rectangle, PaperPoint::new(x, 148.5));
    window.rotation_degrees = degrees;
    window.manual_frame = manual;
    window.range = range;
    window
}

fn range_sheet(event: &Event, degrees: f64, manual: Option<ManualWindowFrame>) -> PrintSheet {
    let after = SplitRangeReference { after: Some(course_control(event, "33")) };
    sheet(
        "分割",
        A3_LANDSCAPE,
        vec![range_window("first", 105.0, Some(SplitRangeReference::FIRST), degrees, manual), range_window("second", 315.0, Some(after), degrees, manual)],
    )
}

#[test]
fn each_range_window_prints_its_own_range_and_none_of_the_other() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let mut event = synthetic.event.clone();
    split_at(&mut event, "33", SplitStartMark::Start);
    let sheet = range_sheet(&event, 0.0, Some(WHOLE_MAP));
    let layouts = writer.layouts(&event, &sheet);
    assert_eq!(layouts.iter().map(|layout| layout.range.as_ref().map(|range| range.number)).collect::<Vec<_>>(), [Some(1), Some(2)]);
    let controls = [("31", 0, true), ("33", 0, true), ("36", 0, false), ("32", 0, false), ("f1", 0, false), ("s1", 1, false), ("31", 1, false), ("33", 1, true), ("36", 1, true), ("32", 1, true)];
    let legs = [
        ("s1", "31", 0, true),
        ("31", "33", 0, true),
        ("36", "32", 0, false),
        ("32", "f1", 0, false),
        ("s1", "31", 1, false),
        ("31", "33", 1, false),
        ("33", "36", 1, true),
        ("36", "32", 1, true),
    ];
    let mut spots = Vec::new();
    for (code, index, shown) in controls {
        spots.extend(checks(&layouts[index], &[(format!("{code} in range {}", index + 1), position(&event, code), 4.5, shown)]));
    }
    for (a, b, index, shown) in legs {
        spots.extend(checks(&layouts[index], &[(format!("leg {a}-{b} in range {}", index + 1), middle(&event, a, b), 0.6, shown)]));
    }
    writer.write("ranges", &synthetic, &event, &sheet, json!({ "spots": spots }));
}

#[test]
fn the_second_range_starts_with_the_chosen_mark_at_the_split() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    for (name, mark, symbol) in [("mark-start", SplitStartMark::Start, CourseSymbolID::Start), ("mark-map-exchange", SplitStartMark::MapExchange, CourseSymbolID::MapExchange)] {
        let mut event = synthetic.event.clone();
        split_at(&mut event, "33", mark);
        let sheet = range_sheet(&event, 0.0, Some(WHOLE_MAP));
        let layouts = writer.layouts(&event, &sheet);
        let second = &layouts[1];
        let items = items_of(second, &LayoutOwner::Control(course_control(&event, "33")));
        assert_eq!(items.len(), 1, "{name}");
        assert_eq!(items[0].symbol, symbol, "{name}");
        let spots = checks(second, &[(format!("33 with {name}"), position(&event, "33"), 4.5, true)]);
        writer.write(name, &synthetic, &event, &sheet, json!({ "spots": spots }));
    }
}

fn corners(path: &omstr_path::Path) -> Vec<Point> {
    let mut found: Vec<Point> = Vec::new();
    for element in path.elements() {
        let (PathElement::MoveTo(point) | PathElement::LineTo(point)) = element else { continue };
        if !found.iter().any(|known| known.distance(*point) < 1e-6) {
            found.push(*point);
        }
    }
    found
}

#[test]
fn a_quarter_turned_range_window_puts_the_start_mark_on_the_map_mark() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let mut event = synthetic.event.clone();
    move_control(&mut event, "33", NORTH_LINE_CROSS);
    split_at(&mut event, "33", SplitStartMark::Start);
    for (name, manual) in [("turned-range-fitted", None), ("turned-range-hand", Some(WHOLE_MAP))] {
        let sheet = range_sheet(&event, 90.0, manual);
        let layouts = writer.layouts(&event, &sheet);
        let second = &layouts[1];
        let triangle = items_of(second, &LayoutOwner::Control(course_control(&event, "33"))).into_iter().find(|item| item.symbol == CourseSymbolID::Start).expect("a start triangle");
        let LayoutShape::Stroke(stroke) = &triangle.shape else { panic!("{name}: the triangle is not stroked") };
        let corners: Vec<Point> = corners(&stroke.path).into_iter().map(|corner| second.paper_from_rotated_map.apply(corner)).collect();
        assert_eq!(corners.len(), 3, "{name}");
        let centre = Point::new(corners.iter().map(|corner| corner.x).sum::<f64>() / 3.0, corners.iter().map(|corner| corner.y).sum::<f64>() / 3.0);
        let mark = second.paper_from_map.apply(NORTH_LINE_CROSS.point());
        assert_close(centre, mark, 0.1, name);
        writer.write(name, &synthetic, &event, &sheet, json!({ "mark": page_point(second.paper_size.height, mark) }));
    }
}

fn swift_window_section(event: &Event, first: &str, last: &str) -> MaskSection {
    let mut section = MaskSection::new(MaskSectionID::new(format!("{first}-{last}")), course_control(event, first), course_control(event, last), MaskStyle::Window);
    section.radius = MapLength::metres(SWIFT_DEFAULT_WINDOW_DIAMETER.value / 2.0);
    section.width = SWIFT_DEFAULT_CORRIDOR_WIDTH;
    section
}

#[test]
fn the_second_range_whitens_the_first_ranges_opening_when_its_own_section_covers_it() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let mut event = synthetic.event.clone();
    split_at(&mut event, "33", SplitStartMark::Start);
    let sections = vec![swift_window_section(&event, "s1", "31"), swift_window_section(&event, "33", "f1")];
    course_a(&mut event).mask = Some(CourseMask { sections, ..CourseMask::default() });
    let swift = SheetScene::load("split-white").event;
    let measures = |event: &Event| -> Vec<(CourseControlID, CourseControlID, MaskStyle, MapLength, MapLength)> {
        let mask = event.course(&CourseID::new("A")).expect("A").mask.clone().expect("a mask");
        mask.sections.into_iter().map(|section| (section.first, section.last, section.style, section.radius, section.width)).collect()
    };
    assert_eq!(measures(&event), measures(&swift));
    let sheet = range_sheet(&event, 0.0, Some(WHOLE_MAP));
    let layouts = writer.layouts(&event, &sheet);
    let spots = [position(&event, "s1"), middle(&event, "s1", "31"), MapPoint::new(47.0, -25.25), middle(&event, "31", "33")];
    let white: Vec<Value> = spots.iter().map(|spot| json!({ "what": format!("{spot:?}"), "at": map_on_page(&layouts[1], *spot), "within": 0.6 })).collect();
    writer.write("split-white", &synthetic, &event, &sheet, json!({ "white": white }));
    let whole = sheet_of_one(range_window("whole", 105.0, None, 0.0, Some(WHOLE_MAP)));
    let whole_layout = &writer.layouts(&event, &whole)[0];
    let spots = checks(whole_layout, &[("leg s1-31 in the whole course".to_owned(), middle(&event, "s1", "31"), 0.6, true)]);
    writer.write("split-white-whole", &synthetic, &event, &whole, json!({ "spots": spots }));
}

fn sheet_of_one(window: SheetWindow) -> PrintSheet {
    sheet("全体", A3_LANDSCAPE, vec![window])
}

#[test]
fn a_leg_over_another_ranges_control_stays_whole_and_that_controls_circle_stays_round() {
    let writer = Writer::new();
    let synthetic = Synthetic::insert();
    let mut event = synthetic.event.clone();
    move_control(&mut event, "32", MapPoint::new(50.0, -27.5));
    split_at(&mut event, "33", SplitStartMark::Start);
    let sheet = range_sheet(&event, 0.0, Some(WHOLE_MAP));
    let layouts = writer.layouts(&event, &sheet);
    let (from, to) = (position(&event, "31"), position(&event, "33"));
    let length = ((to.x - from.x).powi(2) + (to.y - from.y).powi(2)).sqrt();
    let mut leg = Vec::new();
    let mut t = 4.0 / length;
    while t <= 1.0 - 4.0 / length + 1e-9 {
        let spot = MapPoint::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
        leg.extend(checks(&layouts[0], &[(format!("leg at {t:.3}"), spot, 0.4, true)]));
        t += 0.5 / length;
    }
    assert!(leg.len() > 10, "{}", leg.len());
    let second = &layouts[1];
    let circle = items_of(second, &LayoutOwner::Control(course_control(&event, "32")))[0];
    let LayoutShape::Stroke(stroke) = &circle.shape else { panic!("the circle is not stroked") };
    let found = stroke.path.bounding_box().expect("a box");
    let radius = found.width / 2.0;
    let ring: Vec<Value> = (0..36)
        .map(|step| {
            let angle = f64::from(step) * std::f64::consts::PI / 18.0;
            let on_ring = second.paper_from_rotated_map.apply(Point::new(found.mid_x() + radius * angle.cos(), found.mid_y() + radius * angle.sin()));
            json!({ "what": format!("circle at {}°", step * 10), "at": page_point(second.paper_size.height, on_ring), "within": 0.3, "shown": true })
        })
        .collect();
    writer.write("crossing", &synthetic, &event, &sheet, json!({ "leg": leg, "ring": ring }));
}

#[test]
fn the_turned_window_scenes_are_written_for_the_circle_centre_check() {
    let fonts = japanese_library();
    let mut written = Vec::new();
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        let turned = scene.record["groups"].as_array().expect("groups").iter().any(|group| group == "turned-window");
        if scene.output_kind() != "sheet" || !turned {
            continue;
        }
        let id = scene.record["output"]["sheet"].as_str().expect("a sheet");
        let sheet = scene.event.sheets.iter().find(|sheet| sheet.id.raw_value() == id).expect("the sheet").clone();
        let pdf = SheetPdf::write(&scene.event, &sheet, &scene.underlays(), &fonts);
        if let Some(folder) = output_folder() {
            std::fs::create_dir_all(&folder).expect("the output folder");
            std::fs::write(folder.join(format!("turned-{name}.pdf")), &pdf).expect("the PDF");
        }
        written.push(name);
    }
    assert!(written.len() >= 8, "{written:?}");
}
