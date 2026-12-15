mod support;

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use omstr_model::course_mask::{MaskEditOperation, MaskSectionID, MaskStyle};
use omstr_model::custom_objects::CustomLayers;
use omstr_model::event::{CourseID, Event, RuleSetReference, Underlay, UnderlayID, UnderlayKind};
use omstr_model::forking::{ForkID, ForkingError};
use omstr_model::georeferencing::{GeoreferenceMode, Georeferencing};
use omstr_model::mask_sections::MaskSectionProblem;
use omstr_model::migrations;
use omstr_model::north_lines::{DrawnNorthLines, NorthLineSymbols};
use omstr_model::project_archive::ProjectArchive;
use omstr_model::project_format::{Migration, MigrationChain, ProjectFormat, ProjectFormatError, ProjectObject};
use omstr_model::relay::Assignments;
use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::Deserializer;
use serde_json::{json, Value};
use support::*;

fn object_from(value: Value) -> ProjectObject {
    match value {
        Value::Object(object) => object,
        other => panic!("not an object: {other}"),
    }
}

fn rule_set_after(object: &ProjectObject) -> (Option<String>, Option<i64>) {
    let rule_set = object["event"]["ruleSet"].as_object().cloned().unwrap_or_default();
    (rule_set.get("id").and_then(Value::as_str).map(str::to_string), rule_set.get("version").and_then(Value::as_i64))
}

fn course_m() -> CourseID {
    CourseID::new("course-m")
}

fn mutated_sample(change: impl FnOnce(&mut Vec<Value>)) -> Vec<u8> {
    let mut object = encoded_object(&current_sample());
    let event = event_of(&mut object);
    let courses = array_of(event, "courses");
    let course = with_id(courses, "course-m");
    let mask = course.get_mut("mask").and_then(Value::as_object_mut).expect("course-m has a mask");
    change(array_of(mask, "sections"));
    bytes(&object)
}

#[test]
fn current_output_is_the_committed_sample_as_normalized_json() {
    let written: Value = serde_json::from_slice(&ProjectFormat::encode(&current_sample()).unwrap()).unwrap();
    let committed: Value = serde_json::from_slice(&sample_bytes("format-v11")).unwrap();
    assert_eq!(first_difference(&written, &committed, ""), None);
}

#[test]
fn the_frozen_first_round_version_four_sample_still_opens_to_its_own_event() {
    let raw = object(&sample_bytes("format-v4-m4a"));
    assert_eq!(raw["formatVersion"].as_i64(), Some(4));
    assert_eq!(sample("format-v4-m4a"), swift_decoded("format-v4-m4a"));
}

#[test]
#[ignore = "reads the real projects listed in OMSTR_M4A_PROJECTS"]
fn the_first_round_subject_projects_still_open() {
    let Some(paths) = environment_paths("OMSTR_M4A_PROJECTS") else { return };
    for (index, path) in paths.iter().enumerate() {
        let bytes = std::fs::read(project_json_path(path)).unwrap();
        let event = ProjectFormat::decode(&bytes).unwrap_or_else(|error| panic!("project {index}: {error:?}"));
        let mut migrated = object(&bytes);
        if migrated["formatVersion"].as_i64() != Some(4) {
            continue;
        }
        for migration in [
            migrations::version_four::MIGRATION,
            migrations::version_five::MIGRATION,
            migrations::version_six::MIGRATION,
            migrations::version_seven::MIGRATION,
            migrations::version_eight::MIGRATION,
        ] {
            (migration.upgrade)(&mut migrated).unwrap();
        }
        migrated.insert("formatVersion".to_string(), json!(9));
        let resaved = Value::Object(encoded_object(&event));
        assert_eq!(first_difference(&resaved, &Value::Object(migrated), ""), None, "project {index}");
    }
}

#[test]
#[ignore = "reads the real projects listed in OMSTR_M4B_PROJECTS"]
fn the_second_round_subject_projects_reopen_to_the_same_event_after_saving() {
    let Some(paths) = environment_paths("OMSTR_M4B_PROJECTS") else { return };
    for (index, path) in paths.iter().enumerate() {
        let original = ProjectFormat::decode(&std::fs::read(project_json_path(path)).unwrap())
            .unwrap_or_else(|error| panic!("project {index}: {error:?}"));
        let archive = ProjectArchive::write(&original, &BTreeMap::new()).unwrap();
        assert_eq!(ProjectArchive::read(&archive).unwrap().event, original, "project {index}");
    }
}

#[test]
fn the_frozen_version_three_sample_opens_without_masks_or_custom_objects() {
    let opened = sample("format-v3");
    assert_eq!(opened, swift_decoded("format-v3"));
    assert!(opened.courses.iter().all(|course| course.mask.is_none()));
    assert_eq!(opened.custom, CustomLayers::default());
    assert_eq!(opened.drawn_north_lines, DrawnNorthLines::default());
    assert!(opened.underlays.iter().all(|underlay| underlay.north_line_symbols == NorthLineSymbols::Automatic));
    assert_eq!(opened.rule_set, RuleSetReference::new("omstr.course-checks", 2));
}

#[test]
fn version_three_to_four_leaves_the_rule_set_alone() {
    let mut object =
        object_from(json!({"formatVersion": 3, "event": {"ruleSet": {"id": "omstr.course-checks", "version": 1}, "underlays": [{"id": "u"}]}}));
    (migrations::version_three::MIGRATION.upgrade)(&mut object).unwrap();
    assert_eq!(rule_set_after(&object), (Some("omstr.course-checks".to_string()), Some(1)));
    assert!(object["event"]["underlays"][0].get("northLineSymbols").is_some());
}

#[test]
fn the_migrated_north_line_defaults_are_the_type_defaults() {
    let decoded: DrawnNorthLines = serde_json::from_value(migrations::version_three::drawn_north_lines()).unwrap();
    assert_eq!(decoded, DrawnNorthLines::default());
}

#[test]
fn every_version_four_element_survives_a_round_trip() {
    let event = current_sample();
    let mixed = event.course(&course_m()).and_then(|course| course.mask.clone()).expect("course-m has a mask");
    let styles: HashSet<MaskStyle> = mixed.sections.iter().map(|section| section.style).collect();
    assert_eq!(styles, HashSet::from([MaskStyle::Window, MaskStyle::Corridor]));
    let operations: HashSet<MaskEditOperation> = mixed.edits.iter().map(|edit| edit.operation).collect();
    assert_eq!(
        operations,
        HashSet::from([
            MaskEditOperation::AddToWhiteRange,
            MaskEditOperation::RemoveFromWhiteRange,
            MaskEditOperation::AddWhite,
            MaskEditOperation::RemoveWhite,
        ])
    );
    assert!(!event.custom.colors.is_empty());
    assert_eq!(event.custom.symbols.len(), 4);
    assert!(!event.custom.objects.is_empty());
    let reopened = ProjectFormat::decode(&ProjectFormat::encode(&event).unwrap()).unwrap();
    assert_eq!(reopened, event);
    assert_eq!(reopened.course(&course_m()).and_then(|course| course.mask.clone()), Some(mixed));
    assert_eq!(reopened.custom, event.custom);
    assert_eq!(reopened.drawn_north_lines, event.drawn_north_lines);
}

fn keys(value: &Value) -> HashSet<String> {
    value.as_object().expect("an object").keys().cloned().collect()
}

fn key_set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn generated_shapes_are_not_saved() {
    let mut raw = encoded_object(&current_sample());
    let event = event_of(&mut raw).clone();
    let mask = event["courses"].as_array().unwrap().iter().find(|course| course["id"] == "course-m").unwrap()["mask"].clone();
    assert_eq!(keys(&mask), key_set(&["sections", "whiteOpacityPercent", "keepClear", "edits", "whiteContent"]));
    assert!(mask["sections"].as_array().unwrap().iter().all(|section| keys(section) == key_set(&["id", "first", "last", "style", "radius", "width"])));
    assert!(mask["edits"].as_array().unwrap().iter().all(|edit| keys(edit) == key_set(&["id", "operation", "shape", "isEnabled"])));
    assert_eq!(
        keys(&Value::Object(event)),
        key_set(&[
            "name", "date", "mapScale", "referenceUnderlayID", "underlays", "ruleSet", "controls", "courses", "specialSymbols",
            "georeferencing", "classes", "forks", "teams", "competitors", "assignments", "drawnNorthLines", "custom", "sheets",
        ])
    );
}

#[test]
fn the_frozen_version_two_sample_is_still_version_two_with_rule_set_version_one() {
    let raw = object(&sample_bytes("format-v2"));
    assert_eq!(raw["formatVersion"].as_i64(), Some(2));
    assert_eq!(raw["event"]["ruleSet"]["id"].as_str(), Some("omstr.course-checks"));
    assert_eq!(raw["event"]["ruleSet"]["version"].as_i64(), Some(1));
}

#[test]
fn the_version_two_sample_opens_with_empty_forking_and_an_untouched_rule_set() {
    let opened = sample("format-v2");
    assert_eq!(opened, swift_decoded("format-v2"));
    assert_eq!(opened.rule_set, RuleSetReference::new("omstr.course-checks", 1));
    assert!(opened.forks().is_empty());
    assert!(opened.teams.is_empty());
    assert!(opened.competitors.is_empty());
    assert_eq!(opened.assignments, Assignments::default());
}

#[test]
fn version_two_to_three_leaves_a_rule_set_other_than_the_current_one_alone() {
    let mut object = object_from(json!({"formatVersion": 2, "event": {"ruleSet": {"id": "omstr.crossing", "version": 1}}}));
    (migrations::version_two::MIGRATION.upgrade)(&mut object).unwrap();
    assert_eq!(rule_set_after(&object), (Some("omstr.crossing".to_string()), Some(1)));
}

#[test]
fn a_self_containing_fork_is_refused_on_load() {
    let mut object = object(&sample_bytes("format-v3"));
    let forks = array_of(event_of(&mut object), "forks");
    let fork = forks[0].as_object_mut().unwrap();
    array_of(fork, "branches")[0]["elements"] = json!([{"fork": "fork-x"}]);
    assert_eq!(
        ProjectFormat::decode(&bytes(&object)),
        Err(ProjectFormatError::InvalidForks(ForkingError::ContainsItself(ForkID::new("fork-x"))))
    );
}

#[test]
fn a_course_referring_to_an_undefined_fork_is_refused_on_load() {
    let mut object = object(&sample_bytes("format-v3"));
    event_of(&mut object).insert("forks".to_string(), json!([]));
    assert_eq!(
        ProjectFormat::decode(&bytes(&object)),
        Err(ProjectFormatError::InvalidForks(ForkingError::UnknownFork(ForkID::new("fork-x"))))
    );
}

#[test]
fn a_section_whose_boundary_is_not_on_the_course_opens_and_is_reported_as_a_problem() {
    let data = mutated_sample(|sections| sections[0]["last"] = json!("cc-x1-32"));
    assert_eq!(
        ProjectFormat::decode(&data).unwrap().mask_section_problems(),
        [MaskSectionProblem::BoundaryNotOnCourse { course: course_m(), section: MaskSectionID::new("section-corridor") }]
    );
}

#[test]
fn reversed_and_overlapping_sections_open_and_are_reported_as_problems() {
    let reversed = mutated_sample(|sections| {
        sections[1]["first"] = json!("cc-m-34");
        sections[1]["last"] = json!("cc-m-33");
    });
    assert_eq!(
        ProjectFormat::decode(&reversed).unwrap().mask_section_problems(),
        [MaskSectionProblem::Reversed { course: course_m(), section: MaskSectionID::new("section-window") }]
    );
    let overlapping = mutated_sample(|sections| sections[1]["first"] = json!("cc-m-31"));
    assert_eq!(
        ProjectFormat::decode(&overlapping).unwrap().mask_section_problems(),
        [MaskSectionProblem::Overlapping {
            course: course_m(),
            first: MaskSectionID::new("section-corridor"),
            second: MaskSectionID::new("section-window"),
        }]
    );
}

#[test]
#[ignore = "reads the real project named by OMSTR_SUBJECT_PROJECT"]
fn the_subject_version_two_project_opens() {
    let Some(paths) = environment_paths("OMSTR_SUBJECT_PROJECT") else { return };
    let bytes = std::fs::read(project_json_path(&paths[0])).unwrap();
    assert_eq!(object(&bytes)["formatVersion"].as_i64(), Some(2));
    let event = ProjectFormat::decode(&bytes).unwrap();
    assert_eq!(event.courses.len(), 15);
    assert_eq!(event.controls.len(), 139);
    assert_eq!(event.classes.len(), 17);
    assert_eq!(event.rule_set, RuleSetReference::new("omstr.course-checks", 1));
    assert!(event.forks().is_empty());
}

#[test]
fn the_version_one_sample_opens_through_the_shipped_chain_with_automatic_georeferencing() {
    let opened = sample("format-v1");
    assert_eq!(opened, swift_decoded("format-v1"));
    assert_eq!(opened.georeferencing, Georeferencing::default());
    assert_eq!(opened.underlays[0].grid_reference, None);
    assert_eq!(opened.rule_set, RuleSetReference::new("omstr.course-checks", 1));
}

#[test]
fn a_version_one_control_with_legacy_description_text_is_refused_rather_than_dropped() {
    let mut object = object(&sample_bytes("format-v1"));
    array_of(event_of(&mut object), "controls")[1]["description"] = json!(["1.13"]);
    assert_eq!(
        ProjectFormat::decode(&bytes(&object)),
        Err(ProjectFormatError::UnconvertibleDescription { control_code: "31".to_string() })
    );
}

#[test]
#[ignore = "reads the real project named by OMSTR_SUBJECT_VERSION_ONE_PROJECT"]
fn the_subject_version_one_project_opens() {
    let Some(paths) = environment_paths("OMSTR_SUBJECT_VERSION_ONE_PROJECT") else { return };
    let bytes = std::fs::read(project_json_path(&paths[0])).unwrap();
    assert_eq!(object(&bytes)["formatVersion"].as_i64(), Some(1));
    let event = ProjectFormat::decode(&bytes).unwrap();
    assert_eq!(event.courses.len(), 15);
    assert_eq!(event.controls.len(), 139);
    assert_eq!(event.georeferencing.mode, GeoreferenceMode::Automatic);
    assert_eq!(event.rule_set, RuleSetReference::new("omstr.course-checks", 1));
}

struct TopLevelKeys(Vec<(String, Value)>);

impl<'de> serde::Deserialize<'de> for TopLevelKeys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeysInOrder;
        impl<'de> Visitor<'de> for KeysInOrder {
            type Value = TopLevelKeys;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<TopLevelKeys, A::Error> {
                let mut keys = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    let value = if key == "formatVersion" { map.next_value::<Value>()? } else { map.next_value::<IgnoredAny>().map(|_| Value::Null)? };
                    keys.push((key, value));
                }
                Ok(TopLevelKeys(keys))
            }
        }
        deserializer.deserialize_map(KeysInOrder)
    }
}

#[test]
fn version_is_at_the_top_level_and_keys_are_sorted() {
    let written = ProjectFormat::encode(&current_sample()).unwrap();
    let TopLevelKeys(keys) = serde_json::from_slice(&written).unwrap();
    assert_eq!(keys.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(), ["event", "formatVersion"]);
    assert_eq!(keys[1].1, json!(11));
}

#[test]
fn writing_an_archive_twice_then_reading_gives_the_last_content() {
    let first = ProjectArchive::write(&current_sample(), &BTreeMap::new()).unwrap();
    let mut changed = current_sample();
    changed.name = "Renamed".to_string();
    let second = ProjectArchive::write(&changed, &BTreeMap::new()).unwrap();
    assert_ne!(first, second);
    let read = ProjectArchive::read(&second).unwrap();
    assert_eq!(read.event, changed);
    assert!(read.maps.is_empty());
}

#[test]
fn an_archive_round_trip_gives_back_the_sample() {
    let archive = ProjectArchive::write(&current_sample(), &BTreeMap::new()).unwrap();
    assert_eq!(ProjectArchive::read(&archive).unwrap().event, current_sample());
}

#[test]
fn version_one_to_two_writes_course_checks_version_one_whatever_the_current_rule_set_is() {
    let mut object = object_from(json!({"formatVersion": 1, "event": {"ruleSet": {"id": "omstr.crossing", "version": 1}, "controls": []}}));
    (migrations::version_one::MIGRATION.upgrade)(&mut object).unwrap();
    assert_eq!(rule_set_after(&object), (Some("omstr.course-checks".to_string()), Some(1)));
    assert_ne!(RuleSetReference::current().version, 1);
}

#[test]
fn a_new_event_points_at_the_current_rule_set_version_two() {
    assert_eq!(Event::new("E", 10000).rule_set, RuleSetReference::new("omstr.course-checks", 2));
}

#[test]
fn version_two_to_three_leaves_course_checks_version_one_alone() {
    let mut object = object_from(json!({"formatVersion": 2, "event": {"ruleSet": {"id": "omstr.course-checks", "version": 1}}}));
    (migrations::version_two::MIGRATION.upgrade)(&mut object).unwrap();
    assert_eq!(rule_set_after(&object).1, Some(1));
}

fn rename_event_title(object: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    let mut event = object.get("event").and_then(Value::as_object).cloned().unwrap_or_default();
    let title = event.remove("title");
    match title {
        Some(title) => event.insert("name".to_string(), title),
        None => event.remove("name"),
    };
    object.insert("event".to_string(), Value::Object(event));
    Ok(())
}

#[test]
fn older_versions_are_upgraded_step_by_step() {
    let mut migrations = vec![Migration { from: 0, upgrade: rename_event_title }];
    migrations.extend(ProjectFormat::migration_chain().migrations);
    let chain = MigrationChain { current_version: 11, migrations };
    let event = ProjectFormat::decode_with_chain(&sample_bytes("format-v0"), &chain).unwrap();
    assert_eq!(event.name, "Legacy event");
    assert_eq!(event.controls.len(), 1);
}

#[test]
fn missing_migration_and_newer_versions_are_refused() {
    assert_eq!(ProjectFormat::decode(&sample_bytes("format-v0")), Err(ProjectFormatError::MissingMigration { from: 0 }));
    assert_eq!(
        ProjectFormat::decode(br#"{"formatVersion": 12, "event": {}}"#),
        Err(ProjectFormatError::NewerVersion { found: 12, supported: 11 })
    );
}

#[test]
fn every_shipped_migration_has_a_fixture_of_the_version_it_upgrades() {
    for migration in ProjectFormat::migration_chain().migrations {
        let folder = project_format_fixtures().join("input").join(format!("format-v{}", migration.from));
        assert!(folder.exists(), "format-v{}", migration.from);
    }
}

#[test]
fn an_underlay_bookmark_survives_a_round_trip_byte_for_byte() {
    let mut event = current_sample();
    let bookmark: Vec<u8> = (0..=255).collect();
    let mut underlay = Underlay::new(UnderlayID::new("underlay-bookmarked"), UnderlayKind::Ocad, "maps/bookmarked.ocd");
    underlay.bookmark = Some(bookmark.clone());
    event.underlays.push(underlay);
    let written = ProjectFormat::encode(&event).unwrap();
    let raw = object(&written);
    let underlays = raw["event"]["underlays"].as_array().unwrap();
    let stored = underlays.iter().find(|underlay| underlay["id"] == "underlay-bookmarked").unwrap()["bookmark"].as_str().unwrap();
    assert!(!stored.contains('\n'));
    let reopened = ProjectFormat::decode(&written).unwrap();
    assert_eq!(reopened.underlay(&UnderlayID::new("underlay-bookmarked")).unwrap().bookmark.as_deref(), Some(bookmark.as_slice()));
}
