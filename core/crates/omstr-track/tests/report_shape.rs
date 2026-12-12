use std::collections::BTreeSet;

use omstr_track::synth;
use omstr_track::{analyze, analyze_on_map, AnalysisSettings, MapSettings, RunInput};
use serde_json::Value;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/report-shape.txt");

/// 値の型と鍵の道すじだけを並べる。配列の中身は 1 つにまとめ、null とそうでないものは両方残す
fn shape(value: &Value, path: &str, out: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                shape(value, &format!("{path}.{key}"), out);
            }
        }
        Value::Array(items) => {
            out.insert(format!("{path}[]"));
            for item in items {
                shape(item, &format!("{path}[]"), out);
            }
        }
        Value::Null => {
            out.insert(format!("{path}: null"));
        }
        Value::Bool(_) => {
            out.insert(format!("{path}: bool"));
        }
        Value::Number(_) => {
            out.insert(format!("{path}: number"));
        }
        Value::String(_) => {
            out.insert(format!("{path}: string"));
        }
    }
}

fn current_shape() -> String {
    let frame = synth::frame();
    let runners = synth::straight_runners();
    let runs: Vec<RunInput> = runners.iter().map(|r| RunInput::new(r.name, synth::synthesize(r, &frame).gpx)).collect();
    let mut runs = runs;
    runs.push(RunInput::new("壊れた", "<gpx></gpx>"));
    let analysis = analyze(&synth::course(synth::STRAIGHT), &runs, &AnalysisSettings::default()).unwrap();
    let mut paths = BTreeSet::new();
    shape(&serde_json::to_value(analysis.report()).unwrap(), "report", &mut paths);
    for run in analysis.runs.iter().flatten() {
        shape(&serde_json::to_value(analysis.series(run)).unwrap(), "series", &mut paths);
    }
    shape(&serde_json::to_value(mapped_report()).unwrap(), "report", &mut paths);
    shape(&serde_json::to_value(synth::map_features()).unwrap(), "map", &mut paths);
    shape(&serde_json::to_value(MapSettings::default()).unwrap(), "mapSettings", &mut paths);
    shape(&serde_json::to_value(synth::course(synth::FORKED)).unwrap(), "course", &mut paths);
    paths.into_iter().map(|p| p + "\n").collect()
}

fn mapped_report() -> omstr_track::report::Report {
    let frame = synth::frame();
    let runs: Vec<RunInput> = synth::mapped_runners().iter().map(|r| RunInput::new(r.name, synth::synthesize(r, &frame).gpx)).collect();
    analyze_on_map(&synth::course(synth::MAPPED), Some(&synth::map_features()), &runs, &AnalysisSettings::default()).unwrap().report()
}

/// JSON の形を固定する。形を変えたら OMSTR_TRACK_BLESS=1 で書き直し、差分を見て schema を上げるか決める
#[test]
fn the_report_keeps_its_shape() {
    let current = current_shape();
    if std::env::var_os("OMSTR_TRACK_BLESS").is_some() {
        std::fs::write(FIXTURE, &current).unwrap();
    }
    let fixed = std::fs::read_to_string(FIXTURE).unwrap();
    assert_eq!(current, fixed, "JSON の形が変わった");
}

#[test]
fn the_report_names_its_schema_and_leg_keys() {
    let frame = synth::frame();
    let runner = &synth::straight_runners()[0];
    let runs = [RunInput::new(runner.name, synth::synthesize(runner, &frame).gpx)];
    let report = analyze(&synth::course(synth::STRAIGHT), &runs, &AnalysisSettings::default()).unwrap().report();
    assert_eq!(report.schema, "omstr-track/1");
    let keys: Vec<&str> = report.runs[0].legs.iter().map(|l| l.leg_key.as_str()).collect();
    assert_eq!(keys, ["S-31", "31-32", "32-33", "33-34", "34-35", "35-F"]);
    assert_eq!(report.course.variations[0].leg_keys, keys);
}

#[test]
fn findings_name_the_vocabulary_version_and_leg_key() {
    let report = mapped_report();
    assert_eq!(report.map.as_ref().unwrap().vocabulary.version, "causes-1");
    let finding = &report.findings[0];
    let keys = &report.runs.iter().find(|r| r.name == finding.run).unwrap().legs;
    assert!(keys.iter().any(|leg| leg.leg_key == finding.leg_key));
    let json = serde_json::to_value(&report).unwrap();
    assert!(json["findings"][0]["legKey"].is_string());
    assert!(!report.findings.is_empty() && report.findings.iter().all(|f| f.vocabulary == "causes-1"));
    assert!(json["findings"].as_array().unwrap().iter().all(|f| f["vocabulary"] == "causes-1"));
    assert_eq!(json["map"]["vocabulary"]["version"], "causes-1");
}
