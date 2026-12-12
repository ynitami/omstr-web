#[path = "support/golden_shapes.rs"]
mod golden_shapes;
#[path = "support/layout_compare.rs"]
mod layout_compare;
#[path = "support/mask_compare.rs"]
mod mask_compare;
#[path = "support/mask_ideal.rs"]
mod mask_ideal;
#[path = "support/mask_oracle.rs"]
mod mask_oracle;
#[path = "support/number_expectations.rs"]
mod number_expectations;
#[path = "support/swift_number_ink.rs"]
mod swift_number_ink;
#[path = "support/swift_event.rs"]
mod swift_event;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use std::cell::RefCell;
use std::collections::HashSet;

use golden_shapes::{line_hausdorff, number_difference, swift_path, FLATTENING};
use layout_compare::{
    box_difference, edge_differences, items_differences, number_box_off, number_differences, number_label, numbers_of, rect_of, EdgeCheck, EdgeException,
    COINCIDENT_BOUNDARY, NUMBER_PLACE, SWIFT_EDGE_DIFFERS,
};
use number_expectations::box_limits;
use mask_compare::{layout_summary_differences, mask_edge_differences, region_differences};
use mask_ideal::{region_ideal_differences, SwiftDeparture};
use mask_oracle::MaskOracle;
use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutOwner, NumberLabel};
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::number_glyphs::{number_path, number_size, use_number_ink};
use omstr_model::sheet::{SheetPaper, SheetWindow, WindowShape};
use omstr_model::sheet_layout::{SheetMeasure, SheetRotation, SheetWindowLayout};
use omstr_model::split_ranges::{SplitPointMark, SplitRange, SplitRangeDrawing};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{AffineTransform, Point, Rect};
use serde_json::Value;
use swift_event::swift_event;
use swift_number_ink::SwiftNumberInk;

const SHEET_LAYOUT_EXCEPTIONS: &[EdgeException] = &[
    ("sample sheet-splits window-whole", "course-m", "section-corridor", &COINCIDENT_BOUNDARY),
    ("sample sheet-splits window-range-first", "course-m", "section-corridor", &COINCIDENT_BOUNDARY),
];

const SHEET_MASK_EXCEPTIONS: &[(&str, &str, &SwiftDeparture)] = &[];

struct Unverified {
    scene: &'static str,
    item: &'static str,
    limit: Option<f64>,
    reason: &'static str,
}

impl Unverified {
    fn covers(&self, scene: &str, difference: &str) -> bool {
        if self.scene != scene {
            return false;
        }
        match self.limit {
            None => difference == self.item,
            Some(limit) => {
                difference.strip_prefix(self.item).is_some_and(|rest| rest.starts_with(':')) && measured(difference).is_some_and(|off| off <= limit)
            }
        }
    }
}

fn measured(difference: &str) -> Option<f64> {
    let before = &difference[..difference.rfind(" over ")?];
    before.rsplit([' ', '(']).next()?.parse().ok()
}

const TOUCHING_NEIGHBOUR: &str = "Swift's edge is cut into two open pieces where a neighbour's boundary touches it, leaving gaps of 0.00082 and 0.0068 mm within 0.008 mm of the neighbour's ideal boundary; Rust keeps one closed loop there; the Hausdorff distance stays within 0.05 mm";

const EXCEPTED_EDGE_BOX: &str = "set by the bounding box of course-m's section-corridor edge, which is a listed exception (COINCIDENT_BOUNDARY); every other item's box is within 4.5e-7 mm of Swift's";

const CLOSED_LOOP: &str = "section-0: 1 closed loops against Swift 0";

const WINDOW_UNVERIFIED: &[Unverified] = &[
    Unverified { scene: "split/line-corridor sheet-0 window-0", item: CLOSED_LOOP, limit: None, reason: TOUCHING_NEIGHBOUR },
    Unverified { scene: "split/line-corridor sheet-0 window-2", item: CLOSED_LOOP, limit: None, reason: TOUCHING_NEIGHBOUR },
    Unverified { scene: "split/line-corridor sheet-0 window-4", item: CLOSED_LOOP, limit: None, reason: TOUCHING_NEIGHBOUR },
    Unverified { scene: "sample sheet-splits window-range-first", item: "mapCenter", limit: Some(0.0120), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "size", limit: Some(0.0089), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "fittedSize", limit: Some(0.0089), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "paperFromMap", limit: Some(0.0080), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "paperFromRotatedMap", limit: Some(0.0080), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "outline radius", limit: Some(0.0045), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "outlinePath", limit: Some(0.0045), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "badgeCenter plain", limit: Some(0.0032), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample sheet-splits window-range-first", item: "badgeCenter cutLines", limit: Some(0.0032), reason: EXCEPTED_EDGE_BOX },
];

const SPLIT_RANGE_UNVERIFIED: &[Unverified] = &[Unverified { scene: "line/corridor-narrow 2", item: CLOSED_LOOP, limit: None, reason: TOUCHING_NEIGHBOUR }];

const OVERVIEW_UNVERIFIED: &[Unverified] = &[];

const PRINT_PAGE_UNVERIFIED: &[Unverified] = &[
    Unverified { scene: "sample course-m", item: "courseExtent", limit: Some(0.0239), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "sample course-m", item: "automaticPrintContent", limit: Some(0.0239), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "forking/sample course-m", item: "courseExtent", limit: Some(0.0239), reason: EXCEPTED_EDGE_BOX },
    Unverified { scene: "forking/sample course-m", item: "automaticPrintContent", limit: Some(0.0239), reason: EXCEPTED_EDGE_BOX },
];

const NUMBER_VALUE: f64 = 1e-9;
const PLACE: f64 = 1e-6;

fn fixture(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures").join(name);
    serde_json::from_slice(&std::fs::read(&path).unwrap_or_else(|error| panic!("{name}: {error}"))).expect("JSON")
}

fn scene_event(scene: &Value, layouts: &Value) -> Event {
    if scene["event"].is_object() {
        return swift_event(&scene["event"]);
    }
    let name = scene["layoutScene"].as_str().expect("an event or a layout scene");
    let found = layouts["scenes"].as_array().expect("scenes").iter().find(|s| s["name"] == name).unwrap_or_else(|| panic!("no layout scene {name}"));
    swift_event(&found["event"])
}

fn catalog() -> &'static CourseSymbolCatalog {
    CourseSymbolCatalog::isom2017_2()
}

struct Tolerance {
    plain: f64,
    round: f64,
}

impl Tolerance {
    fn of(spread: f64, scale: f64) -> Tolerance {
        Tolerance { plain: PLACE + 2.0 * spread * scale, round: PLACE + 2.0 * std::f64::consts::SQRT_2 * spread * scale }
    }

    fn for_shape(&self, shape: WindowShape) -> f64 {
        match shape {
            WindowShape::Circle => self.round,
            WindowShape::Rectangle => self.plain,
        }
    }
}

fn swift_box(item: &Value) -> Option<Rect> {
    (!item["boundingBox"].is_null()).then(|| rect_of(&item["boundingBox"]))
}

fn sides(rect: Rect) -> [f64; 4] {
    [rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()]
}

fn excepted_edges(scene: &str, course: &str) -> Vec<&'static str> {
    SHEET_LAYOUT_EXCEPTIONS
        .iter()
        .chain(SWIFT_EDGE_DIFFERS)
        .filter(|(s, c, _, _)| *s == scene && *c == course)
        .map(|(_, _, section, _)| *section)
        .collect()
}

fn excepted(item: &Value, sections: &[&str]) -> bool {
    item["owner"]["kind"] == "corridorEdge" && sections.iter().any(|section| item["owner"]["section"] == *section)
}

#[derive(Default)]
struct Spread {
    others: f64,
    numbers: f64,
    numbers_over: Vec<String>,
}

impl Spread {
    fn d(&self) -> f64 {
        self.others
    }
}

fn spread(swift: &Value, rust: &[LayoutItem], numbers: &[NumberLabel], excepted_sections: &[&str]) -> Spread {
    let boxes: Vec<(Rect, Rect, &LayoutItem)> = swift
        .as_array()
        .expect("items")
        .iter()
        .zip(rust)
        .filter(|(s, _)| !s["isSpecial"].as_bool().expect("isSpecial") && !excepted(s, excepted_sections))
        .filter_map(|(s, r)| Some((swift_box(s)?, r.bounding_box()?, r)))
        .collect();
    let mut spread = Spread::default();
    for (swift_box, rust_box, item) in boxes {
        let Some(number) = number_label(&item.owner, numbers) else {
            let off = sides(swift_box).into_iter().zip(sides(rust_box)).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
            spread.others = spread.others.max(off);
            continue;
        };
        let off = number_box_off(swift_box, rust_box);
        let limits = box_limits(&number.text, number.digit_height);
        spread.numbers = off.iter().copied().fold(spread.numbers, f64::max);
        if off.iter().zip(limits).any(|(off, limit)| *off > limit) {
            spread.numbers_over.push(format!("number {:?} box sides off {off:?} over {limits:?}", number.text));
        }
    }
    spread
}

fn box_presence_differences(label: &str, swift: &Value, rust: &[LayoutItem]) -> Vec<String> {
    swift
        .as_array()
        .expect("items")
        .iter()
        .zip(rust)
        .enumerate()
        .filter_map(|(k, (s, r))| {
            let special = s["isSpecial"].as_bool().expect("isSpecial");
            let mut found = Vec::new();
            if special != r.is_special() {
                found.push(format!("{label}[{k}]: isSpecial {} against Swift {special}", r.is_special()));
            }
            if swift_box(s).is_some() != r.bounding_box().is_some() {
                found.push(format!("{label}[{k}]: box present {} against Swift {}", r.bounding_box().is_some(), swift_box(s).is_some()));
            }
            (!found.is_empty()).then(|| found.join("; "))
        })
        .collect()
}

fn rect_difference(name: &str, swift: &Value, rust: Option<Rect>, tolerance: f64) -> Option<String> {
    match (swift.is_null(), rust) {
        (true, None) => None,
        (false, Some(rust)) => {
            let off = sides(rect_of(swift)).into_iter().zip(sides(rust)).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            (off > tolerance).then(|| format!("{name}: {rust:?} against Swift {swift} ({off} over {tolerance})"))
        }
        _ => Some(format!("{name}: {rust:?} against Swift {swift}")),
    }
}

fn point_difference(name: &str, swift: &Value, rust: Point, tolerance: f64) -> Option<String> {
    let n = numbers_of(swift);
    let off = (n[0] - rust.x).abs().max((n[1] - rust.y).abs());
    (off > tolerance).then(|| format!("{name}: {rust:?} against Swift {swift} ({off} over {tolerance})"))
}

fn size_difference(name: &str, swift: &Value, width: f64, height: f64, tolerance: f64) -> Option<String> {
    point_difference(name, swift, Point::new(width, height), tolerance)
}

fn transform_difference(name: &str, swift: &Value, rust: &AffineTransform, tolerance: f64) -> Option<String> {
    let n = numbers_of(swift);
    let linear = [rust.a, rust.b, rust.c, rust.d].iter().zip(&n[..4]).any(|(a, b)| (a - b).abs() > NUMBER_VALUE);
    let off = (rust.tx - n[4]).abs().max((rust.ty - n[5]).abs());
    if linear {
        return Some(format!("{name}: linear part of {rust:?} against Swift {swift}"));
    }
    (off > tolerance).then(|| format!("{name}: {rust:?} against Swift {swift} ({off} over {tolerance})"))
}

fn exact<T: PartialEq + std::fmt::Debug>(name: &str, swift: T, rust: T) -> Option<String> {
    (swift != rust).then(|| format!("{name}: {rust:?} against Swift {swift:?}"))
}

fn range_json(range: &SplitRange) -> Value {
    serde_json::json!({
        "number": range.number,
        "after": range.reference.after.as_ref().map(|id| id.raw_value()),
        "bounds": [range.bounds.start(), range.bounds.end()],
    })
}

fn mark_name(mark: Option<SplitPointMark>) -> Value {
    match mark {
        None => Value::Null,
        Some(SplitPointMark::Start) => "start".into(),
        Some(SplitPointMark::MapExchange) => "mapExchange".into(),
        Some(SplitPointMark::PlainCircle) => "plainCircle".into(),
    }
}

fn texts_json(texts: &std::collections::HashMap<omstr_model::event::CourseControlID, String>) -> Value {
    let mut keys: Vec<_> = texts.keys().collect();
    keys.sort_by(|a, b| a.raw_value().cmp(b.raw_value()));
    keys.into_iter().map(|id| serde_json::json!({"courseControl": id.raw_value(), "text": texts[id]})).collect()
}

fn drawing_differences(swift: &Value, rust: &SplitRangeDrawing) -> Vec<String> {
    let mut differences = Vec::new();
    let mut ids: Vec<_> = rust.points.keys().collect();
    ids.sort_by(|a, b| a.raw_value().cmp(b.raw_value()));
    let points: Value = ids
        .into_iter()
        .map(|id| {
            let point = &rust.points[id];
            serde_json::json!({"courseControl": id.raw_value(), "mark": mark_name(point.mark), "heading": point.heading.as_ref().map(|h| h.raw_value())})
        })
        .collect();
    differences.extend(exact("drawing points", &swift["points"], &points));
    differences.extend(exact("drawing numberTexts", &swift["numberTexts"], &texts_json(&rust.number_texts)));
    let swift_centers = swift["numberCenters"].as_array().expect("numberCenters");
    if swift_centers.len() != rust.number_centers.len() {
        differences.push(format!("drawing numberCenters: {} against Swift {}", rust.number_centers.len(), swift_centers.len()));
    }
    for center in swift_centers {
        let id = center["courseControl"].as_str().expect("a course control");
        match rust.number_centers.iter().find(|(key, _)| key.raw_value() == id) {
            None => differences.push(format!("drawing numberCenters: Rust has no {id}")),
            Some((_, point)) => differences.extend(point_difference(&format!("drawing numberCenter {id}"), &center["center"], *point, NUMBER_PLACE)),
        }
    }
    differences
}

fn layout_differences(swift: &Value, rust: &CourseLayout, edges: &EdgeCheck) -> Vec<String> {
    let mut differences = items_differences("items", &swift["items"], &rust.items, &rust.numbers);
    differences.extend(box_presence_differences("items", &swift["items"], &rust.items));
    differences.extend(edge_differences(edges, &swift["items"], &rust.items));
    differences.extend(items_differences("pickOnlyItems", &swift["pickOnlyItems"], &rust.pick_only_items, &rust.numbers));
    differences.extend(number_differences(&swift["numbers"], &rust.numbers));
    differences
}

struct Failures {
    unverified: &'static [Unverified],
    found: RefCell<Vec<String>>,
    used: RefCell<HashSet<usize>>,
}

impl Failures {
    fn new(unverified: &'static [Unverified]) -> Failures {
        Failures { unverified, found: RefCell::new(Vec::new()), used: RefCell::new(HashSet::new()) }
    }

    fn add(&self, label: &str, differences: Vec<String>) {
        let kept: Vec<String> = differences
            .into_iter()
            .filter(|difference| {
                match self.unverified.iter().position(|row| row.covers(label, difference)) {
                    Some(row) => {
                        self.used.borrow_mut().insert(row);
                        false
                    }
                    None => true,
                }
            })
            .collect();
        if !kept.is_empty() {
            self.found.borrow_mut().push(format!("{label}: {}", kept.join("; ")));
        }
    }

    fn check(&self, what: &str) {
        let stale: Vec<(&str, &str)> = self
            .unverified
            .iter()
            .enumerate()
            .filter(|(row, _)| !self.used.borrow().contains(row))
            .map(|(_, row)| (row.scene, row.item))
            .collect();
        let found = self.found.borrow();
        assert!(found.is_empty(), "{} {what} differ:\n{}", found.len(), found.join("\n"));
        assert!(stale.is_empty(), "unverified rows that now match: {stale:?}");
        assert!(self.unverified.iter().all(|row| !row.reason.is_empty()), "an unverified row without a reason");
    }
}

fn report_spread(label: &str, spread: &Spread) {
    if std::env::var_os("OMSTR_PRINT_SPREAD").is_some() {
        eprintln!("spread {label} {:e} numbers {:e}", spread.others, spread.numbers);
    }
}

fn shown_positions(event: &Event, shown: &Course) -> Vec<Point> {
    shown.course_controls().iter().filter_map(|control| event.control(&control.control_id)).map(|control| control.position.point()).collect()
}

fn enclosing_center(points: &[Point]) -> Option<Point> {
    let first = points.first()?;
    let rect = points.iter().fold(Rect::new(first.x, first.y, 0.0, 0.0), |r, p| r.union(&Rect::new(p.x, p.y, 0.0, 0.0)));
    Some(Point::new(rect.mid_x(), rect.mid_y()))
}

fn window_differences(label: &str, event: &Event, swift: &Value, rust: &SheetWindowLayout) -> Vec<String> {
    let mut differences = Vec::new();
    let mut window: SheetWindow = serde_json::from_value(swift["window"].clone()).expect("a window");
    if window.range.as_ref().is_some_and(|range| !rust.course.points_at_a_split_range(range)) {
        window.range = None;
    }
    differences.extend(exact("window", &window, &rust.window));
    differences.extend(exact("number", swift["number"].as_u64().expect("a number") as usize, rust.number));
    differences.extend(exact("course", swift["course"].as_str().expect("a course"), rust.course.id.raw_value()));
    differences.extend(exact("drawsCourse", swift["drawsCourse"].as_bool().expect("drawsCourse"), rust.draws_course));
    differences.extend(exact("symbolsFit", swift["symbolsFit"].as_bool().expect("symbolsFit"), rust.symbols_fit));
    differences.extend(size_difference("paperSize", &swift["paperSize"], rust.paper_size.width, rust.paper_size.height, NUMBER_VALUE));
    differences.extend(exact("range", &swift["range"], &rust.range.as_ref().map_or(Value::Null, range_json)));

    let spread = match (&swift["rotatedLayout"], &rust.rotated_layout) {
        (Value::Null, None) => Spread::default(),
        (Value::Null, Some(_)) | (_, None) => {
            differences.push(format!("rotatedLayout present {} against Swift {}", rust.rotated_layout.is_some(), !swift["rotatedLayout"].is_null()));
            Spread::default()
        }
        (swift_layout, Some(layout)) => spread(&swift_layout["items"], &layout.items, &layout.numbers, &excepted_edges(label, rust.course.id.raw_value())),
    };
    report_spread(label, &spread);
    differences.extend(spread.numbers_over.iter().cloned());
    let scale = event.map_scale as f64 / rust.course.print_scale as f64;
    let on_map = Tolerance::of(spread.d(), 1.0).for_shape(rust.window.shape);
    let on_paper = Tolerance::of(spread.d(), scale).for_shape(rust.window.shape);

    differences.extend(point_difference("mapCenter", &swift["mapCenter"], rust.map_center.point(), on_map));
    differences.extend(size_difference("size", &swift["size"], rust.size.width, rust.size.height, on_paper));
    match (&swift["fittedSize"], rust.fitted_size) {
        (Value::Null, None) => {}
        (swift_size, Some(size)) if !swift_size.is_null() => {
            differences.extend(size_difference("fittedSize", swift_size, size.width, size.height, on_paper))
        }
        _ => differences.push(format!("fittedSize {:?} against Swift {}", rust.fitted_size, swift["fittedSize"])),
    }
    differences.extend(transform_difference("paperFromMap", &swift["paperFromMap"], &rust.paper_from_map, on_paper));
    differences.extend(transform_difference("paperFromRotatedMap", &swift["paperFromRotatedMap"], &rust.paper_from_rotated_map, on_paper));
    differences.extend(point_difference("enclosureOffset", &swift["enclosureOffset"], rust.enclosure_offset, on_paper));
    match (rust.outline(), swift["outline"]["kind"].as_str()) {
        (omstr_model::sheet_layout::WindowOutline::Circle { center, radius }, Some("circle")) => {
            differences.extend(point_difference("outline center", &swift["outline"]["center"], center, on_paper));
            let swift_radius = swift["outline"]["radius"].as_f64().expect("a radius");
            let off = (swift_radius - radius).abs();
            if off > on_paper {
                differences.push(format!("outline radius: {radius} against Swift {swift_radius} ({off} over {on_paper})"));
            }
        }
        (omstr_model::sheet_layout::WindowOutline::Rectangle(rect), Some("rectangle")) => {
            differences.extend(rect_difference("outline rect", &swift["outline"]["rect"], Some(rect), on_paper));
        }
        (outline, kind) => differences.push(format!("outline {outline:?} against Swift {kind:?}")),
    }
    let outline_off = line_hausdorff(&swift_path(&swift["outlinePath"]), &rust.outline().path());
    if outline_off > on_paper + 2.0 * FLATTENING {
        differences.push(format!("outlinePath: Hausdorff distance {outline_off} over {}", on_paper + 2.0 * FLATTENING));
    }
    differences.extend(point_difference("badgeCenter plain", &swift["badgeCenter"]["plain"], rust.badge_center(false), on_paper));
    differences.extend(point_difference("badgeCenter cutLines", &swift["badgeCenter"]["cutLines"], rust.badge_center(true), on_paper));

    let mask_elements: Vec<&str> = rust.mask_course.course_controls().iter().map(|control| control.id.raw_value()).collect();
    let swift_elements: Vec<&str> = swift["maskCourseElements"].as_array().expect("maskCourseElements").iter().map(|v| v.as_str().expect("an id")).collect();
    differences.extend(exact("maskCourseElements", swift_elements, mask_elements));
    differences.extend(exact("maskSections", &swift["maskSections"], &sections_json(&rust.mask_course)));
    match (&swift["splitDrawing"], &rust.split_drawing) {
        (Value::Null, None) => {}
        (swift_drawing, Some(drawing)) if !swift_drawing.is_null() => differences.extend(drawing_differences(swift_drawing, drawing)),
        _ => differences.push(format!("splitDrawing present {} against Swift {}", rust.split_drawing.is_some(), !swift["splitDrawing"].is_null())),
    }

    if let (Some(layout), false) = (&rust.rotated_layout, swift["rotatedLayout"].is_null()) {
        differences.extend(rotated_layout_differences(label, event, swift, rust, layout));
    }
    differences
}

fn rotated_layout_differences(label: &str, event: &Event, swift: &Value, rust: &SheetWindowLayout, layout: &CourseLayout) -> Vec<String> {
    let course = event.course(&rust.course.id).expect("the window's course");
    let shown = rust.range.as_ref().map_or_else(|| event.shown_course(course), |range| course.split_range_copy(range));
    let pivot = enclosing_center(&shown_positions(event, &shown)).expect("a pivot for a rotated layout");
    let theta = rust.window.rotation_degrees;
    let turned = event.rotated_copy(pivot.into(), theta);
    let turned_course = turned.course(&course.id).expect("the turned course");
    let oracle_course = rust.range.as_ref().map_or_else(|| turned_course.clone(), |range| turned_course.split_range_copy(range));
    let center = rust.map_center.point();
    let difference = Point::new(center.x - pivot.x, center.y - pivot.y);
    let rotated = AffineTransform::rotation(SheetRotation::math_radians(theta)).apply(difference);
    let undo = AffineTransform::translation(rotated.x - difference.x, rotated.y - difference.y);
    let check = EdgeCheck {
        scene: label,
        event: &turned,
        course: &oracle_course,
        frame: Some(Rect::new(-1e6, -1e6, 2e6, 2e6)),
        undo,
        drawing: rust.split_drawing.as_ref(),
        exceptions: SHEET_LAYOUT_EXCEPTIONS,
    };
    layout_differences(&swift["rotatedLayout"], layout, &check)
}

fn sections_json(course: &Course) -> Value {
    course
        .mask
        .iter()
        .flat_map(|mask| &mask.sections)
        .map(|section| serde_json::json!({"section": section.id.raw_value(), "first": section.first.raw_value(), "last": section.last.raw_value()}))
        .collect()
}

#[test]
fn every_swift_window_layout_matches() {
    let golden = fixture("sheet-layout/windows.json");
    let layouts = fixture("course-layout/layouts.json");
    let scenes = golden["scenes"].as_array().expect("scenes");
    assert_eq!(scenes.len(), 8);
    let swift_ink = use_number_ink(SwiftNumberInk::from_golden());
    let failures = Failures::new(WINDOW_UNVERIFIED);
    let mut windows = 0;
    for scene in scenes {
        let name = scene["name"].as_str().expect("a name");
        let event = scene_event(scene, &layouts);
        for sheet_record in scene["sheets"].as_array().expect("sheets") {
            let sheet_id = sheet_record["sheet"].as_str().expect("a sheet id");
            let sheet = event.sheets.iter().find(|sheet| sheet.id.raw_value() == sheet_id).expect("the sheet");
            let found = event.window_layouts(sheet, catalog());
            let swift_windows = sheet_record["windows"].as_array().expect("windows");
            if found.len() != swift_windows.len() {
                failures.add(&format!("{name} {sheet_id}"), vec![format!("{} windows against Swift {}", found.len(), swift_windows.len())]);
                continue;
            }
            for (swift, rust) in swift_windows.iter().zip(&found) {
                windows += 1;
                let label = format!("{name} {sheet_id} {}", rust.window.id.raw_value());
                failures.add(&label, window_differences(&label, &event, swift, rust));
            }
        }
    }
    assert_eq!(windows, 38);
    failures.check("windows");
    drop(swift_ink);

    let widths = fixture("sheet-layout/number-widths.json");
    for string in widths["strings"].as_array().expect("strings") {
        let text = string["text"].as_str().expect("a text");
        let digit_height = string["digitHeight"].as_f64().expect("a digit height");
        let width = number_size(text, digit_height).width;
        assert!((width - string["width"].as_f64().expect("a width")).abs() <= NUMBER_PLACE, "{text} width {width}");
        assert_eq!(box_difference(text, text, digit_height, rect_of(&string["box"]), number_path(text, digit_height, Point::ZERO).bounding_box()), None);
    }
}

fn mask_differences(label: &str, event: &Event, copy: &Course, drawing: &SplitRangeDrawing, frame: Rect, swift: &Value) -> Vec<String> {
    let layout = event.mask_layout(copy, Some(drawing));
    let swift_edges: Vec<Value> = swift["corridorEdges"].as_array().cloned().unwrap_or_default();
    let edge_sections: Vec<String> = swift_edges.iter().map(|edge| edge["section"].as_str().expect("a section").to_owned()).collect();
    let mut differences = layout_summary_differences(layout.as_ref(), &swift["mask"], &edge_sections);
    let geometry = event.mask_geometry(copy, frame, Some(drawing));
    let swift_geometry = &swift["geometry"];
    differences.extend(exact("hasGeometry", swift["hasGeometry"].as_bool().expect("hasGeometry"), geometry.is_some()));
    let (Some(geometry), Some(layout), false) = (geometry, layout, swift_geometry.is_null()) else { return differences };
    let oracle = MaskOracle::drawn(event, copy, frame, Some(drawing));
    let departure = |part: &str| SHEET_MASK_EXCEPTIONS.iter().find(|(scene, p, _)| *scene == label && *p == part).map(|(_, _, departure)| *departure);
    differences.extend(region_ideal_differences(&oracle, &geometry));
    for (key, rust) in [
        ("whiteRange", &geometry.white_range),
        ("visibleArea", &geometry.visible_area),
        ("keptClear", &geometry.kept_clear),
        ("white", &geometry.white),
    ] {
        differences.extend(region_differences(&oracle, key, departure(key), &swift_path(&swift_geometry[key]), rust));
    }
    differences.extend(number_difference("opacity", swift_geometry["opacity"].as_f64().expect("opacity"), geometry.opacity));
    differences.extend(mask_edge_differences(&oracle, &layout, &swift_edges, departure));
    differences
}

#[test]
fn every_swift_split_range_layout_matches() {
    let golden = fixture("sheet-layout/split-ranges.json");
    let scenes = golden["scenes"].as_array().expect("scenes");
    assert_eq!(scenes.len(), 21);
    let failures = Failures::new(SPLIT_RANGE_UNVERIFIED);
    let mut ranges = 0;
    for scene in scenes {
        let name = scene["name"].as_str().expect("a name");
        let event = swift_event(&scene["event"]);
        let course = event.course(&CourseID::new(scene["course"].as_str().expect("a course"))).expect("the scene's course");
        let frame = rect_of(&scene["frame"]);
        let texts = event.split_range_number_texts(course);
        let mut numbers: Vec<_> = texts.keys().copied().collect();
        numbers.sort();
        let rust_texts: Value = numbers.iter().map(|n| serde_json::json!({"range": n, "texts": texts_json(&texts[n])})).collect();
        failures.add(name, exact("numberTexts", &scene["numberTexts"], &rust_texts).into_iter().collect());
        let found = course.split_ranges();
        let swift_ranges = scene["ranges"].as_array().expect("ranges");
        if found.len() != swift_ranges.len() {
            failures.add(name, vec![format!("{} ranges against Swift {}", found.len(), swift_ranges.len())]);
            continue;
        }
        for (swift, range) in swift_ranges.iter().zip(&found) {
            ranges += 1;
            let label = format!("{name} {}", range.number);
            let mut differences: Vec<String> = exact("range", &swift["range"], &range_json(range)).into_iter().collect();
            let length = event.split_range_length(range, course);
            differences.extend(number_difference("length millimetres", swift["length"]["millimetres"].as_f64().expect("millimetres"), length.millimetres));
            differences.extend(number_difference("length metres", swift["length"]["metres"].as_f64().expect("metres"), length.metres));
            let drawing = event.split_range_drawing(course, range);
            differences.extend(drawing_differences(&swift["drawing"], &drawing));
            let copy = course.split_range_copy(range);
            let elements: Vec<&str> = copy.course_controls().iter().map(|control| control.id.raw_value()).collect();
            let swift_elements: Vec<&str> = swift["copyElements"].as_array().expect("copyElements").iter().map(|v| v.as_str().expect("an id")).collect();
            differences.extend(exact("copyElements", swift_elements, elements));
            differences.extend(exact("copySections", &swift["copySections"], &sections_json(&copy)));
            let edits: Value = copy.mask.iter().flat_map(|mask| &mask.edits).map(|edit| Value::from(edit.id.raw_value())).collect();
            differences.extend(exact("copyEdits", &swift["copyEdits"], &edits));
            match event.split_range_layout(range, course) {
                Err(error) => differences.push(format!("layout: {error:?}")),
                Ok(layout) => {
                    let check = EdgeCheck {
                        scene: &label,
                        event: &event,
                        course: &copy,
                        frame: Some(frame),
                        undo: AffineTransform::IDENTITY,
                        drawing: Some(&drawing),
                        exceptions: SHEET_LAYOUT_EXCEPTIONS,
                    };
                    differences.extend(layout_differences(&swift["layout"], &layout, &check));
                }
            }
            differences.extend(mask_differences(&label, &event, &copy, &drawing, frame, swift));
            failures.add(&label, differences);
        }
    }
    assert_eq!(ranges, 46);
    failures.check("split ranges");
}

#[test]
fn every_swift_overview_layout_matches() {
    let golden = fixture("sheet-layout/overviews.json");
    let layouts = fixture("course-layout/layouts.json");
    let courses = golden["courses"].as_array().expect("courses");
    assert_eq!(courses.len(), 5);
    let failures = Failures::new(OVERVIEW_UNVERIFIED);
    for record in courses {
        let event = scene_event(record, &layouts);
        let id = CourseID::new(record["course"].as_str().expect("a course"));
        let course = event.course(&id).expect("the course");
        let label = format!("{} {}", record["layoutScene"].as_str().expect("a scene"), id.raw_value());
        match event.overview_layout(course) {
            Err(error) => failures.add(&label, vec![format!("overview: {error:?}")]),
            Ok(overview) => {
                let mut differences = items_differences("items", &record["items"], &overview.items, &overview.numbers);
                differences.extend(box_presence_differences("items", &record["items"], &overview.items));
                let edges = overview.pickable_items().filter(|item| matches!(item.owner, LayoutOwner::CorridorEdge(_))).count();
                differences.extend(exact("corridor edges in the overview", 0, edges));
                let numbers: Vec<&str> = overview.numbers.iter().map(|number| number.text.as_str()).collect();
                let swift_numbers: Vec<&str> = record["numbers"].as_array().expect("numbers").iter().map(|n| n.as_str().expect("a text")).collect();
                differences.extend(exact("numbers", swift_numbers, numbers));
                let spread = spread(&record["items"], &overview.items, &overview.numbers, &[]);
                report_spread(&label, &spread);
                differences.extend(spread.numbers_over);
                failures.add(&label, differences);
            }
        }
    }
    failures.check("overviews");
}

fn extent_items_differences(swift: &Value, rust: &[LayoutItem]) -> Vec<String> {
    let swift = swift.as_array().expect("extentItems");
    if swift.len() != rust.len() {
        return vec![format!("extentItems: {} against Swift {}", rust.len(), swift.len())];
    }
    swift
        .iter()
        .zip(rust)
        .enumerate()
        .flat_map(|(k, (s, r))| {
            let symbol = serde_json::to_value(r.symbol).expect("a symbol name");
            let owner = layout_compare::owner_json(&r.owner);
            let mut found = Vec::new();
            if symbol != s["symbol"] || owner != s["owner"] {
                found.push(format!("extentItems[{k}]: {symbol} {owner} against Swift {} {}", s["symbol"], s["owner"]));
            }
            found
        })
        .chain(box_presence_differences("extentItems", &Value::Array(swift.clone()), rust))
        .collect()
}

#[test]
fn every_swift_print_page_matches() {
    let golden = fixture("sheet-layout/print-pages.json");
    let layouts = fixture("course-layout/layouts.json");
    let scenes = golden["scenes"].as_array().expect("scenes");
    assert_eq!(scenes.len(), 20);
    let _swift_ink = use_number_ink(SwiftNumberInk::from_golden());
    let failures = Failures::new(PRINT_PAGE_UNVERIFIED);
    let mut courses = 0;
    for scene in scenes {
        let name = scene["name"].as_str().expect("a name");
        let event = scene_event(scene, &layouts);
        failures.add(name, rect_difference("referenceMapExtent", &scene["referenceMapExtent"], event.reference_map_extent(), PLACE).into_iter().collect());
        for record in scene["courses"].as_array().expect("courses") {
            courses += 1;
            let id = CourseID::new(record["course"].as_str().expect("a course"));
            let course = event.course(&id).expect("the course");
            let label = format!("{name} {}", id.raw_value());
            let source = if course.has_forking_elements() { event.overview_layout(course).ok() } else { event.layout(course).ok() };
            let Some(source) = source else {
                failures.add(&label, vec!["Rust has no layout for the extent".to_owned()]);
                continue;
            };
            let mut differences = extent_items_differences(&record["extentItems"], &source.items);
            let spread = spread(&record["extentItems"], &source.items, &source.numbers, &excepted_edges(name, id.raw_value()));
            report_spread(&label, &spread);
            differences.extend(spread.numbers_over.iter().cloned());
            let on_map = Tolerance::of(spread.d(), 1.0).plain;
            differences.extend(
                ((record["paperPerCanonical"].as_f64().expect("paperPerCanonical") - event.paper_per_canonical(course)).abs() > NUMBER_VALUE)
                    .then(|| format!("paperPerCanonical {}", event.paper_per_canonical(course))),
            );
            differences.extend(rect_difference("courseExtent", &record["courseExtent"], event.course_extent(course), on_map));
            differences.extend(rect_difference("automaticPrintContent", &record["automaticPrintContent"], event.automatic_print_content(course), on_map));
            let swift_page = &record["printPage"];
            match (event.print_page(course), swift_page.is_null()) {
                (None, true) => {}
                (Some(page), false) => {
                    let paper: SheetPaper = serde_json::from_value(swift_page["paper"].clone()).expect("a paper");
                    differences.extend(exact("paper", paper, page.paper));
                    differences.extend(exact("fits", swift_page["fits"].as_bool().expect("fits"), page.fits));
                    differences.extend(exact("isAutomatic", swift_page["isAutomatic"].as_bool().expect("isAutomatic"), page.is_automatic));
                    differences.extend(exact("paperName", swift_page["paperName"].as_str().expect("paperName"), page.paper_name().as_str()));
                    differences.extend(
                        ((swift_page["paperPerCanonical"].as_f64().expect("paperPerCanonical") - page.paper_per_canonical).abs() > NUMBER_VALUE)
                            .then(|| format!("page paperPerCanonical {}", page.paper_per_canonical)),
                    );
                    differences.extend(rect_difference("paperArea", &swift_page["paperArea"], Some(page.paper_area), on_map));
                    differences.extend(rect_difference("printedArea", &swift_page["printedArea"], page.printed_area, on_map));
                    differences.extend(rect_difference("frame", &swift_page["frame"], Some(page.frame), on_map));
                }
                (page, _) => differences.push(format!("printPage present {} against Swift {}", page.is_some(), !swift_page.is_null())),
            }
            failures.add(&label, differences);
        }
    }
    assert_eq!(courses, 28);
    failures.check("print pages");
}

fn corners(rect: Rect) -> [Point; 4] {
    [Point::new(rect.min_x(), rect.min_y()), Point::new(rect.max_x(), rect.min_y()), Point::new(rect.min_x(), rect.max_y()), Point::new(rect.max_x(), rect.max_y())]
}

fn ink_reach(rust: &SheetWindowLayout, scale: f64, inks: &[Rect]) -> Vec<(f64, f64)> {
    let center = rust.map_center.point();
    let (half_width, half_height) = ((rust.size.width / 2.0 - SheetMeasure::MARGIN) / scale, (rust.size.height / 2.0 - SheetMeasure::MARGIN) / scale);
    let points = inks.iter().flat_map(|ink| corners(*ink));
    match rust.window.shape {
        WindowShape::Circle => vec![(points.map(|p| p.distance(center)).fold(0.0, f64::max), half_width)],
        WindowShape::Rectangle => {
            let points: Vec<Point> = points.collect();
            vec![
                (points.iter().map(|p| (p.x - center.x).abs()).fold(0.0, f64::max), half_width),
                (points.iter().map(|p| (p.y - center.y).abs()).fold(0.0, f64::max), half_height),
            ]
        }
    }
}

fn report_bundled_window(label: &str, swift: &Value, rust: &SheetWindowLayout, scale: f64) {
    if std::env::var_os("OMSTR_PRINT_WINDOWS").is_none() {
        return;
    }
    let numbers = rust.rotated_layout.as_ref().map_or(&[][..], |layout| &layout.numbers[..]);
    let side = numbers.iter().flat_map(|number| box_limits(&number.text, number.digit_height)).fold(0.0, f64::max);
    let reach = match rust.window.shape {
        WindowShape::Circle => std::f64::consts::SQRT_2 * side,
        WindowShape::Rectangle => side,
    };
    let center = numbers_of(&swift["mapCenter"]);
    let size = numbers_of(&swift["size"]);
    let moved = (center[0] - rust.map_center.x).abs().max((center[1] - rust.map_center.y).abs());
    let grown = (size[0] - rust.size.width).abs().max((size[1] - rust.size.height).abs());
    eprintln!("window {label} mapCenter {moved:e} within {reach:e} size {grown:e} within {:e}", 2.0 * reach * scale);
}

#[test]
fn bundled_number_ink_meets_the_edge_of_every_fitted_window_and_course_extent() {
    let layouts = fixture("course-layout/layouts.json");
    let mut differences = Vec::new();
    let mut windows = 0;
    for scene in fixture("sheet-layout/windows.json")["scenes"].as_array().expect("scenes") {
        let name = scene["name"].as_str().expect("a name");
        let event = scene_event(scene, &layouts);
        for sheet_record in scene["sheets"].as_array().expect("sheets") {
            let sheet_id = sheet_record["sheet"].as_str().expect("a sheet id");
            let sheet = event.sheets.iter().find(|sheet| sheet.id.raw_value() == sheet_id).expect("the sheet");
            for (swift, rust) in sheet_record["windows"].as_array().expect("windows").iter().zip(event.window_layouts(sheet, catalog())) {
                if rust.window.manual_frame.is_some() || rust.rotated_layout.is_none() {
                    continue;
                }
                windows += 1;
                let label = format!("{name} {sheet_id} {}", rust.window.id.raw_value());
                let scale = event.map_scale as f64 / rust.course.print_scale as f64;
                report_bundled_window(&label, swift, &rust, scale);
                let inks: Vec<Rect> = rust.enclosed_items().iter().filter_map(|item| item.bounding_box()).collect();
                for (reach, edge) in ink_reach(&rust, scale, &inks) {
                    if (reach - edge).abs() > PLACE {
                        differences.push(format!("{label}: the outermost ink reaches {reach} against the window's inner edge {edge}"));
                    }
                }
            }
        }
    }
    let mut extents = 0;
    for scene in fixture("sheet-layout/print-pages.json")["scenes"].as_array().expect("scenes") {
        let name = scene["name"].as_str().expect("a name");
        let event = scene_event(scene, &layouts);
        for record in scene["courses"].as_array().expect("courses") {
            let course = event.course(&CourseID::new(record["course"].as_str().expect("a course"))).expect("the course");
            let Some(extent) = event.course_extent(course) else { continue };
            let layout = if course.has_forking_elements() { event.overview_layout(course).ok() } else { event.layout(course).ok() }.expect("a layout");
            extents += 1;
            let inks: Vec<Rect> = layout.items.iter().filter(|item| !item.is_special()).filter_map(|item| item.bounding_box()).collect();
            let outer = [
                inks.iter().map(|ink| ink.min_x()).fold(f64::INFINITY, f64::min),
                inks.iter().map(|ink| ink.min_y()).fold(f64::INFINITY, f64::min),
                inks.iter().map(|ink| ink.max_x()).fold(f64::NEG_INFINITY, f64::max),
                inks.iter().map(|ink| ink.max_y()).fold(f64::NEG_INFINITY, f64::max),
            ];
            if outer.iter().zip(sides(extent)).any(|(ink, side)| (ink - side).abs() > PLACE) {
                differences.push(format!("{name} {}: the outermost ink {outer:?} against the course extent {:?}", course.id.raw_value(), sides(extent)));
            }
        }
    }
    assert_eq!((windows, extents), (27, 25));
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
