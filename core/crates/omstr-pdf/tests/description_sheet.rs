#[path = "support/iof_relay_sample.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod iof_relay_sample;
#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;

use std::sync::Arc;

use iof_relay_sample::{iof_course, iof_sample_event, IofRelaySample};
use omstr_model::control_description::{ControlDescription, DescriptionInstruction, DescriptionPlacement};
use omstr_model::event::{ControlID, CourseControl, CourseControlID, CourseElement, Leg, LegID, LegSegment, MarkedSpan};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_path::{AffineTransform, Path, Point, Rect};
use omstr_pdf::description::{DescriptionPdf, DescriptionRenderer, DescriptionRow, DescriptionSheet, DescriptionTable, DescriptionTableMetrics, PastedDescriptions};
use omstr_pdf::geometry::PageGeometry;
use omstr_pdf::sheets::{course_sheet, team_leg_pages};
use omstr_pdf::surface::Surface;
use omstr_pdf::writer::{Blend, FillRule, GlyphRun, Rgb, RgbImage, Stroke};
use omstr_text::FontLibrary;

fn control(number: usize) -> DescriptionRow {
    DescriptionRow::Control { number: number.to_string(), code: (30 + number).to_string(), description: ControlDescription::default() }
}

fn start() -> DescriptionRow {
    DescriptionRow::Start { code: "S1".to_owned(), description: ControlDescription::default() }
}

#[derive(Default)]
struct TextRecorder {
    texts: Vec<String>,
}

impl Surface for TextRecorder {
    fn save(&mut self) {}
    fn restore(&mut self) {}
    fn concat(&mut self, _transform: &AffineTransform) {}
    fn clip(&mut self, _path: &Path, _rule: FillRule) {}
    fn clip_rect(&mut self, _rect: Rect) {}
    fn set_state(&mut self, _blend: Blend, _alpha: f64) {}
    fn fill(&mut self, _path: &Path, _color: Rgb, _rule: FillRule) {}
    fn fill_rect(&mut self, _rect: Rect, _color: Rgb) {}
    fn stroke(&mut self, _path: &Path, _color: Rgb, _stroke: &Stroke) {}
    fn image(&mut self, _image: &Arc<RgbImage>, _bounds: Rect) {}
    fn group(&mut self, _bounds: Rect, _alpha: f64, body: &mut dyn FnMut(&mut dyn Surface)) {
        body(self);
    }
    fn text(&mut self, run: &GlyphRun, _placement: &AffineTransform, _color: Rgb) {
        self.texts.push(run.text.iter().flatten().cloned().collect());
    }
}

#[test]
fn thick_lines_fall_every_third_control_and_around_special_instructions() {
    let mut rows = vec![start()];
    rows.extend((1..=5).map(control));
    rows.push(DescriptionRow::Instruction { symbol: "15.1".to_owned(), length: Some(100.0) });
    rows.extend((6..=9).map(control));
    rows.push(DescriptionRow::Finish { symbol: "16.3".to_owned(), length: Some(200.0) });
    assert_eq!(
        DescriptionSheet { rows }.thick_boundaries(),
        vec![true, true, false, false, true, false, true, true, false, false, true, true, true]
    );
}

#[test]
fn the_sheet_of_a_course_has_title_classes_header_controls_and_a_finish_row() {
    let mut event = iof_sample_event();
    event.courses[0].climb = Some(42.0);
    let sheet = DescriptionSheet::make(&event, &event.courses[0], None);
    assert_eq!(sheet.rows.len(), 7);
    assert_eq!(sheet.rows[0], DescriptionRow::Title("Sample & <Test>".to_owned()));
    assert_eq!(sheet.rows[1], DescriptionRow::Classes("M21 W21".to_owned()));
    let DescriptionRow::Header { course, climb, .. } = &sheet.rows[2] else { panic!("{:?}", sheet.rows[2]) };
    assert_eq!(course, "A");
    assert_eq!(climb, "40 m");
    assert_eq!(sheet.rows[3], start());
    assert_eq!(sheet.rows[4], control(1));
    assert_eq!(sheet.rows[5], control(2));
    assert_eq!(sheet.rows[6], DescriptionRow::Finish { symbol: "16.3".to_owned(), length: Some(600.0) });
}

#[test]
fn a_course_that_ends_at_the_start_ends_with_a_finish_row() {
    let event = iof_sample_event();
    let course = event.courses.iter().find(|course| course.name == "Loop").expect("the loop course");
    let rows = DescriptionSheet::make(&event, course, None).rows;
    assert_eq!(rows.iter().filter(|row| matches!(row, DescriptionRow::Start { .. })).count(), 1);
    assert_eq!(rows.last(), Some(&DescriptionRow::Finish { symbol: "16.3".to_owned(), length: Some(850.0) }));
}

#[test]
fn the_course_rows_come_from_the_course() {
    let mut event = iof_sample_event();
    let mut placed = CourseControl::new(CourseControlID::new("A-1"), ControlID::new("c31"));
    placed.instruction_after = Some(DescriptionInstruction { symbol: "15.2".to_owned(), length: Some(50.0) });
    event.courses[0].elements[1] = CourseElement::Control(placed);
    event.courses[0].finish_instruction = Some(DescriptionInstruction { symbol: "16.1".to_owned(), length: Some(80.0) });
    let rows = DescriptionSheet::make(&event, &event.courses[0], None).rows;
    assert_eq!(rows[5], DescriptionRow::Instruction { symbol: "15.2".to_owned(), length: Some(50.0) });
    assert_eq!(rows.last(), Some(&DescriptionRow::Finish { symbol: "16.1".to_owned(), length: Some(80.0) }));
}

#[test]
fn the_distance_to_the_start_triangle_is_the_row_above_the_start() {
    let mut event = iof_sample_event();
    let CourseElement::Control(start_control) = &mut event.courses[0].elements[0] else { panic!("the course does not open with a control") };
    start_control.instruction_after = Some(DescriptionInstruction { symbol: "14.1".to_owned(), length: Some(150.0) });
    let rows = DescriptionSheet::make(&event, &event.courses[0], None).rows;
    assert_eq!(rows[3], DescriptionRow::Instruction { symbol: "14.1".to_owned(), length: Some(150.0) });
    assert_eq!(rows[4], start());
    assert_eq!(rows[5], control(1));
}

#[test]
fn the_default_metrics_are_the_middle_of_the_iof_range() {
    assert_eq!(DescriptionTableMetrics::DEFAULT_CELL_MILLIMETRES, 6.0);
    assert!(DescriptionTableMetrics::cell_is_in_range(DescriptionTableMetrics::DEFAULT_CELL_MILLIMETRES));
    assert_eq!(DescriptionSheet { rows: vec![control(1), control(2)] }.size(6.0), (48.0, 12.0));
}

#[test]
fn a_forked_course_gets_one_table_per_variation() {
    let event = IofRelaySample::forked().event;
    let tables = DescriptionPdf::tables(&event);
    assert!(tables.notices.is_empty());
    for course in event.courses.iter().filter(|course| course.has_forking_elements()) {
        let names: Vec<String> =
            event.output_variations(course).expect("the variations").variations.iter().map(|variation| event.variation_name(course, variation)).collect();
        let titles: Vec<String> = tables.tables.iter().map(|table| table.title.clone()).filter(|title| names.contains(title)).collect();
        assert_eq!(titles, names);
    }
}

#[test]
fn each_team_leg_page_carries_the_table_of_its_own_variation() {
    let mut sample = IofRelaySample::forked();
    for course in &mut sample.event.courses {
        course.print_area = Some(MapRect { min_x: 0.0, min_y: -297.0, max_x: 297.0, max_y: 0.0 });
        course.description_placement = Some(DescriptionPlacement { top_left: MapPoint { x: 5.0, y: -5.0 }, cell_size: 5.0 });
    }
    let event = &sample.event;
    let pages = team_leg_pages(event, &sample.relay_id).expect("the team leg pages").pages;
    assert_eq!(pages.len(), 18);
    for page in &pages {
        let course = &page.sheet.layout.course;
        let geometry = PageGeometry::of(event, course).expect("the page");
        let pasted = PastedDescriptions::make(event, course, &geometry).unwrap_or_else(|| panic!("{}", page.summary.name));
        let codes: Vec<&str> = pasted
            .sheet
            .rows
            .iter()
            .filter_map(|row| match row {
                DescriptionRow::Control { code, .. } => Some(code.as_str()),
                _ => None,
            })
            .collect();
        let expected: Vec<&str> = page.summary.control_codes.iter().map(String::as_str).filter(|code| *code != "S1" && *code != "F1").collect();
        assert_eq!(codes, expected, "{}", page.summary.name);
        assert!(pasted.sheet.rows.iter().any(|row| matches!(row, DescriptionRow::Header { course, .. } if *course == page.summary.name)));
        assert_eq!(pasted.cell, 5.0);
    }
    let forked = event.courses.iter().find(|course| course.has_forking_elements()).expect("a forked course");
    let overview = course_sheet(event, forked).expect("the overview");
    let geometry = PageGeometry::of(event, &overview.layout.course).expect("the page");
    assert!(PastedDescriptions::make(event, &overview.layout.course, &geometry).is_none());
}

#[test]
fn a_pasted_table_too_tall_for_the_paper_continues_in_columns_beside_it() {
    let mut event = iof_sample_event();
    event.courses[0].description_placement = Some(DescriptionPlacement { top_left: MapPoint { x: 10.0, y: -277.0 }, cell_size: 6.0 });
    let page = PageGeometry { paper_size: (210.0, 297.0), print_area: Rect::new(0.0, -300.0, 210.0, 297.0), paper_per_canonical: 1.0 };
    let pasted = PastedDescriptions::make(&event, &event.courses[0], &page).expect("the pasted table");
    assert_eq!(pasted.pieces.iter().map(|piece| piece.rows.clone()).collect::<Vec<_>>(), vec![0..3, 3..6, 6..7]);
    assert_eq!(pasted.pieces.iter().map(|piece| piece.top_left.x).collect::<Vec<_>>(), vec![10.0, 58.0, 106.0]);
    assert_eq!(pasted.frame(), Some(Rect::new(10.0, 5.0, 144.0, 18.0)));
}

#[test]
fn the_standalone_pdf_splits_a_table_taller_than_the_page() {
    let mut rows = vec![DescriptionRow::Title("T".to_owned())];
    rows.extend((1..=60).map(control));
    let pages = DescriptionPdf::pages(&[DescriptionTable { title: "Long".to_owned(), sheet: DescriptionSheet { rows } }], 6.0, DescriptionPdf::A4_PORTRAIT);
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].iter().map(|placed| placed.rows.clone()).collect::<Vec<_>>(), vec![0..46, 46..61]);
    assert_eq!(pages[0].iter().map(|placed| placed.top_left.x).collect::<Vec<_>>(), vec![10.0, 58.0]);
}

#[test]
fn the_standalone_description_pdf_is_vector_text_on_a4() {
    let mut event = iof_sample_event();
    event.controls[1].description = ControlDescription { feature: Some("1.8".to_owned()), location: Some("12.1NE".to_owned()), ..ControlDescription::default() };
    let fonts = FontLibrary::latin_only();
    let (pdf, _) = DescriptionPdf::write(&event, DescriptionTableMetrics::DEFAULT_CELL_MILLIMETRES, &fonts);
    assert_eq!(pdf_facts::page_count(&pdf), 1);
    assert_eq!(pdf_facts::media_boxes(&pdf), vec![[0.0, 0.0, 595.2756, 841.8898]]);
    let streams = pdf_facts::decoded_streams(&pdf);
    assert!(streams.iter().any(|stream| stream.contains(" Tf") && stream.contains("TJ")), "the text is set as text");
    assert!(!String::from_utf8_lossy(&pdf).contains("/Subtype /Image"), "nothing is a picture");

    let mut recorder = TextRecorder::default();
    let renderer = DescriptionRenderer::new(&fonts);
    for table in DescriptionPdf::tables(&event).tables {
        let rows = 0..table.sheet.rows.len();
        renderer.draw(&mut recorder, &table.sheet, rows, Point::new(10.0, 287.0), 6.0);
    }
    let text = recorder.texts.join("\n");
    for course in ["A", "Loop", "Open", "Tiny"] {
        assert!(recorder.texts.iter().any(|written| written == course), "{course}");
    }
    assert!(text.contains("31"));
    assert!(!text.contains("1.8"), "a known symbol is drawn, not written as its number");
}

#[test]
fn each_course_measures_the_finish_leg_by_its_own_shape() {
    let mut event = iof_sample_event();
    event.courses.push(iof_course("B", &["s1", "c31", "issue", "c32", "f1"]));
    let mut leg = Leg::new(LegID::new("leg-c32-f1"), ControlID::new("c32"), ControlID::new("f1"));
    leg.shape = vec![LegSegment { bend: Some(MapPoint { x: 70.0, y: -160.0 }), ..LegSegment::default() }, LegSegment::default()];
    leg.marked_route = Some(MarkedSpan::default());
    event.courses[0].legs = vec![leg];
    let a = DescriptionSheet::make(&event, &event.courses[0], None).rows.last().cloned();
    let b = DescriptionSheet::make(&event, &event.courses[4], None).rows.last().cloned();
    assert_ne!(a, b);
    assert_eq!(b, Some(DescriptionRow::Finish { symbol: "16.3".to_owned(), length: Some(600.0) }));
}
