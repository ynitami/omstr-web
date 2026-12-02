mod support;

use std::collections::HashSet;

use omstr_ocad::OcadFile;
use support::fixture::OcadFixture;

fn numbers(list: &[i64]) -> HashSet<i64> {
    list.iter().copied().collect()
}

fn differing_offsets(a: &[u8], b: &[u8]) -> Vec<usize> {
    a.iter().zip(b).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| i).collect()
}

#[test]
fn marks_only_the_chosen_symbols_hidden_and_keeps_every_other_byte() {
    let original = OcadFixture::build_default();

    let hidden = OcadFile::bytes_hiding_symbols(&original, &numbers(&[505_000, 999_000])).expect("hides");

    let file = OcadFile::parse(&hidden).expect("hidden copy parses");
    assert_eq!(file.symbols.iter().filter(|s| s.is_hidden()).map(|s| s.number).collect::<Vec<_>>(), [505_000]);
    assert_eq!(differing_offsets(&original, &hidden).len(), 1);
    assert_eq!(hidden.len(), original.len());
    assert_eq!(OcadFile::parse(&original).expect("original parses").objects.len(), file.objects.len());
}

#[test]
fn keeps_the_other_status_bits_of_a_symbol_already_marked() {
    let original = OcadFixture::build_default();
    let marked = OcadFile::bytes_hiding_symbols(&original, &numbers(&[403_000])).expect("hides");
    let offset = differing_offsets(&original, &marked)[0];
    let mut protected = original.clone();
    protected[offset] = 1;

    let hidden = OcadFile::bytes_hiding_symbols(&protected, &numbers(&[403_000])).expect("hides");

    assert_eq!(hidden[offset], 3);
    assert_eq!(OcadFile::bytes_hiding_symbols(&hidden, &numbers(&[403_000])).expect("hides"), hidden);
}

#[test]
fn leaves_the_bytes_alone_when_no_symbol_matches() {
    let original = OcadFixture::build_default();

    assert_eq!(OcadFile::bytes_hiding_symbols(&original, &HashSet::new()).expect("hides"), original);
}
