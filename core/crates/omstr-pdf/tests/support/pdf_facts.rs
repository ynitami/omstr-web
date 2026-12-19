pub fn page_count(pdf: &[u8]) -> usize {
    let text = String::from_utf8_lossy(pdf);
    text.matches("/Type /Page").count() - text.matches("/Type /Pages").count()
}

pub fn media_boxes(pdf: &[u8]) -> Vec<[f64; 4]> {
    let text = String::from_utf8_lossy(pdf);
    text.split("/MediaBox [")
        .skip(1)
        .map(|rest| {
            let numbers: Vec<f64> = rest.split(']').next().expect("a box").split_whitespace().map(|value| value.parse().expect("a number")).collect();
            [numbers[0], numbers[1], numbers[2], numbers[3]]
        })
        .collect()
}

pub fn decoded_streams(pdf: &[u8]) -> Vec<String> {
    let mut streams = Vec::new();
    let mut from = 0;
    while let Some(found) = find(&pdf[from..], b">>\nstream\n") {
        let start = from + found + b">>\nstream\n".len();
        let end = start + find(&pdf[start..], b"endstream").expect("the end of a stream");
        let raw = pdf[start..end].strip_suffix(b"\n").unwrap_or(&pdf[start..end]);
        let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(raw).unwrap_or_else(|_| raw.to_vec());
        streams.push(String::from_utf8_lossy(&bytes).into_owned());
        from = end;
    }
    streams
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}
