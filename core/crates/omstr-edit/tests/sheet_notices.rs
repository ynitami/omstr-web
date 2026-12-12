mod support;

use std::collections::{HashMap, HashSet};

use omstr_edit::north_line_rules::{set_omits_north_lines, shown_course};
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_notices::{
    sheet_notices, SheetNotice, SheetNoticeContext, SheetNoticeCounterpart, SheetNoticeKind, SheetNoticeSubject,
};
use omstr_model::course_mask::{CourseMask, LengthUnit, MapLength, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Underlay, UnderlayID,
    UnderlayKind,
};
use omstr_model::north_line_omission::UnderlayNorthLineSymbols;
use omstr_model::north_lines::{DrawnNorthLineExtent, NorthAngleReference};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{PaperPoint, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_model::symbol_hiding::UnderlaySymbolHiding;
use omstr_text::FontLibrary;

fn course_id() -> CourseID {
    CourseID::new("course-turn")
}

fn map() -> UnderlayID {
    UnderlayID::new("map")
}

fn event(rotations: &[f64], extent: DrawnNorthLineExtent, white: bool) -> Event {
    let mut event = Event::new("North", 10000);
    let spots = [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("42", ControlKind::Control, 47.0, -26.0), ("f", ControlKind::Finish, 6.0, -55.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut turned = Course::new(course_id(), "回す", 10000);
    turned.elements = spots
        .iter()
        .map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("c-{id}")), ControlID::new(*id))))
        .collect();
    turned.print_area = Some(MapRect { min_x: 0.0, min_y: -70.0, max_x: 70.0, max_y: 0.0 });
    if white {
        let mask = CourseMask {
            sections: vec![MaskSection::new(MaskSectionID::new("w"), CourseControlID::new("c-41"), CourseControlID::new("c-42"), MaskStyle::Window)],
            ..CourseMask::default()
        };
        turned.mask = Some(mask);
    }
    event.courses = vec![turned];
    event.drawn_north_lines.extent = extent;
    let mut sheet = PrintSheet::new(SheetID::new("sheet"), "回す練習");
    sheet.paper = SheetPaper::A4_LANDSCAPE;
    sheet.draws_title = false;
    sheet.draws_cut_lines = false;
    sheet.windows = rotations
        .iter()
        .enumerate()
        .map(|(index, degrees)| {
            let mut window = SheetWindow::new(
                SheetWindowID::new(format!("w{}", index + 1)),
                course_id(),
                WindowShape::Circle,
                PaperPoint::new(50.0 + index as f64 * 60.0, 100.0),
            );
            window.rotation_degrees = *degrees;
            window
        })
        .collect();
    event.sheets = vec![sheet];
    event
}

fn default_event(rotations: &[f64]) -> Event {
    event(rotations, DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, false)
}

fn set(codes: &[&str]) -> HashSet<String> {
    codes.iter().map(|code| code.to_string()).collect()
}

fn symbols(codes: &[&str], used: &[&str]) -> UnderlayNorthLineSymbols {
    UnderlayNorthLineSymbols { codes: HashMap::from([(map(), set(codes))]), used_codes: HashMap::from([(map(), set(used))]) }
}

fn all_notices(event: &Event, north_lines: Option<&UnderlayNorthLineSymbols>) -> Vec<SheetNotice> {
    let library = FontLibrary::latin_only();
    let measures = TitleMeasures::BUNDLED;
    let context = SheetNoticeContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() };
    sheet_notices(event, north_lines, &context)
}

fn noticed(event: &Event, north_lines: Option<&UnderlayNorthLineSymbols>) -> Vec<usize> {
    all_notices(event, north_lines)
        .into_iter()
        .filter(|notice| notice.kind == SheetNoticeKind::NorthLines)
        .filter_map(|notice| match notice.subject {
            SheetNoticeSubject::Window { number, .. } => Some(number),
            SheetNoticeSubject::Title => None,
        })
        .collect()
}

#[test]
fn only_turned_windows_are_noticed() {
    assert_eq!(noticed(&default_event(&[0.0, 90.0, 135.0, 200.0]), Some(&symbols(&["601.0"], &["601.0"]))), vec![2, 3, 4]);
}

#[test]
fn the_message_and_tag_say_the_north_can_be_told() {
    let notices = all_notices(&default_event(&[135.0]), Some(&symbols(&["601.0"], &["601.0"])));
    let notice = notices.iter().find(|notice| notice.kind == SheetNoticeKind::NorthLines).unwrap();
    assert_eq!(notice.message(), "シート「回す練習」 窓 1 の地図を回していますが、磁北線が出ています（北が分かります）");
    assert_eq!(notice.kind.tag(), "磁北線あり");
}

#[test]
fn an_omitting_course_is_never_noticed() {
    let mut omitting = event(&[90.0, 135.0], DrawnNorthLineExtent::WholeMap, false);
    set_omits_north_lines(&mut omitting, true, &course_id()).unwrap();
    assert_eq!(noticed(&omitting, Some(&symbols(&["601.0"], &["601.0"]))), Vec::<usize>::new());
}

#[test]
fn hiding_the_north_line_symbol_everywhere_stops_the_underlay_line_notice() {
    let mut hiding = default_event(&[135.0]);
    hiding.courses[0].symbol_hiding = vec![UnderlaySymbolHiding { underlay: map(), hidden_everywhere: vec!["601.0".to_string()], hidden_in_white: vec![] }];
    assert_eq!(noticed(&hiding, Some(&symbols(&["601.0"], &["601.0"]))), Vec::<usize>::new());
    hiding.drawn_north_lines.extent = DrawnNorthLineExtent::WholeMap;
    assert_eq!(noticed(&hiding, Some(&symbols(&["601.0"], &["601.0"]))), vec![1]);
}

#[test]
fn whole_map_drawn_lines_are_noticed_without_underlay_lines() {
    assert_eq!(noticed(&event(&[135.0], DrawnNorthLineExtent::WholeMap, false), Some(&symbols(&[], &[]))), vec![1]);
    assert_eq!(noticed(&default_event(&[135.0]), Some(&symbols(&[], &[]))), Vec::<usize>::new());
}

#[test]
fn unknown_or_non_ocad_underlays_alone_are_not_noticed() {
    let scan = UnderlayID::new("scan");
    let pdf_only = UnderlayNorthLineSymbols { codes: HashMap::from([(scan.clone(), set(&[]))]), used_codes: HashMap::from([(scan, set(&[]))]) };
    assert_eq!(noticed(&default_event(&[135.0]), Some(&pdf_only)), Vec::<usize>::new());
}

#[test]
fn north_line_symbols_that_the_map_does_not_use_are_not_noticed() {
    assert_eq!(noticed(&default_event(&[135.0]), Some(&symbols(&["601.0"], &[]))), Vec::<usize>::new());
}

#[test]
fn a_chosen_unused_symbol_stops_drawn_lines_in_the_white_as_the_export_does() {
    assert_eq!(noticed(&event(&[135.0], DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, true), Some(&symbols(&["601.0"], &[]))), Vec::<usize>::new());
    assert_eq!(noticed(&event(&[135.0], DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone, true), Some(&symbols(&[], &[]))), vec![1]);
}

#[test]
fn unread_underlays_give_no_north_line_notice() {
    assert_eq!(noticed(&event(&[135.0], DrawnNorthLineExtent::WholeMap, false), None), Vec::<usize>::new());
}

#[test]
fn no_spacing_or_true_north_without_georeferencing_gives_no_drawn_line_notice() {
    let mut flat = event(&[135.0], DrawnNorthLineExtent::WholeMap, false);
    flat.drawn_north_lines.spacing = MapLength::new(0.0, LengthUnit::MapMillimetres);
    assert_eq!(noticed(&flat, Some(&symbols(&[], &[]))), Vec::<usize>::new());
    let mut true_north = event(&[135.0], DrawnNorthLineExtent::WholeMap, false);
    true_north.drawn_north_lines.angle_reference = NorthAngleReference::TrueNorth;
    assert_eq!(noticed(&true_north, Some(&symbols(&[], &[]))), Vec::<usize>::new());
}

#[test]
fn the_toggle_is_one_edit_that_can_be_undone() {
    let before = default_event(&[135.0]);
    let mut after = before.clone();
    set_omits_north_lines(&mut after, true, &course_id()).unwrap();
    assert!(after.course(&course_id()).unwrap().omits_north_lines);
    assert_eq!(noticed(&after, Some(&symbols(&["601.0"], &["601.0"]))), Vec::<usize>::new());
    set_omits_north_lines(&mut after, false, &course_id()).unwrap();
    assert_eq!(after, before);
    assert!(set_omits_north_lines(&mut after, true, &CourseID::new("missing")).is_err());
}

#[test]
fn stage_one_never_draws_the_omitted_lines_but_the_hidden_symbol_toggle_does_in_later_stages() {
    let mut omitting = Course::new(course_id(), "回す", 10000);
    omitting.omits_north_lines = true;
    assert!(shown_course(&omitting, Stage::Map, true).omits_north_lines);
    assert!(shown_course(&omitting, Stage::Map, false).omits_north_lines);
    assert!(!shown_course(&omitting, Stage::Output, true).omits_north_lines);
    assert!(shown_course(&omitting, Stage::Output, false).omits_north_lines);
}

fn kinds_of(event: &Event) -> Vec<SheetNoticeKind> {
    all_notices(event, None).into_iter().map(|notice| notice.kind).collect()
}

#[test]
fn a_window_near_the_paper_edge_is_noticed_and_one_in_the_middle_is_not() {
    let mut event = default_event(&[0.0]);
    assert_eq!(kinds_of(&event), Vec::<SheetNoticeKind>::new());
    event.sheets[0].windows[0].paper_center = PaperPoint::new(2.0, 100.0);
    assert!(kinds_of(&event).contains(&SheetNoticeKind::PaperEdge));
}

#[test]
fn two_windows_on_the_same_spot_overlap_and_name_each_other() {
    let mut event = default_event(&[0.0, 0.0]);
    event.sheets[0].windows[1].paper_center = event.sheets[0].windows[0].paper_center;
    let overlap: Vec<SheetNotice> = all_notices(&event, None).into_iter().filter(|notice| notice.kind == SheetNoticeKind::Overlap).collect();
    assert_eq!(overlap.len(), 1);
    assert_eq!(overlap[0].counterpart, Some(SheetNoticeCounterpart::Window { number: 1 }));
    assert_eq!(overlap[0].message(), "シート「回す練習」 窓 2が窓 1 と重なっています");
}

#[test]
fn a_window_that_leaves_the_reference_map_is_noticed_as_outside() {
    let mut event = default_event(&[0.0]);
    let mut underlay = Underlay::new(map(), UnderlayKind::Ocad, "map.ocd");
    underlay.extent = Some(MapRect { min_x: 0.0, min_y: -70.0, max_x: 70.0, max_y: 0.0 });
    event.underlays = vec![underlay];
    event.reference_underlay_id = Some(map());
    event.underlays[0].extent = Some(MapRect { min_x: 1000.0, min_y: 1000.0, max_x: 1010.0, max_y: 1010.0 });
    assert!(kinds_of(&event).contains(&SheetNoticeKind::OutsideMap));
}

fn named(path: &str) -> String {
    omstr_model::north_line_omission::NorthLineOmission::name(&Underlay::new(map(), UnderlayKind::Ocad, path))
}

#[test]
fn the_underlay_name_in_a_north_line_notice_is_the_last_path_component() {
    assert_eq!(named("maps/a.ocd"), "a.ocd");
    assert_eq!(named("maps/a.ocd/"), "a.ocd");
    assert_eq!(named("/"), "/");
    assert_eq!(named("//"), "/");
    assert_eq!(named(""), "");
}

#[test]
fn mask_and_split_notice_messages_read_as_swift_wrote_them() {
    use omstr_edit::mask_notices::{MaskNotice, MaskNoticeKind};
    use omstr_edit::split_notices::{SplitNotice, SplitNoticeKind};
    use omstr_model::course_mask::MaskEditID;
    let mask = |kind| MaskNotice { course: course_id(), course_name: "A".to_string(), edit: MaskEditID::new("e"), kind }.message();
    assert_eq!(mask(MaskNoticeKind::WhitensSectionControl), "A: 白を足す手修正が、マスク区間のコントロールの位置を白くしています");
    assert_eq!(mask(MaskNoticeKind::WhitensSectionRoute), "A: 白を足す手修正が、マスク区間の見える領域（window は R、コリドーは W/2 の内側）を白くしています");
    assert_eq!(mask(MaskNoticeKind::WhitensKeptClearArea), "A: 白を足す手修正が、マスク区間の外のレッグとコントロールを守る距離の内側を白くしています");
    let split = SplitNotice { course: course_id(), course_name: "A".to_string(), range: 2, kind: SplitNoticeKind::NotOnAnySheet };
    assert_eq!(split.message(), "Aの分割範囲 2 がどのシートにも入っていません");
}

#[test]
fn a_circle_wider_than_the_map_is_outside_even_when_its_centre_is_inside() {
    use omstr_model::symbology::CourseSymbolCatalog;
    let mut event = default_event(&[0.0]);
    let layouts = event.window_layouts(&event.sheets[0], CourseSymbolCatalog::isom2017_2());
    let layout = &layouts[0];
    let height = layout.paper_size.height;
    let inverse = layout.paper_from_map.inverted().unwrap();
    let centre = omstr_path::Point::new(layout.window.paper_center.x, height - layout.window.paper_center.y).applying(&inverse);
    let mut underlay = Underlay::new(map(), UnderlayKind::Ocad, "map.ocd");
    underlay.extent = Some(MapRect { min_x: centre.x - 0.5, min_y: centre.y - 0.5, max_x: centre.x + 0.5, max_y: centre.y + 0.5 });
    event.underlays = vec![underlay];
    event.reference_underlay_id = Some(map());
    assert!(kinds_of(&event).contains(&SheetNoticeKind::OutsideMap));
    event.underlays[0].extent = Some(MapRect { min_x: centre.x - 500.0, min_y: centre.y - 500.0, max_x: centre.x + 500.0, max_y: centre.y + 500.0 });
    assert!(!kinds_of(&event).contains(&SheetNoticeKind::OutsideMap));
}
