#[path = "support/golden_scenes.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない物がある")]
mod golden_scenes;

use golden_scenes::GoldenScene;
use omstr_model::event::Event;
use omstr_pdf::sheets::{team_leg_index, ExportPaths, ExportUnits};

const SYNTHETIC_PDFS: [&str; 12] = [
    "A.pdf",
    "RA.pdf",
    "variations/RA ADE.pdf",
    "variations/RA AED.pdf",
    "variations/RA BDE.pdf",
    "variations/RA BED.pdf",
    "variations/RA CDE.pdf",
    "variations/RA CED.pdf",
    "RB.pdf",
    "variations/RB A.pdf",
    "variations/RB B.pdf",
    "variations/RB C.pdf",
];

fn synthetic() -> Event {
    GoldenScene::load("unmasked-ocad-insert-course-A").event
}

fn pdf_paths(units: &ExportUnits) -> Vec<String> {
    units.courses.iter().flat_map(|unit| std::iter::once(ExportPaths::course(&unit.course)).chain(unit.variations.iter().map(ExportPaths::variation))).collect()
}

#[test]
fn the_units_are_those_the_pdf_command_wrote_before_they_were_moved_into_export() {
    let units = ExportUnits::make(&synthetic(), None).expect("units");
    assert_eq!(pdf_paths(&units), SYNTHETIC_PDFS);
    assert_eq!(units.relays.iter().map(|unit| ExportPaths::relay(&unit.relay)).collect::<Vec<_>>(), ["relay/Relay.pdf"]);
    assert_eq!(units.relays.iter().map(|unit| unit.pages.len()).collect::<Vec<_>>(), [6]);
    assert_eq!(units.relays.first().map(|unit| team_leg_index(&unit.pages).split('\n').filter(|line| !line.is_empty()).count()), Some(7));
    assert!(units.includes_descriptions);
}

#[test]
fn one_course_leaves_out_the_relay_and_the_descriptions() {
    let units = ExportUnits::make(&synthetic(), Some("RB")).expect("units");
    assert_eq!(pdf_paths(&units), ["RB.pdf", "variations/RB A.pdf", "variations/RB B.pdf", "variations/RB C.pdf"]);
    assert!(units.relays.is_empty());
    assert!(!units.includes_descriptions);
}
