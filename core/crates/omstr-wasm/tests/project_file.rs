use omstr_model::project_format::ProjectFormat;
use omstr_model::event::RuleSetReference;
use omstr_wasm::{ArchiveBuilder, ArchiveContents, ProjectFile, ProjectFileError, NEW_PROJECT_MAP_SCALE};
use serde_json::{json, Value};

fn repository_file(path: &str) -> Vec<u8> {
    let full = format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&full).unwrap_or_else(|error| panic!("{full}: {error}"))
}

fn sample_project(folder: &str) -> Vec<u8> {
    let direct = format!("fixtures/project-format/input/{folder}/project.json");
    if std::path::Path::new(&format!("{}/../../../{direct}", env!("CARGO_MANIFEST_DIR"))).exists() {
        repository_file(&direct)
    } else {
        repository_file(&format!("fixtures/project-format/input/{folder}/sample.omstr/project.json"))
    }
}

fn map_bytes() -> Vec<u8> {
    repository_file("fixtures/ocad/synthetic-without-text.ocd")
}

fn archive_of(project_json: &[u8], maps: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut builder = ArchiveBuilder::new(project_json).unwrap();
    for (id, bytes) in maps {
        builder.add_map(id, bytes.clone());
    }
    builder.finish().unwrap()
}

fn kind_of<T>(result: Result<T, ProjectFileError>) -> &'static str {
    match result {
        Ok(_) => "ok",
        Err(error) => error.kind_name(),
    }
}

#[test]
fn an_archive_reads_back_into_the_same_project_json_and_map_bytes() {
    let project = sample_project("format-v9");
    let archive = archive_of(&project, &[("underlay-map", map_bytes())]);
    let mut read = ArchiveContents::read(&archive).unwrap();
    let decoded = ProjectFormat::decode(&project).unwrap();
    assert_eq!(read.project_json().unwrap(), ProjectFormat::encode(&decoded).unwrap());
    assert_eq!(read.map_ids(), ["underlay-map"]);
    assert_eq!(read.take_map("underlay-map"), Some(map_bytes()));
    assert_eq!(read.take_map("underlay-map"), None);
    let again = archive_of(&read.project_json().unwrap(), &[("underlay-map", map_bytes())]);
    assert_eq!(again, archive);
}

#[test]
fn a_swift_project_json_of_every_version_reads_and_writes_the_current_format() {
    for folder in ["format-v1", "format-v2", "format-v3", "format-v4", "format-v4-m4a", "format-v5", "format-v6", "format-v7", "format-v8", "format-v9", "format-v10", "format-v11"] {
        let file = ProjectFile::from_project_json(&sample_project(folder)).unwrap_or_else(|error| panic!("{folder}: {error:?}"));
        let written = file.project_json().unwrap();
        let reread: Value = serde_json::from_slice(&written).unwrap();
        assert_eq!(reread["formatVersion"], json!(ProjectFormat::CURRENT_VERSION), "{folder}");
        assert_eq!(&ProjectFormat::decode(&written).unwrap(), file.event(), "{folder}");
    }
}

#[test]
fn the_summary_names_the_event_the_courses_and_the_underlays() {
    let file = ProjectFile::from_project_json(&sample_project("format-v9")).unwrap();
    let summary: Value = serde_json::from_str(&file.summary()).unwrap();
    let event = file.event();
    assert_eq!(summary["eventName"], json!(event.name));
    assert_eq!(summary["courseCount"], json!(event.courses.len()));
    let underlays = summary["underlays"].as_array().unwrap();
    assert_eq!(underlays.len(), event.underlays.len());
    assert_eq!(
        underlays[0],
        json!({ "id": "underlay-map", "kind": "ocad", "relativePath": "../maps/MAP.ocd", "contentHash": "sha256:0000" })
    );
    assert_eq!(underlays[1]["contentHash"], Value::Null);
}

#[test]
fn changing_the_event_name_changes_only_the_name_in_the_project_json() {
    let project = sample_project("format-v9");
    let mut file = ProjectFile::from_project_json(&project).unwrap();
    let before: Value = serde_json::from_slice(&file.project_json().unwrap()).unwrap();
    file.change_event_name("名前を変えた大会");
    let mut after: Value = serde_json::from_slice(&file.project_json().unwrap()).unwrap();
    assert_eq!(after["event"]["name"], json!("名前を変えた大会"));
    after["event"]["name"] = before["event"]["name"].clone();
    assert_eq!(after, before);
}

#[test]
fn errors_name_their_kind_and_the_versions_involved() {
    assert_eq!(kind_of(ArchiveContents::read(b"not a zip at all, just some text that is long enough")), "archive.notAZip");
    assert_eq!(kind_of(ProjectFile::from_project_json(b"{ not json")), "project.unreadableJson");
    let refused_v0 = ProjectFile::from_project_json(&sample_project("format-v0")).err().unwrap();
    assert_eq!((refused_v0.kind_name(), refused_v0.found()), ("project.missingMigration", Some(0.0)));
    let mut v12: Value = serde_json::from_slice(&sample_project("format-v11")).unwrap();
    v12["formatVersion"] = json!(12);
    let refused_v12 = ProjectFile::from_project_json(&serde_json::to_vec(&v12).unwrap()).err().unwrap();
    assert_eq!(
        (refused_v12.kind_name(), refused_v12.found(), refused_v12.supported()),
        ("project.newerVersion", Some(12.0), Some(11.0))
    );
    let missing_map = archive_of(&sample_project("format-v9"), &[("underlay-map", map_bytes())]);
    let renamed = replace_all(&missing_map, b"maps/underlay-map.ocd", b"maps/underlay-map.xyz", 0);
    let refused_missing = ArchiveContents::read(&renamed).err().unwrap();
    assert_eq!((refused_missing.kind_name(), refused_missing.detail()), ("archive.missingEntry", "maps/underlay-map.ocd".to_string()));
}

fn replace_all(bytes: &[u8], from: &[u8], to: &[u8], skip: usize) -> Vec<u8> {
    let mut out = bytes.to_vec();
    let mut found = 0;
    let mut at = 0;
    while let Some(position) = out[at..].windows(from.len()).position(|window| window == from) {
        let start = at + position;
        if found >= skip {
            out[start..start + to.len()].copy_from_slice(to);
        }
        found += 1;
        at = start + from.len();
    }
    assert!(found > skip, "found the bytes to replace");
    out
}

#[test]
fn relinking_an_underlay_keeps_its_folder_takes_the_new_file_name_and_drops_the_bookmark() {
    let mut project: Value = serde_json::from_slice(&sample_project("format-v9")).unwrap();
    project["event"]["underlays"][0]["bookmark"] = json!("AAEC");
    let mut file = ProjectFile::from_project_json(&serde_json::to_vec(&project).unwrap()).unwrap();
    assert!(file.relink_underlay("underlay-map", "地図.OCD"));
    assert!(file.relink_underlay("underlay-photo", "photo.png"));
    assert!(!file.relink_underlay("underlay-ghost", "x.png"));
    let map = file.event().underlays.iter().find(|underlay| underlay.id.raw_value() == "underlay-map").unwrap();
    assert_eq!((map.relative_path.as_str(), &map.bookmark, map.content_hash.as_deref()), ("../maps/地図.OCD", &None, Some("sha256:0000")));
    let photo = file.event().underlays.iter().find(|underlay| underlay.id.raw_value() == "underlay-photo").unwrap();
    assert_eq!(photo.relative_path, "photo.png");
}

#[test]
fn a_new_project_is_an_empty_event_at_one_to_ten_thousand_with_the_current_rule_set() {
    let event = ProjectFormat::decode(&ProjectFile::new_project("新しい大会").project_json().unwrap()).unwrap();
    assert_eq!(event.name, "新しい大会");
    assert_eq!(event.map_scale, NEW_PROJECT_MAP_SCALE);
    assert_eq!(NEW_PROJECT_MAP_SCALE, 10000);
    assert_eq!(event.rule_set, RuleSetReference::current());
    assert!(event.underlays.is_empty());
    assert!(event.controls.is_empty());
    assert!(event.courses.is_empty());
    assert_eq!(event.reference_underlay_id, None);
}

#[test]
fn a_new_project_summary_has_no_courses_and_no_underlays() {
    let summary: Value = serde_json::from_str(&ProjectFile::new_project("新しい大会").summary()).unwrap();
    assert_eq!(summary["courseCount"], json!(0));
    assert_eq!(summary["underlays"], json!([]));
}
