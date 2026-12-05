use std::path::PathBuf;

use omstr_model::event::{PurpleBlend, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::{AffineTransform2D, MapRect};
use omstr_underlay::dpi::pixels_per_millimetre;
use omstr_underlay::jpeg_orientation::without_orientation;
use omstr_underlay::layer_order::{underlay_layer_order, PurpleMode};
use omstr_underlay::{native_bounds, pdf_page_box, reference_bounds, NativeSize, UnderlayLoadError};
use serde_json::Value;

const BOUNDS_PLACE: f64 = 1e-9;
const SAMPLE_COUNT: usize = 8;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/underlay")
}

fn read_json(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(folder().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))).expect("valid JSON")
}

fn samples() -> Vec<Value> {
    let mut names: Vec<String> = std::fs::read_dir(folder())
        .expect("fixtures/underlay exists")
        .map(|entry| entry.expect("entry").file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".json") && name != "dpi.json" && name != "pdf-boxes.json")
        .collect();
    names.sort();
    names.iter().map(|name| read_json(name)).collect()
}

fn rect(value: &Value) -> MapRect {
    let field = |key: &str| value[key].as_f64().unwrap_or_else(|| panic!("{key} in {value}"));
    MapRect::new(field("min_x"), field("min_y"), field("max_x"), field("max_y"))
}

fn transform(value: &Value) -> AffineTransform2D {
    let field = |key: &str| value[key].as_f64().expect("transform field");
    AffineTransform2D { a: field("a"), b: field("b"), c: field("c"), d: field("d"), tx: field("tx"), ty: field("ty") }
}

fn kind(value: &Value) -> UnderlayKind {
    match value.as_str() {
        Some("ocad") => UnderlayKind::Ocad,
        Some("pdf") => UnderlayKind::Pdf,
        Some("image") => UnderlayKind::Image,
        other => panic!("unknown kind {other:?}"),
    }
}

fn assert_rect_near(label: &str, actual: MapRect, expected: MapRect) {
    for (a, e) in [
        (actual.min_x, expected.min_x),
        (actual.min_y, expected.min_y),
        (actual.max_x, expected.max_x),
        (actual.max_y, expected.max_y),
    ] {
        assert!((a - e).abs() <= BOUNDS_PLACE, "{label}: {actual:?} against Swift {expected:?}");
    }
}

#[test]
fn every_written_sample_is_read() {
    assert_eq!(samples().len(), SAMPLE_COUNT);
}

#[test]
fn native_and_reference_bounds_of_pdf_and_image_underlays_match_swift() {
    let mut checked = 0;
    for sample in samples() {
        for underlay in sample["underlays"].as_array().expect("underlays") {
            let label = format!("{} {}", sample["name"], underlay["id"]);
            let size = match kind(&underlay["kind"]) {
                UnderlayKind::Pdf => NativeSize::PdfMediaBox(rect(&underlay["media_box_pt"])),
                UnderlayKind::Image => NativeSize::Image {
                    width: underlay["image_size"]["width"].as_u64().expect("width") as u32,
                    height: underlay["image_size"]["height"].as_u64().expect("height") as u32,
                },
                UnderlayKind::Ocad => continue,
            };
            let native = native_bounds(size, underlay["pixels_per_millimetre"].as_f64());
            assert_rect_near(&label, native, rect(&underlay["native_bounds"]));
            assert_rect_near(&label, reference_bounds(native, &transform(&underlay["to_reference"])), rect(&underlay["reference_bounds"]));
            checked += 1;
        }
    }
    assert_eq!(checked, 8);
}

#[test]
fn an_image_without_the_pixels_per_millimetre_field_is_drawn_at_three_hundred_dpi_whatever_the_file_says() {
    let sample = read_json("png-default.json");
    let underlay = &sample["underlays"][0];
    assert!(underlay["pixels_per_millimetre"].is_null());
    let read = underlay["read_pixels_per_millimetre"].as_f64().expect("the file has a resolution");
    assert!((read - 300.0 / 25.4).abs() > 1.0);
    let native = native_bounds(NativeSize::Image { width: 480, height: 360 }, None);
    assert_rect_near("png-default", native, MapRect::new(0.0, -360.0 / (300.0 / 25.4), 480.0 / (300.0 / 25.4), 0.0));
}

#[test]
fn image_resolution_is_read_as_image_io_reads_it() {
    let dpi = read_json("dpi.json");
    let expected = dpi["read_pixels_per_millimetre"].as_object().expect("files");
    assert!(expected.len() >= 10);
    for (name, value) in expected {
        let bytes = std::fs::read(folder().join(name)).expect("input image");
        assert_eq!(pixels_per_millimetre(&bytes), value.as_f64(), "{name}");
    }
}

#[test]
fn the_pdf_page_box_is_the_media_box_and_rotation_core_graphics_reports() {
    let bytes = std::fs::read(folder().join("pages.pdf")).expect("pages.pdf");
    let pages = read_json("pdf-boxes.json");
    let pages = pages["pages"].as_array().expect("pages");
    for page in pages {
        let index = page["index"].as_i64().expect("index");
        let found = pdf_page_box(&bytes, index).expect("readable page");
        assert_eq!(found.media_box, rect(&page["media_box_pt"]), "page {index}");
        assert_eq!(found.rotate, page["rotation_angle"].as_i64().expect("rotation"), "page {index}");
        assert_eq!(found.page_count, pages.len());
    }
    assert!(pages.iter().any(|page| page["crop_box_pt"] != page["media_box_pt"]));
    assert!(pages.iter().any(|page| page["rotation_angle"].as_i64() != Some(0)));
    assert_eq!(pdf_page_box(&bytes, pages.len() as i64), Err(UnderlayLoadError::NoPage(pages.len() as i64)));
}

#[test]
fn underlays_are_layered_in_the_order_swift_drew_them() {
    for sample in samples() {
        let underlays: Vec<Underlay> = sample["underlays"]
            .as_array()
            .expect("underlays")
            .iter()
            .map(|u| {
                let mut underlay = Underlay::new(UnderlayID::new(u["id"].as_str().expect("id")), kind(&u["kind"]), "");
                underlay.purple_blend = if u["purple_blend"] == "insert" { PurpleBlend::Insert } else { PurpleBlend::Multiply };
                underlay
            })
            .collect();
        let order = underlay_layer_order(&underlays, None);
        let expected: Vec<&str> = sample["order"].as_array().expect("order").iter().map(|id| id.as_str().expect("id")).collect();
        assert_eq!(order.ids.iter().map(|id| id.raw_value()).collect::<Vec<_>>(), expected, "{}", sample["name"]);
        assert_eq!(matches!(order.mode, PurpleMode::Insert { .. }), sample["purple_mode"] == "insert", "{}", sample["name"]);
    }
}

#[test]
fn removing_the_jpeg_orientation_changes_only_the_orientation_value() {
    let bytes = std::fs::read(folder().join("image-b.jpg")).expect("image-b.jpg");
    let patched = without_orientation(&bytes);
    let differing: Vec<usize> = (0..bytes.len()).filter(|&i| bytes[i] != patched[i]).collect();
    assert_eq!(differing.len(), 1);
    assert_eq!(&bytes[differing[0] - 1..=differing[0]], &[0, 6]);
    assert_eq!(&patched[differing[0] - 1..=differing[0]], &[0, 1]);
    assert_eq!(pixels_per_millimetre(&patched), pixels_per_millimetre(&bytes));
    assert_eq!(without_orientation(&patched).as_ref(), patched.as_ref());
}
