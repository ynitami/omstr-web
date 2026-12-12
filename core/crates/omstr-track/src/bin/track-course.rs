use std::process::ExitCode;

use omstr_track::course::CourseDefinition;
use omstr_track::gpx::parse_gpx;
use omstr_track::ocad_map::CourseSetting;

const USAGE: &str = "使い方: track-course course-setting.ocd [--course 名前 | --visited run.gpx [--radius 30]] > course.csv";

fn main() -> ExitCode {
    match run() {
        Ok(csv) => {
            print!("{csv}");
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
    let path = args.first().ok_or(USAGE)?;
    let option = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let setting = CourseSetting::parse(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?)?;
    let course = if let Some(name) = option("--course") {
        setting.course(name)?
    } else if let Some(gpx) = option("--visited") {
        let radius = option("--radius").and_then(|v| v.parse().ok()).unwrap_or(30.0);
        let track = parse_gpx(&std::fs::read_to_string(gpx).map_err(|e| format!("{gpx}: {e}"))?).map_err(|e| format!("{gpx}: {e:?}"))?;
        let points: Vec<_> = track.points.iter().map(|p| p.position).collect();
        CourseDefinition::visited("visited", &setting.controls, &points, radius)
    } else {
        let names: Vec<&str> = setting.courses.iter().map(|(name, _)| name.as_str()).collect();
        return Err(format!("{USAGE}\nコース: {}（コントロール {} 個）", names.join(", "), setting.controls.len()));
    };
    Ok(course.controls.iter().map(|c| format!("{},{:.7},{:.7}\n", c.code, c.position.lat, c.position.lon)).collect())
}
