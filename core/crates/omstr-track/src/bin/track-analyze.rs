use std::path::Path;
use std::process::ExitCode;

use omstr_track::course::CourseDefinition;
use omstr_track::geo::LocalFrame;
use omstr_track::gpx::parse_gpx;
use omstr_track::run::Run;
use omstr_track::{analyze, AnalysisSettings};

const USAGE: &str = "使い方: track-analyze [--radius 30] [--map map.ocd] [--interval 5] course.csv run1.gpx [run2.gpx ...]";

fn main() -> ExitCode {
    match run() {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, String> {
    let mut settings = AnalysisSettings::default();
    let mut paths = Vec::new();
    let mut map_path: Option<String> = None;
    let mut contour_interval_m = 5.0;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--radius" {
            settings.passage.radius_m = args.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?;
        } else if arg == "--map" {
            map_path = Some(args.next().ok_or(USAGE)?);
        } else if arg == "--interval" {
            contour_interval_m = args.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?;
        } else {
            paths.push(arg);
        }
    }
    let [course_path, gpx_paths @ ..] = &paths[..] else { return Err(USAGE.to_string()) };
    if gpx_paths.is_empty() {
        return Err(USAGE.to_string());
    }

    let read = |path: &str| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"));
    let stem = |path: &str| Path::new(path).file_stem().map_or(path.to_string(), |s| s.to_string_lossy().into_owned());
    let course = CourseDefinition::parse_csv(stem(course_path), &read(course_path)?).map_err(|e| format!("{course_path}: {e}"))?;
    let frame = LocalFrame::centered_on(&course.positions());
    let runs = gpx_paths
        .iter()
        .map(|path| {
            let track = parse_gpx(&read(path)?).map_err(|e| format!("{path}: {e}"))?;
            Run::from_gpx(&stem(path), &track, &frame).map_err(|e| format!("{path}: {e}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let terrain = map_path.map(|path| load_map(&path, &frame, contour_interval_m)).transpose()?;
    Ok(analyze(&course, &runs, frame, terrain, settings).to_json().pretty())
}

#[cfg(feature = "ocad")]
fn load_map(path: &str, frame: &LocalFrame, contour_interval_m: f64) -> Result<omstr_track::terrain::Terrain, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    omstr_track::ocad_map::terrain_from_ocad(&bytes, frame, contour_interval_m).map_err(|e| format!("{path}: {e}"))
}

#[cfg(not(feature = "ocad"))]
fn load_map(_: &str, _: &LocalFrame, _: f64) -> Result<omstr_track::terrain::Terrain, String> {
    Err("地図を読むには ocad の機能を有効にしてビルドしてください".to_string())
}
