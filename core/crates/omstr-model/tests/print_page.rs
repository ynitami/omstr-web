#[path = "support/fork_fixture.rs"]
mod fork_fixture;

use fork_fixture::ForkFixture;
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event, SpecialSymbol, SpecialSymbolID,
    Underlay, UnderlayID, UnderlayKind,
};
use omstr_model::primitives::{AffineTransform2D, MapPoint, MapRect};
use omstr_model::print_page::PrintPage;
use omstr_model::sheet::{PaperOrientation, PaperSize, SheetPaper};
use omstr_model::symbology::CourseSymbolID;
use omstr_path::Rect;

const A4_PORTRAIT: SheetPaper = SheetPaper { size: PaperSize::A4, orientation: PaperOrientation::Portrait };
const A4_LANDSCAPE: SheetPaper = SheetPaper { size: PaperSize::A4, orientation: PaperOrientation::Landscape };
const A3_PORTRAIT: SheetPaper = SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Portrait };
const A3_LANDSCAPE: SheetPaper = SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Landscape };

fn close(a: f64, b: f64, accuracy: f64) -> bool {
    (a - b).abs() <= accuracy
}

#[test]
fn the_smallest_paper_that_holds_the_content_is_chosen_in_order() {
    let cases = [
        ((200.0, 280.0), A4_PORTRAIT, true, "A4 縦"),
        ((280.0, 200.0), A4_LANDSCAPE, true, "A4 横"),
        ((290.0, 400.0), A3_PORTRAIT, true, "A3 縦"),
        ((400.0, 290.0), A3_LANDSCAPE, true, "A3 横"),
        ((430.0, 200.0), A3_LANDSCAPE, false, "A3 横（入りません）"),
        ((150.0, 150.0), A4_PORTRAIT, true, "A4 縦"),
        ((250.0, 200.0), A4_LANDSCAPE, true, "A4 横"),
        ((210.0, 297.0), A4_PORTRAIT, true, "A4 縦"),
        ((210.009, 297.009), A4_PORTRAIT, true, "A4 縦"),
        ((210.02, 200.0), A4_LANDSCAPE, true, "A4 横"),
        ((210.02, 297.0), A3_PORTRAIT, true, "A3 縦"),
        ((420.009, 297.009), A3_LANDSCAPE, true, "A3 横"),
        ((420.02, 100.0), A3_LANDSCAPE, false, "A3 横（入りません）"),
    ];
    for ((width, height), paper, fits, name) in cases {
        let page = PrintPage::new(Rect::new(30.0, -40.0, width, height), 1.0, true);
        assert_eq!(page.paper, paper, "{width}x{height}");
        assert_eq!(page.fits, fits, "{width}x{height}");
        assert_eq!(page.paper_name(), name, "{width}x{height}");
    }
}

#[test]
fn the_paper_is_centred_on_the_content_and_as_large_as_the_paper_at_the_print_scale() {
    for paper_per_canonical in [1.0, 10000.0 / 15000.0] {
        let content = Rect::new(100.0, -300.0, 120.0, 150.0);
        let page = PrintPage::new(content, paper_per_canonical, true);
        let (width, height) = page.paper.millimetres();
        assert!(close(page.paper_area.mid_x(), content.mid_x(), 1e-9));
        assert!(close(page.paper_area.mid_y(), content.mid_y(), 1e-9));
        assert!(close(page.paper_area.width * paper_per_canonical, width, 1e-9));
        assert!(close(page.paper_area.height * paper_per_canonical, height, 1e-9));
        assert_eq!(page.printed_area, Some(page.paper_area));
        assert_eq!(page.frame, page.paper_area);
    }
}

#[test]
fn a_manual_area_sits_in_the_middle_of_its_paper_and_prints_only_where_it_overlaps_the_paper() {
    let small = Rect::new(10.0, 20.0, 120.0, 60.0);
    let page = PrintPage::new(small, 1.0, false);
    assert_eq!(page.paper, A4_PORTRAIT);
    assert_eq!(page.printed_area, Some(small));
    assert_eq!(page.frame, small);
    assert!(close(page.paper_area.mid_x(), small.mid_x(), 1e-9));
    assert!(close(page.paper_area.mid_y(), small.mid_y(), 1e-9));

    let large = Rect::new(0.0, 0.0, 460.0, 320.0);
    let overflow = PrintPage::new(large, 1.0, false);
    assert_eq!(overflow.paper, A3_LANDSCAPE);
    assert!(!overflow.fits);
    assert_eq!(overflow.frame, large);
    assert_eq!(overflow.printed_area, Some(Rect::new(20.0, 11.5, 420.0, 297.0)));

    let wide = Rect::new(0.0, 0.0, 460.0, 100.0);
    assert_eq!(PrintPage::new(wide, 1.0, false).printed_area, Some(Rect::new(20.0, 0.0, 420.0, 100.0)));
}

fn course_event(far: MapPoint, print_scale: i64) -> Event {
    let mut event = Event::new("Test", 10000);
    let mut course = Course::new(CourseID::new("course-a"), "A", print_scale);
    for (index, (code, kind, x, y)) in
        [("S1", ControlKind::Start, 0.0, 0.0), ("31", ControlKind::Control, far.x, 0.0), ("32", ControlKind::Control, far.x, far.y), ("F1", ControlKind::Finish, 0.0, far.y)]
            .into_iter()
            .enumerate()
    {
        let control = Control::new(ControlID::new(format!("control-{code}")), code, kind, MapPoint::new(x, y));
        course.elements.push(CourseElement::Control(CourseControl::new(CourseControlID::new(format!("a-{index}")), control.id.clone())));
        event.controls.push(control);
    }
    event.courses = vec![course];
    event
}

fn event_for(target: (f64, f64), print_scale: i64) -> Event {
    let scale = 10000.0 / print_scale as f64;
    let wanted = (target.0 / scale, target.1 / scale);
    let mut far = MapPoint::new(wanted.0 / 2.0, wanted.1 / 2.0);
    for _ in 0..3 {
        let event = course_event(far, print_scale);
        let content = event.automatic_print_content(&event.courses[0]).expect("a layout");
        far = MapPoint::new(far.x + wanted.0 - content.width, far.y + wanted.1 - content.height);
    }
    course_event(far, print_scale)
}

#[test]
fn the_automatic_paper_holds_the_course_with_a_five_millimetre_margin_on_paper() {
    let cases = [
        ((150.0, 250.0), A4_PORTRAIT, true),
        ((260.0, 180.0), A4_LANDSCAPE, true),
        ((250.0, 380.0), A3_PORTRAIT, true),
        ((380.0, 250.0), A3_LANDSCAPE, true),
        ((460.0, 250.0), A3_LANDSCAPE, false),
    ];
    for print_scale in [10000, 15000] {
        for (target, paper, fits) in cases {
            let event = event_for(target, print_scale);
            let course = &event.courses[0];
            let scale = event.paper_per_canonical(course);
            let extent = event.course_extent(course).unwrap();
            let content = event.automatic_print_content(course).unwrap();
            assert_eq!(content, extent.inset_by(-5.0 / scale, -5.0 / scale));
            assert!(close(content.width * scale, target.0, 0.5), "{target:?} 1:{print_scale}");
            assert!(close(content.height * scale, target.1, 0.5), "{target:?} 1:{print_scale}");
            let page = event.print_page(course).unwrap();
            assert_eq!(page.paper, paper, "{target:?} 1:{print_scale}");
            assert_eq!(page.fits, fits, "{target:?} 1:{print_scale}");
            assert!(page.is_automatic);
            assert!(close(page.paper_area.mid_x(), extent.mid_x(), 1e-9));
            assert!(close(page.paper_area.mid_y(), extent.mid_y(), 1e-9));
        }
    }
}

#[test]
fn special_symbols_do_not_widen_the_course() {
    let mut event = event_for((150.0, 250.0), 10000);
    let before = event.course_extent(&event.courses[0]).unwrap();
    let course = event.courses[0].id.clone();
    event.special_symbols = vec![SpecialSymbol {
        id: SpecialSymbolID::new("special-0"),
        symbol: CourseSymbolID::FirstAidPost,
        points: vec![MapPoint::new(900.0, 900.0)],
        angle_degrees: 0.0,
        courses: None,
    }];
    assert!(event.layout(event.course(&course).unwrap()).unwrap().items.iter().any(|item| item.is_special()));
    assert_eq!(event.course_extent(event.course(&course).unwrap()), Some(before));
}

#[test]
fn a_forked_course_uses_its_overview_whatever_variation_is_shown() {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32")];
    let fork = f.fork(branches);
    let index = f.event.controls.iter().position(|control| control.code == "32").unwrap();
    f.event.controls[index].position = MapPoint::new(400.0, 0.0);
    let elements = vec![f.c("S1"), CourseElement::Fork(fork), f.c("F1")];
    let id = f.course_of_kind("A", elements, CourseKind::Individual);
    let event = f.event;
    let course = event.course(&id).unwrap();
    let overview = event.print_page(course).unwrap();
    assert!(overview.paper_area.max_x() > 400.0);
    assert_eq!(event.print_page(&event.shown_course(course)), Some(overview.clone()));
    let variations = event.output_variations(course).unwrap().variations;
    assert_eq!(variations.len(), 2);
    for variation in &variations {
        let flat = event.flattened(course, variation).unwrap();
        assert_eq!(event.print_page(&flat), Some(overview.clone()));
    }
    let representative = event.course_extent(&event.shown_course(course)).unwrap();
    assert_ne!(Some(representative), event.course_extent(course));
}

#[test]
fn a_course_without_controls_gets_an_a4_portrait_in_the_middle_of_the_map() {
    let mut event = Event::new("Empty", 10000);
    let mut map = Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "map.ocd");
    map.extent = Some(MapRect::new(0.0, -200.0, 300.0, 0.0));
    map.to_reference = AffineTransform2D { tx: 10.0, ..AffineTransform2D::IDENTITY };
    event.underlays = vec![map];
    event.reference_underlay_id = Some(UnderlayID::new("map"));
    event.courses = vec![Course::new(CourseID::new("a"), "A", 15000)];
    let page = event.print_page(&event.courses[0]).unwrap();
    assert_eq!(page.paper, A4_PORTRAIT);
    assert!(close(page.paper_area.mid_x(), 160.0, 1e-9));
    assert!(close(page.paper_area.mid_y(), -100.0, 1e-9));
    assert!(close(page.paper_area.width, 210.0 * 1.5, 1e-9));
}

#[test]
fn a_course_with_controls_but_no_map_still_gets_a_paper_and_with_neither_there_is_none() {
    let event = event_for((260.0, 180.0), 10000);
    assert_eq!(event.reference_map_extent(), None);
    assert_eq!(event.print_page(&event.courses[0]).map(|page| page.paper), Some(A4_LANDSCAPE));

    let mut empty = Event::new("Nothing", 10000);
    empty.courses = vec![Course::new(CourseID::new("a"), "A", 10000)];
    assert_eq!(empty.print_page(&empty.courses[0]), None);
}
