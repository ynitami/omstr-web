#[path = "support/pdf_facts.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod pdf_facts;

use std::collections::HashMap;

use omstr_export::class_label;
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_path::{AffineTransform, Rect};
use omstr_pdf::course_map::{label_ink, write_sheets, CourseMapComposer, PdfUnderlay};
use omstr_pdf::geometry::PageGeometry;
use omstr_pdf::ink_raster::GrayRaster;
use omstr_pdf::sheets::course_sheet;
use omstr_pdf::surface::Surface;
use omstr_pdf::writer::RgbImage;
use omstr_text::FontLibrary;

fn black_bottom_half(width_mm: usize, height_mm: usize, dpi: f64) -> RgbImage {
    let per_mm = dpi / 25.4;
    let width = (width_mm as f64 * per_mm) as usize;
    let height = (height_mm as f64 * per_mm) as usize;
    let white_rows = height - height / 2;
    let rgb = (0..height).flat_map(|row| std::iter::repeat_n(if row < white_rows { 255 } else { 0 }, width * 3)).collect();
    RgbImage { width: width as u32, height: height as u32, rgb, alpha: None }
}

fn image_event(dpi: f64) -> (Event, Underlay) {
    let mut underlay = Underlay::new(UnderlayID::new("image"), UnderlayKind::Image, "underlay.png");
    underlay.pixels_per_millimetre = Some(dpi / 25.4);
    let mut event = Event::new("Test", 10000);
    event.underlays = vec![underlay.clone()];
    event.reference_underlay_id = Some(underlay.id.clone());
    event.controls = vec![Control::new(ControlID::new("c31"), "31", ControlKind::Control, MapPoint { x: 50.0, y: -50.0 })];
    let mut course = Course::new(CourseID::new("A"), "A", 10000);
    course.elements = vec![CourseElement::Control(CourseControl::new(CourseControlID::new("c31@1"), ControlID::new("c31")))];
    event.courses = vec![course];
    (event, underlay)
}

#[test]
fn a_dimmed_raster_underlay_is_lighter() {
    let (_, mut underlay) = image_event(100.0);
    underlay.display.dim_percent = 50.0;
    let underlays = [PdfUnderlay::image(&underlay, black_bottom_half(20, 20, 100.0))];
    let fonts = FontLibrary::latin_only();
    let mut raster = GrayRaster::new((20.0, 20.0), 1.0, &fonts);
    raster.concat(&AffineTransform::new(1.0, 0.0, 0.0, 1.0, 0.0, 20.0));
    let scenes = HashMap::new();
    let composer = CourseMapComposer { underlays: &underlays, layout: None, mask: None, drawn_north_lines: None, custom: None, scenes: &scenes, circles: None };
    composer.draw(&mut raster, Rect::new(0.0, -20.0, 20.0, 20.0));
    assert!((raster.gray_at(10, 4) * 255.0 - 127.5).abs() <= 3.0, "{}", raster.gray_at(10, 4));
}

#[test]
fn a_pdf_with_one_page_is_written_for_a_course() {
    let (event, underlay) = image_event(100.0);
    let underlays = [PdfUnderlay::image(&underlay, black_bottom_half(100, 100, 100.0))];
    let sheet = course_sheet(&event, &event.courses[0]).expect("a sheet");
    let pdf = write_sheets(&[sheet], &event, &underlays, "A", &FontLibrary::latin_only());
    assert_eq!(pdf_facts::page_count(&pdf), 1);
    let media_box = pdf_facts::media_boxes(&pdf)[0];
    assert!((media_box[2] - 210.0 * 72.0 / 25.4).abs() < 0.01);
    assert!((media_box[3] - 297.0 * 72.0 / 25.4).abs() < 0.01);
}

#[test]
fn the_pdf_label_avoids_an_inked_band_of_the_underlay() {
    let (mut event, underlay) = image_event(50.0);
    event.classes = vec![CompetitionClass { id: CompetitionClassID::new("m21"), name: "M21".to_string(), course_id: Some(CourseID::new("A")), relay_legs: None }];
    let rendering = PdfUnderlay::image(&underlay, black_bottom_half(100, 100, 50.0));
    let reference = rendering.loaded.reference_bounds;
    event.courses[0].print_area = Some(MapRect { min_x: reference.x, min_y: reference.y, max_x: reference.max_x(), max_y: reference.max_y() });
    let underlays = [rendering];
    let fonts = FontLibrary::latin_only();
    let sheet = course_sheet(&event, &event.courses[0]).expect("a sheet");
    let page = PageGeometry::of(&event, &event.courses[0]).expect("a page");
    let grid = label_ink(&page, &sheet.layout, &underlays, &HashMap::new()).ink_grid();
    let ink = |rect: Rect| grid.ink(Some(rect));
    let label = class_label::make(sheet.label.as_deref().expect("a label"), &sheet.layout.items, &page.label_page(), Some(&ink), None, &fonts);
    let low = page.paper_point(omstr_path::Point::new(reference.x, reference.y));
    let high = page.paper_point(omstr_path::Point::new(reference.max_x(), reference.max_y()));
    let paper = Rect::new(low.x, low.y, high.x - low.x, high.y - low.y);
    let lower = Rect::new(paper.x, paper.y, paper.width, paper.height / 2.0).inset_by(2.0, 2.0);
    let upper = Rect::new(paper.x, paper.mid_y(), paper.width, paper.height / 2.0).inset_by(2.0, 2.0);
    assert!(ink(lower) > lower.width * lower.height * 0.9);
    assert!(ink(upper) < upper.width * upper.height * 0.1);
    assert!(ink(label.frame()) < 1.0, "{:?}", label.frame());
}

#[test]
fn the_purple_over_a_half_black_image_is_written_for_the_course_pdf_spec() {
    let Some(root) = std::env::var_os("OMSTR_TEST_OUT") else { return };
    let (event, underlay) = image_event(100.0);
    let underlays = [PdfUnderlay::image(&underlay, black_bottom_half(100, 100, 100.0))];
    let sheet = course_sheet(&event, &event.courses[0]).expect("a sheet");
    let page = PageGeometry::of(&event, &event.courses[0]).expect("a page");
    let on_white = page.paper_point(omstr_path::Point::new(50.0, -50.0 + 3.75));
    let on_black = page.paper_point(omstr_path::Point::new(50.0, -50.0 - 3.75));
    let pdf = write_sheets(&[sheet], &event, &underlays, "A", &FontLibrary::latin_only());
    let out = std::path::PathBuf::from(root).join("course-pdf/probes");
    std::fs::create_dir_all(&out).expect("the output folder");
    std::fs::write(out.join("purple-over-half-black.pdf"), pdf).expect("written");
    let points = format!("{{\"paper\":[{},{}],\"onWhite\":[{},{}],\"onBlack\":[{},{}]}}\n", page.paper_size.0, page.paper_size.1, on_white.x, on_white.y, on_black.x, on_black.y);
    std::fs::write(out.join("purple-over-half-black.json"), points).expect("written");
}
