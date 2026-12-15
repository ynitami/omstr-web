mod support;

use std::collections::BTreeMap;

use omstr_model::event::{CourseElement, UnderlayID};
use omstr_model::forking::{Branch, BranchID, Fork, ForkCatalog, ForkID};
use omstr_model::project_archive::{ArchiveReadError, ProjectArchive};
use omstr_model::project_format::{ProjectFormat, ProjectFormatError};
use serde_json::{json, Map, Value};
use support::*;

const SMALL_STACK: usize = 1 << 20;
const LONG_CHAIN: usize = 6_000;

fn on_a_small_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new().stack_size(SMALL_STACK).spawn(work).unwrap().join().unwrap()
}

fn chain_fork_id(index: usize) -> String {
    if index == 0 {
        "fork-x".to_string()
    } else {
        format!("fork-chain-{index}")
    }
}

fn typed_chain(length: usize) -> Vec<Fork> {
    (0..length)
        .map(|index| {
            let elements = if index + 1 < length { vec![CourseElement::Fork(ForkID::new(chain_fork_id(index + 1)))] } else { Vec::new() };
            Fork { id: ForkID::new(chain_fork_id(index)), branches: vec![Branch { id: BranchID::new(format!("branch-chain-{index}")), elements }] }
        })
        .collect()
}

fn json_chain(length: usize) -> Value {
    Value::Array(
        (0..length)
            .map(|index| {
                let elements = if index + 1 < length { json!([{ "fork": chain_fork_id(index + 1) }]) } else { json!([]) };
                json!({ "id": chain_fork_id(index), "branches": [{ "id": format!("branch-chain-{index}"), "elements": elements }] })
            })
            .collect(),
    )
}

fn sample_with_fork_chain(folder: &str, length: usize) -> Vec<u8> {
    let mut object = object(&sample_bytes(folder));
    event_of(&mut object).insert("forks".to_string(), json_chain(length));
    bytes(&object)
}

#[test]
fn a_very_long_fork_chain_builds_its_catalog_on_a_small_stack() {
    let catalog = on_a_small_stack(|| ForkCatalog::new(&typed_chain(LONG_CHAIN)).map(|catalog| (catalog.outer_first().to_vec(), catalog.nesting_depth())));
    let (outer_first, depth) = catalog.unwrap();
    let expected: Vec<ForkID> = (0..LONG_CHAIN).map(|index| ForkID::new(chain_fork_id(index))).collect();
    assert_eq!(outer_first, expected);
    assert_eq!(depth, LONG_CHAIN);
}

#[test]
fn a_project_whose_forks_nest_too_deeply_is_refused_in_the_current_and_the_version_eight_format() {
    for folder in ["format-v10", "format-v8"] {
        let data = sample_with_fork_chain(folder, LONG_CHAIN);
        assert_eq!(
            on_a_small_stack(move || ProjectFormat::decode(&data)),
            Err(ProjectFormatError::ForksNestedTooDeeply { depth: LONG_CHAIN, deepest: ProjectFormat::DEEPEST_FORK_NESTING }),
            "{folder}"
        );
        let one_too_deep = sample_with_fork_chain(folder, ProjectFormat::DEEPEST_FORK_NESTING + 1);
        assert_eq!(
            on_a_small_stack(move || ProjectFormat::decode(&one_too_deep)),
            Err(ProjectFormatError::ForksNestedTooDeeply {
                depth: ProjectFormat::DEEPEST_FORK_NESTING + 1,
                deepest: ProjectFormat::DEEPEST_FORK_NESTING
            }),
            "{folder}"
        );
    }
}

#[test]
fn forks_nested_as_deeply_as_allowed_open_on_a_small_stack_in_both_formats() {
    for folder in ["format-v10", "format-v8"] {
        let data = sample_with_fork_chain(folder, ProjectFormat::DEEPEST_FORK_NESTING);
        let event = on_a_small_stack(move || ProjectFormat::decode(&data)).unwrap_or_else(|error| panic!("{folder}: {error:?}"));
        assert_eq!(event.forks().len(), ProjectFormat::DEEPEST_FORK_NESTING, "{folder}");
    }
}

fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32fast::hash(data);
        for part in [
            &0x0403_4b50u32.to_le_bytes()[..],
            &20u16.to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u32.to_le_bytes(),
            &crc.to_le_bytes(),
            &(data.len() as u32).to_le_bytes(),
            &(data.len() as u32).to_le_bytes(),
            &(name.len() as u16).to_le_bytes(),
            &0u16.to_le_bytes(),
            name.as_bytes(),
            data,
        ] {
            out.extend_from_slice(part);
        }
        for part in [
            &0x0201_4b50u32.to_le_bytes()[..],
            &20u16.to_le_bytes(),
            &20u16.to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u32.to_le_bytes(),
            &crc.to_le_bytes(),
            &(data.len() as u32).to_le_bytes(),
            &(data.len() as u32).to_le_bytes(),
            &(name.len() as u16).to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u16.to_le_bytes(),
            &0u32.to_le_bytes(),
            &offset.to_le_bytes(),
            name.as_bytes(),
        ] {
            central.extend_from_slice(part);
        }
    }
    let central_offset = out.len() as u32;
    out.extend_from_slice(&central);
    for part in [
        &0x0605_4b50u32.to_le_bytes()[..],
        &0u16.to_le_bytes(),
        &0u16.to_le_bytes(),
        &(entries.len() as u16).to_le_bytes(),
        &(entries.len() as u16).to_le_bytes(),
        &(central.len() as u32).to_le_bytes(),
        &central_offset.to_le_bytes(),
        &0u16.to_le_bytes(),
    ] {
        out.extend_from_slice(part);
    }
    out
}

fn with_declared_size(zip: &[u8], name: &str, size: u32) -> Vec<u8> {
    let mut out = zip.to_vec();
    let signature = 0x0201_4b50u32.to_le_bytes();
    let header = (0..out.len() - 46)
        .find(|&at| out[at..at + 4] == signature && out[at + 46..].starts_with(name.as_bytes()))
        .expect("the central directory names the entry");
    out[header + 24..header + 28].copy_from_slice(&size.to_le_bytes());
    out
}

fn manifest(version: i64, maps: Value) -> Vec<u8> {
    serde_json::to_vec(&json!({ "archiveVersion": version, "project": "project.json", "maps": maps })).unwrap()
}

fn project() -> Vec<u8> {
    sample_bytes("format-v9")
}

#[test]
fn an_archive_version_below_one_is_refused() {
    for version in [0, -1] {
        let archive = stored_zip(&[("project.json", &project()), ("manifest.json", &manifest(version, json!({})))]);
        assert_eq!(ProjectArchive::read(&archive), Err(ArchiveReadError::InvalidArchiveVersion { found: version }));
    }
}

#[test]
fn a_manifest_naming_an_underlay_the_project_does_not_have_is_refused() {
    let archive = stored_zip(&[
        ("project.json", &project()),
        ("manifest.json", &manifest(1, json!({ "underlay-ghost": "maps/underlay-ghost.ocd" }))),
        ("maps/underlay-ghost.ocd", b"map"),
    ]);
    assert_eq!(ProjectArchive::read(&archive), Err(ArchiveReadError::UnknownUnderlay("underlay-ghost".to_string())));
}

#[test]
fn a_manifest_pointing_at_one_entry_twice_is_refused() {
    let at_the_project = stored_zip(&[("project.json", &project()), ("manifest.json", &manifest(1, json!({ "underlay-map": "project.json" })))]);
    assert_eq!(ProjectArchive::read(&at_the_project), Err(ArchiveReadError::RepeatedEntry("project.json".to_string())));
    let at_the_manifest = stored_zip(&[("project.json", &project()), ("manifest.json", &manifest(1, json!({ "underlay-map": "manifest.json" })))]);
    assert_eq!(ProjectArchive::read(&at_the_manifest), Err(ArchiveReadError::RepeatedEntry("manifest.json".to_string())));
}

#[test]
fn entries_larger_than_a_gibibyte_together_are_refused_before_reading_them() {
    let mut event_object = object(&project());
    let underlays = array_of(event_of(&mut event_object), "underlays");
    let mut second = underlays[0].clone();
    second["id"] = json!("underlay-second");
    underlays.push(second);
    let two_underlays = bytes(&event_object);
    let archive = stored_zip(&[
        ("project.json", &two_underlays),
        ("manifest.json", &manifest(1, json!({ "underlay-map": "maps/a.ocd", "underlay-second": "maps/b.ocd" }))),
        ("maps/a.ocd", b"a"),
        ("maps/b.ocd", b"b"),
    ]);
    assert_eq!(ProjectArchive::read(&archive).map(|read| read.maps.len()), Ok(2));
    let half = 1u32 << 29;
    let declared = with_declared_size(&with_declared_size(&archive, "maps/a.ocd", half), "maps/b.ocd", half + 1);
    assert_eq!(ProjectArchive::read(&declared), Err(ArchiveReadError::TooLargeInTotal));
}

#[test]
fn an_archive_without_maps_for_its_underlays_reads_with_no_maps() {
    let archive = ProjectArchive::write(&current_sample(), &BTreeMap::new()).unwrap();
    let read = ProjectArchive::read(&archive).unwrap();
    assert_eq!(read.event, current_sample());
    assert!(read.maps.is_empty());
    assert_eq!(ProjectArchive::write(&read.event, &read.maps).unwrap(), archive);
}

#[test]
fn every_swift_sample_survives_import_export_and_import_again() {
    let folders: Vec<String> = input_folders().into_iter().filter(|folder| folder != "format-v0").collect();
    assert_eq!(
        folders,
        ["format-v1", "format-v10", "format-v11", "format-v2", "format-v3", "format-v4", "format-v4-m4a", "format-v5", "format-v6", "format-v7", "format-v8", "format-v9"]
    );
    for folder in folders {
        let original = sample(&folder);
        let maps = BTreeMap::from([(UnderlayID::new("underlay-map"), b"map bytes".to_vec())]);
        let maps: BTreeMap<UnderlayID, Vec<u8>> = maps.into_iter().filter(|(id, _)| original.underlay(id).is_some()).collect();
        let first = ProjectArchive::read(&ProjectArchive::write(&original, &maps).unwrap()).unwrap();
        assert_eq!(first.event, original, "{folder}");
        assert_eq!(first.maps, maps, "{folder}");
        let second = ProjectArchive::read(&ProjectArchive::write(&first.event, &first.maps).unwrap()).unwrap();
        assert_eq!(second, first, "{folder}");
        for underlay in &original.underlays {
            let kept = second.event.underlay(&underlay.id).unwrap();
            assert_eq!(
                (&kept.relative_path, &kept.bookmark, &kept.content_hash),
                (&underlay.relative_path, &underlay.bookmark, &underlay.content_hash),
                "{folder}"
            );
        }
    }
}

fn v9_with(change: impl FnOnce(&mut Map<String, Value>)) -> Vec<u8> {
    let mut object = object(&project());
    change(event_of(&mut object));
    bytes(&object)
}

fn refused_as_undecodable(data: &[u8]) -> bool {
    matches!(ProjectFormat::decode(data), Err(ProjectFormatError::UndecodableEvent { .. }))
}

#[test]
fn forms_swift_reads_but_never_writes_are_refused() {
    let float_integer = v9_with(|event| {
        event.insert("mapScale".to_string(), json!(10000.0));
    });
    assert!(refused_as_undecodable(&float_integer));
    let exponent_integer = String::from_utf8(project()).unwrap().replacen("\"mapScale\" : 10000,", "\"mapScale\" : 10000e0,", 1);
    assert!(exponent_integer.contains("10000e0"));
    assert!(refused_as_undecodable(exponent_integer.as_bytes()));
    let extra_case_key = v9_with(|event| {
        let underlay = array_of(event, "underlays")[0].as_object_mut().unwrap();
        underlay.get_mut("northLineSymbols").unwrap().as_object_mut().unwrap().insert("note".to_string(), json!(1));
    });
    assert!(refused_as_undecodable(&extra_case_key));
    let unused_element_key = v9_with(|event| {
        let course = array_of(event, "courses")[0].as_object_mut().unwrap();
        array_of(course, "elements")[0].as_object_mut().unwrap().insert("fork".to_string(), json!(1));
    });
    assert!(refused_as_undecodable(&unused_element_key));
    let loose_bookmark = v9_with(|event| {
        array_of(event, "underlays")[0].as_object_mut().unwrap().insert("bookmark".to_string(), json!("AB=="));
    });
    assert!(refused_as_undecodable(&loose_bookmark));
}
