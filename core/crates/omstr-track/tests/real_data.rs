//! 実データでの確かめ。データはリポジトリに入れず、環境変数で渡す。
//! OMSTR_TRACK_COURSE は track-course が書いたコースの JSON、OMSTR_TRACK_GPX は GPX のパスを : で区切ったもの
use std::time::Instant;

use omstr_track::{analyze, AnalysisSettings, PublishedCourse, RunInput};

#[test]
fn a_real_run_is_analysed_within_two_seconds() {
    let (Some(course), Some(gpx)) = (std::env::var_os("OMSTR_TRACK_COURSE"), std::env::var_os("OMSTR_TRACK_GPX")) else {
        eprintln!("OMSTR_TRACK_COURSE と OMSTR_TRACK_GPX が無いので飛ばす");
        return;
    };
    let course: PublishedCourse = serde_json::from_str(&std::fs::read_to_string(course).unwrap()).unwrap();
    let paths: Vec<String> = gpx.to_string_lossy().split(':').map(str::to_string).collect();
    for path in paths {
        let input = RunInput::new(path.clone(), std::fs::read_to_string(&path).unwrap());
        let started = Instant::now();
        let analysis = analyze(&course, std::slice::from_ref(&input), &AnalysisSettings::default()).unwrap();
        let report = analysis.report();
        let elapsed = started.elapsed().as_secs_f64();
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let run = &report.runs[0];
        let found = run.passages.iter().filter(|p| p.time.is_some()).count();
        eprintln!("{path}: {elapsed:.2} s, 変化 {}, 通過 {found}/{}, 合計 {:?} s", run.variation, run.passages.len(), run.total_s);
        assert!(elapsed < 2.0, "{path}: {elapsed} s");
    }
}
