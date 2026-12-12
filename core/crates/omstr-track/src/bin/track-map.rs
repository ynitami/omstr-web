use std::process::ExitCode;

use omstr_track::map::check_contour_interval;
use omstr_track::{MapFeatures, PublishedCourse};

const USAGE: &str = "使い方: track-map map.ocd course.json [--interval 5] > map.json\n\
地図の OCAD から植生・道・等高線と、規則セットの通れない物・立入禁止の物を取り出し、course.json の地図の座標に移す。--interval は等高線の間隔（m）";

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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(map_path), Some(course_path)) = (args.first(), args.get(1)) else { return Err(USAGE.to_string()) };
    let interval = match args.iter().position(|a| a == "--interval").and_then(|i| args.get(i + 1)) {
        Some(value) => value.parse::<f64>().map_err(|_| format!("--interval {value} が数ではありません"))?,
        None => 5.0,
    };
    check_contour_interval(interval).map_err(|problem| format!("--interval: {problem}"))?;
    let bytes = std::fs::read(map_path).map_err(|e| format!("{map_path}: {e}"))?;
    let course: PublishedCourse =
        serde_json::from_str(&std::fs::read_to_string(course_path).map_err(|e| format!("{course_path}: {e}"))?).map_err(|e| format!("{course_path}: {e}"))?;
    let features = MapFeatures::from_ocad_for_course(&bytes, &course.georeference, interval)?;
    serde_json::to_string(&features).map_err(|e| e.to_string())
}
