use omstr_model::event::{Underlay, UnderlayID, UnderlayKind};
use omstr_pdf::course_map::PdfUnderlay;
use omstr_pdf::pdf_import::{import_page, page_count, PdfImportError, PdfObject};

fn flate(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 6)
}

struct PdfBuilder {
    bytes: Vec<u8>,
    pending_offsets: Vec<(u32, usize)>,
    previous_xref: Option<usize>,
}

impl PdfBuilder {
    fn new() -> Self {
        Self {
            bytes: b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec(),
            pending_offsets: Vec::new(),
            previous_xref: None,
        }
    }

    fn object(&mut self, number: u32, body: &str) -> &mut Self {
        self.pending_offsets.push((number, self.bytes.len()));
        self.bytes
            .extend_from_slice(format!("{number} 0 obj\n{body}\nendobj\n").as_bytes());
        self
    }

    fn stream(&mut self, number: u32, dictionary_entries: &str, data: &[u8]) -> &mut Self {
        self.stream_with_length(number, dictionary_entries, &data.len().to_string(), data)
    }

    fn stream_with_length(&mut self, number: u32, dictionary_entries: &str, length: &str, data: &[u8]) -> &mut Self {
        self.pending_offsets.push((number, self.bytes.len()));
        self.bytes.extend_from_slice(
            format!("{number} 0 obj\n<< {dictionary_entries} /Length {length} >>\nstream\n").as_bytes(),
        );
        self.bytes.extend_from_slice(data);
        self.bytes.extend_from_slice(b"\nendstream\nendobj\n");
        self
    }

    fn xref_section(&mut self, size: u32, trailer_entries: &str) -> &mut Self {
        let xref_offset = self.bytes.len();
        let mut section = String::from("xref\n");
        if self.previous_xref.is_none() {
            section.push_str("0 1\n0000000000 65535 f\r\n");
        }
        for (number, offset) in self.pending_offsets.drain(..) {
            section.push_str(&format!("{number} 1\n{offset:010} 00000 n\r\n"));
        }
        let previous = self
            .previous_xref
            .map(|offset| format!(" /Prev {offset}"))
            .unwrap_or_default();
        section.push_str(&format!(
            "trailer\n<< /Size {size}{previous} {trailer_entries} >>\nstartxref\n{xref_offset}\n%%EOF\n"
        ));
        self.bytes.extend_from_slice(section.as_bytes());
        self.previous_xref = Some(xref_offset);
        self
    }

    fn bytes(&self) -> Vec<u8> {
        self.bytes.clone()
    }
}

const FAKE_JPEG: &[u8] = b"\xFF\xD8\xFF\xE0fake jpeg payload\x00\x01\xFF\xD9";

fn single_page_file() -> Vec<u8> {
    let content = flate(b"q 1 0 0 1 0 0 cm /Im1 Do Q");
    PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(
            3,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /XObject << /Im1 5 0 R >> /Font << /F1 6 0 R >> >> /Contents 4 0 R >>",
        )
        .stream_with_length(4, "/Filter /FlateDecode", "7 0 R", &content)
        .stream(5, "/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode", FAKE_JPEG)
        .object(6, "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>")
        .object(7, &content.len().to_string())
        .xref_section(8, "/Root 1 0 R")
        .bytes()
}

fn dictionary_entry<'a>(object: &'a PdfObject, key: &[u8]) -> Option<&'a PdfObject> {
    let (PdfObject::Dictionary(entries) | PdfObject::Stream { dictionary: entries, .. }) = object else {
        return None;
    };
    entries
        .iter()
        .find(|(name, _)| name.as_slice() == key)
        .map(|(_, value)| value)
}

fn name(text: &str) -> PdfObject {
    PdfObject::Name(text.as_bytes().to_vec())
}

#[test]
fn a_plain_file_with_an_xref_table_yields_its_decoded_content_media_box_and_resource_objects() {
    let page = import_page(&single_page_file(), 0).unwrap();

    assert_eq!(page.content, b"q 1 0 0 1 0 0 cm /Im1 Do Q");
    assert_eq!(page.media_box, [0.0, 0.0, 595.0, 842.0]);
    assert_eq!(page.rotate, 0);
    assert_eq!(
        dictionary_entry(dictionary_entry(&page.resources, b"Font").unwrap(), b"F1"),
        Some(&PdfObject::Reference(6, 0))
    );
    assert_eq!(
        page.objects.keys().copied().collect::<Vec<_>>(),
        vec![(5, 0), (6, 0)]
    );
    assert_eq!(
        dictionary_entry(&page.objects[&(6, 0)], b"BaseFont"),
        Some(&name("Helvetica"))
    );
}

#[test]
fn a_resource_image_stream_comes_back_raw_with_its_filter_and_real_length() {
    let page = import_page(&single_page_file(), 0).unwrap();

    let PdfObject::Stream { dictionary, data } = &page.objects[&(5, 0)] else {
        panic!("the image is not a stream: {:?}", page.objects[&(5, 0)]);
    };
    assert_eq!(data.as_slice(), FAKE_JPEG);
    let image = PdfObject::Stream {
        dictionary: dictionary.clone(),
        data: data.clone(),
    };
    assert_eq!(dictionary_entry(&image, b"Filter"), Some(&name("DCTDecode")));
    assert_eq!(
        dictionary_entry(&image, b"Length"),
        Some(&PdfObject::Integer(i64::try_from(FAKE_JPEG.len()).unwrap()))
    );
}

#[test]
fn a_content_stream_length_given_as_an_indirect_reference_is_honoured() {
    let content = b"0 0 m 10 10 l S endstream-looking text";
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] /Contents 4 0 R >>")
        .stream_with_length(4, "", "5 0 R", content)
        .object(5, &content.len().to_string())
        .xref_section(6, "/Root 1 0 R")
        .bytes();

    assert_eq!(import_page(&bytes, 0).unwrap().content, content);
}

fn png_up_encode(rows: &[Vec<u8>]) -> Vec<u8> {
    let mut encoded = Vec::new();
    let mut previous = vec![0u8; rows[0].len()];
    for row in rows {
        encoded.push(2);
        encoded.extend(row.iter().zip(&previous).map(|(byte, above)| byte.wrapping_sub(*above)));
        previous.clone_from(row);
    }
    encoded
}

fn xref_stream_row(entry_type: u8, field: u32, index: u16) -> Vec<u8> {
    let mut row = vec![entry_type];
    row.extend_from_slice(&field.to_be_bytes());
    row.extend_from_slice(&index.to_be_bytes());
    row
}

fn file_with_xref_stream_and_object_stream() -> Vec<u8> {
    let members = [
        (1u32, "<< /Type /Catalog /Pages 2 0 R >>"),
        (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
        (3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Resources 7 0 R /Contents 4 0 R >>"),
        (7, "<< /Font << /F1 8 0 R >> >>"),
        (8, "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>"),
    ];
    let mut header = String::new();
    let mut body = String::new();
    for (number, text) in members {
        header.push_str(&format!("{number} {} ", body.len()));
        body.push_str(text);
        body.push('\n');
    }
    let object_stream = flate(format!("{header}{body}").as_bytes());

    let mut bytes = b"%PDF-1.7\n".to_vec();
    let content = flate(b"BT /F1 12 Tf (xref stream) Tj ET");
    let content_offset = bytes.len();
    bytes.extend_from_slice(format!("4 0 obj\n<< /Filter /FlateDecode /Length {} >>\nstream\n", content.len()).as_bytes());
    bytes.extend_from_slice(&content);
    bytes.extend_from_slice(b"\nendstream\nendobj\n");
    let object_stream_offset = bytes.len();
    bytes.extend_from_slice(
        format!(
            "5 0 obj\n<< /Type /ObjStm /N {} /First {} /Filter /FlateDecode /Length {} >>\nstream\n",
            members.len(),
            header.len(),
            object_stream.len()
        )
        .as_bytes(),
    );
    bytes.extend_from_slice(&object_stream);
    bytes.extend_from_slice(b"\nendstream\nendobj\n");
    let xref_offset = bytes.len();

    let offset = |value: usize| u32::try_from(value).unwrap();
    let rows = vec![
        xref_stream_row(0, 0, 65535),
        xref_stream_row(2, 5, 0),
        xref_stream_row(2, 5, 1),
        xref_stream_row(2, 5, 2),
        xref_stream_row(1, offset(content_offset), 0),
        xref_stream_row(1, offset(object_stream_offset), 0),
        xref_stream_row(1, offset(xref_offset), 0),
        xref_stream_row(2, 5, 3),
        xref_stream_row(2, 5, 4),
    ];
    let xref_data = flate(&png_up_encode(&rows));
    bytes.extend_from_slice(
        format!(
            "6 0 obj\n<< /Type /XRef /Size 9 /W [1 4 2] /Root 1 0 R /Filter /FlateDecode /DecodeParms << /Predictor 12 /Columns 7 >> /Length {} >>\nstream\n",
            xref_data.len()
        )
        .as_bytes(),
    );
    bytes.extend_from_slice(&xref_data);
    bytes.extend_from_slice(format!("\nendstream\nendobj\nstartxref\n{xref_offset}\n%%EOF\n").as_bytes());
    bytes
}

#[test]
fn a_file_with_an_xref_stream_and_an_object_stream_yields_its_page() {
    let page = import_page(&file_with_xref_stream_and_object_stream(), 0).unwrap();

    assert_eq!(page.content, b"BT /F1 12 Tf (xref stream) Tj ET");
    assert_eq!(page.media_box, [0.0, 0.0, 200.0, 100.0]);
    assert_eq!(
        dictionary_entry(dictionary_entry(&page.resources, b"Font").unwrap(), b"F1"),
        Some(&PdfObject::Reference(8, 0))
    );
    assert_eq!(
        dictionary_entry(&page.objects[&(8, 0)], b"BaseFont"),
        Some(&name("Courier"))
    );
    assert_eq!(page.objects.len(), 1);
}

#[test]
fn a_page_inherits_resources_media_box_and_rotate_from_the_page_tree() {
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(
            2,
            "<< /Type /Pages /Kids [9 0 R] /Count 1 /MediaBox [20 30 360 370] /Rotate 90 /Resources << /Font << /F1 5 0 R >> >> >>",
        )
        .object(9, "<< /Type /Pages /Parent 2 0 R /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 9 0 R /Contents 4 0 R >>")
        .stream(4, "", b"inherited")
        .object(5, "<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman >>")
        .xref_section(10, "/Root 1 0 R")
        .bytes();

    let page = import_page(&bytes, 0).unwrap();

    assert_eq!(page.media_box, [20.0, 30.0, 360.0, 370.0]);
    assert_eq!(page.rotate, 90);
    assert_eq!(page.content, b"inherited");
    assert!(page.objects.contains_key(&(5, 0)));
}

#[test]
fn a_media_box_with_swapped_corners_is_normalised() {
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [360.5 370 20 -30] >>")
        .xref_section(4, "/Root 1 0 R")
        .bytes();

    let page = import_page(&bytes, 0).unwrap();

    assert_eq!(page.media_box, [20.0, -30.0, 360.5, 370.0]);
    assert_eq!(page.content, b"");
}

#[test]
fn contents_given_as_an_array_of_streams_are_joined_with_a_newline() {
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] /Contents [4 0 R 5 0 R] >>")
        .stream(4, "/Filter [/FlateDecode]", &flate(b"0 0 m"))
        .stream(5, "", b"10 10 l S")
        .xref_section(6, "/Root 1 0 R")
        .bytes();

    assert_eq!(import_page(&bytes, 0).unwrap().content, b"0 0 m\n10 10 l S");
}

fn two_page_file() -> Vec<u8> {
    PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 /MediaBox [0 0 100 100] >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /Contents 5 0 R >>")
        .object(4, "<< /Type /Page /Parent 2 0 R /Contents 6 0 R >>")
        .stream(5, "", b"first page")
        .stream(6, "", b"second page")
        .xref_section(7, "/Root 1 0 R")
        .bytes()
}

#[test]
fn the_second_page_of_a_two_page_file_is_found_by_its_zero_based_index() {
    let bytes = two_page_file();

    assert_eq!(page_count(&bytes), Ok(2));
    assert_eq!(import_page(&bytes, 0).unwrap().content, b"first page");
    assert_eq!(import_page(&bytes, 1).unwrap().content, b"second page");
    assert_eq!(import_page(&bytes, 2), Err(PdfImportError::NoSuchPage));
}

#[test]
fn an_incremental_update_replaces_the_page_content_through_prev() {
    let mut builder = PdfBuilder::new();
    builder
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 50 50] /Contents 4 0 R >>")
        .stream(4, "", b"original content")
        .xref_section(5, "/Root 1 0 R");
    let original = builder.bytes();
    builder
        .stream(4, "/Filter /FlateDecode", &flate(b"updated content"))
        .xref_section(5, "/Root 1 0 R");

    assert_eq!(import_page(&original, 0).unwrap().content, b"original content");
    assert_eq!(import_page(&builder.bytes(), 0).unwrap().content, b"updated content");
}

#[test]
fn a_trailer_with_encrypt_is_refused_as_encrypted() {
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 50 50] >>")
        .object(4, "<< /Filter /Standard /V 2 /R 3 /O (owner) /U (user) /P -4 >>")
        .xref_section(5, "/Root 1 0 R /Encrypt 4 0 R")
        .bytes();

    assert_eq!(import_page(&bytes, 0), Err(PdfImportError::Encrypted));
    assert_eq!(page_count(&bytes), Err(PdfImportError::Encrypted));
}

#[test]
fn truncated_and_random_bytes_are_unreadable() {
    let valid = single_page_file();
    assert_eq!(import_page(&valid[..40], 0), Err(PdfImportError::Unreadable));
    assert_eq!(page_count(&valid[..40]), Err(PdfImportError::Unreadable));

    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    let random: Vec<u8> = (0..4096)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state.to_le_bytes()[0]
        })
        .collect();
    assert_eq!(import_page(&random, 0), Err(PdfImportError::Unreadable));
    assert_eq!(import_page(&[], 0), Err(PdfImportError::Unreadable));
}

#[test]
fn every_prefix_of_valid_files_is_read_without_panicking() {
    for bytes in [single_page_file(), file_with_xref_stream_and_object_stream()] {
        for length in 0..bytes.len() {
            let _ = import_page(&bytes[..length], 0);
            let _ = page_count(&bytes[..length]);
        }
    }
}

#[test]
fn a_startxref_pointing_at_junk_falls_back_to_scanning_for_objects() {
    let bytes = two_page_file();
    let keyword = bytes.windows(9).rposition(|window| window == b"startxref").unwrap();
    let mut broken = bytes[..keyword].to_vec();
    broken.extend_from_slice(b"startxref\n3\n%%EOF\n");

    assert_eq!(page_count(&broken), Ok(2));
    assert_eq!(import_page(&broken, 1).unwrap().content, b"second page");
}

#[test]
fn a_file_without_any_xref_or_trailer_is_read_by_finding_its_catalog() {
    let bytes = two_page_file();
    let xref = bytes.windows(4).rposition(|window| window == b"xref").unwrap();

    assert_eq!(import_page(&bytes[..xref], 0).unwrap().content, b"first page");
}

#[test]
fn a_content_stream_with_an_unsupported_filter_is_reported_by_name() {
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 50 50] /Contents 4 0 R >>")
        .stream(4, "/Filter /LZWDecode", b"\x80\x0b\x60\x50\x22\x0c\x0c\x85\x01")
        .xref_section(5, "/Root 1 0 R")
        .bytes();

    assert_eq!(
        import_page(&bytes, 0),
        Err(PdfImportError::UnsupportedFilter("LZWDecode".to_string()))
    );
}

#[test]
fn the_lexer_reads_escaped_names_strings_and_numbers_in_resources() {
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(
            3,
            "<< /Type /Page /Parent 2 0 R /MediaBox [.5 -3 +4.0 7] % a comment\n/Resources << /Properties << /P#20one << /Title (a (nested\\)) \\101\\0533 \\\nx) /Hex <48 65 6c6C 6> /Numbers [.5 -3 +4.0 7 true null] >> >> >> >>",
        )
        .xref_section(4, "/Root 1 0 R")
        .bytes();

    let page = import_page(&bytes, 0).unwrap();
    let properties = dictionary_entry(&page.resources, b"Properties").unwrap();
    let property = dictionary_entry(properties, b"P one").unwrap();

    assert_eq!(page.media_box, [0.5, -3.0, 4.0, 7.0]);
    assert_eq!(
        dictionary_entry(property, b"Title"),
        Some(&PdfObject::String(b"a (nested)) A+3 x".to_vec()))
    );
    assert_eq!(
        dictionary_entry(property, b"Hex"),
        Some(&PdfObject::String(b"Hell`".to_vec()))
    );
    assert_eq!(
        dictionary_entry(property, b"Numbers"),
        Some(&PdfObject::Array(vec![
            PdfObject::Real(0.5),
            PdfObject::Integer(-3),
            PdfObject::Real(4.0),
            PdfObject::Integer(7),
            PdfObject::Bool(true),
            PdfObject::Null,
        ]))
    );
}

#[test]
fn a_pdf_underlay_whose_media_box_does_not_start_at_zero_is_placed_at_its_own_origin() {
    let bytes = PdfBuilder::new()
        .object(1, "<< /Type /Catalog /Pages 2 0 R >>")
        .object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
        .object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [72 144 288 432] /Contents 4 0 R >>")
        .stream(4, "", b"72 144 72 72 re f")
        .xref_section(5, "/Root 1 0 R")
        .bytes();
    let underlay = Underlay::new(UnderlayID::new("shifted"), UnderlayKind::Pdf, "shifted.pdf");

    let placed = PdfUnderlay::pdf(&underlay, &bytes).unwrap();

    let bounds = placed.native_bounds();
    let millimetres_per_point = 25.4 / 72.0;
    for (found, expected) in [(bounds.min_x(), 72.0), (bounds.min_y(), 144.0), (bounds.max_x(), 288.0), (bounds.max_y(), 432.0)] {
        assert!((found - expected * millimetres_per_point).abs() < 1e-9, "{bounds:?}");
    }
}
