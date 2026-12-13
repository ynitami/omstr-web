use std::collections::BTreeSet;

use omstr_track::geo::Xy;
use omstr_track::synth::{self, Move};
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
    shape(&serde_json::to_value(judged_report()).unwrap(), "report", &mut paths);
    shape(&serde_json::to_value(synth::judged_plan()).unwrap(), "plan", &mut paths);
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

fn judged_report() -> omstr_track::report::Report {
    let at = synth::judged_control;
    let mut legs = synth::judged_legs(3.4);
    legs[1] = vec![Move::To(Xy::new(530.0, -560.0), 3.4), Move::To(Xy::new(530.0, -460.0), 3.4), Move::To(at("72"), 3.4), Move::Punch("72"), Move::Wait(20.0)];
    let drift_start = at("73") + Xy::new(0.0, -100.0);
    legs[3] = vec![Move::To(drift_start, 3.4), Move::To(Xy::new(1050.0, -786.6), 3.4), Move::To(Xy::new(1000.0, -836.6), 3.4), Move::To(at("74"), 3.4), Move::Punch("74")];
    let wave = (0..=100).map(|i| Move::To(Xy::new(1300.0 + i as f64, -1100.0 + 8.0 * (std::f64::consts::TAU * i as f64 / 30.0).sin()), 3.4));
    legs[4] = wave.chain([Move::To(at("75"), 3.4), Move::Punch("75")]).collect();
    let runner = synth::judged_runner("判定", 2.0, legs);
    let mut run = RunInput::new(runner.name, synth::synthesize(&runner, &synth::frame()).gpx);
    run.plan = Some(synth::judged_plan());
    let report = analyze(&synth::judged_course(), &[run], &AnalysisSettings::default()).unwrap().report();
    assert!(report.mistakes.len() >= 4, "{:#?}", report.mistakes);
    report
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
