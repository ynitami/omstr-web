use omstr_ocad::{OcadFile, OcadReadError};

const HEADER_LEN: usize = 36;
const SYMBOL_BLOCK_AT: usize = 2 + 1 + 1 + 2 + 1 + 1;
const STRING_BLOCK_AT: usize = SYMBOL_BLOCK_AT + 4 + 4 + 16;

fn header(mark: u16, version: i16) -> Vec<u8> {
    let mut bytes = vec![0u8; HEADER_LEN];
    bytes[0..2].copy_from_slice(&mark.to_le_bytes());
    bytes[4..6].copy_from_slice(&version.to_le_bytes());
    bytes
}

fn put_u32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

#[test]
fn empty_version_12_file_has_no_symbols_objects_or_colors() {
    let file = OcadFile::parse(&header(0x0CAD, 12)).expect("header-only file parses");

    assert_eq!(file.header.version, 12);
    assert!(file.symbols.is_empty());
    assert!(file.objects.is_empty());
    assert!(file.colors.is_empty());
    assert!(file.diagnostics.is_empty());
}

#[test]
fn missing_ocad_mark_is_rejected() {
    let error = OcadFile::parse(&header(0x1234, 12)).err().expect("wrong mark fails");

    assert_eq!(error, OcadReadError::NotOcadFile);
    assert!(error.to_string().contains("0x0CAD"), "{error}");
}

#[test]
fn versions_before_12_are_rejected() {
    let error = OcadFile::parse(&header(0x0CAD, 11)).err().expect("version 11 fails");

    assert_eq!(error.to_string(), "unsupported OCAD version 11");
}

#[test]
fn truncated_header_is_rejected_instead_of_panicking() {
    let bytes = header(0x0CAD, 12);

    for len in 0..HEADER_LEN {
        assert!(OcadFile::parse(&bytes[..len]).is_err(), "length {len} should fail");
    }
}

#[test]
fn block_pointer_past_the_end_is_rejected() {
    let mut bytes = header(0x0CAD, 12);
    put_u32(&mut bytes, STRING_BLOCK_AT, 1_000_000);

    let error = OcadFile::parse(&bytes).err().expect("dangling block fails");

    assert_eq!(error.to_string(), "read of 4100 bytes at 1000000 exceeds file size 36");
}

#[test]
fn block_chain_that_loops_is_rejected() {
    let string_block_len = 4 + 256 * 16;
    let mut bytes = header(0x0CAD, 12);
    bytes.resize(HEADER_LEN + string_block_len, 0);
    put_u32(&mut bytes, STRING_BLOCK_AT, HEADER_LEN as u32);
    put_u32(&mut bytes, HEADER_LEN, HEADER_LEN as u32);

    let error = OcadFile::parse(&bytes).err().expect("looping chain fails");

    assert_eq!(error.to_string(), "block chain loops back to offset 36");
}
