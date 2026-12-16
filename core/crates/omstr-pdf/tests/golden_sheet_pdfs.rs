#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;
#[path = "support/sheet_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod sheet_scenes;
#[path = "../../omstr-model/tests/support/swift_number_ink.rs"]
mod swift_number_ink;
#[path = "../../omstr-model/tests/support/swift_text_measures.rs"]
mod swift_text_measures;

use golden_scenes::japanese_library;
use omstr_model::symbology::DescriptionSymbolCatalog;
use omstr_model::event::ControlID;
use omstr_model::course_layout::LayoutOwner;
use omstr_model::number_glyphs::{use_number_ink, BundledNumberInk, NumberInk};
use omstr_path::{Path, PathElement};
use std::rc::Rc;
use omstr_model::rects::rect_applying;
use omstr_model::sheet_layout::{SheetWindowLayout, WindowOutline, WindowSizing};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{AffineTransform, Point, Rect};
use omstr_pdf::course_map::{write_sheets, HiddenSceneCache, PrintedPage};
use omstr_pdf::description::{DescriptionPdf, DescriptionSymbolSheet, DescriptionTableMetrics};
use omstr_pdf::geometry::PageGeometry;
use omstr_model::sheet::PrintSheet;
use omstr_model::sheet_title::{SheetTitle, TitleMeasures};
use omstr_pdf::sheet_pdf::{SheetPainter, SheetPdf};
use omstr_pdf::surface::Surface;
use omstr_pdf::writer::{Blend, FillRule, GlyphRun, Rgb, RgbImage, Stroke};
use sheet_scenes::{sheet_scene_names, SheetScene};
use swift_number_ink::SwiftNumberInk;

#[test]
fn the_description_scenes_write_the_tables_swift_wrote() {
    let fonts = japanese_library();
    let mut written = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if scene.output_kind() != "descriptions" {
            continue;
        }
        let tables = DescriptionPdf::tables(&scene.event);
        let titles: Vec<&str> = tables.tables.iter().map(|table| table.title.as_str()).collect();
        let recorded: Vec<&str> = scene.record["tables"].as_array().expect("tables").iter().map(|table| table["title"].as_str().expect("a title")).collect();
        assert_eq!(titles, recorded, "{name}");
        for (table, record) in tables.tables.iter().zip(scene.record["tables"].as_array().expect("tables")) {
            let rows: Vec<String> = table.sheet.rows.iter().map(|row| row.summary()).collect();
            let recorded_rows: Vec<&str> = record["rows"].as_array().expect("rows").iter().map(|row| row.as_str().expect("a row")).collect();
            assert_eq!(rows, recorded_rows, "{name} {}", table.title);
            let thick: Vec<bool> = record["thick"].as_array().expect("thick").iter().map(|value| value.as_bool().expect("a flag")).collect();
            assert_eq!(table.sheet.thick_boundaries(), thick, "{name} {}", table.title);
        }
        let cell = scene.record["output"]["cell"].as_f64().expect("a cell");
        assert_eq!(cell, DescriptionTableMetrics::DEFAULT_CELL_MILLIMETRES);
        let pages = DescriptionPdf::pages(&tables.tables, cell, DescriptionPdf::A4_PORTRAIT);
        let recorded_pages = scene.record["placements"].as_array().expect("placements");
        assert_eq!(pages.len(), recorded_pages.len(), "{name}");
        for (page, recorded_page) in pages.iter().zip(recorded_pages) {
            let placed: Vec<(String, usize, usize, f64, f64)> =
                page.iter().map(|placed| (tables.tables[placed.table].title.clone(), placed.rows.start, placed.rows.end, placed.top_left.x, placed.top_left.y)).collect();
            let recorded: Vec<(String, usize, usize, f64, f64)> = recorded_page
                .as_array()
                .expect("a page")
                .iter()
                .map(|placed| {
                    let rows = placed["rows"].as_array().expect("rows");
                    let top_left = placed["topLeft"].as_array().expect("a corner");
                    (
                        placed["table"].as_str().expect("a title").to_owned(),
                        rows[0].as_u64().expect("a row") as usize,
                        rows[1].as_u64().expect("a row") as usize,
                        top_left[0].as_f64().expect("x"),
                        top_left[1].as_f64().expect("y"),
                    )
                })
                .collect();
            assert_eq!(placed, recorded, "{name}");
        }
        let (bytes, notices) = DescriptionPdf::write(&scene.event, cell, &fonts);
        let recorded_notices: Vec<&str> = scene.record["notices"].as_array().expect("notices").iter().map(|notice| notice.as_str().expect("a notice")).collect();
        assert_eq!(notices.iter().map(|notice| notice.message()).collect::<Vec<_>>(), recorded_notices, "{name}");
        scene.write_web_pdf(&bytes);
        written += 1;
    }
    assert_eq!(written, 2);
}

#[test]
fn the_symbol_sheet_puts_every_symbol_where_swift_did() {
    let scene = SheetScene::load("description-symbols");
    let catalog = DescriptionSymbolCatalog::control_descriptions_2024();
    let cell = scene.record["output"]["cell"].as_f64().expect("a cell");
    assert_eq!(cell, DescriptionSymbolSheet::CELL);
    let slots = DescriptionSymbolSheet::slots(catalog, cell);
    let recorded = scene.record["symbols"].as_array().expect("symbols");
    assert_eq!(slots.len(), recorded.len());
    assert_eq!(slots.len(), catalog.symbols.len());
    for (slot, record) in slots.iter().zip(recorded) {
        let id = &catalog.symbols[slot.symbol].id;
        assert_eq!(id, record["id"].as_str().expect("an id"));
        assert_eq!(slot.page as u64, record["page"].as_u64().expect("a page"), "{id}");
        let frame: Vec<f64> = record["box"].as_array().expect("a box").iter().map(|value| value.as_f64().expect("a number")).collect();
        let ours = [slot.frame.x, slot.frame.y, slot.frame.width, slot.frame.height];
        for (a, b) in ours.iter().zip(&frame) {
            assert!((a - b).abs() < 1e-9, "{id}: {ours:?} {frame:?}");
        }
    }
    let pages = slots.last().map_or(0, |slot| slot.page + 1);
    assert_eq!(pages, scene.record["pages"].as_array().expect("pages").len());
    scene.write_web_pdf(&DescriptionSymbolSheet::write(catalog, cell, &japanese_library()));
}

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().expect("numbers").iter().map(|number| number.as_f64().expect("a number")).collect()
}

fn assert_near(ours: &[f64], swift: &[f64], tolerance: f64, what: &str) {
    assert_eq!(ours.len(), swift.len(), "{what}");
    for (a, b) in ours.iter().zip(swift) {
        assert!((a - b).abs() <= tolerance, "{what}: {ours:?} {swift:?}");
    }
}

#[test]
fn the_map_table_scenes_paste_the_table_where_swift_did_and_keep_the_label_clear() {
    let fonts = japanese_library();
    let mut checked = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if !scene.record["groups"].as_array().expect("groups").iter().any(|group| group == "map-table") {
            continue;
        }
        let underlays = scene.underlays();
        let sheets = scene.map_sheets();
        let hiding = HiddenSceneCache::new(&underlays);
        let pages = scene.record["pages"].as_array().expect("pages");
        assert_eq!(sheets.len(), pages.len(), "{name}");
        for (sheet, record) in sheets.iter().zip(pages) {
            let geometry = PageGeometry::of(&scene.event, &sheet.layout.course).expect("a page");
            let a5_on_swifts_a4 = scene.record["groups"].as_array().expect("groups").iter().any(|group| group.as_str().is_some_and(|group| group.starts_with("frame-a5")));
            let swift_paper = if a5_on_swifts_a4 { numbers(&record["printAreaOnPaper"])[2..].to_vec() } else { numbers(&record["paperSize"]) };
            assert_near(&[geometry.paper_size.0, geometry.paper_size.1], &swift_paper, 1e-9, &name);
            let origin = if a5_on_swifts_a4 { numbers(&record["printAreaOnPaper"])[..2].to_vec() } else { vec![0.0, 0.0] };
            let on_our_paper = |values: Vec<f64>| -> Vec<f64> { values.iter().enumerate().map(|(index, value)| if index < 2 { value - origin[index] } else { *value }).collect() };
            let printed = PrintedPage::make(sheet, &scene.event, geometry, &underlays, &hiding, &fonts);
            let descriptions = printed.descriptions.as_ref().expect("a pasted table");
            let swift = &record["descriptions"];
            assert_eq!(descriptions.cell, swift["cell"].as_f64().expect("a cell"), "{name}");
            assert_near(&[descriptions.top_left.x, descriptions.top_left.y], &on_our_paper(numbers(&swift["topLeft"])), 0.05, &name);
            let frame = descriptions.frame().expect("a frame");
            assert_near(&[frame.x, frame.y, frame.width, frame.height], &on_our_paper(numbers(&swift["frame"])), 0.05, &name);
            let rows: Vec<String> = descriptions.sheet.rows.iter().map(|row| row.summary()).collect();
            let swift_rows: Vec<&str> = swift["rows"].as_array().expect("rows").iter().map(|row| row.as_str().expect("a row")).collect();
            assert_eq!(rows, swift_rows, "{name}");
            let pieces: Vec<Vec<f64>> = descriptions.pieces.iter().map(|piece| vec![piece.rows.start as f64, piece.rows.end as f64, piece.top_left.x, piece.top_left.y]).collect();
            let swift_pieces: Vec<Vec<f64>> = swift["pieces"]
                .as_array()
                .expect("pieces")
                .iter()
                .map(|piece| [numbers(&piece["rows"]), on_our_paper(numbers(&piece["topLeft"]))].concat())
                .collect();
            assert_eq!(pieces.len(), swift_pieces.len(), "{name}");
            for (ours, theirs) in pieces.iter().zip(&swift_pieces) {
                assert_near(ours, theirs, 0.05, &name);
            }
            match (&printed.label, record.get("label").filter(|label| !label.is_null())) {
                (Some(label), Some(swift_label)) => {
                    assert_eq!(label.text, swift_label["text"].as_str().expect("a text"), "{name}");
                    let swift_origin = on_our_paper(numbers(&swift_label["origin"]));
                    let swift_size = numbers(&swift_label["size"]);
                    let corner_of_the_label_box_both_versions_anchor = |x: f64, y: f64, width: f64, height: f64| {
                        let left = if x + width / 2.0 < geometry.paper_size.0 / 2.0 { x } else { x + width };
                        let edge = if y + height / 2.0 < geometry.paper_size.1 / 2.0 { y } else { y + height };
                        [left, edge]
                    };
                    assert_near(
                        &corner_of_the_label_box_both_versions_anchor(label.origin.x, label.origin.y, label.size.width, label.size.height),
                        &corner_of_the_label_box_both_versions_anchor(swift_origin[0], swift_origin[1], swift_size[0], swift_size[1]),
                        0.05,
                        &name,
                    );
                    let label_rect = Rect::new(label.origin.x, label.origin.y, label.size.width, label.size.height);
                    let overlap_width = label_rect.max_x().min(frame.max_x()) - label_rect.min_x().max(frame.min_x());
                    let overlap_height = label_rect.max_y().min(frame.max_y()) - label_rect.min_y().max(frame.min_y());
                    assert!(overlap_width <= 1e-9 || overlap_height <= 1e-9, "{name}: the label overlaps the table");
                }
                (None, None) => {}
                (ours, theirs) => panic!("{name}: label {ours:?} against {theirs:?}"),
            }
            checked += 1;
        }
    }
    assert!(checked >= 7, "{checked}");
}

fn transform_numbers(transform: &AffineTransform) -> [f64; 6] {
    [transform.a, transform.b, transform.c, transform.d, transform.tx, transform.ty]
}

fn turned_by_hand(point: Point, map_center: Point, degrees: f64, paper_per_map: f64, paper_center_from_top: Point, paper_height: f64) -> Point {
    let radians = degrees.to_radians();
    let (dx, dy) = (point.x - map_center.x, point.y - map_center.y);
    let turned = Point::new(radians.cos() * dx + radians.sin() * dy, -radians.sin() * dx + radians.cos() * dy);
    Point::new(paper_center_from_top.x + paper_per_map * turned.x, paper_height - paper_center_from_top.y + paper_per_map * turned.y)
}

fn number_centre_spread(layout: &SheetWindowLayout<'_>, swift: &serde_json::Value, what: &str) -> f64 {
    let ours: Vec<Rect> = layout
        .rotated_layout
        .iter()
        .flat_map(|rotated| rotated.items.iter())
        .filter(|item| matches!(item.owner, LayoutOwner::Number(_)))
        .map(|item| rect_applying(&item.bounding_box().expect("a number box"), &layout.paper_from_rotated_map))
        .collect();
    let theirs: Vec<Vec<f64>> = swift["numbers"].as_array().expect("numbers").iter().map(|number| numbers(&number["box"])).collect();
    assert_eq!(ours.len(), theirs.len(), "{what} numbers");
    ours.iter()
        .zip(&theirs)
        .map(|(ours, theirs)| Point::new(ours.mid_x(), ours.mid_y()).distance(Point::new(theirs[0] + theirs[2] / 2.0, theirs[1] + theirs[3] / 2.0)))
        .fold(0.0, f64::max)
}

fn item_boxes_on_the_turned_map(layout: &SheetWindowLayout<'_>) -> Vec<(bool, Rect)> {
    layout
        .enclosed_items()
        .iter()
        .map(|item| (matches!(item.owner, LayoutOwner::Number(_)), item.bounding_box().expect("a box")))
        .collect()
}

struct BundledShapesInSwiftsBoxes {
    swift: Rc<dyn NumberInk>,
}

impl BundledShapesInSwiftsBoxes {
    fn shared() -> Rc<dyn NumberInk> {
        Rc::new(BundledShapesInSwiftsBoxes { swift: SwiftNumberInk::from_golden() })
    }
}

fn subpath_boxes(path: &Path) -> Vec<Rect> {
    let mut pieces: Vec<Vec<PathElement>> = Vec::new();
    for element in path.elements() {
        if matches!(element, PathElement::MoveTo(_)) {
            pieces.push(Vec::new());
        }
        pieces.last_mut().expect("a path that starts with a move").push(*element);
    }
    pieces.into_iter().map(|piece| Path::from_elements(piece).bounding_box().expect("a box")).collect()
}

impl NumberInk for BundledShapesInSwiftsBoxes {
    fn number_path(&self, text: &str, digit_height: f64, center: Point) -> Path {
        let boxes = subpath_boxes(&self.swift.number_path(text, digit_height, center));
        let mut path = Path::new();
        for (character, swift_box) in text.chars().zip(&boxes) {
            let shape = BundledNumberInk.number_path(&character.to_string(), digit_height, Point::new(0.0, 0.0));
            let ours = shape.bounding_box().expect("a digit");
            let into_swifts_box = AffineTransform::translation(-ours.x, -ours.y)
                .concatenating(&AffineTransform::scale(swift_box.width / ours.width, swift_box.height / ours.height))
                .concatenating(&AffineTransform::translation(swift_box.x, swift_box.y));
            path.add_path(&shape.transformed(&into_swifts_box));
        }
        path
    }
}

#[test]
fn the_comparison_ink_fills_swifts_number_boxes_with_the_bundled_digits() {
    let swift = SwiftNumberInk::from_golden();
    let boxed = BundledShapesInSwiftsBoxes::shared();
    for text in ["1", "12", "47", "203"] {
        let center = Point::new(10.0, 20.0);
        assert_eq!(swift.number_path(text, 6.0, center).bounding_box(), boxed.number_path(text, 6.0, center).bounding_box(), "{text}");
        let swift_boxes = subpath_boxes(&swift.number_path(text, 6.0, center));
        assert_eq!(swift_boxes.len(), text.chars().count(), "{text}");
    }
}

fn union_of(boxes: &[(bool, Rect)]) -> Rect {
    boxes.iter().map(|(_, rect)| *rect).reduce(|a, b| a.union(&b)).expect("items")
}

fn shrink_by_the_number_ink(swift_ink: &SheetWindowLayout<'_>, bundled: &SheetWindowLayout<'_>, what: &str) -> [f64; 2] {
    let theirs = item_boxes_on_the_turned_map(swift_ink);
    let ours = item_boxes_on_the_turned_map(bundled);
    assert_eq!(theirs.iter().map(|(number, _)| *number).collect::<Vec<_>>(), ours.iter().map(|(number, _)| *number).collect::<Vec<_>>(), "{what} items");
    let (their_union, our_union) = (union_of(&theirs), union_of(&ours));
    let sides: [fn(&Rect) -> f64; 4] = [|rect| rect.x, |rect| rect.y, |rect| rect.x + rect.width, |rect| rect.y + rect.height];
    for side in sides {
        if (side(&their_union) - side(&our_union)).abs() > 1e-9 {
            let edge_items: Vec<bool> = theirs.iter().filter(|(_, rect)| (side(rect) - side(&their_union)).abs() <= 1e-9).map(|(number, _)| *number).collect();
            assert!(edge_items.iter().all(|number| *number), "{what}: an edge that moved is not set by a number");
        }
    }
    let transform = swift_ink.paper_from_rotated_map;
    let paper_per_map = transform.a.hypot(transform.b);
    [paper_per_map * (their_union.width - our_union.width), paper_per_map * (their_union.height - our_union.height)]
}

fn outline_numbers(outline: &WindowOutline) -> Vec<f64> {
    match outline {
        WindowOutline::Circle { center, radius } => vec![center.x, center.y, *radius],
        WindowOutline::Rectangle(rect) => vec![rect.x, rect.y, rect.width, rect.height],
    }
}

fn check_against_swift(scene: &SheetScene, layout: &SheetWindowLayout<'_>, swift: &serde_json::Value, paper_height: f64, draws_cut_lines: bool) -> usize {
    let what = format!("{} {}", scene.name, layout.number);
    assert!(number_centre_spread(layout, swift, &what) <= 1e-6, "{what} numbers");
    assert_eq!(layout.number as u64, swift["number"].as_u64().expect("a number"), "{what}");
    assert_eq!(layout.course.id.raw_value(), swift["course"].as_str().expect("a course"), "{what}");
    assert_eq!(layout.range.as_ref().map(|range| range.number as u64), swift["range"].as_u64(), "{what}");
    assert_eq!(matches!(layout.sizing(), WindowSizing::Fitted), swift["sizing"] == "fitted", "{what}");
    assert_eq!(layout.symbols_fit, swift["symbolsFit"].as_bool().expect("a flag"), "{what}");
    assert_near(&transform_numbers(&layout.paper_from_map), &numbers(&swift["paperFromMap"]), 1e-6, &what);
    assert_near(&transform_numbers(&layout.paper_from_rotated_map), &numbers(&swift["paperFromRotatedMap"]), 1e-6, &what);
    let badge = layout.badge_center(draws_cut_lines);
    assert_near(&[badge.x, badge.y], &numbers(&swift["badge"]), 1e-6, &what);
    assert_near(&outline_numbers(&layout.outline()), &swift_outline(swift, &layout.outline(), &what), 1e-6, &what);
    let degrees = swift["rotationDegrees"].as_f64().expect("degrees");
    let map_center = numbers(&swift["mapCenter"]);
    let paper_center = numbers(&swift["paperCenter"]);
    let paper_per_map = scene.event.map_scale as f64 / layout.course.print_scale as f64;
    let mut turned_circles = 0;
    for disc in swift["discs"].as_array().expect("discs") {
        let owner = disc["owner"].as_str().expect("an owner");
        let Some(id) = owner.strip_prefix("control ") else { continue };
        let control_id = id.split_once('@').map(|(control, _)| control).expect("an id written as control@serial");
        let control = scene.event.control(&ControlID::new(control_id)).unwrap_or_else(|| panic!("{what} {owner}"));
        let position = Point::new(control.position.x, control.position.y);
        let by_hand = turned_by_hand(position, Point::new(map_center[0], map_center[1]), degrees, paper_per_map, Point::new(paper_center[0], paper_center[1]), paper_height);
        assert_near(&[by_hand.x, by_hand.y], &numbers(&disc["centre"]), 0.05, &format!("{what} {owner} by hand"));
        let ours = layout.paper_from_map.apply(position);
        let ours_by_hand = turned_by_hand(position, layout.map_center.point(), layout.window.rotation_degrees, paper_per_map, layout.paper_center(), paper_height);
        assert_near(&[ours.x, ours.y], &[ours_by_hand.x, ours_by_hand.y], 0.05, &format!("{what} {owner} ours by hand"));
        assert_near(&[ours.x, ours.y], &numbers(&disc["centre"]), 0.05, &format!("{what} {owner}"));
        if degrees.rem_euclid(360.0) != 0.0 {
            turned_circles += 1;
        }
    }
    turned_circles
}

fn swift_outline(swift: &serde_json::Value, ours: &WindowOutline, what: &str) -> Vec<f64> {
    match (ours, swift["outline"]["kind"].as_str().expect("a kind")) {
        (WindowOutline::Circle { .. }, "circle") => [numbers(&swift["outline"]["centre"]), vec![swift["outline"]["radius"].as_f64().expect("a radius")]].concat(),
        (WindowOutline::Rectangle(_), "rectangle") => numbers(&swift["outline"]["rect"]),
        (ours, theirs) => panic!("{what}: {ours:?} against {theirs}"),
    }
}

#[test]
fn the_sheet_scenes_lay_out_every_window_where_swift_did_with_swifts_number_ink() {
    let catalog = CourseSymbolCatalog::isom2017_2();
    let _swift_ink = use_number_ink(SwiftNumberInk::from_golden());
    let mut turned_circles = 0;
    let mut windows = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if scene.output_kind() != "sheet" {
            continue;
        }
        let sheet = scene.sheet();
        let layouts = scene.event.window_layouts(&sheet, catalog);
        let recorded = scene.record["windows"].as_array().expect("windows");
        assert_eq!(layouts.len(), recorded.len(), "{name}");
        let (_, paper_height) = sheet.paper.millimetres();
        for (layout, swift) in layouts.iter().zip(recorded) {
            turned_circles += check_against_swift(&scene, layout, swift, paper_height, sheet.draws_cut_lines);
            windows += 1;
        }
    }
    assert!(windows >= 20, "{windows}");
    assert!(turned_circles >= 10, "{turned_circles}");
}

#[test]
fn a_fitted_rectangle_with_the_bundled_number_ink_shrinks_about_its_centre_by_what_the_number_boxes_lose() {
    let catalog = CourseSymbolCatalog::isom2017_2();
    let mut inset_windows = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if scene.output_kind() != "sheet" {
            continue;
        }
        let sheet = scene.sheet();
        let swift_ink = use_number_ink(SwiftNumberInk::from_golden());
        let with_swift_ink = scene.event.window_layouts(&sheet, catalog);
        drop(swift_ink);
        let bundled = scene.event.window_layouts(&sheet, catalog);
        for ((theirs, ours), swift) in with_swift_ink.iter().zip(&bundled).zip(scene.record["windows"].as_array().expect("windows")) {
            let what = format!("{name} {}", ours.number);
            let (WindowOutline::Rectangle(_), WindowSizing::Fitted) = (ours.outline(), ours.sizing()) else { continue };
            let [narrower, lower] = shrink_by_the_number_ink(theirs, ours, &what);
            let recorded = numbers(&swift["outline"]["rect"]);
            let expected = [recorded[0] + narrower / 2.0, recorded[1] + lower / 2.0, recorded[2] - narrower, recorded[3] - lower];
            assert_near(&outline_numbers(&ours.outline()), &expected, 1e-6, &what);
            if [narrower, lower].iter().any(|shrink| shrink.abs() > 1e-3) {
                inset_windows += 1;
            }
        }
    }
    assert!(inset_windows >= 2, "{inset_windows}");
}

fn swift_title_measures(library: &omstr_text::FontLibrary) -> (omstr_text::TableMeasures, omstr_text::TableMeasures) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/sheet-title/layouts.json");
    let layouts: serde_json::Value = serde_json::from_slice(&std::fs::read(path).expect("layouts.json")).expect("JSON");
    let mut by_name: std::collections::BTreeMap<String, Vec<(Vec<swift_text_measures::SwiftGlyph>, f64)>> = std::collections::BTreeMap::new();
    for scene in layouts["scenes"].as_array().expect("scenes") {
        for sheet in scene["sheets"].as_array().expect("sheets") {
            for line in sheet["lines"].as_array().expect("lines") {
                let name = line["font"].as_str().expect("a font key").split('@').next().expect("a PostScript name").to_string();
                by_name.entry(name).or_default().push((swift_text_measures::swift_glyphs(line), line["fontSize"].as_f64().expect("a size")));
            }
        }
    }
    let table = |name: &str| swift_text_measures::swift_table(&by_name[name], omstr_text::postscript_face(name).expect("a bundled title face"), library, None);
    (table(SheetTitle::REGULAR_FONT_NAME), table(SheetTitle::BOLD_FONT_NAME))
}

#[test]
fn every_sheet_title_sits_where_swift_set_it_with_swifts_advances() {
    let fonts = japanese_library();
    let (regular, bold) = swift_title_measures(&fonts);
    let swift_tables = TitleMeasures { regular: &regular, bold: &bold };
    let mut lines = 0;
    let mut scenes_with_titles = Vec::new();
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if scene.output_kind() != "sheet" || !scene.sheet().draws_title {
            continue;
        }
        let title = SheetTitle::layout(&scene.event, &scene.sheet(), &fonts, &swift_tables);
        let recorded = scene.record["title"].as_array().expect("title lines");
        assert_eq!(title.lines.len(), recorded.len(), "{name}");
        for (ours, swift) in title.lines.iter().zip(recorded) {
            let what = format!("{name} {}", ours.text);
            assert_eq!(ours.text, swift["text"].as_str().expect("text"), "{what}");
            assert_eq!(ours.font_size, swift["size"].as_f64().expect("a size"), "{what}");
            assert_eq!(ours.bold, swift["bold"].as_bool().expect("bold"), "{what}");
            assert_near(&[ours.baseline_origin.x, ours.baseline_origin.y], &numbers(&swift["baseline"]), 1e-6, &what);
            lines += 1;
        }
        scenes_with_titles.push(name);
    }
    assert!(scenes_with_titles.iter().any(|name| name == "pdf-underlay-sheet"), "{scenes_with_titles:?}");
    assert!(lines >= 20, "{lines}");
}

fn outlined_text_boxes(event: &omstr_model::event::Event, sheet: &PrintSheet, fonts: &omstr_text::FontLibrary) -> Vec<[f64; 4]> {
    if !sheet.draws_title {
        return Vec::new();
    }
    let (_, paper_height) = sheet.paper.millimetres();
    let badge = |center: Point, diameter: f64| Rect::new(center.x - diameter / 2.0, center.y - diameter / 2.0, diameter, diameter);
    let title = SheetTitle::layout(event, sheet, fonts, &TitleMeasures::BUNDLED);
    let window_badges = event.window_layouts(sheet, CourseSymbolCatalog::isom2017_2()).iter().filter_map(|layout| match layout.badge_outline(sheet.draws_cut_lines) {
        WindowOutline::Circle { center, radius } => Some(badge(center, 2.0 * radius)),
        WindowOutline::Rectangle(_) => None,
    }).collect::<Vec<_>>();
    std::iter::once(title.bounds)
        .chain(window_badges)
        .map(|rect| [rect.x, paper_height - rect.y - rect.height, rect.width, rect.height])
        .collect()
}

#[test]
fn the_sheet_pdfs_the_browser_compares_are_drawn_with_swifts_number_ink_where_it_moves_a_window() {
    let fonts = japanese_library();
    let catalog = CourseSymbolCatalog::isom2017_2();
    let mut drawn_with_swift_ink = Vec::new();
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if scene.output_kind() != "sheet" {
            continue;
        }
        let sheet = scene.sheet();
        let bundled: Vec<Vec<f64>> = scene.event.window_layouts(&sheet, catalog).iter().map(|layout| outline_numbers(&layout.outline())).collect();
        let swift_ink = use_number_ink(BundledShapesInSwiftsBoxes::shared());
        let moved = scene.event.window_layouts(&sheet, catalog).iter().zip(&bundled).any(|(theirs, ours)| outline_numbers(&theirs.outline()).iter().zip(ours).any(|(a, b)| (a - b).abs() > 1e-6));
        if !moved {
            drop(swift_ink);
        } else {
            drawn_with_swift_ink.push(name.clone());
        }
        let underlays = scene.underlays();
        scene.write_web_pdf(&SheetPdf::write(&scene.event, &sheet, &underlays, &fonts));
        scene.write_web_file("outlined-text.json", &serde_json::to_vec(&outlined_text_boxes(&scene.event, &sheet, &fonts)).expect("JSON"));
    }
    assert_eq!(drawn_with_swift_ink, ["sheet-two-windows", "split-export-three-ranges", "pdf-underlay-sheet"]);
}

struct WhiteInk<'f> {
    fonts: &'f omstr_text::FontLibrary,
    transforms: Vec<AffineTransform>,
    current: AffineTransform,
    centres: Vec<(String, Point)>,
}

impl Surface for WhiteInk<'_> {
    fn save(&mut self) {
        self.transforms.push(self.current);
    }
    fn restore(&mut self) {
        self.current = self.transforms.pop().unwrap_or(AffineTransform::IDENTITY);
    }
    fn concat(&mut self, transform: &AffineTransform) {
        self.current = transform.concatenating(&self.current);
    }
    fn clip(&mut self, _path: &omstr_path::Path, _rule: FillRule) {}
    fn clip_rect(&mut self, _rect: Rect) {}
    fn set_state(&mut self, _blend: Blend, _alpha: f64) {}
    fn fill(&mut self, _path: &omstr_path::Path, _color: Rgb, _rule: FillRule) {}
    fn fill_rect(&mut self, _rect: Rect, _color: Rgb) {}
    fn stroke(&mut self, _path: &omstr_path::Path, _color: Rgb, _stroke: &Stroke) {}
    fn image(&mut self, _image: &std::sync::Arc<RgbImage>, _bounds: Rect) {}
    fn group(&mut self, _bounds: Rect, _alpha: f64, body: &mut dyn FnMut(&mut dyn Surface)) {
        body(self);
    }
    fn text(&mut self, run: &GlyphRun, placement: &AffineTransform, color: Rgb) {
        if color != Rgb::WHITE {
            return;
        }
        let font = self.fonts.font(run.face).expect("a bundled face");
        let scale = run.size / font.units_per_em();
        let mut ink: Option<Rect> = None;
        for glyph in &run.glyphs {
            let Some(found) = font.face().glyph_bounding_box(ttf_parser::GlyphId(glyph.glyph)) else { continue };
            let rect = Rect::new(glyph.x + f64::from(found.x_min) * scale, f64::from(found.y_min) * scale, f64::from(found.x_max - found.x_min) * scale, f64::from(found.y_max - found.y_min) * scale);
            ink = Some(ink.map_or(rect, |known| known.union(&rect)));
        }
        let ink = ink.expect("ink");
        let to_page = placement.concatenating(&self.current);
        let centre = to_page.apply(Point::new(ink.mid_x(), ink.mid_y()));
        self.centres.push((run.text.iter().flatten().cloned().collect(), centre));
    }
}

#[test]
fn the_window_badges_centre_their_number_ink_on_their_disc() {
    let fonts = japanese_library();
    let mut checked = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if scene.output_kind() != "sheet" {
            continue;
        }
        let id = scene.record["output"]["sheet"].as_str().expect("a sheet");
        let sheet = scene.event.sheets.iter().find(|sheet| sheet.id.raw_value() == id).expect("the sheet").clone();
        if !sheet.draws_title {
            continue;
        }
        let underlays = scene.underlays();
        let painter = SheetPainter { event: &scene.event, sheet: &sheet, underlays: &underlays, fonts: &fonts, catalog: CourseSymbolCatalog::isom2017_2() };
        let mut recorder = WhiteInk { fonts: &fonts, transforms: Vec::new(), current: AffineTransform::IDENTITY, centres: Vec::new() };
        painter.draw(&mut recorder);
        let (_, paper_height) = sheet.paper.millimetres();
        for layout in painter.layouts() {
            let number = layout.number.to_string();
            let badge = layout.badge_center(sheet.draws_cut_lines);
            let expected = Point::new(badge.x, paper_height - badge.y);
            let found = recorder.centres.iter().filter(|(text, _)| text == &number).map(|(_, centre)| centre.distance(expected)).fold(f64::INFINITY, f64::min);
            assert!(found <= 0.05, "{name} badge {number}: {found}");
            checked += 1;
        }
    }
    assert!(checked >= 5, "{checked}");
}

#[test]
fn the_assignment_scene_writes_swifts_pages_in_swifts_order_with_swifts_notices() {
    let fonts = japanese_library();
    let mut checked = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if scene.output_kind() != "assignment" {
            continue;
        }
        let class = omstr_model::competition_class::CompetitionClassID::new(scene.record["output"]["class"].as_str().expect("a class"));
        let result = omstr_pdf::sheets::assignment_sheets(&scene.event, &class).expect("assignment sheets");
        let titles: Vec<&str> = result.sheets.iter().map(|sheet| sheet.title.as_str()).collect();
        let swift_titles: Vec<&str> = scene.record["pages"].as_array().expect("pages").iter().map(|page| page["title"].as_str().expect("a title")).collect();
        assert_eq!(titles, swift_titles, "{name}");
        let swift_notices: Vec<&str> = scene.record["notices"].as_array().expect("notices").iter().map(|notice| notice.as_str().expect("a notice")).collect();
        assert_eq!(result.notices, swift_notices, "{name}");
        let underlays = scene.underlays();
        let title = scene.record["output"]["title"].as_str().expect("a title");
        scene.write_web_pdf(&write_sheets(&result.sheets, &scene.event, &underlays, title, &fonts));
        checked += 1;
    }
    assert_eq!(checked, 1);
}

#[test]
fn every_course_map_scene_writes_as_many_pages_as_swift() {
    let fonts = japanese_library();
    let mut written = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if !matches!(scene.output_kind(), "course" | "team") {
            continue;
        }
        let sheets = scene.map_sheets();
        assert_eq!(sheets.len(), scene.record["pages"].as_array().expect("pages").len(), "{name}");
        let underlays = scene.underlays();
        scene.write_web_pdf(&write_sheets(&sheets, &scene.event, &underlays, &name, &fonts));
        written += 1;
    }
    assert!(written >= 15, "{written}");
}

#[test]
fn every_course_map_label_is_anchored_where_swift_anchored_it() {
    let fonts = japanese_library();
    let mut misplaced = Vec::new();
    let mut checked = 0;
    for name in sheet_scene_names() {
        let scene = SheetScene::load(&name);
        if !matches!(scene.output_kind(), "course" | "team" | "assignment") {
            continue;
        }
        let underlays = scene.underlays();
        let hiding = HiddenSceneCache::new(&underlays);
        let a5_on_swifts_a4 = scene.record["groups"].as_array().expect("groups").iter().any(|group| group.as_str().is_some_and(|group| group.starts_with("frame-a5")));
        let sheets = match scene.output_kind() {
            "assignment" => {
                let class = omstr_model::competition_class::CompetitionClassID::new(scene.record["output"]["class"].as_str().expect("a class"));
                omstr_pdf::sheets::assignment_sheets(&scene.event, &class).expect("assignment sheets").sheets
            }
            _ => scene.map_sheets(),
        };
        for (sheet, record) in sheets.iter().zip(scene.record["pages"].as_array().expect("pages")) {
            let geometry = PageGeometry::of(&scene.event, &sheet.layout.course).expect("a page");
            let origin = if a5_on_swifts_a4 { numbers(&record["printAreaOnPaper"])[..2].to_vec() } else { vec![0.0, 0.0] };
            let printed = PrintedPage::make(sheet, &scene.event, geometry, &underlays, &hiding, &fonts);
            let (Some(label), Some(swift_label)) = (&printed.label, record.get("label").filter(|label| !label.is_null())) else {
                assert!(printed.label.is_none() && record.get("label").is_none_or(serde_json::Value::is_null), "{name}: one version has no label");
                continue;
            };
            let swift_origin = numbers(&swift_label["origin"]);
            let swift_size = numbers(&swift_label["size"]);
            let anchored = |x: f64, y: f64, width: f64, height: f64| {
                [if x + width / 2.0 < geometry.paper_size.0 / 2.0 { x } else { x + width }, if y + height / 2.0 < geometry.paper_size.1 / 2.0 { y } else { y + height }]
            };
            let ours = anchored(label.origin.x, label.origin.y, label.size.width, label.size.height);
            let theirs = anchored(swift_origin[0] - origin[0], swift_origin[1] - origin[1], swift_size[0], swift_size[1]);
            if ours.iter().zip(&theirs).any(|(a, b)| (a - b).abs() > 0.05) {
                misplaced.push(format!("{name}: {ours:?} {theirs:?}"));
            }
            checked += 1;
        }
    }
    assert_eq!(misplaced, Vec::<String>::new());
    assert!(checked >= 20, "{checked}");
}
