use std::collections::BTreeMap;
use std::path::PathBuf;

use omstr_text::{bundled_script, is_installed, postscript_face, BundledFace, FontRequest, FontResolver, Script, Style, MAC_FONT_FAMILIES};
use serde_json::Value;

fn golden(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/text").join(name);
    serde_json::from_slice(&std::fs::read(&path).expect("a text golden")).expect("valid JSON")
}

fn request(family: &str) -> FontRequest<'_> {
    FontRequest { family, size: 3.5, style: Style::REGULAR }
}

#[test]
fn the_mac_font_list_matches_the_swift_golden() {
    let fonts = golden("mac-fonts.json");
    let families: Vec<&str> = fonts["families"].as_array().expect("families").iter().map(|f| f.as_str().expect("a name")).collect();
    assert_eq!(MAC_FONT_FAMILIES, families.as_slice());
    let checked = fonts["isInstalled"].as_object().expect("isInstalled");
    assert!(!checked.is_empty());
    for (name, installed) in checked {
        assert_eq!(is_installed(name), installed.as_bool().expect("a flag"), "{name}");
    }
}

#[test]
fn the_resolver_substitutes_the_names_swift_substituted() {
    let runs = golden("runs.json");
    for map in runs["maps"].as_array().expect("maps") {
        let mut resolver = FontResolver::new();
        let ocd = map["map"].as_str().expect("a map name");
        for object in map["objects"].as_array().expect("objects") {
            let family = object["textSymbol"]["fontName"].as_str().unwrap_or_else(|| panic!("{ocd}: an object without a font name"));
            resolver.resolve(&request(family));
        }
        let swift: BTreeMap<String, String> =
            map["substitutedFonts"].as_object().expect("substitutedFonts").iter().map(|(k, v)| (k.clone(), v.as_str().expect("a name").to_owned())).collect();
        assert_eq!(resolver.substitutions(), &swift, "{ocd}");
    }
}

#[test]
fn a_family_name_matches_without_regard_to_case_but_a_postscript_name_does_not() {
    let mut resolver = FontResolver::new();
    assert_eq!(resolver.resolve(&request("arial")).family, "arial");
    assert_eq!(resolver.resolve(&request("ArialMT")).family, "Arial");
    assert_eq!(resolver.resolve(&request("HiraginoSans-W3")).face, BundledFace::LatinRegular);
    let substitutions: Vec<(&str, &str)> = resolver.substitutions().iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(substitutions, [("ArialMT", "Arial"), ("HiraginoSans-W3", "Arial")]);
}

#[test]
fn japanese_families_take_the_japanese_face_and_its_bold() {
    let mut resolver = FontResolver::new();
    let bold = FontRequest { family: "Hiragino Sans", size: 3.5, style: Style { bold: true, italic: true } };
    assert_eq!(resolver.resolve(&bold).face, BundledFace::JapaneseBold);
    assert_eq!(bundled_script("YuGothic"), Script::Japanese);
    assert_eq!(bundled_script("Helvetica Neue"), Script::Latin);
    assert_eq!(resolver.resolve(&FontRequest { family: "Helvetica", size: 3.5, style: Style { bold: true, italic: true } }).face, BundledFace::LatinBoldItalic);
}

#[test]
fn postscript_names_of_the_title_and_the_numbers_bypass_the_family_rule() {
    assert_eq!(postscript_face("ArialMT"), Some(BundledFace::LatinRegular));
    assert_eq!(postscript_face("HiraginoSans-W3"), Some(BundledFace::JapaneseRegular));
    assert_eq!(postscript_face("HiraginoSans-W6"), Some(BundledFace::JapaneseBold));
    assert_eq!(postscript_face("Hiragino Sans"), None);
}
