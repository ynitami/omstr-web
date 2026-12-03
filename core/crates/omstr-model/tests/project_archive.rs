mod support;

use std::collections::BTreeMap;

use omstr_model::event::{Event, UnderlayID};
use omstr_model::project_archive::{ArchiveReadError, ArchiveWriteError, ProjectArchive};
use omstr_model::project_format::ProjectFormatError;
use support::*;

fn map_bytes() -> Vec<u8> {
    let path = repository().join("fixtures/ocad/synthetic-without-text.ocd");
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn underlay_map() -> UnderlayID {
    UnderlayID::new("underlay-map")
}

fn maps() -> BTreeMap<UnderlayID, Vec<u8>> {
    BTreeMap::from([(underlay_map(), map_bytes())])
}

fn written_sample() -> Vec<u8> {
    ProjectArchive::write(&current_sample(), &maps()).unwrap()
}

fn project_zip(name: &str) -> Vec<u8> {
    let path = repository().join("fixtures/project-zip").join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32fast::hash(data);
        let local: [&[u8]; 11] = [
            &0x0403_4b50u32.to_le_bytes(),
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
        ];
        local.iter().for_each(|part| out.extend_from_slice(part));
        out.extend_from_slice(data);
        let header: [&[u8]; 17] = [
            &0x0201_4b50u32.to_le_bytes(),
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
        ];
        header.iter().for_each(|part| central.extend_from_slice(part));
    }
    let central_offset = out.len() as u32;
    out.extend_from_slice(&central);
    let end: [&[u8]; 8] = [
        &0x0605_4b50u32.to_le_bytes(),
        &0u16.to_le_bytes(),
        &0u16.to_le_bytes(),
        &(entries.len() as u16).to_le_bytes(),
        &(entries.len() as u16).to_le_bytes(),
        &(central.len() as u32).to_le_bytes(),
        &central_offset.to_le_bytes(),
        &0u16.to_le_bytes(),
    ];
    end.iter().for_each(|part| out.extend_from_slice(part));
    out
}

fn manifest(version: i64, maps: &str) -> Vec<u8> {
    format!(r#"{{"archiveVersion": {version}, "project": "project.json", "maps": {maps}}}"#).into_bytes()
}

fn project() -> Vec<u8> {
    sample_bytes("format-v8")
}

fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let mut out = bytes.to_vec();
    let mut start = 0;
    let mut count = 0;
    while let Some(found) = out[start..].windows(from.len()).position(|window| window == from) {
        let at = start + found;
        out[at..at + to.len()].copy_from_slice(to);
        start = at + to.len();
        count += 1;
    }
    assert!(count > 0, "the bytes to replace are in the archive");
    out
}

#[test]
fn writing_then_reading_an_archive_gives_back_the_event_and_the_maps() {
    let archive = written_sample();
    assert_eq!(archive, written_sample());
    let read = ProjectArchive::read(&archive).unwrap();
    assert_eq!(read.event, current_sample());
    assert_eq!(read.maps, maps());
    let underlay = read.event.underlay(&underlay_map()).unwrap();
    assert_eq!(underlay.relative_path, "../maps/MAP.ocd");
}

#[test]
fn a_map_for_an_underlay_the_event_does_not_have_is_refused_when_writing() {
    let missing = UnderlayID::new("underlay-missing");
    assert_eq!(
        ProjectArchive::write(&current_sample(), &BTreeMap::from([(missing.clone(), vec![1, 2, 3])])),
        Err(ArchiveWriteError::UnknownUnderlay(missing))
    );
}

#[test]
fn an_archive_compressed_by_another_tool_reads() {
    for name in ["zip-reordered.zip", "ditto-keep-parent.zip"] {
        let read = ProjectArchive::read(&project_zip(name)).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        assert_eq!(read.event, sample("format-v8"), "{name}");
        assert_eq!(read.maps, maps(), "{name}");
    }
}

#[test]
fn broken_archives_are_refused_without_panicking() {
    let archive = written_sample();
    for length in 0..archive.len() {
        assert!(ProjectArchive::read(&archive[..length]).is_err(), "cut at {length}");
    }
    for position in (0..archive.len()).step_by(3) {
        let mut changed = archive.clone();
        changed[position] ^= 0x5a;
        let _ = ProjectArchive::read(&changed);
    }
    let climbing = replaced(&archive, b"maps/underlay-map.ocd", b"../../evil/xx-map.ocd");
    assert_eq!(ProjectArchive::read(&climbing), Err(ArchiveReadError::UnsafeName("../../evil/xx-map.ocd".to_string())));
    let absolute = stored_zip(&[("/project.json", &project()), ("manifest.json", &manifest(1, "{}"))]);
    assert_eq!(ProjectArchive::read(&absolute), Err(ArchiveReadError::UnsafeName("/project.json".to_string())));
    let newer = stored_zip(&[("project.json", &project()), ("manifest.json", &manifest(2, "{}"))]);
    assert_eq!(ProjectArchive::read(&newer), Err(ArchiveReadError::NewerArchiveVersion { found: 2, supported: 1 }));
}

#[test]
fn archives_that_break_the_rules_are_refused_with_the_reason() {
    let duplicated = stored_zip(&[("project.json", &project()), ("manifest.json", &manifest(1, "{}")), ("project.json", &project())]);
    assert_eq!(ProjectArchive::read(&duplicated), Err(ArchiveReadError::DuplicateName("project.json".to_string())));
    let missing_map = stored_zip(&[("project.json", &project()), ("manifest.json", &manifest(1, r#"{"underlay-map": "maps/underlay-map.ocd"}"#))]);
    assert_eq!(ProjectArchive::read(&missing_map), Err(ArchiveReadError::MissingEntry("maps/underlay-map.ocd".to_string())));
    let without_manifest = stored_zip(&[("project.json", &project())]);
    assert_eq!(ProjectArchive::read(&without_manifest), Err(ArchiveReadError::MissingManifest));
    let good = stored_zip(&[("manifest.json", &manifest(1, "{}")), ("project.json", &project())]);
    let name_at = good.windows(b"\"event\"".len()).position(|window| window == b"\"event\"").unwrap();
    let mut flipped = good.clone();
    flipped[name_at + 1] = b'E';
    assert_eq!(ProjectArchive::read(&flipped), Err(ArchiveReadError::CrcMismatch("project.json".to_string())));
    assert_eq!(ProjectArchive::read(&good).unwrap().event, sample("format-v8"));
    let not_a_project = stored_zip(&[("manifest.json", &manifest(1, "{}")), ("project.json", b"[]")]);
    assert_eq!(ProjectArchive::read(&not_a_project), Err(ArchiveReadError::Project(ProjectFormatError::NotAProject)));
    assert_eq!(ProjectArchive::read(b"not a zip at all, just some text that is long enough"), Err(ArchiveReadError::NotAZip));
}

#[test]
fn an_archive_of_a_swift_version_one_sample_is_upgraded_on_reading() {
    let archive = stored_zip(&[("manifest.json", &manifest(1, "{}")), ("project.json", &sample_bytes("format-v1"))]);
    let read: Event = ProjectArchive::read(&archive).unwrap().event;
    assert_eq!(read, swift_decoded("format-v1"));
}
