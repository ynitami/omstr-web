use omstr_export::ocad_fonts::{contains_cjk, mac_to_windows, windows_name, Choice, JAPANESE_WINDOWS_FONTS};

const NUMBER_FONT_NAME: &str = "ArialMT";
use omstr_export::class_label::CLASS_LABEL_FONT_NAME;

fn choice(name: &str, notice: Option<&str>) -> Choice {
    Choice { name: name.to_owned(), notice: notice.map(str::to_owned) }
}

#[test]
fn every_fixed_font_export_draws_with_has_a_windows_name() {
    for name in [NUMBER_FONT_NAME, CLASS_LABEL_FONT_NAME, "Helvetica", "Helvetica-Bold", "Hiragino Sans"] {
        assert!(mac_to_windows().contains_key(name), "{name}");
    }
    assert!(mac_to_windows().values().all(|name| name.is_ascii()));
}

#[test]
fn ascii_text_keeps_a_windows_name_the_setter_chose() {
    assert_eq!(windows_name("MS Gothic", "A1"), choice("MS Gothic", None));
    assert_eq!(windows_name("ArialMT", "31"), choice("Arial", None));
}

#[test]
fn japanese_text_gets_a_japanese_windows_font_with_a_notice() {
    assert_eq!(windows_name("Meiryo", "給水"), choice("Meiryo", None));
    assert_eq!(windows_name("Hiragino Sans", "給水").name, "Meiryo");
    assert_eq!(
        windows_name("Helvetica-Bold", "M21（全体図）"),
        choice("Meiryo", Some("日本語の文字「M21（全体図）」のフォント Helvetica-Bold を、Windows の Meiryo にしました"))
    );
    assert_eq!(windows_name("HiraMinProN-W3", "注意").name, "MS Mincho");
}

#[test]
fn a_non_ascii_font_name_becomes_arial() {
    assert_eq!(
        windows_name("Zapfinö", "A"),
        choice("Arial", Some("フォント名 Zapfinö は OCAD の欄に書けないので、Arial にしました"))
    );
}

#[test]
fn the_font_tables_and_cjk_ranges_match_the_swift_source() {
    let expected: Vec<(&str, &str)> = vec![
        ("Arial-BoldMT", "Arial"),
        ("ArialMT", "Arial"),
        ("Helvetica", "Arial"),
        ("Helvetica Neue", "Arial"),
        ("Helvetica-Bold", "Arial"),
        ("HelveticaNeue", "Arial"),
        ("HelveticaNeue-Bold", "Arial"),
        ("HiraKakuPro-W3", "Meiryo"),
        ("HiraKakuPro-W6", "Meiryo"),
        ("HiraKakuProN-W3", "Meiryo"),
        ("HiraKakuProN-W6", "Meiryo"),
        ("HiraKakuStdN-W8", "Meiryo"),
        ("HiraMaruProN-W4", "Meiryo"),
        ("HiraMinProN-W3", "MS Mincho"),
        ("HiraMinProN-W6", "MS Mincho"),
        ("Hiragino Kaku Gothic Pro", "Meiryo"),
        ("Hiragino Kaku Gothic ProN", "Meiryo"),
        ("Hiragino Kaku Gothic StdN", "Meiryo"),
        ("Hiragino Maru Gothic ProN", "Meiryo"),
        ("Hiragino Mincho Pro", "MS Mincho"),
        ("Hiragino Mincho ProN", "MS Mincho"),
        ("Hiragino Sans", "Meiryo"),
        ("HiraginoSans-W0", "Meiryo"),
        ("HiraginoSans-W1", "Meiryo"),
        ("HiraginoSans-W2", "Meiryo"),
        ("HiraginoSans-W3", "Meiryo"),
        ("HiraginoSans-W4", "Meiryo"),
        ("HiraginoSans-W5", "Meiryo"),
        ("HiraginoSans-W6", "Meiryo"),
        ("HiraginoSans-W7", "Meiryo"),
        ("HiraginoSans-W8", "Meiryo"),
        ("HiraginoSans-W9", "Meiryo"),
    ];
    assert_eq!(mac_to_windows().iter().map(|(mac, windows)| (*mac, *windows)).collect::<Vec<_>>(), expected);

    let mut japanese: Vec<&str> = JAPANESE_WINDOWS_FONTS.to_vec();
    japanese.sort_unstable();
    assert_eq!(
        japanese,
        [
            "BIZ UDGothic",
            "BIZ UDMincho",
            "BIZ UDPGothic",
            "BIZ UDPMincho",
            "MS Gothic",
            "MS Mincho",
            "MS PGothic",
            "MS PMincho",
            "MS UI Gothic",
            "Meiryo",
            "Meiryo UI",
            "Yu Gothic",
            "Yu Gothic UI",
            "Yu Mincho",
        ]
    );

    for (first, last) in [(0x3000, 0x30FF), (0x3400, 0x4DBF), (0x4E00, 0x9FFF), (0xF900, 0xFAFF), (0xFF00, 0xFFEF)] {
        for inside in [first, last] {
            assert!(contains_cjk(&char::from_u32(inside).unwrap().to_string()), "U+{inside:04X}");
        }
        for outside in [first - 1, last + 1] {
            assert!(!contains_cjk(&char::from_u32(outside).unwrap().to_string()), "U+{outside:04X}");
        }
    }
}
