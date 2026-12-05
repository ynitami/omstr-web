use omstr_model::primitives::MapRect;
use omstr_underlay::{pdf_page_box, UnderlayLoadError};

fn deflate(bytes: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(bytes, 6)
}

struct Writer {
    out: Vec<u8>,
    offsets: Vec<(u32, usize)>,
}

impl Writer {
    fn new() -> Writer {
        Writer { out: b"%PDF-1.7\n".to_vec(), offsets: Vec::new() }
    }

    fn object(&mut self, number: u32, body: &[u8]) {
        self.offsets.push((number, self.out.len()));
        self.out.extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        self.out.extend_from_slice(body);
        self.out.extend_from_slice(b"\nendobj\n");
    }

    fn stream(&mut self, number: u32, dict: &str, data: &[u8]) {
        let mut body = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
        body.extend_from_slice(data);
        body.extend_from_slice(b"\nendstream");
        self.object(number, &body);
    }
}

fn png_up_rows(rows: &[Vec<u8>]) -> Vec<u8> {
    let mut previous = vec![0u8; rows[0].len()];
    let mut out = Vec::new();
    for row in rows {
        out.push(2);
        out.extend(row.iter().zip(&previous).map(|(byte, above)| byte.wrapping_sub(*above)));
        previous = row.clone();
    }
    out
}

fn compressed_pdf(with_prev_update: bool) -> Vec<u8> {
    let mut writer = Writer::new();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 /MediaBox [0 0 595 842] /Rotate 180 >>",
        "<< /Type /Page /Parent 2 0 R >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [ 10.5 20 400 300 ] /Rotate 270 >>",
    ];
    let mut header = String::new();
    let mut body = String::new();
    for (i, object) in objects.iter().enumerate() {
        header.push_str(&format!("{} {} ", i + 1, body.len()));
        body.push_str(object);
        body.push('\n');
    }
    let first = header.len();
    let stream = deflate(format!("{header}{body}").as_bytes());
    writer.stream(5, &format!("/Type /ObjStm /N 4 /First {first} /Filter /FlateDecode"), &stream);
    let xref_at = writer.out.len();
    let mut rows = vec![vec![0u8, 0, 0, 0]];
    for index in 0..4u8 {
        rows.push(vec![2, 0, 5, index]);
    }
    let offset = writer.offsets[0].1;
    rows.push(vec![1, (offset >> 8) as u8, offset as u8, 0]);
    rows.push(vec![1, (xref_at >> 8) as u8, xref_at as u8, 0]);
    let data = deflate(&png_up_rows(&rows));
    writer.stream(
        6,
        "/Type /XRef /Size 7 /W [1 2 1] /Root 1 0 R /Filter /FlateDecode /DecodeParms << /Predictor 12 /Columns 4 >>",
        &data,
    );
    let mut last = xref_at;
    if with_prev_update {
        writer.object(4, b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 50] >>");
        let updated = writer.offsets.last().expect("object 4").1;
        last = writer.out.len();
        writer.out.extend_from_slice(format!("xref\n4 1\n{updated:010} 00000 n \ntrailer\n<< /Size 7 /Root 1 0 R /Prev {xref_at} >>\n").as_bytes());
    }
    writer.out.extend_from_slice(format!("startxref\n{last}\n%%EOF\n").as_bytes());
    writer.out
}

#[test]
fn pages_in_a_compressed_object_stream_inherit_the_box_and_rotation_from_the_page_tree() {
    let bytes = compressed_pdf(false);
    let first = pdf_page_box(&bytes, 0).expect("first page");
    assert_eq!(first.media_box, MapRect::new(0.0, 0.0, 595.0, 842.0));
    assert_eq!(first.rotate, 180);
    let second = pdf_page_box(&bytes, 1).expect("second page");
    assert_eq!(second.media_box, MapRect::new(10.5, 20.0, 400.0, 300.0));
    assert_eq!(second.rotate, 270);
    assert_eq!(second.page_count, 2);
}

#[test]
fn an_incremental_update_replaces_the_object_it_rewrites() {
    let bytes = compressed_pdf(true);
    assert_eq!(pdf_page_box(&bytes, 1).expect("second page").media_box, MapRect::new(0.0, 0.0, 100.0, 50.0));
    assert_eq!(pdf_page_box(&bytes, 0).expect("first page").media_box, MapRect::new(0.0, 0.0, 595.0, 842.0));
}

#[test]
fn a_file_whose_cross_reference_offset_is_wrong_is_read_by_scanning_its_objects() {
    let text = "%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [300 400 0 0] >>\nendobj\ntrailer\n<< /Root 1 0 R >>\nstartxref\n99999\n%%EOF\n";
    let found = pdf_page_box(text.as_bytes(), 0).expect("reconstructed");
    assert_eq!(found.media_box, MapRect::new(0.0, 0.0, 300.0, 400.0));
}

#[test]
fn bytes_that_are_not_a_pdf_are_unreadable_and_a_missing_page_is_named() {
    assert!(matches!(pdf_page_box(b"not a pdf at all", 0), Err(UnderlayLoadError::Unreadable(_))));
    assert_eq!(pdf_page_box(&compressed_pdf(false), 2), Err(UnderlayLoadError::NoPage(2)));
    assert_eq!(pdf_page_box(&compressed_pdf(false), -1), Err(UnderlayLoadError::NoPage(-1)));
}
