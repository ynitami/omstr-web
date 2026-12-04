use std::collections::BTreeSet;

use omstr_model::event::{Event, RuleSetReference};
use omstr_rules::{RuleSet, RuleSetError};

#[test]
fn the_event_default_rule_set_is_bundled_with_its_sources() {
    let rules = RuleSet::bundled(&Event::new("E", 10000).rule_set).expect("bundled");
    assert_eq!(rules.forbidden_crossing.underlay_symbols, vec![520]);
    assert_eq!(rules.forbidden_crossing.course_symbols, vec!["708", "709"]);
    assert_eq!(rules.forbidden_crossing.crossable_at_right_angle, vec!["711"]);
    assert_eq!(rules.impassable_crossing.underlay_symbols.iter().copied().collect::<BTreeSet<_>>(), BTreeSet::from([201, 301, 307, 515, 518, 529]));
    assert!(rules
        .forbidden_crossing
        .sources
        .iter()
        .chain(&rules.impassable_crossing.sources)
        .chain(&rules.missing_description.sources)
        .chain(&rules.control_code.sources)
        .all(|source| source.url.starts_with("https://")));
    assert_eq!(rules.control_code.minimum_code, 31);
    assert_eq!(rules.reference(), RuleSetReference::new("omstr.course-checks", 2));
}

#[test]
fn an_unknown_version_is_reported() {
    let unknown = RuleSetReference::new("omstr.course-checks", 99);
    assert_eq!(RuleSet::bundled(&unknown), Err(RuleSetError::Missing(unknown.clone())));
}
