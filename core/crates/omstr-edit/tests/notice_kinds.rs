mod support;

use omstr_edit::mask_notices::{mask_notices, MaskNotice, MaskNoticeKind};
use omstr_edit::sheet_notices::{sheet_notices, SheetNotice, SheetNoticeContext, SheetNoticeKind};
use omstr_edit::split_notices::{split_notices, SplitNotice, SplitNoticeKind};
use omstr_model::course_mask::{CourseMask, MaskEdit, MaskEditID, MaskEditOperation, MaskSection, MaskSectionID, MaskShape, MaskStyle};
use omstr_model::course_splits::{CourseSplit, SplitNumbering, SplitRangeReference};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{ManualWindowFrame, PaperPoint, PrintSheet, SheetID, SheetPaper, SheetWindow, SheetWindowID, WindowShape};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_text::FontLibrary;
use support::Forked;

fn course_id() -> CourseID {
    CourseID::new("course")
}

fn plain_event() -> Event {
    let mut event = Event::new("Kinds", 10000);
    let spots = [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("42", ControlKind::Control, 47.0, -26.0), ("f", ControlKind::Finish, 6.0, -55.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut course = Course::new(course_id(), "練習", 10000);
    course.elements = spots
        .iter()
        .map(|(id, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("c-{id}")), ControlID::new(*id))))
        .collect();
    course.print_area = Some(MapRect { min_x: 0.0, min_y: -70.0, max_x: 70.0, max_y: 0.0 });
    event.courses = vec![course];
    event
}

fn with_window(mut event: Event, course: CourseID, frame: Option<ManualWindowFrame>) -> Event {
    let mut sheet = PrintSheet::new(SheetID::new("sheet"), "シート");
    sheet.paper = SheetPaper::A4_LANDSCAPE;
    sheet.draws_title = false;
    sheet.draws_cut_lines = false;
    let mut window = SheetWindow::new(SheetWindowID::new("w1"), course, WindowShape::Circle, PaperPoint::new(150.0, 100.0));
    window.manual_frame = frame;
    sheet.windows = vec![window];
    event.sheets = vec![sheet];
    event
}

fn sheet_kinds(event: &Event) -> Vec<SheetNoticeKind> {
    let library = FontLibrary::latin_only();
    let measures = TitleMeasures::BUNDLED;
    let context = SheetNoticeContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() };
    sheet_notices(event, None, &context).into_iter().map(|notice: SheetNotice| notice.kind).collect()
}

#[test]
fn a_window_on_a_forked_course_is_noticed_as_forked_and_one_on_a_plain_course_is_not() {
    let forked = Forked::new();
    let event = with_window(forked.event, forked.course_id, Some(ManualWindowFrame { map_center: MapPoint::new(100.0, 0.0), width: 80.0, height: 80.0 }));
    assert_eq!(sheet_kinds(&event), vec![SheetNoticeKind::Forked]);
    let notice = sheet_notices_of(&event).remove(0);
    assert_eq!(notice.message(), "シート「シート」 窓 1のコースに分岐があります（窓には地図だけを刷ります）");

    let plain = with_window(plain_event(), course_id(), None);
    assert_eq!(sheet_kinds(&plain), Vec::<SheetNoticeKind>::new());
}

fn sheet_notices_of(event: &Event) -> Vec<SheetNotice> {
    let library = FontLibrary::latin_only();
    let measures = TitleMeasures::BUNDLED;
    let context = SheetNoticeContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() };
    sheet_notices(event, None, &context)
}

#[test]
fn a_window_too_small_for_the_course_symbols_is_noticed_and_a_large_enough_one_is_not() {
    let frame = |size: f64| Some(ManualWindowFrame { map_center: MapPoint::new(30.0, -30.0), width: size, height: size });
    let small = with_window(plain_event(), course_id(), frame(10.0));
    assert_eq!(sheet_kinds(&small), vec![SheetNoticeKind::SymbolsDoNotFit]);
    assert_eq!(
        sheet_notices_of(&small)[0].message(),
        "シート「シート」 窓 1にコースの記号が入りきっていません（大きさか地図の中心を直してください）"
    );
    let large = with_window(plain_event(), course_id(), frame(150.0));
    assert_eq!(sheet_kinds(&large), Vec::<SheetNoticeKind>::new());
}

fn masked(edit: Option<(MaskEditOperation, MaskShape, bool)>) -> Event {
    let mut event = plain_event();
    let mut mask = CourseMask {
        sections: vec![MaskSection::new(MaskSectionID::new("w"), CourseControlID::new("c-41"), CourseControlID::new("c-42"), MaskStyle::Window)],
        ..CourseMask::default()
    };
    if let Some((operation, shape, is_enabled)) = edit {
        mask.edits = vec![MaskEdit { id: MaskEditID::new("e"), operation, shape, is_enabled }];
    }
    event.courses[0].mask = Some(mask);
    event
}

fn circle(x: f64, y: f64, radius: f64) -> MaskShape {
    MaskShape::Circle { center: MapPoint::new(x, y), radius }
}

fn mask_kinds(event: &Event) -> Vec<MaskNoticeKind> {
    mask_notices(event).into_iter().map(|notice: MaskNotice| notice.kind).collect()
}

fn white(shape: MaskShape) -> Event {
    masked(Some((MaskEditOperation::AddWhite, shape, true)))
}

#[test]
fn each_mask_notice_kind_comes_from_a_white_edit_that_reaches_only_its_own_place() {
    assert_eq!(mask_kinds(&white(circle(31.0, -9.0, 1.0))), vec![MaskNoticeKind::WhitensSectionControl, MaskNoticeKind::WhitensSectionRoute]);
    assert_eq!(mask_kinds(&white(circle(34.0, -9.0, 1.0))), vec![MaskNoticeKind::WhitensSectionRoute]);
    assert_eq!(mask_kinds(&white(circle(20.5, -10.5, 1.0))), vec![MaskNoticeKind::WhitensKeptClearArea]);
    let notices = mask_notices(&white(circle(20.5, -10.5, 1.0)));
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].course, course_id());
    assert_eq!(notices[0].edit, MaskEditID::new("e"));
    assert_eq!(notices[0].message(), "練習: 白を足す手修正が、マスク区間の外のレッグとコントロールを守る距離の内側を白くしています");
}

#[test]
fn a_white_edit_away_from_the_course_a_disabled_one_and_other_operations_give_no_mask_notice() {
    assert_eq!(mask_kinds(&white(circle(60.0, -60.0, 1.0))), Vec::<MaskNoticeKind>::new());
    assert_eq!(mask_kinds(&masked(Some((MaskEditOperation::AddWhite, circle(31.0, -9.0, 1.0), false)))), Vec::<MaskNoticeKind>::new());
    for operation in [MaskEditOperation::RemoveWhite, MaskEditOperation::AddToWhiteRange, MaskEditOperation::RemoveFromWhiteRange] {
        assert_eq!(mask_kinds(&masked(Some((operation, circle(31.0, -9.0, 1.0), true)))), Vec::<MaskNoticeKind>::new());
    }
    assert_eq!(mask_kinds(&masked(None)), Vec::<MaskNoticeKind>::new());
    assert_eq!(mask_kinds(&plain_event()), Vec::<MaskNoticeKind>::new());
}

fn split_course(sheet_ranges: &[Option<SplitRangeReference>]) -> Event {
    let mut event = plain_event();
    if let CourseElement::Control(control) = &mut event.courses[0].elements[1] {
        control.split = Some(CourseSplit { numbering: SplitNumbering::Restarting, ..CourseSplit::default() });
    }
    let mut sheet = PrintSheet::new(SheetID::new("sheet"), "シート");
    sheet.windows = sheet_ranges
        .iter()
        .enumerate()
        .map(|(index, range)| {
            let mut window = SheetWindow::new(SheetWindowID::new(format!("w{index}")), course_id(), WindowShape::Circle, PaperPoint::new(100.0, 100.0));
            window.range = range.clone();
            window
        })
        .collect();
    event.sheets = vec![sheet];
    event
}

fn unplaced(event: &Event) -> Vec<usize> {
    split_notices(event).into_iter().map(|notice: SplitNotice| notice.range).collect()
}

#[test]
fn a_split_range_without_a_window_of_its_own_is_noticed_even_beside_a_whole_course_window() {
    let second = SplitRangeReference { after: Some(CourseControlID::new("c-41")) };
    assert_eq!(unplaced(&split_course(&[])), vec![1, 2]);
    assert_eq!(unplaced(&split_course(&[None])), vec![1, 2]);
    assert_eq!(unplaced(&split_course(&[Some(SplitRangeReference::FIRST)])), vec![2]);
    assert_eq!(unplaced(&split_course(&[Some(second.clone())])), vec![1]);
    assert_eq!(unplaced(&split_course(&[Some(SplitRangeReference::FIRST), Some(second)])), Vec::<usize>::new());
    assert_eq!(unplaced(&plain_event()), Vec::<usize>::new());
    let notices = split_notices(&split_course(&[Some(SplitRangeReference::FIRST)]));
    assert_eq!(notices[0].kind, SplitNoticeKind::NotOnAnySheet);
    assert_eq!(notices[0].course, course_id());
    assert_eq!(notices[0].message(), "練習の分割範囲 2 がどのシートにも入っていません");
}

fn circle_window_over_map(map_width: f64, map_height: f64, diameter: f64) -> Event {
    use omstr_model::event::{Underlay, UnderlayID, UnderlayKind};
    let frame = Some(ManualWindowFrame { map_center: MapPoint::new(map_width / 2.0, map_height / 2.0), width: diameter, height: diameter });
    let mut event = with_window(plain_event(), course_id(), frame);
    let mut underlay = Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "map.ocd");
    underlay.extent = Some(MapRect { min_x: 0.0, min_y: 0.0, max_x: map_width, max_y: map_height });
    event.underlays = vec![underlay];
    event.reference_underlay_id = Some(UnderlayID::new("map"));
    event
}

fn is_outside(event: &Event) -> bool {
    sheet_kinds(event).contains(&SheetNoticeKind::OutsideMap)
}

#[test]
fn a_circle_window_is_outside_the_map_when_only_its_width_or_only_its_height_sticks_out() {
    assert!(is_outside(&circle_window_over_map(250.0, 250.0, 300.0)));
    assert!(!is_outside(&circle_window_over_map(250.0, 250.0, 200.0)));
    assert!(is_outside(&circle_window_over_map(250.0, 500.0, 300.0)), "narrow map, tall enough");
    assert!(is_outside(&circle_window_over_map(500.0, 250.0, 300.0)), "wide map, not tall enough");
    assert!(!is_outside(&circle_window_over_map(500.0, 350.0, 300.0)));
}

#[test]
fn two_windows_that_do_not_touch_give_no_overlap_notice_and_touching_ones_do() {
    let mut event = with_window(plain_event(), course_id(), Some(ManualWindowFrame { map_center: MapPoint::new(30.0, -30.0), width: 100.0, height: 100.0 }));
    let mut second = event.sheets[0].windows[0].clone();
    second.id = SheetWindowID::new("w2");
    second.paper_center = PaperPoint::new(150.0, 100.0);
    event.sheets[0].windows.push(second);
    assert!(sheet_kinds(&event).contains(&SheetNoticeKind::Overlap));

    event.sheets[0].windows[0].paper_center = PaperPoint::new(80.0, 100.0);
    event.sheets[0].windows[1].paper_center = PaperPoint::new(220.0, 100.0);
    assert!(!sheet_kinds(&event).contains(&SheetNoticeKind::Overlap), "{:?}", sheet_kinds(&event));
}
