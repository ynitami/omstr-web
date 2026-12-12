#[path = "support/golden_shapes.rs"]
mod golden_shapes;
#[path = "support/sheet_subject.rs"]
mod sheet_subject;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use std::collections::HashSet;

use golden_shapes::line_hausdorff;
use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutOwner, LayoutShape};
use omstr_model::event::{ControlID, CourseControlID, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_layout::{smallest_enclosing_circle, SheetGeometry, SheetRotation, SheetWindowLayout, WindowOutline};
use omstr_model::sheet_title::{SheetTitle, TitleMeasures};
use omstr_model::symbology::CourseSymbolID;
use omstr_path::{AffineTransform, Path, Point};
use omstr_text::{BundledFace, FontLibrary};

const CORRIDOR_EDGE_SHIFT: f64 = 1e-5;

fn subject() -> Event {
    sheet_subject::event(false)
}

fn outline_path(item: &LayoutItem) -> &Path {
    match &item.shape {
        LayoutShape::Fill(path) => path,
        LayoutShape::Stroke(stroke) => &stroke.path,
    }
}

fn is_hatch(item: &LayoutItem) -> bool {
    matches!(&item.shape, LayoutShape::Stroke(stroke) if stroke.clip.is_some())
}

fn plain_layout(event: &Event) -> CourseLayout<'static> {
    event.layout(event.course(&sheet_subject::course_id()).unwrap()).unwrap()
}

fn turned_layout(event: &Event, degrees: f64, pivot: MapPoint) -> CourseLayout<'static> {
    let copy = event.rotated_copy(pivot, degrees);
    copy.layout(copy.course(&sheet_subject::course_id()).unwrap()).unwrap()
}

fn turned_distance(plain: &LayoutItem, transform: &AffineTransform, turned: &LayoutItem) -> f64 {
    line_hausdorff(&outline_path(plain).transformed(transform), outline_path(turned))
}

fn window(shape: WindowShape, x: f64, y: f64, degrees: f64) -> SheetWindow {
    let mut window = SheetWindow::new(SheetWindowID::new("window"), sheet_subject::course_id(), shape, PaperPoint::new(x, y));
    window.rotation_degrees = degrees;
    window
}

fn window_layout<'a>(event: &Event, window: &SheetWindow) -> SheetWindowLayout<'a> {
    event.window_layout(window, 1, SheetPaper::A4_LANDSCAPE, omstr_model::symbology::CourseSymbolCatalog::isom2017_2()).unwrap()
}

fn number_center(layout: &CourseLayout, id: &CourseControlID) -> Point {
    layout.numbers.iter().find(|number| &number.course_control == id).unwrap().center.point()
}

fn rotation(degrees: f64) -> AffineTransform {
    AffineTransform::rotation(SheetRotation::math_radians(degrees))
}

#[test]
fn the_turned_layout_is_the_plain_layout_turned_except_numbers_and_upright_specials() {
    let event = subject();
    let plain = plain_layout(&event);
    for degrees in [90.0, 135.0, 200.0, 300.0] {
        let turned = turned_layout(&event, degrees, sheet_subject::pivot());
        assert_eq!(plain.items.len(), turned.items.len());
        let about = SheetRotation::about(sheet_subject::pivot().point(), degrees);
        let mut compared = HashSet::new();
        for (a, b) in plain.items.iter().zip(&turned.items) {
            if matches!(a.owner, LayoutOwner::Number(_)) {
                continue;
            }
            if [CourseSymbolID::FirstAidPost, CourseSymbolID::RefreshmentPoint].contains(&a.symbol) || is_hatch(a) {
                continue;
            }
            compared.insert(a.symbol);
            assert!(turned_distance(a, &about, b) <= 0.01, "{:?} at {degrees}°", a.symbol);
        }
        let wanted = [
            CourseSymbolID::Start,
            CourseSymbolID::Control,
            CourseSymbolID::Finish,
            CourseSymbolID::CourseLine,
            CourseSymbolID::CrossingPoint,
            CourseSymbolID::OutOfBoundsArea,
        ];
        assert!(wanted.iter().all(|symbol| compared.contains(symbol)), "{compared:?}");
    }
}

#[test]
fn corridor_edges_and_circle_gaps_turn_with_the_course() {
    let event = subject();
    let plain = plain_layout(&event);
    let turned = turned_layout(&event, 135.0, sheet_subject::pivot());
    let about = SheetRotation::about(sheet_subject::pivot().point(), 135.0);
    let edges: Vec<_> = plain.items.iter().zip(&turned.items).filter(|(a, _)| matches!(a.owner, LayoutOwner::CorridorEdge(_))).collect();
    assert!(!edges.is_empty());
    for (a, b) in edges {
        assert!(turned_distance(a, &about, b) <= 0.01);
    }
    let (a, b) = plain.items.iter().zip(&turned.items).find(|(a, _)| a.owner == LayoutOwner::Control(CourseControlID::new("cc-42"))).unwrap();
    assert!(turned_distance(a, &about, b) <= 0.01);
}

#[test]
fn numbers_stay_upright_and_offsets_turn_with_the_map() {
    let event = subject();
    let degrees = 135.0;
    let plain = plain_layout(&event);
    let turned = turned_layout(&event, degrees, sheet_subject::pivot());
    let copy = event.rotated_copy(sheet_subject::pivot(), degrees);
    for (a, b) in plain.items.iter().zip(&turned.items) {
        let LayoutOwner::Number(id) = &a.owner else { continue };
        let (before, after) = (number_center(&plain, id), number_center(&turned, id));
        let shift = AffineTransform::translation(after.x - before.x, after.y - before.y);
        assert!(turned_distance(a, &shift, b) <= 0.01, "{id:?}");
    }
    for id in ["41", "43"] {
        let plain_control = event.control(&ControlID::new(id)).unwrap().position;
        let turned_control = copy.control(&ControlID::new(id)).unwrap().position;
        let course_control = CourseControlID::new(format!("cc-{id}"));
        let plain_number = number_center(&plain, &course_control);
        let turned_number = number_center(&turned, &course_control);
        let offset = rotation(degrees).apply(Point::new(plain_number.x - plain_control.x, plain_number.y - plain_control.y));
        assert!((turned_number.x - turned_control.x - offset.x).abs() <= 1e-9);
        assert!((turned_number.y - turned_control.y - offset.y).abs() <= 1e-9);
    }
}

#[test]
fn numbers_without_offsets_are_placed_again_for_the_paper() {
    let event = subject();
    let plain = plain_layout(&event);
    let turned = turned_layout(&event, 90.0, sheet_subject::pivot());
    let copy = event.rotated_copy(sheet_subject::pivot(), 90.0);
    let id = CourseControlID::new("cc-44");
    let plain_number = number_center(&plain, &id);
    let turned_number = number_center(&turned, &id);
    let plain_control = event.control(&ControlID::new("44")).unwrap().position;
    let turned_control = copy.control(&ControlID::new("44")).unwrap().position;
    let before = Point::new(plain_number.x - plain_control.x, plain_number.y - plain_control.y);
    let after = Point::new(turned_number.x - turned_control.x, turned_number.y - turned_control.y);
    let turned_before = AffineTransform::rotation(-std::f64::consts::FRAC_PI_2).apply(before);
    assert!((after.x - turned_before.x).hypot(after.y - turned_before.y) > 1e-3);
}

#[test]
fn moving_the_pivot_only_shifts_the_layout() {
    let event = subject();
    let pivot = sheet_subject::pivot();
    let first = turned_layout(&event, 135.0, pivot);
    let other = MapPoint::new(pivot.x + 13.7, pivot.y - 4.2);
    let second = turned_layout(&event, 135.0, other);
    let difference = Point::new(other.x - pivot.x, other.y - pivot.y);
    let turned = rotation(135.0).apply(difference);
    let shift = AffineTransform::translation(difference.x - turned.x, difference.y - turned.y);
    for (a, b) in first.items.iter().zip(&second.items) {
        let limit = if matches!(a.owner, LayoutOwner::CorridorEdge(_)) { CORRIDOR_EDGE_SHIFT } else { 1e-6 };
        let distance = turned_distance(a, &shift, b);
        assert!(distance <= limit, "{:?} {distance}", a.owner);
    }
    for (a, b) in first.numbers.iter().zip(&second.numbers) {
        let moved = shift.apply(a.center.point());
        assert!((moved.x - b.center.x).abs() <= 1e-6);
        assert!((moved.y - b.center.y).abs() <= 1e-6);
    }
}

#[test]
fn a_quarter_turn_puts_north_on_the_right_and_paper_y_counts_down() {
    let event = subject();
    let layout = window_layout(&event, &window(WindowShape::Circle, 100.0, 80.0, 90.0));
    let center = layout.paper_from_map.apply(layout.map_center.point());
    let north = layout.paper_from_map.apply(Point::new(layout.map_center.x, layout.map_center.y + 10.0));
    assert!((center.x - 100.0).abs() <= 1e-9);
    assert!((center.y - (210.0 - 80.0)).abs() <= 1e-9);
    assert!(north.x - center.x > 9.99);
    assert!((north.y - center.y).abs() <= 1e-9);
    assert_eq!(SheetGeometry::new(SheetPaper::A4_LANDSCAPE).pdf_point(PaperPoint::new(10.0, 20.0)), Point::new(10.0, 190.0));
}

#[test]
fn the_drawn_layout_sits_on_the_map_through_both_transforms() {
    let event = subject();
    for degrees in [0.0, 90.0, 135.0] {
        let layout = window_layout(&event, &window(WindowShape::Rectangle, 120.0, 90.0, degrees));
        let control = event.control(&ControlID::new("42")).unwrap().position.point();
        let rotated = layout.rotated_layout.as_ref().unwrap();
        let drawn = rotated.items.iter().find(|item| item.owner == LayoutOwner::Control(CourseControlID::new("cc-42"))).unwrap();
        let points: Vec<Point> = outline_path(drawn).flatten(1e-4).into_iter().flat_map(|line| line.points).collect();
        let (circle_center, _) = smallest_enclosing_circle(&points);
        let via_map = layout.paper_from_map.apply(control);
        let via_symbols = layout.paper_from_rotated_map.apply(circle_center);
        assert!((via_map.x - via_symbols.x).abs() <= 0.05, "{degrees}°");
        assert!((via_map.y - via_symbols.y).abs() <= 0.05, "{degrees}°");
    }
}

fn enclosed_corners(layout: &SheetWindowLayout) -> Vec<Point> {
    layout
        .enclosed_items()
        .iter()
        .filter_map(|item| item.bounding_box())
        .flat_map(|found| {
            [
                Point::new(found.min_x(), found.min_y()),
                Point::new(found.max_x(), found.min_y()),
                Point::new(found.min_x(), found.max_y()),
                Point::new(found.max_x(), found.max_y()),
            ]
        })
        .map(|corner| layout.paper_from_rotated_map.apply(corner))
        .collect()
}

#[test]
fn fitted_size_is_the_enclosed_symbols_plus_three_millimetres() {
    let event = subject();
    let rectangle = window_layout(&event, &window(WindowShape::Rectangle, 100.0, 100.0, 0.0));
    let corners = enclosed_corners(&rectangle);
    let min_x = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let max_x = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let min_y = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let max_y = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
    assert!((rectangle.size.width - (max_x - min_x + 6.0)).abs() <= 1e-9);
    assert!((rectangle.size.height - (max_y - min_y + 6.0)).abs() <= 1e-9);
    assert!(((min_x + max_x) / 2.0 - 100.0).abs() <= 1e-9);
    assert!(((min_y + max_y) / 2.0 - (210.0 - 100.0)).abs() <= 1e-9);

    let circle = window_layout(&event, &window(WindowShape::Circle, 100.0, 100.0, 30.0));
    let farthest = enclosed_corners(&circle).iter().map(|p| (p.x - 100.0).hypot(p.y - 110.0)).fold(f64::NEG_INFINITY, f64::max);
    assert!((farthest - (circle.size.width / 2.0 - 3.0)).abs() <= 1e-6);
    assert_eq!(circle.size.height, circle.size.width);
    assert!(circle.symbols_fit);
}

#[test]
fn special_symbols_are_not_enclosed() {
    let placed = window(WindowShape::Rectangle, 100.0, 100.0, 45.0);
    let near_event = subject();
    let far_event = sheet_subject::event(true);
    let near = window_layout(&near_event, &placed);
    let far = window_layout(&far_event, &placed);
    assert_eq!(near.size, far.size);
    assert!(!far.enclosed_items().iter().any(|item| item.is_special()));
    assert_eq!(far.special_items().len(), near.special_items().len() + 2);
}

#[test]
fn turning_can_change_the_fitted_size() {
    let event = subject();
    let sizes: Vec<_> = [0.0, 45.0].iter().map(|&degrees| window_layout(&event, &window(WindowShape::Rectangle, 100.0, 100.0, degrees)).size).collect();
    assert_ne!(sizes[0], sizes[1]);
}

#[test]
fn the_number_badge_sits_up_and_left_outside_the_window_or_its_cut_line() {
    let event = subject();
    for (shape, cut) in [(WindowShape::Circle, false), (WindowShape::Circle, true), (WindowShape::Rectangle, false), (WindowShape::Rectangle, true)] {
        let layout = window_layout(&event, &window(shape, 140.0, 100.0, 0.0));
        let badge = layout.badge_center(cut);
        let outer = layout.outer_outline(cut);
        assert!((outer.distance(badge) - (0.8 + 3.4)).abs() <= 1e-9, "{shape:?} {cut}");
        assert!(badge.x < 140.0);
        assert!(badge.y < 100.0);
        match outer {
            WindowOutline::Circle { center, .. } => assert!(((center.x - badge.x) - (center.y - badge.y)).abs() <= 1e-9),
            WindowOutline::Rectangle(rect) => assert!(((rect.min_x() - badge.x) - (rect.min_y() - badge.y)).abs() <= 1e-9),
        }
        assert_eq!(layout.occupied_outlines(true, cut).len(), 2);
        assert_eq!(layout.occupied_outlines(false, cut).len(), 1);
    }
}

#[test]
fn the_title_lists_the_windows_with_length_and_orientation() {
    let mut event = subject();
    let mut other = event.courses[0].clone();
    other.id = CourseID::new("course-other");
    other.name = "別".to_string();
    event.courses.push(other.clone());
    let mut sheet = PrintSheet::new(SheetID::new("sheet"), "回す練習 2 本");
    let mut second = window(WindowShape::Circle, 160.0, 60.0, 135.0);
    second.id = SheetWindowID::new("window-other");
    second.course = other.id.clone();
    sheet.windows = vec![window(WindowShape::Circle, 60.0, 60.0, 0.0), second];
    let entries = SheetTitle::entries(&event, &sheet);
    assert_eq!(entries.scale.as_deref(), Some("1:10000"));
    let length = format!("{:.2} km", event.length(&event.courses[0]).metres / 1000.0);
    let details: Vec<&str> = entries.windows.iter().map(|entry| entry.detail.as_str()).collect();
    assert_eq!(details, [format!("{length}・北が上"), format!("{length}・135° 回した地図")]);
    let names: Vec<&str> = entries.windows.iter().map(|entry| entry.course.as_str()).collect();
    assert_eq!(names, ["回す", "別"]);

    event.courses[1].print_scale = 15000;
    let mixed = SheetTitle::entries(&event, &sheet);
    assert_eq!(mixed.scale, None);
    assert!(mixed.windows.iter().any(|entry| entry.detail.starts_with("1:15000・")));
    assert_eq!(SheetTitle::orientation_text(359.6, false), "北が上");
}

fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

#[test]
fn the_title_layout_lists_the_windows_and_sits_at_the_top_right() {
    let library = japanese_library();
    let mut event = subject();
    let mut other = event.courses[0].clone();
    other.id = CourseID::new("course-other");
    other.name = "別".to_string();
    event.courses.push(other.clone());
    let mut sheet = PrintSheet::new(SheetID::new("sheet"), "回す練習 2 本");
    let mut second = window(WindowShape::Circle, 160.0, 60.0, 135.0);
    second.id = SheetWindowID::new("window-other");
    second.course = other.id.clone();
    sheet.windows = vec![window(WindowShape::Circle, 60.0, 60.0, 0.0), second];
    let length = format!("{:.2} km", event.length(&event.courses[0]).metres / 1000.0);
    let layout = SheetTitle::layout(&event, &sheet, &library, &TitleMeasures::BUNDLED);
    let texts: Vec<&str> = layout.lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["回す練習 2 本".to_string(), "1:10000".to_string(), "回す".to_string(), format!("{length}・北が上"), "別".to_string(), format!("{length}・135° 回した地図")]);
    assert!(layout.lines.iter().all(|line| line.glyphs.missing.is_empty()));
    assert!((layout.bounds.max_x() - (297.0 - 10.0)).abs() <= 1e-9);
    assert!((layout.bounds.min_y() - 10.0).abs() <= 1e-9);
    let reach = layout.bounds.inset_by(-1e-9, -1e-9);
    assert!(layout.lines.iter().all(|line| reach.contains(Point::new(line.baseline_origin.x + line.width, line.baseline_origin.y))));

    event.courses[1].print_scale = 15000;
    sheet.title_position = Some(PaperPoint { x: 30.0, y: 150.0 });
    let mixed = SheetTitle::layout(&event, &sheet, &library, &TitleMeasures::BUNDLED);
    assert!(!mixed.lines.iter().any(|line| line.text == "1:10000"));
    assert!(mixed.lines[2..].iter().any(|line| line.text.starts_with("1:15000・")));
    assert!(mixed.lines.iter().all(|line| line.glyphs.missing.is_empty()));
    assert_eq!((mixed.bounds.x, mixed.bounds.y), (30.0, 150.0));
    assert_eq!(SheetTitle::orientation_text(359.6, false), "北が上");
}
