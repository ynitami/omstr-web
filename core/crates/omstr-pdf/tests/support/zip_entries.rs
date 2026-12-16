pub fn zip_entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let read_u16 = |at: usize| usize::from(u16::from_le_bytes([zip[at], zip[at + 1]]));
    let read_u32 = |at: usize| u32::from_le_bytes([zip[at], zip[at + 1], zip[at + 2], zip[at + 3]]) as usize;
    let mut entries = Vec::new();
    let mut at = 0;
    while at + 30 <= zip.len() && zip[at..at + 4] == [0x50, 0x4b, 0x03, 0x04] {
        let compressed_size = read_u32(at + 18);
        let name_length = read_u16(at + 26);
        let extra_length = read_u16(at + 28);
        let name_start = at + 30;
        let data_start = name_start + name_length + extra_length;
        let name = String::from_utf8(zip[name_start..name_start + name_length].to_vec()).expect("a UTF-8 name");
        let data = miniz_oxide::inflate::decompress_to_vec(&zip[data_start..data_start + compressed_size]).expect("deflated data");
        entries.push((name, data));
        at = data_start + compressed_size;
    }
    entries
}
