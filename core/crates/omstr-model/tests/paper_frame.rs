use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::paper_frame::{FramePaper, FramePaperSize, PaperFrame, PaperFrameSource};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::print_page::PrintPage;
use omstr_model::sheet::PaperOrientation;
use omstr_path::{Point, Rect};

fn paper(size: FramePaperSize, orientation: PaperOrientation) -> FramePaper {
    FramePaper { size, orientation }
}

fn event_with(print_scale: i64, print_area: Option<MapRect>) -> Event {
    let mut event = Event::new("Frame", 10000);
    let start = Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0));
    let far = Control::new(ControlID::new("31"), "31", ControlKind::Control, MapPoint::new(60.0, 20.0));
    event.controls = vec![start.clone(), far.clone()];
    let mut course = Course::new(CourseID::new("A"), "A", print_scale);
    course.elements = [&start, &far].iter().map(|control| CourseElement::Control(CourseControl::new(CourseControlID::new(control.code.clone()), control.id.clone()))).collect();
    course.print_area = print_area;
    event.courses = vec![course];
    event
}

fn frame_of(event: &Event, extent: Option<Rect>) -> PaperFrame {
    event.paper_frame(&event.courses[0], extent).expect("a frame")
}

#[test]
fn the_six_papers_run_from_a5_portrait_to_a3_landscape_with_their_sizes() {
    let sizes: Vec<(String, (f64, f64))> = FramePaper::ALL.iter().map(|paper| (paper.title(), paper.millimetres())).collect();
    assert_eq!(
        sizes,
        vec![
            ("A5 縦".to_string(), (148.0, 210.0)),
            ("A5 横".to_string(), (210.0, 148.0)),
            ("A4 縦".to_string(), (210.0, 297.0)),
            ("A4 横".to_string(), (297.0, 210.0)),
            ("A3 縦".to_string(), (297.0, 420.0)),
            ("A3 横".to_string(), (420.0, 297.0)),
        ]
    );
}

#[test]
fn a_frame_is_its_paper_carried_to_the_map_by_the_print_scale() {
    let rect = PaperFrame::placed(paper(FramePaperSize::A5, PaperOrientation::Landscape), Point::new(10.0, 20.0), 10000.0 / 15000.0);
    assert_eq!(rect, Rect::new(10.0 - 157.5, 20.0 - 111.0, 315.0, 222.0));
}

#[test]
fn a_stored_area_reads_its_paper_only_within_the_match_tolerance() {
    assert_eq!(PaperFrame::MATCH_TOLERANCE_MILLIMETRES, 0.01);
    let a4 = |extra: f64| MapRect::new(0.0, 0.0, 297.0 + extra, 210.0);
    assert_eq!(PaperFrame::stored_paper(&a4(0.0), 1.0), Some(paper(FramePaperSize::A4, PaperOrientation::Landscape)));
    assert_eq!(PaperFrame::stored_paper(&a4(0.009), 1.0), Some(paper(FramePaperSize::A4, PaperOrientation::Landscape)));
    assert_eq!(PaperFrame::stored_paper(&a4(0.02), 1.0), None);
    assert_eq!(PaperFrame::stored_paper(&MapRect::new(0.0, 0.0, 296.0, 210.0), 1.0), None);
}

#[test]
fn an_unmatched_area_takes_the_smallest_paper_that_holds_it_or_a3_along_its_long_side() {
    let holding = |width: f64, height: f64| PaperFrame::paper_holding((width, height));
    assert_eq!(holding(148.0, 210.0), paper(FramePaperSize::A5, PaperOrientation::Portrait));
    assert_eq!(holding(149.0, 140.0), paper(FramePaperSize::A5, PaperOrientation::Landscape));
    assert_eq!(holding(200.0, 250.0), paper(FramePaperSize::A4, PaperOrientation::Portrait));
    assert_eq!(holding(211.0, 140.0), paper(FramePaperSize::A4, PaperOrientation::Landscape));
    assert_eq!(holding(290.0, 300.0), paper(FramePaperSize::A3, PaperOrientation::Portrait));
    assert_eq!(holding(298.0, 200.0), paper(FramePaperSize::A3, PaperOrientation::Landscape));
    assert_eq!(holding(400.0, 200.0), paper(FramePaperSize::A3, PaperOrientation::Landscape));
    assert_eq!(holding(500.0, 200.0), paper(FramePaperSize::A3, PaperOrientation::Landscape));
    assert_eq!(holding(200.0, 500.0), paper(FramePaperSize::A3, PaperOrientation::Portrait));
}

#[test]
fn the_first_frame_is_a4_in_the_orientation_that_holds_the_course() {
    let first = |size: Option<(f64, f64)>| PaperFrame::first_paper(size);
    assert_eq!(first(None), paper(FramePaperSize::A4, PaperOrientation::Portrait));
    assert_eq!(first(Some((210.0, 297.0))), paper(FramePaperSize::A4, PaperOrientation::Portrait));
    assert_eq!(first(Some((211.0, 200.0))), paper(FramePaperSize::A4, PaperOrientation::Landscape));
    assert_eq!(first(Some((400.0, 100.0))), paper(FramePaperSize::A4, PaperOrientation::Landscape));
    assert_eq!(first(Some((100.0, 400.0))), paper(FramePaperSize::A4, PaperOrientation::Portrait));
}

#[test]
fn a_course_without_an_area_shows_the_first_frame_around_its_content() {
    let event = event_with(10000, None);
    let extent = Rect::new(0.0, -20.0, 260.0, 40.0);
    let frame = frame_of(&event, Some(extent));
    assert_eq!(frame.source, PaperFrameSource::First);
    assert_eq!(frame.paper, paper(FramePaperSize::A4, PaperOrientation::Landscape));
    assert_eq!(frame.rect, Rect::new(130.0 - 148.5, -105.0, 297.0, 210.0));
    assert!(frame.holds_course);
}

#[test]
fn a_stored_frame_keeps_its_place_and_says_whether_it_holds_the_course() {
    let stored = MapRect::new(100.0, 0.0, 248.0, 210.0);
    let event = event_with(10000, Some(stored));
    let frame = frame_of(&event, Some(Rect::new(0.0, 0.0, 60.0, 20.0)));
    assert_eq!(frame.source, PaperFrameSource::Stored);
    assert_eq!(frame.paper, paper(FramePaperSize::A5, PaperOrientation::Portrait));
    assert_eq!(frame.rect, Rect::new(100.0, 0.0, 148.0, 210.0));
    assert!(!frame.holds_course);
    assert!(frame_of(&event, Some(Rect::new(110.0, 10.0, 60.0, 20.0))).holds_course);
}

#[test]
fn an_unmatched_area_is_shown_in_the_frame_of_its_paper_around_its_centre() {
    let event = event_with(10000, Some(MapRect::new(0.0, 0.0, 300.0, 100.0)));
    let frame = frame_of(&event, None);
    assert_eq!(frame.source, PaperFrameSource::Unmatched);
    assert_eq!(frame.paper, paper(FramePaperSize::A3, PaperOrientation::Landscape));
    assert_eq!(frame.rect, Rect::new(150.0 - 210.0, 50.0 - 148.5, 420.0, 297.0));
    assert_eq!(event.courses[0].print_area, Some(MapRect::new(0.0, 0.0, 300.0, 100.0)));
}

#[test]
fn the_fit_tolerance_is_the_print_page_one() {
    assert_eq!(PrintPage::FIT_TOLERANCE_MILLIMETRES, 0.01);
    assert!(PaperFrame::paper_holding((148.005, 210.0)) == paper(FramePaperSize::A5, PaperOrientation::Portrait));
}
