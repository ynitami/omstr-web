//! 実データでの確かめ。データはリポジトリに入れず、環境変数で渡す。
//! OMSTR_TRACK_COURSE は track-course が書いたコースの JSON、OMSTR_TRACK_GPX は GPX のパスを : で区切ったもの。
//! OMSTR_TRACK_MAP を渡すと地図も読む。track-map が書いた JSON か、ocad の機能つきなら .ocd そのもの（等高線の間隔は OMSTR_TRACK_CONTOUR_INTERVAL、既定 5 m）
use std::time::Instant;

use omstr_track::{analyze_on_map, AnalysisSettings, MapFeatures, PublishedCourse, RunInput};

fn map_for(course: &PublishedCourse) -> Option<MapFeatures> {
    let path = std::env::var("OMSTR_TRACK_MAP").ok()?;
    if path.ends_with(".ocd") {
        let interval = std::env::var("OMSTR_TRACK_CONTOUR_INTERVAL").map_or(5.0, |v| v.parse().unwrap());
        return Some(read_ocd(&path, course, interval));
    }
    Some(serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap())
}

#[cfg(feature = "ocad")]
fn read_ocd(path: &str, course: &PublishedCourse, interval: f64) -> MapFeatures {
    MapFeatures::from_ocad_for_course(&std::fs::read(path).unwrap(), &course.georeference, interval).unwrap()
}

#[cfg(not(feature = "ocad"))]
fn read_ocd(_: &str, _: &PublishedCourse, _: f64) -> MapFeatures {
    panic!(".ocd を読むには --features ocad が要る")
}

#[test]
fn a_real_run_is_analysed_within_two_seconds() {
    let (Some(course), Some(gpx)) = (std::env::var_os("OMSTR_TRACK_COURSE"), std::env::var_os("OMSTR_TRACK_GPX")) else {
        eprintln!("OMSTR_TRACK_COURSE と OMSTR_TRACK_GPX が無いので飛ばす");
        return;
    };
    let course: PublishedCourse = serde_json::from_str(&std::fs::read_to_string(course).unwrap()).unwrap();
    let map = map_for(&course);
    let paths: Vec<String> = gpx.to_string_lossy().split(':').map(str::to_string).collect();
    for path in paths {
        let input = RunInput::new(path.clone(), std::fs::read_to_string(&path).unwrap());
        let started = Instant::now();
        let analysis = analyze_on_map(&course, map.as_ref(), std::slice::from_ref(&input), &AnalysisSettings::default()).unwrap();
        let report = analysis.report();
        let elapsed = started.elapsed().as_secs_f64();
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let run = &report.runs[0];
        let found = run.passages.iter().filter(|p| p.time.is_some()).count();
        eprintln!("{path}: {elapsed:.2} s, 変化 {}, 通過 {found}/{}, 合計 {:?} s", run.variation, run.passages.len(), run.total_s);
        for finding in &report.findings {
            eprintln!("  {} {} {:.0}-{:.0} s 損 {:.0} s {:?}", finding.leg_key, finding.kind, finding.from_s, finding.to_s, finding.estimated_loss_s, finding.causes);
        }
        assert!(elapsed < 2.0, "{path}: {elapsed} s");
    }
}
