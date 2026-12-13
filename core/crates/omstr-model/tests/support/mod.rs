#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::path::{Path, PathBuf};

use omstr_model::event::Event;
use omstr_model::project_format::ProjectFormat;
use serde_json::{Map, Value};

pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

pub fn project_format_fixtures() -> PathBuf {
    repository().join("fixtures/project-format")
}

pub fn input_folders() -> Vec<String> {
    let mut folders: Vec<String> = std::fs::read_dir(project_format_fixtures().join("input"))
        .expect("fixtures/project-format/input exists")
        .map(|entry| entry.expect("readable folder entry").file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    folders.sort();
    folders
}

pub fn project_json_path(folder: &Path) -> PathBuf {
    let direct = folder.join("project.json");
    if direct.exists() {
        direct
    } else {
        folder.join("sample.omstr/project.json")
    }
}

pub fn sample_bytes(folder: &str) -> Vec<u8> {
    let path = project_json_path(&project_format_fixtures().join("input").join(folder));
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

pub fn sample(folder: &str) -> Event {
    ProjectFormat::decode(&sample_bytes(folder)).unwrap_or_else(|error| panic!("{folder}: {error:?}"))
}

pub fn current_sample() -> Event {
    sample("format-v10")
}

pub fn swift_decoded(folder: &str) -> Event {
    let path = project_format_fixtures().join("decoded").join(format!("{folder}.json"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    ProjectFormat::decode(&bytes).unwrap_or_else(|error| panic!("{}: {error:?}", path.display()))
}

pub fn object(bytes: &[u8]) -> Map<String, Value> {
    match serde_json::from_slice(bytes).expect("valid JSON") {
        Value::Object(object) => object,
        other => panic!("not an object: {other}"),
    }
}

pub fn bytes(object: &Map<String, Value>) -> Vec<u8> {
    serde_json::to_vec(object).expect("serializable JSON")
}

pub fn encoded_object(event: &Event) -> Map<String, Value> {
    object(&ProjectFormat::encode(event).expect("encodable event"))
}

pub fn decode_object(object: &Map<String, Value>) -> Event {
    ProjectFormat::decode(&bytes(object)).unwrap_or_else(|error| panic!("{error:?}"))
}

pub fn event_of(object: &mut Map<String, Value>) -> &mut Map<String, Value> {
    object.get_mut("event").and_then(Value::as_object_mut).expect("an event object")
}

pub fn array_of<'a>(object: &'a mut Map<String, Value>, key: &str) -> &'a mut Vec<Value> {
    object.get_mut(key).and_then(Value::as_array_mut).unwrap_or_else(|| panic!("an array at {key}"))
}

pub fn with_id<'a>(items: &'a mut [Value], id: &str) -> &'a mut Map<String, Value> {
    items
        .iter_mut()
        .filter_map(Value::as_object_mut)
        .find(|item| item.get("id").and_then(Value::as_str) == Some(id))
        .unwrap_or_else(|| panic!("an item with id {id}"))
}

pub fn same_normalized_json(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(key, value)| y.get(key).is_some_and(|other| same_normalized_json(value, other)))
        }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(u, v)| same_normalized_json(u, v)),
        (Value::Number(x), Value::Number(y)) => same_number(x.as_f64(), y.as_f64()),
        _ => a == b,
    }
}

fn same_number(x: Option<f64>, y: Option<f64>) -> bool {
    let (Some(x), Some(y)) = (x, y) else { return false };
    let limit = 9_007_199_254_740_992.0;
    let integral = |value: f64| value.fract() == 0.0 && value.abs() < limit && value != 0.0;
    if integral(x) && integral(y) {
        x == y
    } else {
        x.to_bits() == y.to_bits()
    }
}

pub fn first_difference(a: &Value, b: &Value, path: &str) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for key in x.keys().chain(y.keys()) {
                match (x.get(key), y.get(key)) {
                    (Some(u), Some(v)) => {
                        if let Some(found) = first_difference(u, v, &format!("{path}/{key}")) {
                            return Some(found);
                        }
                    }
                    _ => return Some(format!("{path}/{key} is on one side only")),
                }
            }
            None
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(index, (u, v))| first_difference(u, v, &format!("{path}/{index}")))
        }
        _ => (!same_normalized_json(a, b)).then(|| format!("{path}: {a} != {b}")),
    }
}

pub fn environment_paths(name: &str) -> Option<Vec<PathBuf>> {
    let value = std::env::var(name).ok()?;
    Some(value.split(':').filter(|path| !path.is_empty()).map(PathBuf::from).collect())
}

pub fn assert_reopens_after_saving_in_the_current_version(variable: &str) {
    let Some(paths) = environment_paths(variable) else { return };
    for (index, path) in paths.iter().enumerate() {
        let original = ProjectFormat::decode(&std::fs::read(project_json_path(path)).expect("a readable project"))
            .unwrap_or_else(|error| panic!("project {index}: {error:?}"));
        let written = ProjectFormat::encode(&original).expect("encodable event");
        assert_eq!(object(&written)["formatVersion"].as_i64(), Some(ProjectFormat::CURRENT_VERSION), "project {index}");
        let archive = omstr_model::project_archive::ProjectArchive::write(&original, &std::collections::BTreeMap::new()).expect("writable archive");
        assert_eq!(omstr_model::project_archive::ProjectArchive::read(&archive).expect("readable archive").event, original, "project {index}");
    }
}
